//! Finite CLI translation; Aniflow owns all media, caption review and native QC.
use super::*;

pub(super) const PROFILE: &str = "finishing-variants-v9";
const RECORD: &str = "flow.aniflow-finishing-acceptance/v1";
const SCOPE: &str = "retained_native_variant_acceptance_and_current_bytes; no_fresh_native_QC_creative_or_publication_authority";

fn decode<T: for<'de> Deserialize<'de>>(value: Value) -> Result<T, Error> {
    serde_json::from_value(value).map_err(|_| error(Code::ProviderRefused, "closed finishing response required"))
}
fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, Error> {
    value.get(key).and_then(Value::as_str)
        .ok_or_else(|| error(Code::InvalidInput, "finishing string field missing"))
}
fn location(value: &Value, key: &str) -> Result<PathBuf, Error> {
    path(&NativePath::from_path(Path::new(text(value, key)?)))
}
fn closed(value: &Value, required: &[&str], optional: &[&str]) -> Result<(), Error> {
    let map = value.as_object().ok_or_else(|| error(Code::InvalidInput, "finishing object required"))?;
    if required.iter().any(|k| !map.contains_key(*k))
        || map.keys().any(|k| !required.contains(&k.as_str()) && !optional.contains(&k.as_str()))
    { return Err(error(Code::InvalidInput, "closed finishing record required")); }
    Ok(())
}
fn version(config: &Value) -> Result<u8, Error> {
    (1..=9).find(|v| config["schema"] == format!("aniflow.finishing-coordinator-request/v{v}"))
        .ok_or_else(|| error(Code::Unavailable, "unsupported finite finishing request version"))
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    id: String,
    role: String,
    required: bool,
    output_path: PathBuf,
    destinations: Vec<String>,
    audio: String,
}
// Match the selected native wire contract before a Flow workspace is written.
// This validates portable member names only; native owners still validate media.
fn output_key(output: &Path) -> Result<String, Error> {
    let name = output.to_str().ok_or_else(|| error(Code::InvalidInput, "UTF-8 delivery member required"))?;
    if name.is_empty() || name.len() > 240 || output.is_absolute()
        || output.extension().and_then(|v| v.to_str()) != Some("mp4")
        || name.split('/').any(|part| {
            let stem = part.split('.').next().unwrap_or_default().to_ascii_lowercase();
            part.is_empty() || matches!(part, "." | "..") || part.ends_with([' ', '.'])
                || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b" ._-".contains(&b))
                || matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
                || (stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt"))
                    && matches!(stem.as_bytes()[3], b'1'..=b'9'))
        })
    { return Err(error(Code::InvalidInput, "native finishing requires portable relative ASCII .mp4 delivery members")); }
    Ok(name.to_ascii_lowercase())
}
/// Reuse the delivery member policy for an unbound project preview.
pub(crate) fn validate_variant_rows(rows: &[Value]) -> Result<(), Error> {
    if !rows.iter().all(Value::is_object) {
        return Err(error(Code::InvalidInput, "named finishing variant objects required"));
    }
    selections(&serde_json::json!({"project":{"variants":rows}}))
        .map(|_| ())
        .map_err(|_| error(Code::InvalidInput, "unsupported finishing variant selection"))
}

