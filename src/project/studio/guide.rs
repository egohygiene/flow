//! Select a single operation over the existing Studio owners. Never run suggested argv.
use super::*;

fn action(stage: &str, note: &str, argv: Value) -> Value {
    json!({"stage":stage, "note":note, "argv":argv})
}

fn rows(report: &Value) -> Result<&[Value], Error> {
    report["stages"].as_array().map(Vec::as_slice).ok_or_else(|| invalid("missing Studio stages"))
}

fn progress(stages: &[Value]) -> Value {
    let accepted = stages.iter().filter(|s| s["state"] == "accepted").count();
    let attention = stages.iter().filter(|s| matches!(s["state"].as_str(),
        Some("preparation_interrupted" | "recovery_required" | "requires_mp4_master_at_most_1_gib"))).count();
    json!({"accepted":accepted, "total":stages.len(), "needs_attention":attention,
           "remaining":stages.len() - accepted})
}

fn choices(report: &Value, preset: &Path, work: &Path) -> Result<Vec<Value>, Error> {
    let mut actions = vec![];
    if report["preparable"].as_array().is_some_and(|a| !a.is_empty()) {
        actions.push(action("studio", "Review the plan, then prepare only missing branches.",
            json!(["flow","studio","--preset",preset,"--work",work,"--expect-plan-sha256",report["plan_sha256"]])));
    }
    for stage in rows(report)? {
        let id = stage["id"].as_str().ok_or_else(|| invalid("missing stage identity"))?;
        match stage["state"].as_str() {
            Some("awaiting_approval_or_run") => {
                let file = stage["plan"].as_str().ok_or_else(|| invalid("missing plan path"))?;
                let root = Path::new(file).parent().ok_or_else(|| invalid("missing plan parent"))?;
                let approval = root.join("approval.json");
                if !approval.try_exists().map_err(|_| invalid("cannot observe approval path"))? {
                    let mut argv = vec![json!("flow"), json!("approve"), json!("--plan"), json!(file),
                        json!("--output"), json!(approval), json!("--acknowledge-trusted-unconfined")];
                    if id != "inspection" { argv.push(json!("--acknowledge-unqualified-candidate")); }
                    argv.push(json!("--approved-by"));
                    let mut row = action(id, "Inspect the plan and trust scope. Supply your reviewer ID only if approved.", json!(argv));
                    row["required_value"] = json!("REVIEWER");
                    actions.push(row);
                }
                actions.push(action(id, "Run only with a reviewed approval. Flow checks the plan and approval together.",
                    json!(["flow","run","--plan",file,"--approval",approval])));
            }
            Some("awaiting_hevc_preview_and_approval") => actions.push(action(id,
                "Preview the HEVC job before separate approval.",
                json!(["flow","studio-hevc","--preset",preset,"--selection",work,"--member",
                    id.strip_prefix("hevc:").ok_or_else(|| invalid("invalid HEVC stage"))?]))),
            Some("requires_mp4_master_at_most_1_gib") => actions.push(action(id,
                "Select an eligible MP4 master up to 1 GiB or omit this copy.", json!([]))),
            Some("preparation_interrupted") => {
                let mut retry = action(id, "Preserve the incomplete preparation. Write a new sibling work document.",
                    json!(["flow","studio-recover","--preset",preset,"--work",work,"--stage",id,
                           "--expect-plan-sha256",report["plan_sha256"],"--output"]));
                retry["required_value"] = json!("NEW_WORK");
                actions.push(retry);
            }
            Some("recovery_required") => {
                let argv = match stage["directory"].as_str() {
                    Some(root) if !id.starts_with("hevc:") =>
                        json!(["flow","status","--run-directory",Path::new(root).join("run")]),
                    _ => json!([]),
                };
                actions.push(action(id, "Preserve the attempt and inspect the owner's recovery instructions.", argv));
            }
            Some("needs_preparation" | "awaiting_clean_master" | "accepted") => {}
            _ => return Err(invalid("unknown Studio state")),
        }
    }
    Ok(actions)
}

