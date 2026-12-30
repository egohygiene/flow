//! Explicit, per-step bridge to Renderflow. Preview never executes a program.
use super::{CancellationSignal, Code, Error, cancelled, delivery::Arguments, digest, error,
    ffmpeg_presets, hash, pin, read_document, strict_json};
use crate::runner::{NativeCapture, NativeInput, ProcessRunnerError, capture_native_with_input};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io::Read, path::{Path, PathBuf}};

mod measurements;
pub(crate) mod readiness;

const LIMIT: u64 = 1_073_741_824;
const RECEIPT_LIMIT: usize = 65_536;
const CHECKS: [&str; 6] = ["container", "faststart", "hevc_hvc1", "packet_timing", "copied_streams", "decode"];

fn capture_hevc(
    provider: &Path, args: &[OsString], search: OsString, timeout_ms: u64,
    token: &dyn CancellationSignal,
) -> Result<NativeCapture, ProcessRunnerError> {
    capture_native_with_input(
        provider, args, &[("PATH".into(), search), ("RENDERFLOW_HEVC_PARENT_PIPE".into(), "1".into())],
        timeout_ms, [RECEIPT_LIMIT as u64, 65_536], NativeInput::ParentPipe, token,
    )
}

fn invalid() -> Error {
    error(Code::InvalidInput, "expected a selected step, absolute paths, bounded files and a fresh output")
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

pub(crate) fn identities(provider: &Path, tools: &Path, input: &Path, token: &dyn CancellationSignal)
    -> Result<Value, Error>
{
    let mut ids = tool_identities(provider, tools, token)?;
    ids["source_sha256"] = json!(regular(input, token)?);
    Ok(ids)
}

fn tool_identities(provider: &Path, tools: &Path, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let tool = |name: &str| {
        let file = tools.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        regular(&file.canonicalize().map_err(|_| invalid())?, token)
    };
    Ok(json!({
        "provider_sha256": regular(provider, token)?,
        "ffmpeg_sha256": tool("ffmpeg")?, "ffprobe_sha256": tool("ffprobe")?
    }))
}

fn verify(raw: &[u8], step: &Value, ids: &Value, output_hash: &str) -> Result<Value, Error> {
    let receipt: Value = strict_json::decode(raw, RECEIPT_LIMIT).map_err(|_| uncertain())?;
    let pixel = if step["preset"]["pixel_format"] == "nv12" { "yuv420p" } else { "yuv420p10le" };
    let measured = step["receipt_version"] == 2;
    let (schema, fields) = if measured { ("renderflow.hevc-export/v2", 23) }
        else { ("renderflow.hevc-export/v1", 16) };
    if receipt.as_object().map(|m| m.len()) != Some(fields)
        || receipt["schema"] != schema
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
    if measured && !measurements::consistent(&receipt, step) {
        return Err(uncertain());
    }
    Ok(receipt)
}

fn file<'a>(v: &'a Value, key: &str) -> Result<&'a Path, Error> {
    Ok(Path::new(v[key].as_str().ok_or_else(invalid)?))
}

