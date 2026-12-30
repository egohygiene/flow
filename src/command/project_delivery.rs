//! Explicit preparation is distinct from read-only project preview and run.
use super::*;
use crate::project;
pub(super) fn execute(
    args: &Arguments,
    token: &dyn CancellationSignal,
) -> Result<Option<Envelope>, Error> {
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
