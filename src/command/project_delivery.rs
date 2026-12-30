//! Explicit preparation is distinct from read-only project preview and run.
use super::*;
use crate::project;
pub(super) fn execute(
    args: &Arguments,
    token: &dyn CancellationSignal,
) -> Result<Option<Envelope>, Error> {
    if args.command == "studio-recover" {
        let id = args.options.get("--stage").and_then(|s| s.to_str())
            .ok_or_else(|| error(Code::Usage, "select the interrupted stage"))?;
        let expected = args.options.get("--expect-plan-sha256").and_then(|s| s.to_str()).filter(|v| pin(v))
            .ok_or_else(|| error(Code::Usage, "review the exact Studio plan before recovery"))?;
        let result = project::studio::recover(&path(args, "--preset")?, &path(args, "--work")?,
            id, expected, &path(args, "--output")?, token)?;
        return success(&args.command, result, Outcome::Complete).map(Some);
    }
    if args.command == "studio-init" {
        let text = |k: &str| args.options.get(k).map(|v| v.to_str().map(str::to_owned)
            .ok_or_else(|| error(Code::Usage, "expected UTF-8 metadata"))).transpose();
        let selected = |k: &str| args.options.get(k).map(|_| path(args, k)).transpose();
        let starter = project::studio::Starter {
            work_id:text("--work-id")?.ok_or_else(|| error(Code::Usage, "work ID required"))?,
            title:text("--title")?, language:text("--language")?, creator:text("--creator")?,
            video:selected("--video")?, video_audio:text("--video-audio")?,
            recipe:selected("--video-configuration")?, preparation:selected("--preparation")?,
            audio:selected("--audio")?, manual_srt:selected("--manual-srt")?,
            installation:selected("--installation-root")?, receipt:text("--receipt-sha256")?,
            tools:selected("--tools-directory")?, tools_version:text("--tools-version")?,
        };
        let result = project::studio::initialize(&starter, &path(args, "--output-directory")?, token)?;
        return success(&args.command, result, Outcome::Complete).map(Some);
    }
    if args.command == "studio" {
        let optional_pin = |key: &str| args.options.get(key).map(|v| {
            v.to_str().filter(|s| pin(s)).ok_or_else(|| error(Code::Usage, "exact reviewed SHA-256 required"))
        }).transpose();
        let output = args.options.get("--output-directory").map(|_| path(args, "--output-directory")).transpose()?;
        if ["--refresh", "--expect-refresh-sha256", "--profile", "--targets",
            "--previous-refresh", "--expect-previous-sha256"].iter()
            .any(|key| args.options.contains_key(*key)) {
            if output.is_some() || args.options.contains_key("--expect-plan-sha256")
                || args.options.contains_key("--expect-catalog-sha256") {
                return Err(error(Code::Usage, "refresh is read-only and cannot prepare or package"));
            }
            let digest = optional_pin("--expect-refresh-sha256")?
                .ok_or_else(|| error(Code::Usage, "pin the reviewed refresh document"))?;
            let option = |key: &str| args.options.get(key).map(|s| s.to_str()
                .ok_or_else(|| error(Code::Usage, "expected a UTF-8 selection"))).transpose();
            let previous = match (
                args.options.get("--previous-refresh"),
                optional_pin("--expect-previous-sha256")?,
            ) {
                (None, None) => None,
                (Some(_), Some(pin)) => Some((path(args, "--previous-refresh")?, pin)),
                _ => return Err(error(Code::Usage, "pin the previous Studio JSON envelope")),
            };
            let value = project::studio::refresh_preview(
                &path(args, "--preset")?, &path(args, "--work")?, &path(args, "--refresh")?,
                digest, option("--profile")?.unwrap_or("default"), option("--targets")?, previous, token,
            )?;
            return success(&args.command, value, Outcome::Complete).map(Some);
        }
        let value = project::studio::guide(
            &path(args, "--preset")?, &path(args, "--work")?,
            optional_pin("--expect-plan-sha256")?, optional_pin("--expect-catalog-sha256")?,
            output.as_deref(), token,
        )?;
        return success(&args.command, value, Outcome::Complete).map(Some);
    }
    if args.command == "studio-report" {
        let exact = |option: &str| args.options.get(option).and_then(|v| v.to_str())
            .filter(|s| pin(s)).ok_or_else(|| error(Code::Usage, "exact report input digest required"));
        let audio = match (args.options.contains_key("--audio-summary"),
                           args.options.contains_key("--audio-summary-sha256")) {
            (true, true) => Some((path(args, "--audio-summary")?, exact("--audio-summary-sha256")?)),
            (false, false) => None,
            _ => return Err(error(Code::Usage, "select both audio summary and its digest")),
        };
        let output = args.options.get("--output").map(|_| path(args, "--output")).transpose()?;
        let value = project::studio::report(&path(args, "--directory")?, exact("--manifest-sha256")?,
            audio, output.as_deref(), token)?;
        return success(&args.command, value, Outcome::Partial).map(Some);
    }
    if args.command == "studio-hevc" {
        let name = args.options.get("--member").and_then(|s| s.to_str())
            .ok_or_else(|| error(Code::Usage, "select an HEVC member by ID"))?;
        let value = project::studio::export(&path(args, "--preset")?, &path(args, "--selection")?,
            name, args, token)?;
        return success(&args.command, value, Outcome::Complete).map(Some);
    }
    if matches!(args.command.as_str(), "studio-package" | "studio-verify") {
        let packaging = args.command == "studio-package";
        let option = if packaging { "--expect-catalog-sha256" } else { "--manifest-sha256" };
        let expected = args.options.get(option).and_then(|s| s.to_str())
            .filter(|s| pin(s)).ok_or_else(|| error(Code::Usage, "exact studio digest required"))?;
        let value = if packaging {
            project::studio::package(&path(args, "--preset")?, &path(args, "--selection")?,
                expected, &path(args, "--output-directory")?, token)?
        } else {
            project::studio::verify(&path(args, "--directory")?, expected, token)?
        };
        return success(&args.command, value, Outcome::Complete).map(Some);
    }
    if args.command == "studio-catalog" {
        let value = project::studio::catalog(
            &path(args, "--preset")?, &path(args, "--selection")?, token,
        )?;
        return success(&args.command, value, Outcome::Complete).map(Some);
    }
    if matches!(args.command.as_str(), "studio-plan" | "studio-prepare") {
        let expected = args.options.get("--expect-plan-sha256").map(|v| {
            v.to_str().filter(|s| pin(s))
                .ok_or_else(|| error(Code::Usage, "reviewed studio plan SHA-256 required"))
        }).transpose()?;
        let result = project::studio::inspect(
            &path(args, "--preset")?, &path(args, "--selection")?, expected, token,
        )?;
        return success(&args.command, result, Outcome::Complete).map(Some);
    }
    if args.command == "project-cascade" {
        let preset = path(args, "--preset")?;
        let selection = path(args, "--selection")?;
        let config = read_document(&preset, 262_144)?;
        let work = read_document(&selection, 16_777_216)?;
        let report = project::cascade::preview(&config, &work)?;
        if read_document(&preset, 262_144)? != config || read_document(&selection, 16_777_216)? != work {
            return Err(error(Code::StalePlan, "publishing documents changed during preview"));
        }
        cancelled(token)?;
        return success(&args.command, report, Outcome::Complete).map(Some);
    }
    if args.command == "project-resolve" {
        let preset_path = path(args, "--preset")?;
        let selection_path = path(args, "--selection")?;
        let preset_bytes = read_document(&preset_path, 262_144)?;
        let selection_bytes = read_document(&selection_path, 16_777_216)?;
        let selected_schema:serde_json::Value=strict_json::decode(&preset_bytes,262_144)?;
        if selected_schema["schema_version"] == "flow.publishing-journey-preset/v1" {
            let resolution=project::journey::preset::resolve(&preset_bytes,&selection_bytes)?;
            if read_document(&preset_path,262_144)?!=preset_bytes || read_document(&selection_path,16_777_216)?!=selection_bytes {
                return Err(error(Code::StalePlan,"journey preset/selection changed"));
            }
            cancelled(token)?;
            let output=path(args,"--output")?;
            write_document(&output,&resolution.project)?;
            let file=crate::native::FilePin::observe(&NativePath::from_path(&output),16_777_216,token)?;
            return success(&args.command,serde_json::json!({"schema_version":"flow.publishing-journey-resolution-command/v1",
                "resolution":resolution,"project_file":file}),Outcome::Complete).map(Some);
        }
        let preset = project::preset::Preset::from_json_slice(&preset_bytes)?;
        let resolution = project::preset::resolve_selection(&preset, &selection_bytes)?;
        if read_document(&preset_path, 131_072)? != preset_bytes
            || read_document(&selection_path, 131_072)? != selection_bytes
        {
            return Err(error(
                Code::StalePlan,
                "preset or project selection changed during resolution",
            ));
        }
        cancelled(token)?;
        let output = path(args, "--output")?;
        write_document(&output, &resolution.project)?;
        let file =
            crate::native::FilePin::observe(&NativePath::from_path(&output), 131_072, token)?;
        let schema = if resolution.schema_version == "flow.resolved-publishing-project/v2" {
            "flow.publishing-project-resolution-command/v2"
        } else {
            "flow.publishing-project-resolution-command/v1"
        };
        return success(&args.command,serde_json::json!({"schema_version":schema,"resolution":resolution,"project_file":file}),Outcome::Complete).map(Some);
    }
    if args.command == "project-status" {
        let sha = args
            .options
            .get("--record-sha256")
            .and_then(|s| s.to_str())
            .ok_or_else(|| error(Code::Usage, "prepared project record digest required"))?;
        let root=path(args,"--workspace")?;
        let record:serde_json::Value=strict_json::decode(&read_document(&root.join("record.json"),16_777_216)?,16_777_216)?;
        if record["schema_version"]=="flow.publishing-journey-record/v1" {
            return success("project-status",project::journey::status(&root,sha,token)?,Outcome::Complete).map(Some);
        }
        return success(
            "project-status",
            project::status(&path(args, "--workspace")?, sha, token)?,
            Outcome::Complete,
        )
        .map(Some);
    }
    if !["project-preview", "project-prepare", "project-source-plan"].contains(&args.command.as_str()) {
        return Ok(None);
    }
    let raw=read_document(&path(args,"--project")?,16_777_216)?;
    let schema:serde_json::Value=strict_json::decode(&raw,16_777_216)?;
    if schema["schema_version"]=="flow.publishing-journey/v1" {
        let project=project::journey::Project::from_json_slice(&raw)?;
        return match args.command.as_str() {
            "project-preview"=>success(&args.command,project::journey::preview(&project,token)?,Outcome::Complete),
            "project-prepare"=>success(&args.command,project::journey::prepare(&project,token)?,Outcome::Complete),
            _=>success(&args.command,project::journey::save_source_plan(&project,&path(args,"--output")?,token)?,Outcome::Complete),
        }.map(Some);
    }
    if args.command=="project-source-plan" {
        return Err(error(Code::InvalidInput,"source-plan export requires a publishing journey"));
    }
    let selected = project::Project::from_json_slice(&raw)?;
    if args.command == "project-preview" {
        success(
            "project-preview",
            project::preview(&selected, token)?,
            Outcome::Complete,
        )
        .map(Some)
    } else {
        success(
            "project-prepare",
            project::prepare(&selected, token)?,
            Outcome::Complete,
        )
        .map(Some)
    }
}

