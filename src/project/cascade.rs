//! Read-only projection of the two existing publishing project owners.
//! No media, installation, provider or approval is opened or created.
use super::{Code, Error, command, error, journey, native, preset};
use serde_json::{Value, json};

fn invalid() -> Error {
    error(Code::InvalidInput, "expected named publishing inputs and matching finishing settings")
}

pub(super) fn row(id: &str, owner: &str, inputs: &[&str], needs: &[&str], reviews: &[&str]) -> Value {
    json!({"id":id, "owner":owner, "inputs":inputs, "depends_on":needs,
           "reviews":reviews, "required":true})
}

fn manual(project: &super::Project) -> Vec<Value> {
    let mut stages = vec![
        row("source_video", "aniflow", &["video", "video_configuration"], &[], &["source_plan"]),
        row("lyrics_bundle", "renderflow", &["manual_srt", "language"], &[], &["words", "timing"]),
    ];
    if project.audio.is_some() {
        stages.push(row("audio_bundle", "renderflow", &["audio", "audio_options"], &[], &["audio_plan"]));
    }
    stages
}

pub(super) fn variants(settings: &journey::Finishing, profile: &str) -> Result<Vec<Value>, Error> {
    native::validate_variant_rows(&settings.variants)?;
    let mut rows = vec![row("clean_master", "aniflow", &["source_plan"], &[], &["source_plan"])];
    rows[0]["source_profile"] = json!(profile);
    for item in &settings.variants {
        let role = item["role"].as_str().ok_or_else(invalid)?;
        let id = item["id"].as_str().ok_or_else(invalid)?;
        let mut inputs = vec!["delivery"];
        let mut reviews = vec!["finishing_plan"];
        if role == "clean" {
            if settings.clean_delivery.is_none() { return Err(invalid()); }
            inputs.push("clean_delivery");
        }
        if role.starts_with("watermarked") {
            match (&settings.creator_text, &settings.creator_image) {
                (Some(_), None) => inputs.push("creator_text"),
                (None, Some(_)) => inputs.push("creator_image"),
                _ => return Err(invalid()),
            }
            reviews.push("brand");
        }
        if role.contains("captioned") {
            inputs.extend(["manual_srt", "captions", "caption_review"]);
            reviews.extend(["words", "timing", "font_and_preview"]);
        }
        let mut variant = row(&format!("variant:{id}"), "aniflow", &inputs, &["clean_master"], &reviews);
        if role.ends_with("_share") {
            let limit = settings.share_selection.as_ref()
                .and_then(|selection| selection["exclusive_maximum_bytes"].as_u64())
                .filter(|n| (1..=105_000_000).contains(n)).ok_or_else(invalid)?;
            variant["inputs"].as_array_mut().ok_or_else(invalid)?.push(json!("share"));
            variant["exclusive_maximum_bytes"] = json!(limit);
        }
        for field in ["role", "required", "output_path", "audio"] {
            variant[field] = item[field].clone();
        }
        rows.push(variant);
    }
    Ok(rows)
}

