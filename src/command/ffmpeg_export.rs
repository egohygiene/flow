//! Explicit, one-step bridge to Renderflow. Preview never executes a program.
use super::{CancellationSignal, Code, Error, cancelled, delivery::Arguments, digest, error,
    ffmpeg_presets, hash, pin, read_document, strict_json};
use crate::runner::capture_native;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io::Read, path::{Path, PathBuf}};

const LIMIT: u64 = 1_073_741_824;
const RECEIPT_LIMIT: usize = 65_536;
const CHECKS: [&str; 6] = ["container", "faststart", "hevc_hvc1", "packet_timing", "copied_streams", "decode"];

fn invalid() -> Error {
    error(Code::InvalidInput, "expected one source step, absolute paths, bounded files and a fresh output")
}
fn uncertain() -> Error {
    error(Code::RecoveryRequired, "HEVC result unconfirmed, inspect retained output and staging before retry")
}
fn regular(path: &Path, token: &dyn CancellationSignal) -> Result<String, Error> {
    let meta = path.symlink_metadata().map_err(|_| invalid())?;
    if !meta.is_file() || !(1..=LIMIT).contains(&meta.len()) {
        return Err(invalid());
    }
    let mut file = fs::File::open(path).map_err(|_| invalid())?;
    let mut sha = Sha256::new();
    let mut buffer = [0; 16_384];
    let mut total = 0_u64;
    loop {
        cancelled(token)?;
        let count = file.read(&mut buffer).map_err(|_| invalid())?;
        if count == 0 { break; }
        total += count as u64;
        if total > meta.len() { return Err(invalid()); }
        sha.update(&buffer[..count]);
    }
    if total != meta.len() { return Err(invalid()); }
    Ok(format!("{:x}", sha.finalize()))
}

fn selected(args: &Arguments, option: &str) -> Result<PathBuf, Error> {
    let path = Path::new(args.options.get(option).ok_or_else(invalid)?);
    if !path.is_absolute() || path.to_str().is_none() { return Err(invalid()); }
    Ok(path.to_owned())
}

fn identities(provider: &Path, tools: &Path, input: &Path, token: &dyn CancellationSignal)
    -> Result<Value, Error>
{
    let tool = |name: &str| {
        let file = tools.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        regular(&file.canonicalize().map_err(|_| invalid())?, token)
    };
    Ok(json!({
        "source_sha256": regular(input, token)?,
        "provider_sha256": regular(provider, token)?,
        "ffmpeg_sha256": tool("ffmpeg")?, "ffprobe_sha256": tool("ffprobe")?
    }))
}

fn verify(raw: &[u8], step: &Value, ids: &Value, output_hash: &str) -> Result<Value, Error> {
    let receipt: Value = strict_json::decode(raw, RECEIPT_LIMIT).map_err(|_| uncertain())?;
    let pixel = if step["preset"]["pixel_format"] == "nv12" { "yuv420p" } else { "yuv420p10le" };
    if receipt.as_object().map(|m| m.len()) != Some(16)
        || receipt["schema"] != "renderflow.hevc-export/v1"
        || receipt["published"] != true
        || receipt["source"] != step["input"] || receipt["output"] != step["output"]
        || receipt["preset"] != step["preset"] || receipt["checks"] != json!(CHECKS)
        || receipt["decoded_pixel_format"] != pixel || receipt["candidate_sha256"] != output_hash
        || !receipt["argv_sha256"].as_str().is_some_and(pin)
        || ["source_sha256", "ffmpeg_sha256", "ffprobe_sha256"].iter().any(|&k| receipt[k] != ids[k])
        || ["ffmpeg", "ffprobe"].iter().any(|&k| !receipt[k].as_str().is_some_and(|s| !s.trim().is_empty()))
        || ["frames", "streams"].iter().any(|&k| receipt[k].as_u64().unwrap_or_default() == 0)
    {
        return Err(uncertain());
    }
    Ok(receipt)
}

