//! Read-only extension resolution next to the current native Studio selection.
use super::*;
use crate::{
    catalog::{ExtensionCatalog, ExtensionObservation, ResolutionRequest},
    contracts::{Domain, ExecutionModeKind, ExtensionLock, ExtensionManifest},
};

mod profiles;
mod history;
mod fingerprints;
mod receipts;
mod availability;
mod budget;
mod routes;

const MAX_PACKET: usize = 1_048_576;
const MAX_TARGETS: usize = 64;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Packet {
    schema_version: String,
    lock: ExtensionLock,
    manifests: Vec<ExtensionManifest>,
    observations: Vec<ExtensionObservation>,
    targets: Vec<Target>,
    selection_defaults: Option<profiles::Saved>,
    #[serde(default)]
    original_bytes: std::collections::BTreeMap<String, u64>,
    max_working_bytes: Option<u64>,
    #[serde(default)]
    observe_inputs: bool,
    #[serde(default)]
    receipts: std::collections::BTreeMap<String, receipts::Record>,
    renderflow: Option<routes::Report>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Target {
    id: String,
    capability: String,
    domain: Domain,
    mode: String,
    kind: ExecutionModeKind,
    source: String,
    media_type: String,
    configuration: Value,
    #[serde(default)]
    profile_configuration: std::collections::BTreeMap<String, Value>,
    #[serde(default = "profiles::defaults")]
    profiles: Vec<String>,
    estimate: Option<budget::Estimate>,
}

fn identifier(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80
        && id.bytes().all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}

fn parse(raw: &[u8], digest: &str) -> Result<Packet, Error> {
    if command::hash(raw) != digest {
        return Err(error(Code::StalePlan, "the reviewed refresh document changed"));
    }
    let packet: Packet = command::strict_json::decode(raw, MAX_PACKET)?;
    if packet.schema_version != "flow.studio-refresh-request/v1"
        || packet.lock.flow_version != env!("CARGO_PKG_VERSION")
        || packet.manifests.len() > MAX_TARGETS || packet.observations.len() > MAX_TARGETS
        || packet.lock.extensions.len() > MAX_TARGETS
        || !(1..=MAX_TARGETS).contains(&packet.targets.len()) {
        return Err(invalid("expected a bounded refresh and a lock for this Flow version"));
    }
    let mut ids = BTreeSet::new();
    for t in &packet.targets {
        if !identifier(&t.id) || matches!(t.id.as_str(), "video" | "audio" | "manual_srt")
            || !ids.insert(&t.id) || !identifier(&t.source) || !identifier(&t.mode)
            || t.capability.is_empty() || t.capability.len() > 192
            || t.media_type.is_empty() || t.media_type.len() > 192
            || !t.configuration.is_object()
            || t.profile_configuration.iter().any(|(name, config)|
                !matches!(name.as_str(), "default" | "quality" | "storage" | "compatibility" | "full")
                    || !config.is_object()) {
            return Err(invalid("unique named targets and explicit configuration objects required"));
        }
    }
    Ok(packet)
}

fn resolve(packet: &Packet, token: &dyn CancellationSignal) -> Result<Vec<Value>, Error> {
    let catalog = ExtensionCatalog::inspect(
        packet.manifests.clone(), packet.lock.clone(), packet.observations.clone(),
    ).map_err(|_| invalid("invalid extension lock or duplicate observations"))?;
    let mut rows = Vec::new();
    for t in &packet.targets {
        cancelled(token)?;
        let request = ResolutionRequest::new(
            t.id.clone(), t.capability.clone(), t.domain, t.mode.clone(), t.kind,
        );
        let outcome = catalog.resolve(&request);
        let binding = outcome.resolved().map(|chosen| json!({
            "extension_id":chosen.extension_id(), "version":chosen.version(),
            "publisher_id":chosen.publisher_id(), "integrity":chosen.integrity(),
            "capability":chosen.capability(), "mode":chosen.execution_mode().name,
            "limits":chosen.execution_mode().limits, "trust":chosen.trust(),
            "granted":chosen.granted_permissions(), "requested":chosen.requested_permissions(),
            "execution_mode":chosen.execution_mode(), "fallback":chosen.fallback_policy()
        }));
        rows.push(json!({"id":t.id, "source":t.source, "media_type":t.media_type,
            "resolution":outcome.evidence(), "binding":binding, "execution_authorized":false}));
    }
    Ok(rows)
}

pub(crate) fn preview(preset: &Path, work: &Path, path: &Path, expected: &str,
                      profile_arg: Option<&str>, targets_arg: Option<&str>,
                      previous: Option<(PathBuf, &str)>,
                      token: &dyn CancellationSignal) -> Result<Value, Error> {
    cancelled(token)?;
    let selected = plan::documents(preset, work)?;
    if overlap(path, &selected.work.workspace)
        || selected.work.inspection.as_ref().is_some_and(|s| overlap(path, &s.directory)) {
        return Err(invalid("keep refresh inputs outside generated and inspected directories"));
    }
    let raw = command::read_document(path, MAX_PACKET as u64)?;
    let mut packet = parse(&raw, expected)?;
    let baseline = previous.as_ref().map(|(file, pin)|
        history::read(file, pin, &selected)).transpose()?;
    let mut targets = resolve(&packet, token)?;
    let choice = profiles::select(&packet, &mut targets, profile_arg, targets_arg)?;
    let profile = choice.profile.as_str();
    let order = choice.order;
    availability::annotate(&packet, &selected.work, &order, &mut targets)?;
    let routes = routes::verify(&packet, &mut targets)?;
    let inputs = fingerprints::observe(&mut packet, &selected, token)?;
    let resources = budget::assess(&packet, &selected, &order, &mut targets)?;
    for row in &mut targets {
        row["explicitly_selected"] = json!(targets_arg.is_some() && row["selection"] == "requested");
    }
    let mut changes = history::compare(baseline.as_ref(), &mut targets)?;
    changes["branches"] = fingerprints::compare(
        &packet, &selected.work, &inputs, profile, &order, baseline.as_ref(), &mut targets,
    )?;
    let retained = receipts::check(
        &packet, &selected, baseline.as_ref(), &resources, &inputs, &order, &mut targets, token,
    )?;
    let native = if selected.studio.installation.is_some() {
        Some(plan::snapshot(&selected, token)?.report)
    } else { None };
    let mut result = json!({
        "schema_version":"flow.studio-refresh/v1", "selection":selected.summary()?,
        "native_plan":native, "refresh_sha256":expected, "lock_id":packet.lock.lock_id,
        "profile":profile, "requested":choice.targets, "selection_origin":choice.origin,
        "evaluation_order":order,
        "work_id":selected.work.metadata.work_id, "changes":changes,
        "observed_inputs":inputs, "verified_candidates":retained,
        "automatic_retries":0, "overwrite_authorized":false,
        "resources":resources, "renderflow":routes,
        "targets":targets, "provider_invoked":false, "approval_created":false,
        "execution_authorized":false, "publication_authorized":false, "release_qualified":false,
    });
    // Leave room for the digest and delivery envelope on the next comparison.
    // A densely repeated catalog can expand well beyond the request size.
    if bytes(&result)?.len() > history::MAX_PREVIOUS as usize - 1024 {
        return Err(invalid("narrow the refresh catalog to keep comparison evidence bounded"));
    }
    let pin = hash(&result)?;
    result["preview_sha256"] = json!(pin);
    cancelled(token)?;
    for output in retained.values() {
        output.current(selected.studio.limits.max_output_bytes, token)?;
    }
    for input in inputs.values() {
        input.current(selected.studio.limits.max_input_bytes, token)?;
    }
    plan::current(&selected, preset, work)?;
    if let Some((file, pin)) = previous {
        if command::hash(&command::read_document(&file, history::MAX_PREVIOUS)?) != pin {
            return Err(error(Code::StalePlan, "previous preview changed during inspection"));
        }
    }
    if command::read_document(path, MAX_PACKET as u64)? != raw {
        return Err(error(Code::StalePlan, "refresh inputs changed during inspection"));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!("../../../examples/publishing/refresh.json")).unwrap()
    }

    fn read(v: &Value) -> Result<Packet, Error> {
        let raw = bytes(v)?;
        parse(&raw, &command::hash(&raw))
    }

    #[test]
    fn resolution_uses_real_lock_and_observations_without_launch() {
        let mut v = fixture();
        let r = resolve(&read(&v).unwrap(), &crate::NeverCancelled).unwrap();
        assert_eq!(r[0]["binding"]["extension_id"],"org.egohygiene.synthetic-adapters");
        assert_eq!(r[0]["execution_authorized"], false);
        v["observations"][0]["available"] = json!(false);
        assert!(resolve(&read(&v).unwrap(), &crate::NeverCancelled).unwrap()[0]["binding"].is_null());
        assert!(parse(&bytes(&v).unwrap(), &"0".repeat(64)).is_err());
        let twin = v["targets"][0].clone();
        v["targets"].as_array_mut().unwrap().push(twin);
        assert!(read(&v).is_err());
    }
}