/// Use JSON quoting for operator text, including any control characters.
pub(super) fn human_report(value: &serde_json::Value) -> String {
    use std::fmt::Write;
    let mut line = String::new();
    let _ = writeln!(line, "\n{}  ·  {} files  ·  {} bytes",
        value["work"]["title"], value["file_count"], value["total_bytes"]);
    let _ = writeln!(line, "Creators  {}\nDescription  {}\nTags  {}",
        value["creators"], value["description"], value["tags"]);
    let _ = writeln!(line, "\nVerified package  {}", value["package_manifest_sha256"]);
    let _ = writeln!(line, "Manual review required. No fresh QC or publishing authorization.");
    for row in value["destinations"].as_array().into_iter().flatten() {
        let state = if row["primary_assigned"] == true { "media assigned" } else { "missing primary media" };
        let _ = writeln!(line, "\n{}  ·  {state}", row["destination"]);
        if !row["fields"].is_null() { let _ = writeln!(line, "  Copy  {}", row["fields"]); }
        for file in row["files"].as_array().into_iter().flatten() {
            let _ = writeln!(line, "  {}  {}  {} bytes", file["id"], file["relative"], file["byte_count"]);
        }
        for audio in row["recorded_audio"].as_array().into_iter().flatten() {
            let _ = writeln!(line, "  Recorded audio  {audio}");
        }
        for action in row["actions"].as_array().into_iter().flatten() {
            let _ = writeln!(line, "  - {}  {}", action["payload_id"], action["reason"]);
        }
    }
    let _ = writeln!(line, "\nPrivate unassigned files  {}", value["unassigned_private_files"]);
    let _ = writeln!(line, "\nShared decisions and checks");
    for action in value["actions"].as_array().into_iter().flatten() {
        let _ = writeln!(line, "  - {}  {}", action["review_scope"], action["reason"]);
    }
    line
}