fn selections(config: &Value) -> Result<Vec<Selection>, Error> {
    let rows: Vec<Selection> = decode(config["project"]["variants"].clone())?;
    let mut ids = BTreeSet::new();
    let mut outputs = BTreeSet::<String>::new();
    if rows.is_empty() || rows.len() > 16 || !rows.iter().any(|v| v.required) {
        return Err(error(Code::InvalidInput, "one to sixteen variants and at least one required variant"));
    }
    for row in &rows {
        let key = output_key(&row.output_path)?;
        if row.id.is_empty() || row.id.len() > 64 || !row.id.as_bytes()[0].is_ascii_lowercase()
            || !row.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_".contains(&b))
            || !ids.insert(row.id.clone())
            || outputs.iter().any(|other| key == *other
                || key.starts_with(&format!("{other}/")) || other.starts_with(&format!("{key}/")))
            || !outputs.insert(key) || !row.destinations.is_empty()
            || !matches!(row.audio.as_str(), "preserve_exact" | "require_silent_source")
            || !matches!(row.role.as_str(), "clean" | "watermarked" | "captioned" | "watermarked_captioned"
                | "clean_share" | "watermarked_share" | "captioned_share" | "watermarked_captioned_share")
        { return Err(error(Code::InvalidInput, "unsupported or ambiguous private finishing selection")); }
    }
    Ok(rows)
}
// Only native-owned path fields are admitted. Outputs are deliberately excluded.
fn selected_paths(config: &Value) -> Result<(BTreeSet<PathBuf>, BTreeSet<PathBuf>), Error> {
    fn visit(v: &Value, depth: usize, files: &mut BTreeSet<PathBuf>, dirs: &mut BTreeSet<PathBuf>) -> Result<(), Error> {
        if depth > 32 { return Err(error(Code::InvalidInput, "finishing path nesting")); }
        match v {
            Value::Object(map) => for (key, value) in map {
                if matches!(key.as_str(), "file" | "executable" | "provider_executable") {
                    let s = value.as_str().ok_or_else(|| error(Code::InvalidInput, "finishing file path must be a string"))?;
                    files.insert(path(&NativePath::from_path(Path::new(s)))?);
                } else if matches!(key.as_str(), "video_run_directory" | "lyrics_run_directory"
                    | "lyrics_delivery_directory" | "preview_run_directory")
                {
                    let s = value.as_str().ok_or_else(|| error(Code::InvalidInput, "finishing evidence path must be a string"))?;
                    dirs.insert(path(&NativePath::from_path(Path::new(s)))?);
                } else { visit(value, depth + 1, files, dirs)?; }
            },
            Value::Array(values) => for value in values { visit(value, depth + 1, files, dirs)?; },
            _ => {}
        }
        Ok(())
    }
    let mut files = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    visit(config, 0, &mut files, &mut dirs)?;
    Ok((files, dirs))
}
fn configuration(request: &Request) -> Result<Value, Error> {
    let value: Value = command::strict_json::decode(
        &command::read_document(&path(&request.configuration)?, 262_144)?, 262_144)?;
    closed(&value, &["schema", "project", "creator_text", "share", "provider_executable"],
        &["caption_review", "clean_delivery", "creator_image"])?;
    closed(&value["project"], &["schema", "video_run_directory", "original_source_id", "master_artifact_id",
        "output_directory", "delivery", "captions", "watermark_owner_configuration_sha256", "share", "variants"], &[])?;
    version(&value)?;
    selections(&value)?;
    if location(&value, "provider_executable")? != path(&request.provider_executable)?
        || location(&value["project"], "output_directory")? != path(&request.run_directory)?.join("native/deliveries")
        || request.inputs.is_empty()
    { return Err(error(Code::InvalidInput, "exact provider, master and reserved delivery directory required")); }
    let (mut files, dirs) = selected_paths(&value)?;
    files.remove(&path(&request.provider_executable)?);
    files.remove(&path(&request.inputs[0])?);
    let expected = files.into_iter().map(|p| NativePath::from_path(&p)).collect::<Vec<_>>();
    if request.inputs[1..] != expected {
        return Err(error(Code::InvalidInput, "inputs must be accepted master followed by all selected file paths in sorted unique order"));
    }
    let root = path(&request.run_directory)?;
    for selected in dirs {
        directory(&selected)?;
        if root.starts_with(&selected) || selected.starts_with(&root) {
            return Err(error(Code::InvalidInput, "finishing workspace overlaps accepted source or review evidence"));
        }
    }
    Ok(value)
}
pub(super) fn validate_configuration(request: &Request) -> Result<(), Error> {
    configuration(request).map(|_| ())
}
pub(super) fn protected_paths(request: &Request) -> Result<Vec<PathBuf>, Error> {
    let (files, dirs) = selected_paths(&configuration(request)?)?;
    Ok(files.into_iter().chain(dirs).collect())
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VariantPlan {
    selection: Selection,
    binding_sha256: String,
    owner: Value,
    native_plan: Value,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    request: Value,
    declared: Value,
    parent_binding_sha256: String,
    variants: Vec<VariantPlan>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnerPlan {
    schema: String,
    coordination_sha256: String,
    payload: Payload,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VariantStatus {
    id: String,
    role: String,
    required: bool,
    binding_sha256: String,
    state: String,
    child_run_directory: PathBuf,
    output_path: PathBuf,
    artifact_sha256: Option<String>,
    artifact_bytes: Option<u64>,
    failure_category: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnerStatus {
    schema: String,
    coordination_sha256: String,
    parent_binding_sha256: String,
    variants: Vec<VariantStatus>,
    required_ready: bool,
    all_selected_ready: bool,
    clean_parent_role: String,
    creative_approval: String,
    publication_authority: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema_version: String,
    native_plan: OwnerPlan,
    native_status: OwnerStatus,
    source_pins: Vec<FilePin>,
    scope: String,
}
fn validate_owner(config: &Value, sources: &[FilePin], plan: &OwnerPlan) -> Result<(), Error> {
    let version = version(config)?;
    let payload = &plan.payload;
    let declared = &payload.declared;
    closed(declared, &["schema", "project_sha256", "payload"], &[])?;
    let subject = &declared["payload"];
    let project_version = text(&config["project"], "schema")?.replace("-request/", "-plan/");
    if plan.schema != format!("aniflow.finishing-coordinator-plan/v{version}")
        || plan.coordination_sha256 != digest(&(&plan.schema, payload))?
        || payload.request != *config || declared["schema"] != project_version
        || declared["project_sha256"] != digest(&(&declared["schema"], subject))?
        || subject["request"] != config["project"] || sources.is_empty()
        || subject["archival_master"]["artifact_id"] != config["project"]["master_artifact_id"]
        || subject["archival_master"]["variant"] != "clean_archival_master"
        || location(&subject["archival_master"], "locator")? != path(&sources[0].path)?
        || subject["archival_master"]["sha256"] != sources[0].sha256
        || subject["archival_master"]["byte_count"].as_u64() != Some(sources[0].byte_count)
        || subject["original_source"]["id"] != config["project"]["original_source_id"]
        || !subject["accepted_completion_id"].as_str().is_some_and(|s| !s.is_empty() && s.len() <= 256)
        || payload.parent_binding_sha256 != digest(&("aniflow.finishing-parent/v1",
            &subject["accepted_completion_id"], &subject["original_source"], &subject["archival_master"]))?
        || payload.variants.len() != selections(config)?.len()
    { return Err(error(Code::ProviderRefused, "finishing plan differs from exact request or currently selected clean master")); }
    for (variant, selected) in payload.variants.iter().zip(selections(config)?) {
        if variant.selection != selected || !release_cohort::is_digest(&variant.binding_sha256)
            || variant.binding_sha256 != digest(&("aniflow.finishing-child/v1", &variant.owner, &variant.native_plan))?
        { return Err(error(Code::ProviderRefused, "finishing child membership/order/binding differs")); }
    }
    Ok(())
}
fn validate_status(plan: &OwnerPlan, root: &Path, status: &OwnerStatus) -> Result<Vec<(PathBuf, String, u64)>, Error> {
    let version = version(&plan.payload.request)?;
    let request = &plan.payload.request;
    let delivery = location(&request["project"], "output_directory")?;
    if status.schema != format!("aniflow.finishing-coordinator-status/v{version}")
        || status.coordination_sha256 != plan.coordination_sha256
        || status.parent_binding_sha256 != plan.payload.parent_binding_sha256
        || status.variants.len() != plan.payload.variants.len()
        || status.creative_approval != "not_recorded_by_fixed_automated_profile"
        || status.publication_authority != "none"
        || status.clean_parent_role != if request.get("clean_delivery").is_some_and(|v| !v.is_null()) {
            "retained_clean_archival_master; clean_delivery_is_independent_derivative"
        } else { "retained_clean_archival_master; not_a_new_clean_encode" }
    { return Err(error(Code::ProviderRefused, "finishing status scope/parent/intent differs")); }
    let mut artifacts = vec![];
    let mut required_ready = true;
    let mut all_ready = true;
    for (selected, observed) in plan.payload.variants.iter().zip(&status.variants) {
        let selection = &selected.selection;
        if observed.id != selection.id || observed.role != selection.role || observed.required != selection.required
            || observed.binding_sha256 != selected.binding_sha256
            || observed.child_run_directory != root.join("children").join(&selected.binding_sha256).join("run")
            || observed.output_path != delivery.join(&selection.output_path)
            || !matches!(observed.state.as_str(), "pending" | "running" | "failed" | "accepted")
        { return Err(error(Code::ProviderRefused, "finishing status changed selected variant or output mapping")); }
        let accepted = observed.state == "accepted";
        required_ready &= !selection.required || accepted;
        all_ready &= accepted;
        if accepted {
            let sha = observed.artifact_sha256.as_ref().filter(|s| release_cohort::is_digest(s))
                .ok_or_else(|| error(Code::ProviderRefused, "accepted variant needs artifact identity"))?;
            let bytes = observed.artifact_bytes.filter(|n| *n > 0)
                .ok_or_else(|| error(Code::ProviderRefused, "accepted variant needs nonempty output"))?;
            if observed.failure_category.is_some()
                || selection.role.ends_with("_share") && request["project"]["share"]["exclusive_maximum_bytes"]
                    .as_u64().is_none_or(|cap| bytes >= cap)
            { return Err(error(Code::ProviderRefused, "accepted variant has failure or breaches strict final-file share cap")); }
            artifacts.push((observed.output_path.clone(), sha.clone(), bytes));
        } else if observed.artifact_sha256.is_some() || observed.artifact_bytes.is_some() {
            return Err(error(Code::ProviderRefused, "unaccepted variant cannot claim accepted bytes"));
        }
    }
    if status.required_ready != required_ready || status.all_selected_ready != all_ready || !required_ready {
        return Err(error(Code::RecoveryRequired, "required finishing variants remain incomplete"));
    }
    Ok(artifacts)
}
fn args(phase: &str, configuration: Option<&NativePath>, run: Option<&Path>) -> Result<Vec<OsString>, Error> {
    let mut value = ["--output", "json", "video", "variants", phase].into_iter().map(OsString::from).collect::<Vec<_>>();
    if let Some(file) = configuration { value.extend(["--request".into(), path(file)?.into_os_string()]); }
    if let Some(root) = run { value.extend(["--run-directory".into(), root.as_os_str().to_owned()]); }
    Ok(value)
}
pub(super) fn execute(context: &Context<'_>, resume: Option<&Path>) -> Result<Receipt, Error> {
    let config = configuration(&context.plan.request)?;
    let descriptor = aniflow::invoke(context, "contract", "release_contract",
        &["--output".into(), "json".into(), "release-contract".into()])?;
    if descriptor != read::<Value>(&path(&context.plan.descriptor.path)?)? {
        return Err(error(Code::Unavailable, "running finishing descriptor differs from exact selected bytes"));
    }
    let root = context.native_root().join("coordinator");
    let owner: OwnerPlan;
    if let Some(selected) = resume {
        context.require_native_run(selected)?;
        if selected != root { return Err(error(Code::RecoveryRequired, "exact retained coordinator root required")); }
        // Native fresh-plan refuses existing mapped outputs. Resume reobserves
        // current_plan itself; never substitute a newly created plan here.
        owner = read(&context.root.join("attempt-0000/native-plan.json"))?;
        let marker: Value = read(&context.root.join("attempt-0000/transform-started.json"))?;
        if marker["plan_sha256"] != context.plan.plan_sha256
            || marker["native_intent_sha256"] != owner.coordination_sha256
        { return Err(error(Code::RecoveryRequired, "original finishing attempt marker differs")); }
    } else {
        create_directory(&context.native_root().join("deliveries"))?;
        owner = decode(aniflow::invoke(context, "plan", "video_variants_plan",
            &args("plan", Some(&context.plan.request.configuration), None)?)?)?;
    }
    validate_owner(&config, &context.plan.sources, &owner)?;
    write(&context.evidence.join("native-plan.json"), &owner)?;
    write(&context.evidence.join("transform-started.json"),
        &serde_json::json!({"schema_version":"flow.native-transform-attempt/v1",
            "plan_sha256":context.plan.plan_sha256,"native_intent_sha256":owner.coordination_sha256,
            "resume":resume.map(NativePath::from_path)}))?;
    let phase = if resume.is_some() { "resume" } else { "run" };
    let result: OwnerStatus = decode(aniflow::invoke(context, "run", &format!("video_variants_{phase}"),
        &args(phase, Some(&context.plan.request.configuration), Some(&root))?)?)?;
    context.require_native_run(&root)?;
    validate_status(&owner, &root, &result)?;
    let current: OwnerStatus = decode(aniflow::invoke(context, "completion", "video_variants_status",
        &args("status", None, Some(&root))?)?)?;
    let outputs = validate_status(&owner, &root, &current)?;
    if current != result { return Err(error(Code::RecoveryRequired, "finishing acceptance changed during readback")); }
    let outputs = context.observe_artifacts(outputs)?;
    let record = Record {schema_version:RECORD.into(), native_plan:owner.clone(), native_status:current,
        source_pins:context.plan.sources.clone(),scope:SCOPE.into()};
    context.finish(&root, &owner.coordination_sha256,
        &serde_json::to_value(record).map_err(|_| error(Code::InvalidInput,"finishing record encoding"))?,outputs)
}
pub(super) fn validate_retained(plan: &Plan, receipt: &Receipt, value: &Value) -> Result<(), Error> {
    let record: Record = decode(value.clone())?;
    validate_owner(&configuration(&plan.request)?, &plan.sources, &record.native_plan)?;
    validate_status(&record.native_plan, &path(&receipt.native_run)?, &record.native_status)?;
    if record.schema_version != RECORD || record.scope != SCOPE || record.source_pins != plan.sources
        || record.native_plan.coordination_sha256 != receipt.native_intent_sha256
        || path(&receipt.native_run)? != path(&plan.request.run_directory)?.join("native/coordinator")
        || read::<OwnerPlan>(&path(&plan.request.run_directory)?.join("attempt-0000/native-plan.json"))? != record.native_plan
    { return Err(error(Code::RecoveryRequired, "retained finishing plan/source/scope differs")); }
    inventory(receipt, value).map(|_| ())
}
pub(super) fn inventory(receipt: &Receipt, value: &Value) -> Result<Vec<ArtifactDescription>, Error> {
    let record: Record = decode(value.clone())?;
    let accepted = record.native_status.variants.iter().filter(|v| v.state == "accepted").collect::<Vec<_>>();
    if accepted.len() != receipt.artifacts.len() { return Err(error(Code::RecoveryRequired,"finishing artifact membership differs")); }
    accepted.into_iter().zip(&receipt.artifacts).map(|(variant,pin)| {
        if variant.output_path != path(&pin.path)? || variant.artifact_sha256.as_deref() != Some(pin.sha256.as_str())
            || variant.artifact_bytes != Some(pin.byte_count)
        { return Err(error(Code::RecoveryRequired, "finishing artifact differs from retained pin")); }
        Ok(ArtifactDescription {artifact_id:variant.id.clone(),purpose:format!("finishing_{}",variant.role),file:pin.clone()})
    }).collect()
}
#[cfg(test)]
mod tests;

pub(super) fn inputs(config: &Value, master: &FilePin) -> Result<Vec<NativePath>, Error> {
    selections(config)?;
    let (mut files, _) = selected_paths(config)?;
    files.remove(&location(config, "provider_executable")?);
    files.remove(&path(&master.path)?);
    Ok(std::iter::once(master.path.clone())
        .chain(files.into_iter().map(|p| NativePath::from_path(&p))).collect())
}
pub(super) fn paths(config: &Value) -> Result<Vec<PathBuf>, Error> {
    selections(config)?;
    let (files, dirs) = selected_paths(config)?;
    Ok(files.into_iter().chain(dirs).collect())
}
