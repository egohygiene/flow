//! Optional evidence from Renderflow, never an instruction to run an edge.
//! Only the reviewed audio projection is supported here. Other media can
//! still use normal Studio discovery without attaching a route report.
use super::*;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Report {
    targets: BTreeMap<String, String>,
    report: Projection,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    schema_version: String,
    routes: Vec<Route>,
    unreachable: Vec<String>,
    groups: Vec<Group>,
    unshared_steps: usize,
    unique_steps: usize,
    avoided_steps: usize,
    execution_authorized: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Route {
    target: String,
    original: String,
    source_format: String,
    eligible_originals: usize,
    evidence: Value,
    edges: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Group {
    original: String,
    execution_order: Vec<String>,
}

fn mismatch() -> Error {
    invalid("Renderflow evidence does not match the reviewed audio branches")
}

fn format(mime: &str) -> Result<&'static str, Error> {
    match mime {
        "audio/wav" => Ok("wav"),
        "audio/flac" => Ok("flac"),
        "audio/mpeg" => Ok("mp3"),
        "audio/opus" => Ok("opus"),
        "audio/ogg" => Ok("ogg"),
        _ => Err(mismatch()),
    }
}

pub(super) fn verify(packet: &Packet, rows: &mut [Value]) -> Result<Value, Error> {
    let Some(input) = &packet.renderflow else { return Ok(Value::Null) };
    let p = &input.report;
    if p.schema_version != "renderflow.studio-routes/v1" || p.execution_authorized
        || !p.unreachable.is_empty() || !(1..=MAX_TARGETS).contains(&p.routes.len())
        || p.routes.len() != input.targets.len() || p.groups.len() != 1
        || p.groups[0].original != "audio" {
        return Err(mismatch());
    }
    let order = &p.groups[0].execution_order;
    let mut seen = BTreeSet::new();
    let mut shared = BTreeMap::new();
    let mut steps = 0;
    for route in &p.routes {
        let id = input.targets.get(&route.target).ok_or_else(mismatch)?;
        if !seen.insert(id) || route.original != "audio" || !(1..=8).contains(&route.eligible_originals)
            || !(1..=16).contains(&route.edges.len())
            || route.evidence["hops"].as_u64() != Some(route.edges.len() as u64) {
            return Err(mismatch());
        }
        let terminal = availability::index(packet, id)?;
        let mut branch = Vec::new();
        let mut cursor = id.as_str();
        for _ in &route.edges {
            let i = availability::index(packet, cursor)?;
            branch.push(i);
            cursor = &packet.targets[i].source;
        }
        if cursor != "audio" || format(&packet.targets[terminal].media_type)? != route.target {
            return Err(mismatch());
        }
        let mut from = route.source_format.as_str();
        let mut position = None;
        let mut quality = 1.0_f64;
        let mut formats = BTreeSet::from([from]);
        for (i, edge) in branch.into_iter().rev().zip(&route.edges) {
            let row = &mut rows[i];
            let target = &packet.targets[i];
            let to = format(&target.media_type)?;
            let parts: Vec<Value> = command::strict_json::decode(edge.as_bytes(), 65_536)?;
            let idx = order.iter().position(|entry| entry == edge).ok_or_else(mismatch)?;
            if parts.len() != 10 || parts[0] != from || parts[1] != to
                || !formats.insert(to) || position.is_some_and(|prev| prev >= idx)
                || row["state"] != "available" || row["class"] != "transformation"
                || !target.capability.starts_with("renderflow/")
                || format(row["input_type_hint"].as_str().ok_or_else(mismatch)?)? != from
                || shared.insert(i, idx).is_some_and(|prior| prior != idx) {
                return Err(mismatch());
            }
            let bits = parts[9].as_u64().and_then(|b| u32::try_from(b).ok()).ok_or_else(mismatch)?;
            let fidelity = f32::from_bits(bits);
            if !(0.0..=1.0).contains(&fidelity) { return Err(mismatch()); }
            quality *= f64::from(fidelity);
            row["route_edge_sha256"] = json!(command::hash(edge.as_bytes()));
            from = to;
            position = Some(idx);
            steps += 1;
        }
        let loss = route.evidence["cumulative_loss"].as_f64().ok_or_else(mismatch)?;
        let total = route.evidence["total_quality"].as_f64().ok_or_else(mismatch)?;
        let within = match &route.evidence["max_loss"] {
            Value::Null => true,
            v => v.as_f64().is_some_and(|limit| (loss..=1.0).contains(&limit)),
        };
        if (loss - (1.0 - quality)).abs() > 1e-12 || (total - quality).abs() > 1e-12
            || !(0.0..=1.0).contains(&loss)
            || !within {
            return Err(mismatch());
        }
        rows[terminal]["route"] = json!(route);
    }
    if steps != p.unshared_steps || shared.len() != p.unique_steps
        || order.len() != shared.len() || steps.checked_sub(shared.len()) != Some(p.avoided_steps)
        || shared.values().collect::<BTreeSet<_>>().len() != shared.len() {
        return Err(mismatch());
    }
    Ok(json!({"schema_version":p.schema_version, "report_sha256":hash(p)?,
        "unshared_steps":steps, "unique_steps":p.unique_steps,
        "avoided_steps":p.avoided_steps, "execution_authorized":false}))
}