/// Resolve an existing preset and selection. Dependencies are logical, never shell instructions.
///
/// # Errors
/// Rejects ambiguous documents, unsupported settings and unsafe finishing members.
pub fn preview(config: &[u8], work: &[u8]) -> Result<Value, Error> {
    let preset_doc: Value = command::strict_json::decode(config, 262_144)?;
    let work_doc: Value = command::strict_json::decode(work, 16_777_216)?;
    if !preset_doc.is_object() || !work_doc.is_object() { return Err(invalid()); }
    if preset_doc["schema_version"] == "flow.studio-preset/v1" {
        return super::studio::cascade(config, work);
    }
    let (family, id, project, stages, destinations) =
        if preset_doc["schema_version"] == "flow.publishing-journey-preset/v1" {
            let result = journey::preset::resolve(config, work)?;
            let p = &result.project;
            let stages = variants(&p.finishing, &p.source.row.profile)?;
            ("journey", result.preset_id, result.project_sha256, stages, json!([]))
        } else {
            let settings = preset::Preset::from_json_slice(config)?;
            let result = preset::resolve_selection(&settings, work)?;
            let p = &result.project;
            ("manual_srt", result.preset_id, result.project_sha256, manual(p), json!(p.destinations))
        };
    let required: Vec<_> = stages.iter().filter(|step| step["required"] == true)
        .map(|step| &step["id"]).collect();
    Ok(json!({
        "schema_version": "flow.publishing-cascade/v1", "family": family, "preset_id": id,
        "preset_file_sha256": command::hash(config), "selection_file_sha256": command::hash(work),
        "project_sha256": project, "steps": stages, "required_artifacts": required,
        "requested_destinations": destinations,
        "before_handoff": ["verify_current_artifacts", "final_audio_and_video_qc", "review_exact_package"],
        "next_command": "project-resolve", "media_inspected": false,
        "provider_invoked": false, "approval_created": false, "publication_authorized": false
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::delivery::parse;

    fn synthetic() -> (Vec<u8>, Value) {
        let config = include_str!("../../examples/publishing/preset.json.in")
            .replace("REPLACE_WITH_EXACT_INSTALLATION_RECEIPT_SHA256", &"a".repeat(64));
        let work = serde_json::from_str(include_str!("../../examples/publishing/selection.json.in")).unwrap();
        (config.into_bytes(), work)
    }

    #[test]
    fn manual_selection_changes_only_the_requested_branches() {
        let (config, mut work) = synthetic();
        let full = preview(&config, &serde_json::to_vec(&work).unwrap()).unwrap();
        assert_eq!(full["required_artifacts"], json!(["source_video","lyrics_bundle","audio_bundle"]));
        assert_eq!(full["publication_authorized"], false);
        assert_eq!(full["provider_invoked"], false);
        assert!(!full.to_string().contains("/absolute/private"));
        work["audio"] = Value::Null;
        work["destinations"] = json!(["archive"]);
        let no_audio = preview(&config, &serde_json::to_vec(&work).unwrap()).unwrap();
        assert_eq!(no_audio["required_artifacts"], json!(["source_video","lyrics_bundle"]));
        assert_eq!(full["steps"][1], no_audio["steps"][1]);
        assert_eq!(no_audio["requested_destinations"], json!(["archive"]));
        assert_ne!(full["project_sha256"], no_audio["project_sha256"]);
        work["manual_srt"] = Value::Null;
        assert!(preview(&config, &serde_json::to_vec(&work).unwrap()).is_err());
    }

    #[test]
    fn accepts_existing_v2_and_refuses_implicit_hooks() {
        let (config, _) = synthetic();
        let raw = include_bytes!("../../examples/publishing/selection-v2.json.in");
        let once = preview(&config, raw).unwrap();
        assert_eq!(once, preview(&config, raw).unwrap());
        let mut work: Value = serde_json::from_slice(raw).unwrap();
        work["upload"] = json!(true);
        assert!(preview(&config, &serde_json::to_vec(&work).unwrap()).is_err());
        let args = ["project-cascade", "--preset", "/p", "--selection", "/s"];
        assert!(parse(args.into_iter().map(Into::into).collect()).is_ok());
        assert!(parse(args.into_iter().chain(["--output","/out"]).map(Into::into).collect()).is_err());
    }

    #[test]
    fn only_the_selected_master_children_depend_on_brand_lyrics_and_share() {
        let mut finishing: journey::Finishing = serde_json::from_value(json!({
            "coordinator_schema":"aniflow.finishing-coordinator-request/v4",
            "project_schema":"aniflow.finishing-variants-request/v4",
            "delivery":{}, "clean_delivery":{}, "creator_text":{}, "captions":{},
            "caption_review":{}, "share":{}, "share_selection":{"exclusive_maximum_bytes":105000000},
            "variants":[
                {"id":"clean","role":"clean","required":true,"output_path":"clean.mp4",
                 "destinations":[],"audio":"preserve_exact"},
                {"id":"small","role":"watermarked_captioned_share","required":false,
                 "output_path":"small.mp4","destinations":[],"audio":"preserve_exact"}
            ]
        })).unwrap();
        let rows = variants(&finishing, "source-video-import-v1").unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1]["inputs"], json!(["delivery","clean_delivery"]));
        assert_eq!(rows[2]["inputs"], json!(["delivery","creator_text","manual_srt",
                                              "captions","caption_review","share"]));
        assert_eq!(rows[2]["depends_on"], json!(["clean_master"]));
        assert_eq!(rows[2]["required"], false);
        assert_eq!(rows[2]["exclusive_maximum_bytes"], 105_000_000);
        finishing.variants[1]["output_path"] = json!("CLEAN.mp4");
        assert!(variants(&finishing, "source-video-import-v1").is_err());
    }
}