pub(crate) fn guide(
    preset: &Path, work: &Path, plan_pin: Option<&str>, catalog_pin: Option<&str>,
    output: Option<&Path>, token: &dyn CancellationSignal,
) -> Result<Value, Error> {
    if catalog_pin.is_some() != output.is_some() || (plan_pin.is_some() && output.is_some()) {
        return Err(error(Code::Usage, "choose preview, one plan pin, or one catalog pin with a fresh output directory"));
    }
    cancelled(token)?;
    utf8(preset)?;
    utf8(work)?;
    if let Some(root) = output { utf8(root)?; }
    let selected = plan::documents(preset, work)?;
    let summary = selected.summary()?;
    let mut guide = json!({
        "schema_version":"flow.studio-guide/v1", "work_id":selected.work.metadata.work_id,
        "selection":summary, "provider_invoked":false,"approval_created":false,
        "publication_authorized":false,"release_qualified":false,"stages":[], "next":[]
    });
    if selected.studio.installation.is_none() {
        if plan_pin.is_some() || output.is_some() {
            return Err(error(Code::Unavailable, "select a verified installation before preparation or packaging"));
        }
        plan::current(&selected, preset, work)?;
        guide["phase"] = json!("preview_only");
        guide["stages"] = json!(summary["steps"].as_array().ok_or_else(|| invalid("missing steps"))?
            .iter().map(|s| json!({"id":s["id"], "state":"planned_only",
                "owner":s["owner"],"depends_on":s["depends_on"]})).collect::<Vec<_>>());
        guide["progress"] = progress(rows(&guide)?);
        guide["next"] = json!([action("installation",
            "Select the verified local installation and configure the chosen tools. No input media was opened.", json!([]))]);
        return Ok(guide);
    }
    if let (Some(root), Some(expected)) = (output, catalog_pin) {
        let receipt = package::package(preset, work, expected, root, token)?;
        let command = if selected.work.handoff.is_some() { "studio-report" } else { "studio-verify" };
        guide["phase"] = json!("packaged_for_review");
        guide["next"] = json!([action("handoff", "Keep the manifest digest separately. Review the copied files.",
            json!(["flow",command,"--directory",root,"--manifest-sha256",receipt["manifest_sha256"]]))]);
        guide["package"] = receipt;
        guide["directory"] = json!(root);
        return Ok(guide);
    }
    let report = plan::inspect(preset, work, plan_pin, token)?;
    plan::current(&selected, preset, work)?;
    guide["stages"] = report["stages"].clone();
    guide["progress"] = progress(rows(&report)?);
    guide["plan_sha256"] = report["plan_sha256"].clone();
    if report["all_accepted"] != true {
        guide["phase"] = json!(if guide["progress"]["needs_attention"] == 0 {
            "in_progress"
        } else { "needs_attention" });
        guide["next"] = json!(choices(&report, preset, work)?);
        return Ok(guide);
    }
    let catalog = catalog::catalog(preset, work, token)?;
    if catalog["plan_sha256"] != report["plan_sha256"] || catalog["complete"] != true {
        return Err(error(Code::StalePlan, "stage evidence changed, inspect Studio again"));
    }
    let within = catalog["within_package_limits"] == true;
    guide["phase"] = json!(if within { "review_catalog" } else { "package_limits_exceeded" });
    let mut next = action("catalog", "Inspect every file and assignment before copying.",
        json!(["flow","studio-catalog","--preset",preset,"--selection",work]));
    let mut collection = vec![next];
    if within {
        next = action("package", "Select a fresh private package directory.",
            json!(["flow","studio","--preset",preset,"--work",work,
                "--expect-catalog-sha256",catalog["catalog_sha256"],"--output-directory"]));
        next["required_value"] = json!("PACKAGE");
        collection.push(next);
    }
    guide["catalog_sha256"] = catalog["catalog_sha256"].clone();
    guide["next"] = json!(collection);
    Ok(guide)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_guide_has_no_media_or_write_effects() {
        let root = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("flow-guide-{}", std::process::id()));
        create(&root).unwrap();
        let preset = root.join("my studio.json");
        let work = root.join("work 雪.json");
        write(&preset, include_bytes!("../../../examples/publishing/studio.json")).unwrap();
        write(&work, include_bytes!("../../../examples/publishing/work.json")).unwrap();
        let call = |plan, catalog, output| guide(&preset, &work, plan, catalog, output, &crate::NeverCancelled);
        let result = call(None,None,None).unwrap();
        assert_eq!(result["phase"], "preview_only");
        assert_eq!(result["stages"].as_array().unwrap().len(), 4);
        assert_eq!(result["provider_invoked"], false);
        let pin = "b".repeat(64);
        let output = root.join("out");
        assert!(call(Some(&pin), None, None).is_err());
        assert!(call(None, Some(&pin), Some(&output)).is_err());
        assert!(call(Some(&pin), Some(&pin), Some(&output)).is_err());
        assert!(call(None, None, Some(&output)).is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn recovery_uses_status_for_runs_and_a_new_work_file_only_for_preparation() {
        let report = json!({"stages":[
            {"id":"audio_bundle","state":"preparation_interrupted"},
            {"id":"clean_master","directory":"/a b","state":"recovery_required"},
            {"id":"lyrics_bundle","state":"accepted"}
        ],"plan_sha256":"pin"});
        let actions = choices(&report, Path::new("/preset"), Path::new("/work")).unwrap();
        assert_eq!(actions[0]["argv"][1],"studio-recover");
        assert_eq!(actions[0]["required_value"],"NEW_WORK");
        assert_eq!(actions[1]["argv"],json!(["flow","status","--run-directory","/a b/run"]));
        assert_eq!(progress(rows(&report).unwrap()),json!({"accepted":1,"total":3,"needs_attention":2,"remaining":2}));
    }

    #[test]
    fn guided_argv_preserves_paths_and_native_trust_boundary() {
        let report = json!({"preparable":[], "stages":[
            {"id":"lyrics_bundle","plan":"/a b/song 雪.json","state":"awaiting_approval_or_run"},
            {"id":"inspection","plan":"/other/check.json","state":"awaiting_approval_or_run"},
            {"id":"clean_master","state":"accepted"}
        ]});
        let actions = choices(&report, Path::new("/preset"), Path::new("/work")).unwrap();
        assert_eq!(actions.len(),4);
        assert_eq!(actions[0]["argv"][3],"/a b/song 雪.json");
        assert!(actions[0].to_string().contains("unqualified-candidate"));
        assert!(!actions[2].to_string().contains("unqualified-candidate"));
        assert_eq!(actions[0]["required_value"],"REVIEWER");
        assert_eq!(actions[1]["argv"][1],"run");
    }
}
