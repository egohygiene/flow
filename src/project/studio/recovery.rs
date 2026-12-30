//! Recover a missing preparation commit point without editing prior evidence.
use super::*;

pub(super) fn validate(selected: &Selection) -> Result<(), Error> {
    let w = &selected.work;
    for (id, previous) in &w.retries {
        let selected = match id.as_str() {
            "clean_master" => w.video.is_some(),
            "lyrics_bundle" => w.manual_srt.is_some(),
            "audio_bundle" => w.audio.is_some(),
            "inspection" => w.inspection.is_some(),
            _ => id.strip_prefix("variant:").is_some_and(|v| w.variants.iter().any(|s| s == v)),
        };
        if !selected || !release_cohort::is_digest(previous) {
            return Err(invalid("retry needs a selected preparation and its previous branch digest"));
        }
    }
    Ok(())
}

pub(super) fn branch(selected: &Selection, id: &str, key: String) -> Result<String, Error> {
    let Some(previous) = selected.work.retries.get(id) else { return Ok(key); };
    hash(&json!({"schema_version":"flow.studio-retry/v1","stage":id,"base":key,"previous":previous}))
}

// The owner validates an existing final document, including any malformed bytes.
// Only known, regular pre-commit files may be left in an interrupted directory.
fn partial(root: &Path, last: &str, allowed: &[&str]) -> Result<bool, Error> {
    match fs::symlink_metadata(root.join(last)) {
        Ok(m) if m.is_file() => return Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err(invalid("unexpected preparation record, preserve the directory")),
    }
    let preserve = || error(Code::RecoveryRequired, "unrecognized preparation evidence, preserve and inspect the directory");
    for entry in fs::read_dir(root).map_err(|_| preserve())? {
        let entry = entry.map_err(|_| preserve())?;
        if !entry.file_type().is_ok_and(|t| t.is_file())
            || !entry.file_name().to_str().is_some_and(|s| allowed.contains(&s)) {
            return Err(preserve());
        }
    }
    Ok(true)
}

pub(super) fn interrupted(job: &jobs::Job) -> Result<bool, Error> {
    match &job.input {
        jobs::Input::Initial { .. } => partial(&job.root, "native-plan.json", &["configuration.json"]),
        jobs::Input::Inspection(_) => partial(&job.root, "inspection-plan.json", &[]),
        jobs::Input::Finish(_) => partial(&job.root, "record.json",
            &["project.json", "finishing-request.json", "finishing-plan.json"]),
    }.map_err(|mut e| {
        e.recovery_directory = Some(NativePath::from_path(&job.root));
        e
    })
}

fn stage<'a>(report: &'a Value, id: &str, state: &str) -> Result<&'a str, Error> {
    report["stages"].as_array().into_iter().flatten()
        .find(|row| row["id"] == id && row["state"] == state)
        .and_then(|row| row["branch_sha256"].as_str())
        .ok_or_else(|| error(Code::RecoveryRequired, "only an interrupted preparation can move to a fresh branch"))
}

fn destination(selected: &Selection, work: &Path, output: &Path) -> Result<(), Error> {
    let parent = work.parent().ok_or_else(|| invalid("work parent required"))?;
    native::path(&NativePath::from_path(output))?;
    if output.parent() != Some(parent) || parent.canonicalize().ok().as_deref() != Some(parent)
        || output.extension().and_then(|s| s.to_str()) != Some("json")
        || overlap(&selected.work.workspace, output)
        || selected.work.inspection.as_ref().is_some_and(|s| overlap(&s.directory, output))
        || !matches!(fs::symlink_metadata(output), Err(e) if e.kind() == std::io::ErrorKind::NotFound) {
        return Err(invalid("choose a fresh sibling .json file outside generated and inspected directories"));
    }
    if let Some(installed) = &selected.studio.installation {
        if overlap(&native::path(&installed.root)?, output) { return Err(invalid("keep retries outside installation")); }
    }
    for tool in &selected.studio.tool_directories {
        if overlap(&native::path(tool)?, output) { return Err(invalid("keep retries outside tools")); }
    }
    Ok(())
}

