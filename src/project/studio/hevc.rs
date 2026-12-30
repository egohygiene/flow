//! Renderflow whole-file HEVC is separate from an Aniflow size-limited share.
use super::*;
use crate::command::{delivery::Arguments, ffmpeg_export, ffmpeg_presets};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    provider: FilePin,
    tools_directory: PathBuf,
    presets: BTreeMap<String, Value>,
    #[serde(default = "ffmpeg_presets::initial_receipt", skip_serializing_if = "legacy_receipt")]
    receipt_version: u8,
}

fn settings(selected: &Selection) -> Result<&Settings, Error> {
    selected.studio.hevc.as_ref().ok_or_else(|| invalid("select HEVC settings in the studio preset"))
}

fn legacy_receipt(version: &u8) -> bool { *version == 1 }

fn step(input: &str, output: &str, preset: &Value, receipt_version: u8) -> Result<Value, Error> {
    let raw = bytes(&json!({"schema_version":"flow.ffmpeg-pipeline/v1","source":input,
        "steps":[{"input":input,"output":output,"preset":preset,"receipt_version":receipt_version}]}))?;
    Ok(ffmpeg_presets::plan(&raw)?["steps"][0].clone())
}

pub(super) fn validate(selected: &Selection) -> Result<(), Error> {
    let w = &selected.work;
    if !w.hevc.is_empty() && (w.video.is_none() || selected.studio.hevc.is_none()) {
        return Err(invalid("HEVC requires a video and named presets"));
    }
    let Some(config) = &selected.studio.hevc else { return Ok(()); };
    let provider = native::path(&config.provider.path)?;
    native::path(&NativePath::from_path(&config.tools_directory))?;
    if overlap(&w.workspace, &provider) || overlap(&w.workspace, &config.tools_directory)
        || !release_cohort::is_digest(&config.provider.sha256)
        || !(1..=1_073_741_824).contains(&config.provider.byte_count)
        || !(1..=16).contains(&config.presets.len())
        || w.hevc.iter().collect::<BTreeSet<_>>().len() != w.hevc.len()
        || w.hevc.iter().any(|id| !config.presets.contains_key(id)) {
        return Err(invalid("unique HEVC names, pinned provider and separate tools required"));
    }
    for (id, preset) in &config.presets {
        if id.is_empty() || id.len() > 48
            || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_".contains(&b)) {
            return Err(invalid("invalid HEVC member name"));
        }
        step("/preview/source.mp4", "/preview/copy.mp4", preset, config.receipt_version)?;
    }
    Ok(())
}

pub(super) fn summary(selected: &Selection, id: &str) -> Result<Value, Error> {
    let config = settings(selected)?;
    let preset = &config.presets[id];
    let mut row = cascade::row(&format!("hevc:{id}"), "renderflow", &["hevc_preset"],
        &["clean_master"], &["hevc_preview", "final_media"]);
    row["preset"] = step("/preview/source.mp4", "/preview/copy.mp4", preset, config.receipt_version)?["preset"].clone();
    if config.receipt_version == 2 { row["receipt_version"] = json!(2); }
    row["maximum_input_bytes"] = json!(1_073_741_824u64);
    Ok(row)
}

pub(super) struct Target {
    pub(super) stage: Value,
    pub(super) member: Option<catalog::Member>,
}

fn acceptance<'a>(plan_sha256: &str, receipt: &'a native::Receipt, master: &FilePin) -> Result<&'a str, Error> {
    if receipt.plan_sha256 != plan_sha256 || !receipt.artifacts.contains(master)
        || !release_cohort::is_digest(&receipt.acceptance_sha256) {
        return Err(error(Code::StalePlan, "HEVC parent does not match the observed acceptance"));
    }
    Ok(&receipt.acceptance_sha256)
}

fn job(selected: &Selection, source: &native::Plan, receipt: &native::Receipt, master: &FilePin, id: &str,
       token: &dyn CancellationSignal) -> Result<Value, Error> {
    let config = settings(selected)?;
    config.provider.current(1_073_741_824, token)?;
    let parent_digest = acceptance(&source.plan_sha256, receipt, master)?;
    let input = native::path(&master.path)?;
    let preset = &config.presets[id];
    let tools = ffmpeg_export::identities(&native::path(&config.provider.path)?,
        &config.tools_directory, &input, token)?;
    let key = hash(&json!({"executables":tools,"id":id, "source_plan":source.plan_sha256,
        "parent_acceptance":parent_digest, "master":master,
        "provider":config.provider, "tools":config.tools_directory, "preset":preset}))?;
    let key = if config.receipt_version == 2 {
        hash(&json!({"base":key,"receipt_version":2}))?
    } else { key };
    let base = selected.work.workspace.join(format!("hevc-{id}-{key}"));
    let step = step(utf8(&input)?, utf8(&base.with_extension("mp4"))?, preset, config.receipt_version)?;
    let bound = ffmpeg_export::bind(&step, &key, &native::path(&config.provider.path)?,
        &config.tools_directory, Some(&base.with_extension("json")), Some(parent_digest), token)?;
    if bound["identities"] != tools || bound["identities"]["source_sha256"] != master.sha256
        || bound["identities"]["provider_sha256"] != config.provider.sha256 {
        return Err(error(Code::StalePlan, "HEVC provider or accepted master changed"));
    }
    Ok(bound)
}

