//! Explicit readiness trial. The child receives the typed preset only.
//! No work media, output name, credential or shell command is forwarded.
use super::*;

fn job(args: &Arguments, token: &dyn CancellationSignal) -> Result<Value, Error> {
    cancelled(token)?;
    let raw = read_document(&selected(args,"--request")?, ffmpeg_presets::MAX_BYTES as u64)?;
    let plan = ffmpeg_presets::plan(&raw)?;
    let steps = plan["steps"].as_array().ok_or_else(invalid)?;
    let index = match args.options.get("--step-index") {
        None if steps.len() == 1 => 0,
        raw => raw.and_then(|s| s.to_str())
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<usize>().ok()).filter(|i| *i < steps.len())
            .ok_or_else(|| error(Code::Usage, "select one preset by its zero-based step index"))?,
    };
    let provider = selected(args,"--provider-executable")?.canonicalize().map_err(|_| invalid())?;
    let tools = selected(args,"--tools-directory")?.canonicalize().map_err(|_| invalid())?;
    if provider.to_str().is_none() || tools.to_str().is_none() || !tools.is_dir() {
        return Err(invalid());
    }
    std::env::join_paths([&tools]).map_err(|_| invalid())?;
    let ids = tool_identities(&provider,&tools,token).map_err(|cause| {
        if cause.code == Code::Cancelled { cause }
        else { error(Code::Unavailable, "cannot bind the selected provider and media tools") }
    })?;
    Ok(json!({
        "schema_version":"flow.hevc-probe-job/v1", "request_sha256":hash(&raw),
        "step_index":index, "preset":steps[index]["preset"], "settings":steps[index]["settings"],
        "provider":provider,"tools_directory":tools,"identities":ids,
        "sample":"two_generated_frames_320x240", "execution":"trusted_unconfined_local_candidate",
        "fallback":"none", "media_access_requested":false, "output_requested":false,
    }))
}

fn exact(value: &Value, keys: &[&str]) -> bool {
    value.as_object().is_some_and(|map| map.len() == keys.len()
        && keys.iter().all(|key| map.contains_key(*key)))
}

fn consistent(report: &Value, selected: &Value) -> bool {
    if !exact(report, &["schema","preset","host_os","host_arch","encoder","input_pixel_format",
        "status","reason","toolchain","sample","fallback","release_qualified","published"])
        || report["schema"] != "renderflow.hevc-readiness/v1"
        || report["preset"] != selected["preset"] || report["encoder"] != selected["settings"]["encoder"]
        || report["input_pixel_format"] != selected["settings"]["pixel_format"]
        || report["host_os"] != std::env::consts::OS
        || !report["host_arch"].as_str().is_some_and(|a| !a.is_empty() && a.len() <= 64
            && a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        || report["fallback"] != "none" || report["published"] != false
        || report["release_qualified"] != false {
        return false;
    }
    let negative = report["status"] == "unavailable" && report["sample"].is_null();
    let tools = &report["toolchain"];
    if report["encoder"] == "hevc_videotoolbox" && !cfg!(target_os = "macos") {
        return negative && report["reason"] == "unsupported_host" && tools.is_null();
    }
    if tools.is_null() {
        return negative && report["reason"] == "tools_unavailable";
    }
    if !exact(tools,&["ffmpeg","ffprobe","ffmpeg_sha256","ffprobe_sha256"])
        || ["ffmpeg_sha256","ffprobe_sha256"].iter().any(|&k| tools[k] != selected["identities"][k])
        || ["ffmpeg","ffprobe"].iter().any(|&k| !tools[k].as_str().is_some_and(|s|
            !s.trim().is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control))) {
        return false;
    }
    if negative {
        return matches!(report["reason"].as_str(), Some("encoder_or_format_unavailable"
            | "initialization_failed" | "sample_validation_failed" | "tool_changed"));
    }
    let sample = &report["sample"];
    let decoded = if report["input_pixel_format"] == "nv12" { "yuv420p" } else { "yuv420p10le" };
    report["status"] == "ready" && report["reason"].is_null()
        && exact(sample,&["frames","width","height","decoded_pixel_format","candidate_sha256"])
        && sample["frames"] == 2 && sample["width"] == 320 && sample["height"] == 240
        && sample["decoded_pixel_format"] == decoded
        && sample["candidate_sha256"].as_str().is_some_and(pin)
}

fn stale() -> Error {
    error(Code::StalePlan, "the HEVC probe selection changed, review a new preview")
}