fn quoted(arg: &str) -> String {
    if !arg.is_empty() && arg.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_./:".contains(&b)) {
        arg.to_owned()
    } else {
        format!("'{}'", arg.replace('\'', "'\\''"))
    }
}

/// Display only. Reject terminal controls and separate operator input from literal arguments.
pub(super) fn human_guide(value: &serde_json::Value) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let _ = writeln!(out, "\nWork {}  ·  {}", value["work_id"], value["phase"]);
    if let Some(counts) = value.get("progress") {
        let _ = writeln!(out, "  {} of {} stages accepted  ·  {} need attention",
            counts["accepted"], counts["total"], counts["needs_attention"]);
    }
    for row in value["stages"].as_array().into_iter().flatten() {
        let id = row["id"].as_str().unwrap_or("unknown");
        let state = row["state"].as_str().unwrap_or("unknown");
        let _ = writeln!(out, "  {id:<28}  {state}");
    }
    for row in value["next"].as_array().into_iter().flatten() {
        let _ = writeln!(out, "\n{}  {}", row["stage"].as_str().unwrap_or("studio"),
            row["note"].as_str().unwrap_or_default());
        let Some(argv) = row["argv"].as_array() else { continue; };
        if argv.is_empty() { continue; }
        if argv.iter().any(|v| v.as_str().is_none_or(|s| s.chars().any(char::is_control))) {
            out.push_str("  Inspect the JSON argument array for non-printable characters.\n");
            continue;
        }
        let command = argv.iter().filter_map(|v| v.as_str()).map(quoted).collect::<Vec<_>>().join(" ");
        let suffix = match row["required_value"].as_str() {
            Some("REVIEWER") => " \"${REVIEWER:?set a reviewer after inspecting this plan}\"",
            Some("NEW_WORK") => " \"${NEW_WORK:?choose a fresh sibling work document}\"",
            Some("PACKAGE") => " \"${PACKAGE:?choose a fresh directory}\"",
            _ => "",
        };
        let _ = writeln!(out, "  {command}{suffix}");
    }
    out
}

#[cfg(test)]
mod guide_tests {
    use super::*;
    #[test]
    fn display_quotes_untrusted_paths_without_running_them() {
        assert_eq!(quoted("flow"), "flow");
        assert_eq!(quoted("a b ' 雪 $(touch file)"), "'a b '\\'' 雪 $(touch file)'");
        let guide = serde_json::json!({"next":[{"argv":["flow","run","\u{001b}[2J"]}]});
        assert!(!human_guide(&guide).contains('\u{001b}'));
    }
}
