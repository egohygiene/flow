//! Portable summary of checked copies and remaining decisions. No remote actions.
use super::*;
use crate::delivery::publishing_readiness as publishing;

fn observed(path: &Path, sha: &str, token: &dyn CancellationSignal) -> Result<FilePin, Error> {
    let file = FilePin::observe(&NativePath::from_path(path), 16_777_216, token)?;
    if file.sha256 != sha { return Err(error(Code::StalePlan, "reviewed report input changed")); }
    Ok(file)
}

pub(crate) fn report(
    root: &Path, expected: &str, audio: Option<(PathBuf, &str)>, output: Option<&Path>,
    token: &dyn CancellationSignal,
) -> Result<Value, Error> {
    let request = publishing::Request {
        schema_version:"flow.publishing-readiness-request/v1".into(),
        package_manifest:observed(&root.join("manifest.json"), expected, token)?,
        audio_summary:audio.map(|(path, sha)| observed(&path, sha, token)).transpose()?,
        timeout_ms:3_600_000,
    };
    let (checked, protected) = publishing::observe(&request, token)?;
    let fields = package::copy_fields(root, expected)?;
    let mut destinations = vec![];
    for d in &checked.requested_destinations {
        let selected = checked.payloads.iter().filter(|file| file.destinations.contains(d))
            .collect::<Vec<_>>();
        let notes = fields["operator"]["destination_fields"].as_array()
            .and_then(|rows| rows.iter().find(|row| row["destination"] == json!(d)))
            .map(|row| &row["fields"]);
        let audio = checked.recorded_audio.iter().filter(|row| row.destination == *d)
            .map(|row| json!({
                "payload_id":row.payload_id, "recorded_state":row.recorded_state,
                "integrated_loudness":row.integrated_loudness, "true_peak":row.true_peak,
                "matches_selected_policy_in_record":row.matches_selected_policy_in_record,
            })).collect::<Vec<_>>();
        let actions = checked.actions.iter().filter(|a| a.destination == Some(*d)).collect::<Vec<_>>();
        destinations.push(json!({
            "destination":d, "primary_assigned":!checked.missing_destination_payloads.contains(d),
            "files":selected, "fields":notes, "recorded_audio":audio, "actions":actions,
        }));
    }
    let shared = checked.actions.iter().filter(|a| a.destination.is_none()).collect::<Vec<_>>();
    let result = json!({
        "schema_version":"flow.studio-report/v1", "state":"manual_review_required",
        "package_manifest_sha256":expected, "catalog_sha256":fields["catalog_sha256"],
        "audio_summary_sha256":checked.audio_summary.as_ref().map(|s| &s.sha256),
        "copied_bytes_verified":checked.current_copied_bytes,
        "file_count":fields["file_count"], "total_bytes":fields["total_bytes"],
        "work":fields["metadata"], "creators":fields["operator"]["creators"],
        "description":fields["operator"]["description"], "tags":fields["operator"]["tags"],
        "unassigned_private_files":fields["unassigned"], "destinations":destinations,
        "reviews":checked.reviews, "actions":shared, "action_count":checked.actions.len(),
        "provider_invoked":false, "current_qc_performed":false,
        "platform_compliance_verified":false, "publication_authorized":false, "release_qualified":false
    });
    cancelled(token)?;
    if let Some(path) = output {
        let parent = path.parent().ok_or_else(|| invalid("report needs an existing parent"))?;
        if parent.canonicalize().ok().as_deref() != Some(parent)
            || protected.iter().any(|p| overlap(path, p)) {
            return Err(invalid("use a new report path outside the package and owner evidence"));
        }
        write(path, &bytes(&result)?)?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_uses_current_bytes_and_only_relative_file_names() {
        let (root, pin) = package::archive_fixture("report");
        let token = &crate::NeverCancelled;
        let preview = report(&root, &pin.sha256, None, None, token).unwrap();
        assert!(preview["copied_bytes_verified"] == true && preview["publication_authorized"] == false);
        assert_eq!(preview["destinations"][0]["files"][0]["relative"], "archive/001-master.mp4");
        assert_eq!(preview["destinations"][0]["primary_assigned"], true);
        assert_eq!(preview["destinations"][1]["primary_assigned"], false);
        assert!(preview["action_count"].as_u64().unwrap() > 0);
        assert!(!preview.to_string().contains(root.to_str().unwrap()));
        assert!(report(&root, &"a".repeat(64), None, None, token).is_err());
        assert!(report(&root, &pin.sha256, None, Some(&root.join("report.json")), token).is_err());
        let out = root.parent().unwrap().join("report.json");
        let saved = report(&root, &pin.sha256, None, Some(&out), token).unwrap();
        assert_eq!(saved, preview);
        assert_eq!(fs::read(&out).unwrap(), bytes(&preview).unwrap());
        assert!(report(&root, &pin.sha256, None, Some(&out), token).is_err());
        assert!(report(&root, &pin.sha256, None, None, &|| true).is_err());
        fs::remove_dir_all(root.parent().unwrap()).unwrap();
    }

    #[test]
    fn report_arguments_do_not_permit_execution() {
        let parse = |argv: &[&str]| crate::command::delivery::parse(argv.iter()
            .map(|v| std::ffi::OsString::from(*v)).collect());
        let pin = "b".repeat(64);
        let args = ["studio-report","--directory","/p","--manifest-sha256",pin.as_str()];
        assert!(parse(&args).is_ok());
        for unsafe_flag in ["--upload","--approve-sha256","--shell","--provider-executable"] {
            let mut invalid = args.to_vec();
            invalid.extend([unsafe_flag, "extra"]);
            assert!(parse(&invalid).is_err());
        }
    }
}