fn eligible(master: &FilePin) -> Result<bool, Error> {
    Ok(master.byte_count <= 1_073_741_824 && native::path(&master.path)?.extension()
        .and_then(|s| s.to_str()).is_some_and(|s| s.eq_ignore_ascii_case("mp4")))
}

fn exists(path: &str) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err(invalid("expected a regular HEVC member")),
    }
}

pub(super) fn targets(selected: &Selection, source: Option<&native::Plan>,
                      receipt: Option<&native::Receipt>, token: &dyn CancellationSignal) -> Result<Vec<Target>, Error> {
    if selected.work.hevc.is_empty() { return Ok(vec![]); }
    let parent = source.map(|plan| native::source_master(plan, token)).transpose()?;
    let mut results = vec![];
    for id in &selected.work.hevc {
        let name = format!("hevc:{id}");
        let mut stage = json!({"id":name,"depends_on":["clean_master"],"state":"awaiting_clean_master"});
        let mut member = None;
        if let (Some(plan), Some(parent)) = (source, &parent) {
            let receipt = receipt.ok_or_else(|| invalid("missing clean master receipt"))?;
            stage["source_plan_sha256"] = json!(plan.plan_sha256);
            stage["parent_acceptance_sha256"] = json!(receipt.acceptance_sha256);
            if !eligible(&parent.master)? {
                stage["state"] = json!("requires_mp4_master_at_most_1_gib");
            } else {
                let bound = job(selected, plan, receipt, &parent.master, id, token)?;
                stage["branch_sha256"] = json!(hash(&bound)?);
                let output = bound["step"]["output"].as_str().ok_or_else(|| invalid("missing HEVC output"))?;
                let record = bound["evidence"].as_str().ok_or_else(|| invalid("missing HEVC receipt"))?;
                match (exists(output)?, exists(record)?) {
                    (false, false) => stage["state"] = json!("awaiting_hevc_preview_and_approval"),
                    (true, true) => {
                        let result = ffmpeg_export::retained(&bound, token)?;
                        let file = FilePin::observe(&NativePath::from_path(Path::new(output)),
                            selected.studio.limits.max_output_bytes, token)?;
                        if result["output_sha256"] != file.sha256 {
                            return Err(error(Code::StalePlan, "HEVC output changed"));
                        }
                        let digest = hash(&result)?;
                        stage["state"] = json!("accepted");
                        stage["acceptance_sha256"] = json!(digest);
                        member = Some(catalog::Member {
                            stage: name, plan_sha256: Some(hash(&bound)?), acceptance_sha256: Some(digest),
                            artifact: native::ArtifactDescription {
                                artifact_id:id.clone(), purpose:"hevc_copy".into(), file,
                            },
                        });
                    }
                    _ => stage["state"] = json!("recovery_required"),
                }
            }
        }
        results.push(Target { stage, member });
    }
    Ok(results)
}

pub(crate) fn export(preset: &Path, work: &Path, id: &str, args: &Arguments,
                     token: &dyn CancellationSignal) -> Result<Value, Error> {
    let selected = plan::documents(preset, work)?;
    if !selected.work.hevc.iter().any(|s| s == id) { return Err(invalid("unselected HEVC member")); }
    let current = || {
        let (source, receipt) = plan::accepted_source(&selected, token)?;
        let parent = native::source_master(&source, token)?;
        if !eligible(&parent.master)? { return Err(invalid("HEVC needs an MP4 master up to 1 GiB")); }
        let value = job(&selected, &source, &receipt, &parent.master, id, token)?;
        plan::current(&selected, preset, work)?;
        Ok(value)
    };
    let bound = current()?;
    ffmpeg_export::submit(args, &bound, token, || {
        if current()? != bound { return Err(error(Code::StalePlan, "HEVC selection changed")); }
        Ok(())
    })
}

#[cfg(test)]
#[test]
fn bind_acceptance_separately_from_source_plan_and_master_bytes() {
    let path = NativePath::from_path(Path::new("/synthetic/master.mp4"));
    let master = FilePin { path:path.clone(), sha256:"a".repeat(64), byte_count:42 };
    let plan = "b".repeat(64);
    let evidence = "c".repeat(64);
    let mut receipt = native::Receipt {
        schema_version:native::RECEIPT_SCHEMA.into(), plan_sha256:plan.clone(),
        row_subject_sha256:"d".repeat(64), native_run:path.clone(), native_intent_sha256:"e".repeat(64),
        acceptance_file:path, acceptance_sha256:evidence.clone(), artifacts:vec![master.clone()],
        state:native::State::Complete, release_qualified:false, creative_approval_inferred:false,
        publication_authority:false,
    };
    assert_eq!(acceptance(&plan, &receipt, &master).unwrap(), evidence.as_str());
    assert!(acceptance(&evidence, &receipt, &master).is_err());
    receipt.artifacts[0].byte_count += 1;
    assert!(acceptance(&plan, &receipt, &master).is_err());
}