pub(super) fn dispatch(args: &Arguments, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let request = selected(args, "--request")?;
    let raw = read_document(&request, ffmpeg_presets::MAX_BYTES as u64)?;
    let plan = ffmpeg_presets::plan(&raw)?;
    let [step] = plan["steps"].as_array().ok_or_else(invalid)?.as_slice() else {
        return Err(invalid());
    };
    let input = Path::new(step["input"].as_str().ok_or_else(invalid)?);
    let output = Path::new(step["output"].as_str().ok_or_else(invalid)?);
    if !matches!(output.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        || !output.parent().is_some_and(Path::is_dir)
    {
        return Err(invalid());
    }
    let provider = selected(args, "--provider-executable")?.canonicalize().map_err(|_| invalid())?;
    let tools = selected(args, "--tools-directory")?.canonicalize().map_err(|_| invalid())?;
    let search = std::env::join_paths([&tools]).map_err(|_| invalid())?;
    if provider.to_str().is_none() || tools.to_str().is_none() { return Err(invalid()); }
    let ids = identities(&provider, &tools, input, token)?;
    let job = json!({
        "schema_version":"flow.hevc-job/v1", "request_sha256":hash(&raw), "step":step,
        "provider":provider, "tools_directory":tools, "identities":ids,
        "destination":"new_file_only", "execution":"trusted_unconfined_local_candidate"
    });
    let approval = digest(&job)?;
    let Some(approved) = args.options.get("--approve-sha256") else {
        if args.acknowledge_trusted_unconfined || args.acknowledge_unqualified_candidate {
            return Err(error(Code::Usage, "use acknowledgements only with an approved preview"));
        }
        return Ok(json!({"schema_version":"flow.hevc-preview/v1", "job":job,
            "approval_sha256":approval, "executed":false}));
    };
    if approved.to_str() != Some(approval.as_str()) {
        return Err(error(Code::StalePlan, "HEVC preview changed, review a fresh preview"));
    }
    if !(args.acknowledge_trusted_unconfined && args.acknowledge_unqualified_candidate) {
        return Err(error(Code::ApprovalRequired, "acknowledge trusted unconfined candidate execution"));
    }
    let argv: Vec<OsString> = vec![
        "video".into(), "encode-hevc".into(), "--input".into(), input.as_os_str().to_owned(),
        "--output".into(), output.as_os_str().to_owned(), "--expect-source-sha256".into(),
        ids["source_sha256"].as_str().ok_or_else(invalid)?.into(),
        "--preset-json".into(), step["preset"].to_string().into(), "--format".into(), "json".into()
    ];
    cancelled(token)?;
    let capture = capture_native(&provider, &argv, &[("PATH".into(), search)], 3_600_000,
        RECEIPT_LIMIT as u64, 65_536, token).map_err(|_| uncertain())?;
    if capture.code != Some(0) || identities(&provider, &tools, input, token).map_err(|_| uncertain())? != ids {
        return Err(uncertain());
    }
    let output_hash = regular(output, token).map_err(|_| uncertain())?;
    let receipt = verify(&capture.stdout, step, &ids, &output_hash)?;
    Ok(json!({"schema_version":"flow.hevc-result/v1", "job":job,
        "approval_sha256":approval, "receipt":receipt, "output_sha256":output_hash, "executed":true}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::delivery::parse;

    #[test]
    fn export_has_a_separate_closed_command() {
        let base = ["ffmpeg-export", "--request", "/job.json", "--provider-executable",
            "/bin/renderflow", "--tools-directory", "/bin", "--format", "json"];
        let parse_with = |extra: &[&str]| parse(base.iter().chain(extra).map(|v| OsString::from(*v)).collect());
        assert!(parse_with(&[]).is_ok());
        assert!(parse_with(&["--approve-sha256", "pin", "--acknowledge-trusted-unconfined",
            "--acknowledge-unqualified-candidate"]).is_ok());
        assert!(parse_with(&["--args", "-y"]).is_err());
        assert!(parse_with(&["--request", "/other"]).is_err());
    }

    #[test]
    fn receipt_requires_all_bindings_and_the_retained_bytes() {
        let ids = json!({"source_sha256":hash(b"input"),"ffmpeg_sha256":hash(b"encoder"),
            "ffprobe_sha256":hash(b"probe")});
        let step = json!({"input":"/source 夢.mp4","output":"/result.mp4",
            "preset":{"id":"hevc-software-quality","version":1,"crf":22}});
        let output = hash(b"result");
        let receipt = json!({
            "schema":"renderflow.hevc-export/v1","preset":step["preset"],"published":true,
            "source":step["input"],"output":step["output"],"checks":CHECKS,
            "source_sha256":ids["source_sha256"],"ffmpeg_sha256":ids["ffmpeg_sha256"],
            "ffprobe_sha256":ids["ffprobe_sha256"],"candidate_sha256":output,"argv_sha256":hash(b"argv"),
            "ffmpeg":"ffmpeg v1","ffprobe":"ffprobe v1","frames":1,"streams":1,
            "decoded_pixel_format":"yuv420p10le"
        });
        let raw = receipt.to_string();
        assert_eq!(verify(raw.as_bytes(), &step, &ids, &output).unwrap(), receipt);
        assert!(verify(raw.as_bytes(), &step, &ids, &hash(b"other")).is_err());
        for field in receipt.as_object().unwrap().keys() {
            let mut changed = receipt.clone();
            changed[field.as_str()] = Value::Null;
            assert!(verify(changed.to_string().as_bytes(), &step, &ids, &output).is_err(), "{field}");
        }
        let repeated = raw.replacen('{', "{\"frames\":2,", 1);
        assert!(verify(repeated.as_bytes(), &step, &ids, &output).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn preview_never_launches_and_stale_or_incomplete_approval_stops_early() {
        use crate::runner::NeverCancelled;
        let root = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("flow export 夢 {}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for name in ["provider", "ffmpeg", "ffprobe", "in.mp4"] {
            fs::write(root.join(name), b"not executable").unwrap();
        }
        let job = json!({"schema_version":"flow.ffmpeg-pipeline/v1","source":root.join("in.mp4"),
            "steps":[{"input":root.join("in.mp4"),"output":root.join("out.mp4"),
                "preset":{"id":"hevc-software-quality","version":1}}]});
        let request = root.join("request.json");
        fs::write(&request, job.to_string()).unwrap();
        let mut args = parse(vec!["ffmpeg-export".into(), "--request".into(), request.into_os_string(),
            "--provider-executable".into(), root.join("provider").into_os_string(),
            "--tools-directory".into(), root.clone().into_os_string()]).unwrap();
        let preview = dispatch(&args, &NeverCancelled).unwrap();
        assert_eq!(preview["executed"], false);
        args.options.insert("--approve-sha256".into(), preview["approval_sha256"].as_str().unwrap().into());
        assert_eq!(dispatch(&args, &NeverCancelled).unwrap_err().code, Code::ApprovalRequired);
        args.acknowledge_trusted_unconfined = true;
        args.acknowledge_unqualified_candidate = true;
        fs::write(root.join("ffprobe"), b"changed").unwrap();
        assert_eq!(dispatch(&args, &NeverCancelled).unwrap_err().code, Code::StalePlan);
        assert!(!root.join("out.mp4").exists());
        fs::write(root.join("out.mp4"), b"existing").unwrap();
        assert_eq!(dispatch(&args, &NeverCancelled).unwrap_err().code, Code::InvalidInput);
        assert_eq!(fs::read(root.join("out.mp4")).unwrap(), b"existing");
        fs::remove_dir_all(root).unwrap();
    }
}