pub(crate) fn dispatch(args: &Arguments, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let selected = job(args, token)?;
    let approval = digest(&selected)?;
    let acknowledged = args.acknowledge_trusted_unconfined && args.acknowledge_unqualified_candidate;
    let Some(pin) = args.options.get("--approve-sha256") else {
        if args.acknowledge_trusted_unconfined || args.acknowledge_unqualified_candidate {
            return Err(error(Code::Usage, "use acknowledgements only with the probe approval"));
        }
        return Ok(json!({
            "schema_version":"flow.hevc-probe-preview/v1", "job":selected,
            "approval_sha256":approval, "executed":false, "export_authorized":false,
        }));
    };
    if pin.to_str() != Some(approval.as_str()) { return Err(stale()); }
    if !acknowledged {
        return Err(error(Code::ApprovalRequired, "acknowledge trusted unconfined probe execution"));
    }
    let provider = file(&selected,"provider")?;
    let tools = file(&selected,"tools_directory")?;
    let path = std::env::join_paths([tools]).map_err(|_| invalid())?;
    let argv: Vec<OsString> = vec![
        "video".into(), "probe-hevc".into(), "--preset-json".into(),
        selected["preset"].to_string().into(), "--format".into(), "json".into(),
    ];
    let refused = || error(Code::ProviderRefused, "no valid HEVC readiness evidence, no fallback");
    if job(args, token)? != selected { return Err(stale()); }
    let capture = capture_native(provider, &argv, &[("PATH".into(), path)], 240_000,
        RECEIPT_LIMIT as u64, 65_536, token);
    cancelled(token)?;
    let capture = capture.map_err(|_| refused())?;
    if capture.code != Some(0) { return Err(refused()); }
    if job(args, token)? != selected { return Err(stale()); }
    let report: Value = strict_json::decode(&capture.stdout, RECEIPT_LIMIT).map_err(|_| refused())?;
    if !consistent(&report, &selected) { return Err(refused()); }
    Ok(json!({
        "schema_version":"flow.hevc-probe-result/v1", "job":selected, "approval_sha256":approval,
        "status":report["status"], "report":report, "executed":true, "export_authorized":false,
        "release_qualified":false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::delivery::parse;

    #[test]
    fn two_frames_require_the_selected_toolchain_and_exact_report() {
        let job = json!({
            "preset":{"id":"hevc-software-quality","version":1,"crf":22},
            "settings":{"pixel_format":"yuv420p10le","encoder":"libx265"},
            "identities":{"ffmpeg_sha256":hash(b"encoder"),"ffprobe_sha256":hash(b"probe")}
        });
        let mut report = json!({
            "schema":"renderflow.hevc-readiness/v1","preset":job["preset"],"status":"ready",
            "host_os":std::env::consts::OS,"host_arch":std::env::consts::ARCH,
            "encoder":"libx265","input_pixel_format":"yuv420p10le","reason":null,
            "toolchain":{"ffmpeg":"test encoder","ffprobe":"test probe",
                "ffmpeg_sha256":hash(b"encoder"),"ffprobe_sha256":hash(b"probe")},
            "sample":{"frames":2,"width":320,"height":240,
                "decoded_pixel_format":"yuv420p10le","candidate_sha256":hash(b"sample")},
            "fallback":"none","published":false,"release_qualified":false
        });
        assert!(consistent(&report,&job));
        for (pointer, bad) in [
            ("/toolchain/ffprobe_sha256",json!(hash(b"other"))), ("/preset/crf",json!(23)),
            ("/sample/frames",json!(1)), ("/sample/decoded_pixel_format",json!("yuv420p")),
            ("/fallback",json!("software")), ("/published",json!(true)),
        ] {
            let mut changed = report.clone();
            *changed.pointer_mut(pointer).unwrap() = bad;
            assert!(!consistent(&changed,&job), "{pointer}");
        }
        report["status"] = json!("unavailable");
        report["reason"] = json!("initialization_failed");
        assert!(!consistent(&report,&job));
        report["sample"] = Value::Null;
        assert!(consistent(&report,&job));
        report["reason"] = json!("success");
        assert!(!consistent(&report,&job));
    }

    #[cfg(unix)]
    #[test]
    fn preview_and_bad_approval_ignore_a_missing_media_file() {
        let root = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("flow probe 夢 {}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for name in ["ffmpeg","ffprobe","provider"] {
            fs::write(root.join(name), name.as_bytes()).unwrap();
        }
        let request = root.join("plan.json");
        fs::write(&request, include_bytes!("../../../examples/hevc-presets.json")).unwrap();
        let mut args = parse(vec!["ffmpeg-probe".into(), "--request".into(),request.into(),
            "--provider-executable".into(),root.join("provider").into(),
            "--tools-directory".into(),root.clone().into(),"--step-index".into(),"0".into()]).unwrap();
        let token = &crate::NeverCancelled;
        let result = dispatch(&args,token).unwrap();
        assert_eq!(result["executed"],false);
        assert!(result["job"].get("input").is_none());
        args.options.insert("--approve-sha256".into(),result["approval_sha256"].as_str().unwrap().into());
        assert_eq!(dispatch(&args,token).unwrap_err().code, Code::ApprovalRequired);
        fs::write(root.join("ffprobe"),b"changed").unwrap();
        assert_eq!(dispatch(&args,token).unwrap_err().code, Code::StalePlan);
        fs::remove_dir_all(root).unwrap();
    }
}
