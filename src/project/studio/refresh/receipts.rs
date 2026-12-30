//! A receipt can suggest a review candidate only. Fresh selection, provider
//! validation, QC and native authorization remain separate even on a hit.
use super::*;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    preview_sha256: String,
    branch_sha256: String,
    outcome: Outcome,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
enum Outcome {
    Completed { path: PathBuf, byte_count: u64, sha256: String, input_sha256: String },
    Interrupted,
    Failed,
}

fn stale() -> Error {
    error(Code::StalePlan, "receipt needs a selected branch of the pinned previous preview")
}

fn validate(packet: &Packet, work: &Work, prior: Option<&Value>, limit: u64) -> Result<(), Error> {
    if packet.receipts.len() > MAX_TARGETS { return Err(stale()); }
    let mut used = BTreeSet::new();
    for (id, record) in &packet.receipts {
        let previous = prior.ok_or_else(stale)?;
        let row = history::find(prior, id).ok_or_else(stale)?;
        if !packet.observe_inputs || previous["preview_sha256"] != record.preview_sha256.as_str()
            || row["state"] != "available" || row["included"] != true
            || row["branch_sha256"] != record.branch_sha256.as_str()
            || !release_cohort::is_digest(&record.branch_sha256)
            || row["class"] == "external_action" {
            return Err(stale());
        }
        if let Outcome::Completed { path, sha256, byte_count, input_sha256 } = &record.outcome {
            native::path(&NativePath::from_path(path))?;
            if !path.starts_with(&work.workspace) || path == &work.workspace || !used.insert(path)
                || !release_cohort::is_digest(sha256) || !release_cohort::is_digest(input_sha256)
                || *byte_count == 0 || *byte_count > limit {
                return Err(invalid("bounded distinct outputs inside the private workspace required"));
            }
        }
    }
    Ok(())
}

fn observe(
    path: &Path, limit: u64, token: &dyn CancellationSignal,
) -> Result<Option<FilePin>, Error> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(invalid("could not inspect the receipt output")),
    };
    if !meta.is_file() || path.canonicalize().ok().as_deref() != Some(path) {
        return Err(invalid("canonical regular receipt output required"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 { return Err(invalid("linked receipt output")); }
    }
    FilePin::observe(&NativePath::from_path(path), limit, token).map(Some)
}

pub(super) fn check(
    packet: &Packet, selected: &Selection, prior: Option<&Value>, budget: &Value,
    inputs: &BTreeMap<String, FilePin>, order: &[String], rows: &mut [Value],
    token: &dyn CancellationSignal,
) -> Result<BTreeMap<String, FilePin>, Error> {
    let limits = &selected.studio.limits;
    validate(packet, &selected.work, prior, limits.max_output_bytes)?;
    let mut verified = BTreeMap::<String, FilePin>::new();
    let mut bytes = 0_u64;
    for id in order {
        cancelled(token)?;
        let i = availability::index(packet, id)?;
        let t = &packet.targets[i];
        let row = &mut rows[i];
        let record = packet.receipts.get(id);
        let source = if availability::roots(&selected.work).iter().any(|(k, _)| *k == t.source.as_str()) {
            inputs.get(&t.source).map(|pin| pin.sha256.as_str())
        } else {
            verified.get(&t.source).map(|pin| pin.sha256.as_str())
        };
        let decision = match record.map(|r| &r.outcome) {
            _ if row["included"] != true => "excluded",
            _ if row["available"] != true => "blocked",
            Some(Outcome::Interrupted) => "inspect_interruption",
            Some(Outcome::Failed) => "inspect_failure",
            _ if budget["state"] == "refused" || budget["state"] == "unknown" => "review_budget",
            _ if row["branch_sha256"].is_null() => "unverified_source",
            _ if row["availability_change"] == "newly_reachable"
                && row["explicitly_selected"] != true => "select_before_use",
            _ if row["branch_change"] != "unchanged" => "plan_fresh_output",
            None => "no_receipt",
            _ if row["cache_eligible"] != true => "not_cacheable",
            Some(Outcome::Completed { path, byte_count, sha256, input_sha256 }) => {
                if source.is_none() { "waiting_for_verified_parent" }
                else if source != Some(input_sha256.as_str()) { "input_mismatch" }
                else {
                    match observe(path, limits.max_output_bytes, token)? {
                        None => "missing_output",
                        Some(pin) if &pin.sha256 != sha256 || pin.byte_count != *byte_count => "output_mismatch",
                        Some(pin) => {
                            bytes = bytes.checked_add(pin.byte_count)
                                .filter(|n| *n <= limits.max_total_output_bytes)
                                .ok_or_else(|| invalid("verified files exceed the output budget"))?;
                            verified.insert(id.clone(), pin);
                            "verified_candidate"
                        }
                    }
                }
            }
        };
        row["recovery"] = json!(decision);
        row["reuse_authorized"] = json!(false);
    }
    Ok(verified)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_receipt_is_bound_to_a_reviewed_branch() {
        let raw = include_bytes!("../../../../examples/publishing/refresh.json");
        let mut p = parse(raw, &command::hash(raw)).unwrap();
        let work: Work = serde_json::from_slice(include_bytes!("../../../../examples/publishing/work.json")).unwrap();
        p.observe_inputs = true;
        let prior = json!({"preview_sha256":"1".repeat(64), "targets":[{
            "id":"archive","branch_sha256":"2".repeat(64),"included":true,"state":"available"
        }]});
        p.receipts.insert("archive".into(), Record {
            preview_sha256: "1".repeat(64), branch_sha256: "2".repeat(64),
            outcome: Outcome::Interrupted,
        });
        assert!(validate(&p, &work, None, 1024).is_err());
        assert!(validate(&p, &work, Some(&prior), 1024).is_ok());
        p.receipts.get_mut("archive").unwrap().branch_sha256 = "3".repeat(64);
        assert!(validate(&p, &work, Some(&prior), 1024).is_err());
    }
}
