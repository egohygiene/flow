//! Serial peak includes retained originals, completed outputs, the output
//! under construction and that branch's scratch. Never infer free disk space.
use super::*;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Estimate {
    output_bytes: u64,
    scratch_bytes: u64,
    expected_ms: u64,
}

fn add(a: u64, b: u64) -> Result<u64, Error> {
    a.checked_add(b).ok_or_else(|| invalid("refresh budget overflow"))
}

pub(super) fn assess(
    packet: &Packet, selected: &Selection, order: &[String], rows: &mut [Value],
) -> Result<Value, Error> {
    let limits = &selected.studio.limits;
    let sources = availability::roots(&selected.work);
    let sizes = &packet.original_bytes;
    if sizes.iter().any(|(k, v)| *v == 0 || !sources.iter().any(|(id, p)| *id == k.as_str() && p.is_some())) {
        return Err(invalid("provide positive byte counts for selected originals only"));
    }
    let mut complete = sources.iter().all(|(k, p)| p.is_none() || sizes.contains_key(*k));
    let original = sizes.values().try_fold(0_u64, |sum, &n| add(sum, n))?;
    let original_known = complete;
    let mut retained = original;
    let mut peak = original;
    let mut duration = 0;
    let mut count = 0;
    let mut violations = BTreeSet::new();
    if sizes.values().any(|n| *n > limits.max_input_bytes) {
        violations.insert("max_input_bytes");
    }
    let mut unsupported = 0;
    let needed: BTreeSet<_> = packet.targets.iter().zip(rows.iter())
        .filter(|(_, row)| row["included"] == true && row["available"] == true)
        .map(|(t, _)| t.source.as_str()).collect();
    for id in order {
        let i = availability::index(packet, id)?;
        let row = &mut rows[i];
        if row["included"] != true { continue; }
        if row["available"] != true { unsupported += 1; continue; }
        let target = &packet.targets[i];
        count += 1;
        let timeout = row["binding"]["limits"]["timeout_ms"].as_u64()
            .ok_or_else(|| invalid("missing processor timeout"))?.min(limits.timeout_ms);
        row["limits"] = json!({
            "timeout_ms":timeout, "max_input_bytes":limits.max_input_bytes,
            "max_output_bytes":limits.max_output_bytes, "automatic_retries":0,
            "on_failure":"block_descendants_preserve_independent_outputs"
        });
        let Some(est) = &target.estimate else {
            complete = false;
            row["budget"] = json!("missing_estimate");
            continue;
        };
        if est.output_bytes == 0 || est.expected_ms == 0 {
            return Err(invalid("positive output size and duration required"));
        }
        let mut reasons = Vec::new();
        if est.expected_ms > timeout { reasons.push("timeout_ms"); }
        if est.output_bytes > limits.max_output_bytes { reasons.push("max_output_bytes"); }
        if est.output_bytes > limits.max_input_bytes && needed.contains(target.id.as_str()) {
            reasons.push("max_input_bytes");
        }
        retained = add(retained, est.output_bytes)?;
        peak = peak.max(add(retained, est.scratch_bytes)?);
        duration = add(duration, est.expected_ms)?;
        violations.extend(reasons.iter().copied());
        row["estimate"] = json!(est);
        row["budget"] = json!(reasons);
    }
    if count > limits.max_artifacts { violations.insert("max_artifacts"); }
    if retained - original > limits.max_total_output_bytes {
        violations.insert("max_total_output_bytes");
    }
    if packet.max_working_bytes.is_some_and(|bound| peak > bound) {
        violations.insert("max_working_bytes");
    }
    let state = if !violations.is_empty() { "refused" }
        else if !complete { "unknown" } else if unsupported > 0 { "partial" }
        else { "within_estimates" };
    Ok(json!({
        "state":state, "violations":violations, "excluded_unreachable":unsupported,
        "reachable_steps":count, "serial":true, "estimates_only":true,
        "original_bytes":original_known.then_some(original),
        "retained_bytes":complete.then_some(retained), "peak_bytes":complete.then_some(peak),
        "expected_ms":complete.then_some(duration), "max_working_bytes":packet.max_working_bytes,
        "limits":limits
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_the_shared_archive_once_and_refuse_peak_overflow() {
        let raw = include_bytes!("../../../../examples/publishing/refresh.json");
        let mut p = parse(raw, &command::hash(raw)).unwrap();
        let selected = Selection {
            work: serde_json::from_slice(include_bytes!("../../../../examples/publishing/work.json")).unwrap(),
            studio: serde_json::from_slice(include_bytes!("../../../../examples/publishing/studio.json")).unwrap(),
            preset_file_sha256: String::new(), selection_file_sha256: String::new(),
        };
        let mut rows = resolve(&p, &crate::NeverCancelled).unwrap();
        let order = profiles::choose(&p, &mut rows, "storage", Some("listening,stream")).unwrap();
        availability::annotate(&p, &selected.work, &order, &mut rows).unwrap();
        let view = assess(&p, &selected, &order, &mut rows).unwrap();
        assert_eq!(view["reachable_steps"], 3);
        assert_eq!(view["original_bytes"], 248128);
        assert_eq!(view["retained_bytes"], 296628);
        assert_eq!(view["peak_bytes"], 344128);
        p.max_working_bytes = Some(344127);
        assert_eq!(assess(&p, &selected, &order, &mut rows).unwrap()["state"], "refused");
        p.original_bytes.insert("audio".into(), u64::MAX);
        assert!(assess(&p, &selected, &order, &mut rows).is_err());
    }
}
