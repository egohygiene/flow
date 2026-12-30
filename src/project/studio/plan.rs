//! Live local planning. Absence permits preparation, never reuse or execution.
use super::*;
use super::jobs::{Binding, Input, Job};

fn stale() -> Error {
    error(Code::StalePlan, "studio inputs or retained plan changed, inspect the current selection")
}

fn directory_exists(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() && path.canonicalize().ok().as_deref() == Some(path) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err(invalid("expected a canonical studio directory without links")),
    }
}

impl Job {
    fn materialize(&self, token: &dyn CancellationSignal) -> Result<(), Error> {
        cancelled(token)?;
        match &self.input {
            Input::Inspection(binding) => {
                create(&self.root)?;
                binding.prepare(&self.root, token)?;
            }
            Input::Finish(project) => {
                journey::prepare(project, token)?;
            }
            Input::Initial { request, configuration, source, provider, descriptor } => {
                create(&self.root)?;
                write(&self.root.join("configuration.json"), configuration)?;
                let plan = native::prepare(request, token)?;
                if plan.sources.as_slice() != std::slice::from_ref(source)
                    || &plan.provider != provider || &plan.descriptor != descriptor
                    || plan.configuration.sha256 != command::hash(configuration) {
                    return Err(stale());
                }
                write(&self.root.join("native-plan.json"), &bytes(&plan)?)?;
            }
        }
        Ok(())
    }

    fn load(&self, token: &dyn CancellationSignal) -> Result<(PathBuf, native::Plan), Error> {
        match &self.input {
            Input::Inspection(_) => Err(invalid("inspection uses a released command plan")),
            Input::Finish(project) => finish::reopen(project, &self.root, token),
            Input::Initial { request, configuration, source, provider, descriptor } => {
                let file = self.root.join("native-plan.json");
                let raw = command::read_document(&file, 16_777_216)?;
                let plan = native::Plan::from_json_slice(&raw)?;
                if bytes(&plan)? != raw || &plan.request != request.as_ref()
                    || plan.sources.as_slice() != std::slice::from_ref(source)
                    || &plan.provider != provider || &plan.descriptor != descriptor
                    || plan.configuration.sha256 != command::hash(configuration) {
                    return Err(stale());
                }
                plan.require_current(token)?;
                Ok((file, plan))
            }
        }
    }

    fn observe(&self, token: &dyn CancellationSignal) -> Result<Observed, Error> {
        cancelled(token)?;
        let mut item = json!({"id":self.id, "branch_sha256":self.key, "directory":self.root,
            "state":"needs_preparation","provider_invoked":false});
        if !directory_exists(&self.root)? {
            return Ok(Observed { item, accepted: None });
        }
        if recovery::interrupted(self)? {
            item["state"] = json!("preparation_interrupted");
            return Ok(Observed { item, accepted: None });
        }
        if let Input::Inspection(binding) = &self.input {
            binding.observe(&self.root, &mut item, token)?;
            return Ok(Observed { item, accepted: None });
        }
        let (file, plan) = self.load(token)?;
        item["plan"] = json!(file);
        item["native_plan_sha256"] = json!(plan.plan_sha256);
        let run = self.root.join("run");
        if !directory_exists(&run)? {
            item["state"] = json!("awaiting_approval_or_run");
            return Ok(Observed { item, accepted: None });
        }
        let observed = native::observe_receipt(&run, &plan.plan_sha256, token)?;
        let Some(receipt) = observed.receipt else {
            item["state"] = json!("recovery_required");
            item["next_action"] = json!(observed.next_action);
            return Ok(Observed { item, accepted: None });
        };
        if receipt.plan_sha256 != plan.plan_sha256 || receipt.state != native::State::Complete
            || receipt.publication_authority || receipt.creative_approval_inferred {
            return Err(stale());
        }
        item["state"] = json!("accepted");
        item["acceptance_sha256"] = json!(receipt.acceptance_sha256);
        item["artifact_count"] = json!(receipt.artifacts.len());
        Ok(Observed { item, accepted: Some((plan, receipt)) })
    }
}

struct Observed {
    item: Value,
    accepted: Option<(native::Plan, native::Receipt)>,
}

pub(super) struct Snapshot {
    pub(super) report: Value,
    pub(super) accepted: Vec<(String, native::Receipt)>,
    pub(super) exports: Vec<catalog::Member>,
    pending: Vec<Job>,
}

pub(super) fn accepted_source(selected: &Selection, token: &dyn CancellationSignal)
    -> Result<(native::Plan, native::Receipt), Error>
{
    let binding = Binding::new(selected, token)?;
    let job = binding.inputs()?.into_iter().find(|j| j.id == "clean_master")
        .ok_or_else(|| invalid("select a source video"))?;
    job.observe(token)?.accepted
        .ok_or_else(|| invalid("accept the clean master before HEVC export"))
}

