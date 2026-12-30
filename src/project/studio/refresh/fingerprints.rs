//! Scope a candidate digest to the input chain and the chosen producer.
//! Membership, the preview pin and the entire lock are separate review data.
use super::*;
use std::collections::BTreeMap;

type Inputs = BTreeMap<String, FilePin>;

pub(super) fn observe(
    packet: &mut Packet, selected: &Selection, token: &dyn CancellationSignal,
) -> Result<Inputs, Error> {
    let mut pins = Inputs::new();
    if packet.observe_inputs {
        for (id, path) in availability::roots(&selected.work) {
            if let Some(path) = path {
                cancelled(token)?;
                let pin = FilePin::observe(&NativePath::from_path(path),
                    selected.studio.limits.max_input_bytes, token)?;
                packet.original_bytes.insert(id.into(), pin.byte_count);
                pins.insert(id.into(), pin);
            }
        }
    }
    Ok(pins)
}

fn parent_key(
    work: &Work, sources: &Inputs, packet: &Packet, rows: &[Value], t: &Target,
) -> Result<(Option<String>, bool), Error> {
    if availability::roots(work).iter().any(|(id, _)| *id == t.source.as_str()) {
        let Some(pin) = sources.get(&t.source) else { return Ok((None, false)); };
        return Ok((Some(hash(&json!({
            "root":t.source, "sha256":pin.sha256, "byte_count":pin.byte_count,
            "language":(t.source == "manual_srt").then_some(&work.metadata.language),
        }))?), true));
    }
    let parent = &rows[availability::index(packet, &t.source)?];
    Ok((parent["branch_sha256"].as_str().map(str::to_owned), parent["cache_eligible"] == true))
}

pub(super) fn compare(
    packet: &Packet, work: &Work, sources: &Inputs, profile: &str, order: &[String],
    prior: Option<&Value>, rows: &mut [Value],
) -> Result<Value, Error> {
    let mut affected = Vec::new();
    let mut stable = Vec::new();
    let mut unverified = Vec::new();
    for id in order {
        let i = availability::index(packet, id)?;
        let t = &packet.targets[i];
        let (input, cacheable) = parent_key(work, sources, packet, rows, t)?;
        let row = &mut rows[i];
        let config = t.profile_configuration.get(profile).unwrap_or(&t.configuration);
        let config_hash = hash(config)?;
        let key = if input.is_some() && row["available"] == true {
            Some(hash(&json!({
                "schema_version":"flow.studio-branch/v1", "flow_version":env!("CARGO_PKG_VERSION"),
                "work_id":work.metadata.work_id, "target":id, "input":input,
                "input_type":row["input_type_hint"], "media_type":t.media_type,
                "producer":row["binding"], "configuration_sha256":config_hash,
                "route_edge_sha256":row["route_edge_sha256"],
            }))?)
        } else { None };
        let previous = history::find(prior, id);
        let change = match key.as_deref() {
            None if row["available"] != true => "blocked",
            None => { unverified.push(id); "unverified_input" }
            Some(k) if previous.is_some_and(|p| p["branch_sha256"] == k) => {
                stable.push(id);
                "unchanged"
            }
            Some(_) => {
                affected.push(id);
                if previous.is_some_and(|p| p["branch_sha256"].is_string()) {
                    "changed"
                } else { "new" }
            }
        };
        row["cache_eligible"] = json!(cacheable && key.is_some()
            && row["binding"]["capability"]["cacheable"] == true
            && row["binding"]["capability"]["deterministic"] == true);
        row["configuration_sha256"] = json!(config_hash);
        row["branch_sha256"] = json!(key);
        row["branch_change"] = json!(change);
    }
    Ok(json!({"new_or_changed":affected, "unchanged":stable, "unverified":unverified}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate(packet: &Packet, profile: &str, digest: &str, prior: Option<&Value>) -> Value {
        let work: Work = serde_json::from_slice(include_bytes!("../../../../examples/publishing/work.json")).unwrap();
        let mut inputs = Inputs::new();
        for (id, path) in availability::roots(&work) {
            inputs.insert(id.into(), FilePin {
                path: NativePath::from_path(path.unwrap()), byte_count: 42,
                sha256: if id == "audio" { digest.repeat(64) } else { "f".repeat(64) },
            });
        }
        let mut rows = resolve(packet, &crate::NeverCancelled).unwrap();
        let order = profiles::choose(packet, &mut rows, profile, None).unwrap();
        availability::annotate(packet, &work, &order, &mut rows).unwrap();
        let delta = compare(packet, &work, &inputs, profile, &order, prior, &mut rows).unwrap();
        json!({"targets":rows, "delta":delta})
    }

    #[test]
    fn isolate_source_settings_and_profile_changes() {
        let raw = include_bytes!("../../../../examples/publishing/refresh.json");
        let mut p = parse(raw, &command::hash(raw)).unwrap();
        let base = simulate(&p, "default", "a", None);
        let audio = simulate(&p, "default", "b", Some(&base));
        assert_eq!(audio["delta"]["new_or_changed"], json!(["archive","listening","stream"]));
        let idx = availability::index(&p, "lyrics").unwrap();
        p.targets[idx].profile_configuration.insert("quality".into(), json!({"wrap":36}));
        let other = simulate(&p, "storage", "a", Some(&base));
        assert_eq!(other["delta"]["new_or_changed"], json!([]));
        let quality = simulate(&p, "quality", "a", Some(&base));
        assert_eq!(quality["delta"]["new_or_changed"], json!(["lyrics"]));
        p.targets[idx].configuration = json!({"wrap":42});
        let config = simulate(&p, "default", "a", Some(&base));
        assert_eq!(config["delta"]["new_or_changed"], json!(["lyrics"]));
    }
}
