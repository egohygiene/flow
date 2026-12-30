//! Compare two reviewed observations, never import execution authority.
use super::*;

pub(super) const MAX_PREVIOUS: u64 = 16_777_216;

fn stale() -> Error {
    error(Code::StalePlan, "expected the pinned, successful Studio refresh for this work")
}

pub(super) fn read(path: &Path, pin: &str, selected: &Selection) -> Result<Value, Error> {
    if overlap(path, &selected.work.workspace)
        || selected.work.inspection.as_ref().is_some_and(|s| overlap(path, &s.directory)) {
        return Err(invalid("keep prior previews outside work and inspected directories"));
    }
    let raw = command::read_document(path, MAX_PREVIOUS)?;
    if command::hash(&raw) != pin { return Err(stale()); }
    let mut envelope: Value = command::strict_json::decode(&raw, MAX_PREVIOUS as usize)?;
    if envelope["schema_version"] != "flow.command-result/v1"
        || envelope["command"] != "studio" || envelope["exit_code"] != 0
        || envelope["outcome"] != "complete" || envelope["diagnostics"] != json!([]) {
        return Err(stale());
    }
    let mut p = envelope["result"].take();
    let saved = p.as_object_mut().and_then(|o| o.remove("preview_sha256")).ok_or_else(stale)?;
    if saved.as_str() != Some(hash(&p)?.as_str())
        || p["schema_version"] != "flow.studio-refresh/v1"
        || p["work_id"].as_str() != Some(selected.work.metadata.work_id.as_str())
        || ["execution_authorized", "provider_invoked", "approval_created",
            "publication_authorized", "release_qualified"].iter().any(|k| p[*k] != false) {
        return Err(stale());
    }
    let rows = p["targets"].as_array().ok_or_else(stale)?;
    let mut seen = BTreeSet::new();
    if !(1..=MAX_TARGETS).contains(&rows.len()) { return Err(stale()); }
    for row in rows {
        let id = row["id"].as_str().ok_or_else(stale)?;
        if !identifier(id) || !seen.insert(id) || !row["available"].is_boolean()
            || !row["included"].is_boolean() || row["execution_authorized"] != false {
            return Err(stale());
        }
    }
    p["preview_sha256"] = saved;
    Ok(p)
}

pub(super) fn find<'a>(prior: Option<&'a Value>, id: &str) -> Option<&'a Value> {
    prior?["targets"].as_array()?.iter().find(|row| row["id"] == id)
}

pub(super) fn compare(prior: Option<&Value>, rows: &mut [Value]) -> Result<Value, Error> {
    let mut current = BTreeSet::new();
    let mut gained = BTreeSet::new();
    let mut lost = BTreeSet::new();
    let mut removed = BTreeSet::new();
    for row in rows {
        let id = row["id"].as_str().ok_or_else(stale)?.to_owned();
        current.insert(id.clone());
        let old = find(prior, &id);
        let change = match (old.map(|r| r["available"] == true), row["available"] == true) {
            (None, _) if prior.is_none() => "initial",
            (Some(false) | None, true) => {
                gained.insert(id);
                "newly_reachable"
            }
            (Some(true), false) => {
                lost.insert(id);
                "newly_blocked"
            }
            (None, false) => "new_unavailable",
            _ => "unchanged",
        };
        row["availability_change"] = json!(change);
        row["selection_changed"] = json!(old.is_some_and(|o| o["included"] != row["included"]));
    }
    if let Some(p) = prior {
        for old in p["targets"].as_array().ok_or_else(stale)? {
            let id = old["id"].as_str().ok_or_else(stale)?;
            if !current.contains(id) { removed.insert(id); }
        }
    }
    Ok(json!({
        "previous_preview_sha256":prior.map(|p| &p["preview_sha256"]),
        "previous_lock_id":prior.map(|p| &p["lock_id"]),
        "previous_profile":prior.map(|p| &p["profile"]),
        "newly_reachable":gained, "newly_blocked":lost, "removed":removed,
        "approval_transferred":false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_gain_does_not_expand_the_default_selection() {
        let prior = json!({"targets":[
            {"id":"archive","included":true,"available":true},
            {"id":"compact","included":false,"available":false},
            {"id":"obsolete","included":false,"available":false}
        ]});
        let mut rows = prior["targets"].as_array().unwrap()[..2].to_vec();
        rows[1]["available"] = json!(true);
        let result = compare(Some(&prior), &mut rows).unwrap();
        assert_eq!(result["newly_reachable"], json!(["compact"]));
        assert_eq!(result["removed"], json!(["obsolete"]));
        assert_eq!(rows[1]["included"], false);
        assert_eq!(rows[0]["availability_change"], "unchanged");
        assert_eq!(result["approval_transferred"], false);
    }
}