pub(super) fn snapshot(selected: &Selection, token: &dyn CancellationSignal) -> Result<Snapshot, Error> {
    let workspace = &selected.work.workspace;
    if !directory_exists(workspace)? && !directory_exists(workspace.parent().ok_or_else(|| invalid("workspace parent required"))?)? {
        return Err(invalid("studio workspace needs an existing canonical parent"));
    }
    let binding = Binding::new(selected, token)?;
    let mut stages = Vec::new();
    let mut pending = Vec::new();
    let mut master = None;
    let mut accepted = Vec::new();
    for job in binding.inputs()? {
        let observed = job.observe(token)?;
        if let Some((plan, receipt)) = observed.accepted {
            accepted.push((job.id.clone(), receipt));
            if job.id == "clean_master" { master = Some(plan); }
        }
        if observed.item["state"] == "needs_preparation" { pending.push(job); }
        stages.push(observed.item);
    }
    if let Some(source) = &master {
        for job in binding.finishes(source)? {
            let mut observed = job.observe(token)?;
            if let Some((_, receipt)) = observed.accepted {
                accepted.push((job.id.clone(), receipt));
            }
            observed.item["depends_on"] = json!(["clean_master"]);
            observed.item["source_plan_sha256"] = json!(source.plan_sha256);
            if observed.item["state"] == "needs_preparation" { pending.push(job); }
            stages.push(observed.item);
        }
    } else {
        for id in &selected.work.variants {
            stages.push(json!({"id":format!("variant:{id}"), "state":"awaiting_clean_master",
                               "depends_on":["clean_master"]}));
        }
    }
    let mut exports = Vec::new();
    let receipt = accepted.iter().find(|(id, _)| id == "clean_master").map(|(_, r)| r);
    for target in hevc::targets(selected, master.as_ref(), receipt, token)? {
        stages.push(target.stage);
        if let Some(member) = target.member { exports.push(member); }
    }
    let mut report = json!({
        "schema_version":"flow.studio-plan/v1", "selection":selected.summary()?,
        "stages":stages, "preparable":pending.iter().map(|j| &j.id).collect::<Vec<_>>(),
        "all_accepted":stages.iter().all(|v| v["state"] == "accepted"),
        "provider_invoked":false,"approval_created":false,"publication_authorized":false,
        "release_qualified":false
    });
    let pin = hash(&report)?;
    report["plan_sha256"] = json!(pin);
    Ok(Snapshot { report, pending, accepted, exports })
}

pub(super) fn documents(preset: &Path, work: &Path) -> Result<Selection, Error> {
    let selected = Selection::read(&command::read_document(preset, 262_144)?,
                                   &command::read_document(work, 131_072)?)?;
    if [preset, work].iter().any(|p| overlap(&selected.work.workspace, p)) {
        return Err(invalid("keep studio documents outside generated state"));
    }
    if let Some(scope) = &selected.work.inspection {
        if overlap(&scope.directory, preset) || overlap(&scope.directory, work) {
            return Err(invalid("keep private studio documents outside the inspection directory"));
        }
    }
    Ok(selected)
}

pub(super) fn current(selected: &Selection, preset: &Path, work: &Path) -> Result<(), Error> {
    if command::hash(&command::read_document(preset, 262_144)?) != selected.preset_file_sha256
        || command::hash(&command::read_document(work, 131_072)?) != selected.selection_file_sha256 {
        return Err(stale());
    }
    Ok(())
}

/// A preview pin permits new plan files only. Execution uses the existing approval owner.
pub(crate) fn inspect(preset: &Path, work: &Path, expected: Option<&str>,
                      token: &dyn CancellationSignal) -> Result<Value, Error> {
    let selected = documents(preset, work)?;
    let before = snapshot(&selected, token)?;
    current(&selected, preset, work)?;
    let Some(pin) = expected else { return Ok(before.report); };
    if before.report["plan_sha256"] != pin { return Err(stale()); }
    if before.pending.is_empty() { return Ok(before.report); }
    cancelled(token)?;
    if !directory_exists(&selected.work.workspace)? { create(&selected.work.workspace)?; }
    for job in &before.pending {
        current(&selected, preset, work)?;
        job.materialize(token).map_err(|mut e| {
            e.recovery_directory = Some(NativePath::from_path(&job.root));
            e
        })?;
    }
    let after = snapshot(&selected, token)?;
    current(&selected, preset, work)?;
    for job in &before.pending {
        if !after.report["stages"].as_array().is_some_and(|rows| rows.iter().any(|row|
            row["id"] == job.id && row["branch_sha256"] == job.key
                && row["state"] == "awaiting_approval_or_run")) {
            return Err(stale());
        }
    }
    Ok(after.report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuse_partial_workspaces_and_staged_file_collisions() {
        let temp = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("flow-studio-plan-{}", std::process::id()));
        create(&temp).unwrap();
        assert!(directory_exists(&temp).unwrap());
        let partial = temp.join("interrupted");
        assert!(!directory_exists(&partial).unwrap());
        write(&partial, b"unowned file").unwrap();
        assert!(directory_exists(&partial).is_err());
        assert!(create(&partial).is_err());
        assert!(write(&partial, b"replacement").is_err());
        assert_eq!(fs::read(&partial).unwrap(), b"unowned file");
        #[cfg(unix)]
        {
            let link = temp.join("redirect");
            std::os::unix::fs::symlink(&temp, &link).unwrap();
            assert!(directory_exists(&link).is_err());
            assert!(create(&link.join("unexpected")).is_err());
            assert!(!temp.join("unexpected").exists());
        }
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn exact_document_bytes_must_survive_inspection() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/publishing");
        let preset = dir.join("studio.json");
        let work = dir.join("work.json");
        let mut chosen = documents(&preset, &work).unwrap();
        current(&chosen, &preset, &work).unwrap();
        chosen.selection_file_sha256 = "0".repeat(64);
        assert_eq!(current(&chosen, &preset, &work).unwrap_err().code, Code::StalePlan);
    }
}