pub(crate) fn recover(
    preset: &Path, work: &Path, id: &str, expected: &str, output: &Path, token: &dyn CancellationSignal,
) -> Result<Value, Error> {
    cancelled(token)?;
    utf8(preset)?;
    utf8(output)?;
    let selected = plan::documents(preset, work)?;
    destination(&selected, work, output)?;
    let before = plan::snapshot(&selected, token)?.report;
    if before["plan_sha256"] != expected {
        return Err(error(Code::StalePlan, "review the current Studio plan before recovery"));
    }
    let previous = stage(&before, id, "preparation_interrupted")?;
    let mut revised = selected.work.clone();
    revised.retries.insert(id.to_owned(), previous.to_owned());
    let raw = bytes(&revised)?;
    let replacement = Selection::read(&command::read_document(preset, 262_144)?, &raw)?;
    let after = plan::snapshot(&replacement, token)?.report;
    let fresh = stage(&after, id, "needs_preparation")?;
    if previous == fresh || plan::snapshot(&selected, token)?.report != before {
        return Err(error(Code::StalePlan, "preparation evidence changed during recovery"));
    }
    plan::current(&selected, preset, work)?;
    cancelled(token)?;
    write(output, &raw)?;
    plan::current(&replacement, preset, output)?;
    Ok(json!({"schema_version":"flow.studio-recovery/v1","stage":id,
        "previous_branch_sha256":previous,"branch_sha256":fresh,
        "work":output,"work_sha256":replacement.selection_file_sha256,
        "provider_invoked":false,"approval_created":false,"publication_authorized":false,
        "next_argv":["flow","studio","--preset",preset,"--work",output]}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_commit_point_accepts_only_known_regular_files() {
        let root = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("flow-studio-partial-{}",std::process::id()));
        create(&root).unwrap();
        let check = || partial(&root, "native-plan.json", &["configuration.json"]);
        assert!(check().unwrap());
        let config = root.join("configuration.json");
        write(&config, b"partial").unwrap();
        assert!(check().unwrap());
        for name in ["approval.json", "unknown"] {
            let member = root.join(name);
            write(&member, b"retained").unwrap();
            assert!(check().is_err());
            fs::remove_file(member).unwrap();
        }
        create(&root.join("run")).unwrap();
        assert!(check().is_err());
        fs::remove_dir(root.join("run")).unwrap();
        #[cfg(unix)]
        {
            let link = root.join("native-plan.json");
            std::os::unix::fs::symlink(&config, &link).unwrap();
            assert!(check().is_err());
            fs::remove_file(link).unwrap();
        }
        write(&root.join("native-plan.json"), b"malformed").unwrap();
        assert!(!check().unwrap());
        assert_eq!(fs::read(config).unwrap(),b"partial");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn changing_one_attempt_preserves_siblings_and_rejects_runs() {
        let mut s = Selection::read(include_bytes!("../../../examples/publishing/studio.json"),
            include_bytes!("../../../examples/publishing/work.json")).unwrap();
        let key = "a".repeat(64);
        s.work.retries.insert("audio_bundle".into(), key.clone());
        s.validate().unwrap();
        assert_eq!(branch(&s,"clean_master",key.clone()).unwrap(),key);
        let fresh = branch(&s,"audio_bundle",key.clone()).unwrap();
        assert_ne!(fresh,key);
        assert_eq!(branch(&s,"audio_bundle",key.clone()).unwrap(),fresh);
        s.work.retries.insert("inspection".into(),key.clone());
        assert!(s.validate().is_err());
        s.work.retries.remove("inspection");
        s.work.retries.insert("audio_bundle".into(),"bad".into());
        assert!(s.validate().is_err());
        for state in ["recovery_required","accepted","awaiting_approval_or_run","needs_preparation"] {
            let report = json!({"stages":[{"id":"audio_bundle","branch_sha256":key,"state":state}]});
            assert!(stage(&report,"audio_bundle","preparation_interrupted").is_err());
        }
    }
}
