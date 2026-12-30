//! Every member comes from a retained domain receipt, never a directory scan.
use super::*;

#[derive(Serialize)]
pub(super) struct Member {
    pub(super) stage: String,
    pub(super) plan_sha256: Option<String>,
    pub(super) acceptance_sha256: Option<String>,
    pub(super) artifact: native::ArtifactDescription,
}

pub(super) struct Inventory {
    pub(super) report: Value,
    pub(super) members: Vec<Member>,
}

fn mismatch() -> Error {
    error(Code::RecoveryRequired, "studio inventory differs from selected roles or accepted files")
}

pub(super) fn check_stage(
    selected: &Selection,
    stage: &str,
    pins: &[FilePin],
    rows: &[native::ArtifactDescription],
) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    let mut paths = BTreeSet::new();
    if rows.is_empty() || pins.len() != rows.len() {
        return Err(mismatch());
    }
    for row in rows {
        if row.artifact_id.trim().is_empty() || row.artifact_id.len() > 256
            || row.artifact_id.chars().any(char::is_control)
            || !seen.insert(&row.artifact_id) || !paths.insert(native::path(&row.file.path)?)
            || !pins.contains(&row.file) {
            return Err(mismatch());
        }
    }
    match stage {
        "clean_master" => {
            if rows.iter().filter(|r| r.purpose == "clean_archival_master").count() != 1
                || rows.iter().any(|r| !matches!(r.purpose.as_str(), "clean_archival_master" | "destination_copy")) {
                return Err(mismatch());
            }
        }
        "lyrics_bundle" | "audio_bundle" => {
            if rows.iter().any(|r| r.purpose != "domain_publication") {
                return Err(mismatch());
            }
        }
        _ => {
            let id = stage.strip_prefix("variant:").ok_or_else(mismatch)?;
            let settings = selected.finish(id)?;
            let role = settings.variants[0]["role"].as_str().ok_or_else(mismatch)?;
            let [row] = rows else { return Err(mismatch()); };
            if !selected.work.variants.iter().any(|v| v == id) || row.artifact_id != id
                || row.purpose != format!("finishing_{role}") {
                return Err(mismatch());
            }
            if role.ends_with("_share") {
                let cap = settings.share_selection.as_ref()
                    .and_then(|s| s["exclusive_maximum_bytes"].as_u64()).ok_or_else(mismatch)?;
                if row.file.byte_count >= cap { return Err(mismatch()); }
            }
        }
    }
    Ok(())
}

pub(super) fn inventory(selected: &Selection, token: &dyn CancellationSignal) -> Result<Inventory, Error> {
    let snapshot = plan::snapshot(selected, token)?;
    let mut members = Vec::new();
    let mut total = 0u64;
    let mut paths = BTreeSet::new();
    for (stage, receipt) in snapshot.accepted {
        cancelled(token)?;
        let plan_sha256 = receipt.plan_sha256.clone();
        let acceptance_sha256 = receipt.acceptance_sha256.clone();
        let pins = receipt.artifacts.clone();
        let mut rows = native::inventory_from_observed(receipt, token)?;
        check_stage(selected, &stage, &pins, &rows)?;
        rows.sort_by(|a,b| a.artifact_id.cmp(&b.artifact_id));
        for artifact in rows {
            if !paths.insert(native::path(&artifact.file.path)?) {
                return Err(mismatch());
            }
            total = total.checked_add(artifact.file.byte_count).ok_or_else(mismatch)?;
            members.push(Member {
                stage: stage.clone(), plan_sha256: Some(plan_sha256.clone()),
                acceptance_sha256: Some(acceptance_sha256.clone()), artifact,
            });
        }
    }
    for member in snapshot.exports.into_iter().chain(handoff::artwork(selected, token)?) {
        if !paths.insert(native::path(&member.artifact.file.path)?) { return Err(mismatch()); }
        total = total.checked_add(member.artifact.file.byte_count).ok_or_else(mismatch)?;
        members.push(member);
    }
    let limits = &selected.studio.limits;
    let within_limits = members.len() <= limits.max_artifacts.min(512) && total <= limits.max_total_output_bytes
        && members.iter().all(|m| m.artifact.file.byte_count <= limits.max_output_bytes);
    let mut report = json!({
        "schema_version":"flow.studio-catalog/v1", "plan_sha256":snapshot.report["plan_sha256"],
        "complete":snapshot.report["all_accepted"], "within_package_limits":within_limits,
        "stages":snapshot.report["stages"], "members":members, "total_bytes":total, "handoff":handoff::details(selected),
        "provider_invoked":false, "approval_created":false, "current_qc_performed":false,
        "publication_authorized":false, "release_qualified":false
    });
    let digest = hash(&report)?;
    report["catalog_sha256"] = json!(digest);
    cancelled(token)?;
    Ok(Inventory { report, members })
}

pub(crate) fn catalog(preset: &Path, work: &Path, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let selected = plan::documents(preset, work)?;
    let inventory = inventory(&selected, token)?;
    plan::current(&selected, preset, work)?;
    Ok(inventory.report)
}