fn absent(path: &Path) -> bool {
    matches!(path.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

/// Always build the job from live selections. A stored job cannot supply executable paths.
pub(crate) fn bind(
    step: &Value, request_sha256: &str, provider: &Path, tools: &Path,
    record: Option<&Path>, parent: Option<&str>, token: &dyn CancellationSignal,
) -> Result<Value, Error> {
    let provider = provider.canonicalize().map_err(|_| invalid())?;
    let tools = tools.canonicalize().map_err(|_| invalid())?;
    let input = file(step, "input")?;
    let output = file(step, "output")?;
    if provider.to_str().is_none() || tools.to_str().is_none() || !tools.is_dir()
        || !output.parent().is_some_and(Path::is_dir) || !pin(request_sha256)
        || parent.is_some_and(|s| !pin(s)) {
        return Err(invalid());
    }
    std::env::join_paths([&tools]).map_err(|_| invalid())?;
    let ids = identities(&provider, &tools, input, token)?;
    let mut job = json!({
        "schema_version":"flow.hevc-job/v1", "request_sha256":request_sha256, "step":step,
        "provider":provider, "tools_directory":tools, "identities":ids,
        "destination":"new_file_only", "execution":"trusted_unconfined_local_candidate"
    });
    if let Some(path) = record {
        let dir = path.parent().ok_or_else(invalid)?;
        if !dir.is_dir() || dir.canonicalize().ok().as_deref() != Some(dir)
            || path.to_str().is_none() || path == input || path == output {
            return Err(invalid());
        }
        job["evidence"] = json!(path);
        job["parent_acceptance_sha256"] = json!(parent);
    }
    Ok(job)
}

fn result(job: &Value, receipt: Value, output: &str) -> Result<Value, Error> {
    Ok(json!({"schema_version":"flow.hevc-result/v1", "job":job,
        "approval_sha256":digest(job)?, "receipt":receipt, "output_sha256":output, "executed":true}))
}

/// Check the exact recorded result and the selected file. No new provider launch.
pub(crate) fn retained(job: &Value, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let record = file(job, "evidence")?;
    let raw = read_document(record, 262_144).map_err(|_| uncertain())?;
    let value: Value = strict_json::decode(&raw, 262_144).map_err(|_| uncertain())?;
    let output = file(&job["step"], "output")?;
    let sha = regular(output, token)?;
    let bytes = serde_json::to_vec(&value["receipt"]).map_err(|_| uncertain())?;
    let receipt = verify(&bytes, &job["step"], &job["identities"], &sha)?;
    let expected = result(job, receipt, &sha)?;
    if expected != value || crate::project::bytes(&expected)? != raw {
        return Err(uncertain());
    }
    Ok(expected)
}

pub(crate) fn submit(
    args: &Arguments, job: &Value, token: &dyn CancellationSignal,
    recheck: impl Fn() -> Result<(), Error>,
) -> Result<Value, Error> {
    let step = &job["step"];
    let ids = &job["identities"];
    let input = file(step, "input")?;
    let output = file(step, "output")?;
    let provider = file(job, "provider")?;
    let tools = file(job, "tools_directory")?;
    let search = std::env::join_paths([tools]).map_err(|_| invalid())?;
    let record = job.get("evidence").map(|_| file(job, "evidence")).transpose()?;
    if !absent(output) || record.is_some_and(|path| !absent(path)) { return Err(invalid()); }
    let approval = digest(job)?;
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
    let mut argv: Vec<OsString> = vec![
        "video".into(), "encode-hevc".into(), "--input".into(), input.as_os_str().to_owned(),
        "--output".into(), output.as_os_str().to_owned(), "--expect-source-sha256".into(),
        ids["source_sha256"].as_str().ok_or_else(invalid)?.into(),
        "--preset-json".into(), step["preset"].to_string().into(), "--format".into(), "json".into()
    ];
    if step["receipt_version"] == 2 {
        argv.extend([OsString::from("--receipt-version"), OsString::from("2")]);
    }
    recheck()?;
    if !absent(output) || record.is_some_and(|path| !absent(path)) { return Err(invalid()); }
    cancelled(token)?;
    let capture = capture_hevc(provider, &argv, search, 3_600_000, token);
    if matches!(&capture, Err(ProcessRunnerError::Cancelled { forced: false })) && absent(output) {
        cancelled(token)?;
    }
    let capture = capture.map_err(|_| uncertain())?;
    if capture.code != Some(0) || &identities(provider, tools, input, token).map_err(|_| uncertain())? != ids {
        return Err(uncertain());
    }
    let output_hash = regular(output, token).map_err(|_| uncertain())?;
    let receipt = verify(&capture.stdout, step, ids, &output_hash)?;
    let value = result(job, receipt, &output_hash)?;
    recheck().map_err(|_| uncertain())?;
    cancelled(token)?;
    if let Some(path) = record {
        crate::project::write(path, &crate::project::bytes(&value)?).map_err(|_| uncertain())?;
        return retained(job, token);
    }
    Ok(value)
}

fn request_job(args: &Arguments, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let request = selected(args, "--request")?;
    let raw = read_document(&request, ffmpeg_presets::MAX_BYTES as u64)?;
    let plan = ffmpeg_presets::plan(&raw)?;
    let steps = plan["steps"].as_array().ok_or_else(invalid)?;
    let provider = selected(args, "--provider-executable")?;
    let tools = selected(args, "--tools-directory")?;
    let digest_request = hash(&raw);
    let index = args.options.get("--step-index");
    let directory = args.options.get("--evidence-directory");
    if index.is_none() && directory.is_none() && steps.len() == 1 {
        return bind(&steps[0], &digest_request, &provider, &tools, None, None, token);
    }
    let index = index.and_then(|s| s.to_str())
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<usize>().ok()).filter(|i| *i < steps.len())
        .ok_or_else(|| error(Code::Usage, "select a zero-based step index and an evidence directory"))?;
    let dir = selected(args, "--evidence-directory")?;
    let mut chain = vec![index];
    let mut cursor = index;
    while let Some(parent) = steps[cursor]["depends_on"].as_u64() {
        if parent >= cursor as u64 { return Err(invalid()); }
        cursor = parent as usize;
        chain.push(cursor);
    }
    let mut previous: Option<(String, Value)> = None;
    for i in chain.into_iter().rev() {
        cancelled(token)?;
        let record = dir.join(format!("step-{i:02}.json"));
        let job = bind(&steps[i], &digest_request, &provider, &tools, Some(&record),
                       previous.as_ref().map(|(digest, _)| digest.as_str()), token)?;
        if let Some((_, sha)) = &previous {
            if *sha != job["identities"]["source_sha256"] { return Err(uncertain()); }
        }
        if i == index { return Ok(job); }
        let parent = retained(&job, token)?;
        previous = Some((digest(&parent)?, parent["output_sha256"].clone()));
    }
    Err(invalid())
}

pub(super) fn dispatch(args: &Arguments, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let job = request_job(args, token)?;
    submit(args, &job, token, || {
        if request_job(args, token)? != job { return Err(uncertain()); }
        Ok(())
    })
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
    fn measured_receipt_rejects_a_downgrade_missing_tracks_and_drift() {
        let ids = json!({"source_sha256":hash(b"input"),"ffmpeg_sha256":hash(b"encoder"),
            "ffprobe_sha256":hash(b"probe")});
        let step = json!({"input":"/source.mp4","output":"/result.mp4", "receipt_version":2,
            "settings":{"pixel_format":"yuv420p10le","encoder":"libx265"},
            "preset":{"id":"hevc-software-quality","version":1,"crf":22}});
        let output = hash(b"result");
        let measurements = json!({
                "width":1280,"height":720,"source_pixel_format":"yuv420p",
                "sample_aspect_ratio":"1:1","field_order":"progressive","color_space":"bt709",
                "color_primaries":"bt709","color_transfer":"bt709","color_range":"tv",
                "source_duration_us":1000000,"output_duration_us":1001000,"preserved_tags":1,
                "tracks":[
                    {"source_codec":"h264","output_codec":"hevc","packets":1,
                     "max_pts_delta_us":1000,"max_duration_delta_us":1000},
                    {"source_codec":"aac","output_codec":"aac","packets":2,
                     "max_pts_delta_us":0,"max_duration_delta_us":0}
                ]
            });
        let receipt = json!({
            "schema":"renderflow.hevc-export/v2","preset":step["preset"],"published":true,
            "source":step["input"],"output":step["output"],"checks":CHECKS,
            "source_sha256":ids["source_sha256"],"ffmpeg_sha256":ids["ffmpeg_sha256"],
            "ffprobe_sha256":ids["ffprobe_sha256"],"candidate_sha256":output,"argv_sha256":hash(b"argv"),
            "ffmpeg":"ffmpeg example","ffprobe":"ffprobe example","frames":1,"streams":2,
            "decoded_pixel_format":"yuv420p10le", "encoder":"libx265", "input_pixel_format":"yuv420p10le",
            "fallback":"none","host_os":std::env::consts::OS,"host_arch":std::env::consts::ARCH,
            "release_qualified":false,
            "measurements":measurements
        });
        let check = |r:&Value| verify(r.to_string().as_bytes(), &step, &ids, &output);
        assert!(check(&receipt).is_ok());
        for (pointer, value) in [
            ("/schema",json!("renderflow.hevc-export/v1")), ("/streams",json!(1)),
            ("/measurements/width",json!(1279)), ("/measurements/color_transfer",json!("smpte2084")),
            ("/measurements/output_duration_us",json!(1001001)), ("/fallback",json!("software")),
            ("/measurements/tracks/1/output_codec",json!("opus")),
            ("/measurements/tracks/0/max_pts_delta_us",json!(1001)),
            ("/measurements/tracks/0/packets",json!(2)), ("/release_qualified",json!(true)),
        ] {
            let mut changed = receipt.clone();
            *changed.pointer_mut(pointer).unwrap() = value;
            assert!(check(&changed).is_err(), "{pointer}");
        }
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

    #[test]
    fn child_requires_the_current_ancestor_but_not_an_unrelated_sibling() {
        let token = &crate::NeverCancelled;
        let root = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("flow chain 夢 {}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for name in ["provider", "ffmpeg", "ffprobe", "in.mp4"] {
            fs::write(root.join(name), b"synthetic").unwrap();
        }
        let step = |input: &str, output: &str| json!({"input":root.join(input), "output":root.join(output),
            "preset":{"id":"hevc-software-quality","version":1}});
        let pipeline = json!({"schema_version":"flow.ffmpeg-pipeline/v1","source":root.join("in.mp4"),
            "steps":[step("in.mp4","a.mp4"), step("in.mp4","b.mp4"), step("a.mp4","c.mp4")]});
        fs::write(root.join("request.json"), pipeline.to_string()).unwrap();
        let mut args = parse(vec!["ffmpeg-export".into(), "--request".into(), root.join("request.json").into(),
            "--provider-executable".into(), root.join("provider").into(), "--tools-directory".into(),
            root.clone().into(), "--step-index".into(), "0".into(), "--evidence-directory".into(),
            root.clone().into()]).unwrap();
        let job = request_job(&args, token).unwrap();
        let step = &job["step"];
        let ids = &job["identities"];
        let output = hash(b"result");
        let receipt = json!({
            "schema":"renderflow.hevc-export/v1","preset":step["preset"],"published":true,
            "source":step["input"],"output":step["output"],"checks":CHECKS,
            "source_sha256":ids["source_sha256"],"ffmpeg_sha256":ids["ffmpeg_sha256"],
            "ffprobe_sha256":ids["ffprobe_sha256"],"candidate_sha256":output,"argv_sha256":hash(b"argv"),
            "ffmpeg":"ffmpeg v1","ffprobe":"ffprobe v1","frames":1,"streams":1,
            "decoded_pixel_format":"yuv420p10le"
        });
        let accepted = result(&job, receipt, &output).unwrap();
        args.options.insert("--step-index".into(), "2".into());
        fs::write(root.join("a.mp4"), b"result").unwrap();
        assert!(dispatch(&args, token).is_err());
        crate::project::write(&root.join("step-00.json"), &crate::project::bytes(&accepted).unwrap()).unwrap();
        let preview = dispatch(&args, token).unwrap();
        assert_eq!(preview["job"]["parent_acceptance_sha256"], digest(&accepted).unwrap());
        assert!(!root.join("b.mp4").exists() && !root.join("c.mp4").exists());
        fs::write(root.join("a.mp4"), b"tamper").unwrap();
        assert!(dispatch(&args, token).is_err());
        args.options.insert("--step-index".into(), "1".into());
        assert!(dispatch(&args, token).is_ok());
        args.options.insert("--step-index".into(), "3".into());
        assert!(dispatch(&args, token).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
