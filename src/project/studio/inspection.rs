//! Optional directory-wide inspection through the pinned released read-only adapter.
use super::*;
use crate::optiflow::{OptiflowReadOnlyAdapter, ProviderIdentity, SourceIdentity};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Scope {
    pub(super) directory: PathBuf,
    generation: u32,
}

pub(super) struct Binding {
    request: command::Request,
    provider: ProviderIdentity,
    source: SourceIdentity,
}

fn inputs(selected: &Selection) -> impl Iterator<Item = &PathBuf> {
    let w = &selected.work;
    w.video.iter().chain(&w.audio).chain(&w.manual_srt)
}

fn provider(selected: &Selection) -> Result<&Path, Error> {
    selected.studio.optiflow_executable.as_deref()
        .ok_or_else(|| invalid("select the pinned Optiflow executable for inspection"))
}

pub(super) fn validate(selected: &Selection) -> Result<(), Error> {
    let Some(scope) = &selected.work.inspection else { return Ok(()); };
    let root = &scope.directory;
    let executable = provider(selected)?;
    native::path(&NativePath::from_path(root))?;
    native::path(&NativePath::from_path(executable))?;
    if scope.generation == 0 || root.parent().is_none()
        || overlap(root, &selected.work.workspace) || overlap(root, executable)
        || overlap(executable, &selected.work.workspace)
        || !inputs(selected).any(|p| p.starts_with(root) && p != root) {
        return Err(invalid("explicit separate inspection directory containing a selected input and positive generation required"));
    }
    if let Some(installation) = &selected.studio.installation {
        if overlap(root, &native::path(&installation.root)?) {
            return Err(invalid("inspection overlaps the selected installation"));
        }
    }
    Ok(())
}

pub(super) fn job(selected: &Selection, scope: &Scope, token: &dyn CancellationSignal)
    -> Result<jobs::Job, Error>
{
    let executable = provider(selected)?;
    let provider = OptiflowReadOnlyAdapter::observe_release(executable, token).map_err(|_| {
        error(Code::Unavailable, "exact Optiflow v0.1.1 executable for this host required")
    })?;
    let source = SourceIdentity::observe(&scope.directory)
        .map_err(|_| invalid("cannot observe inspection directory"))?;
    if native::path(&source.root)? != scope.directory {
        return Err(invalid("canonical inspection directory required"));
    }
    let mut pins = vec![];
    for input in inputs(selected).filter(|p| p.starts_with(&scope.directory)) {
        pins.push(FilePin::observe(&NativePath::from_path(input), selected.studio.limits.max_input_bytes, token)?);
    }
    let key = hash(&json!({"schema_version":"flow.studio-inspection/v1",
        "work_id":selected.work.metadata.work_id, "scope":scope, "source":source,
        "executable":executable, "provider":provider, "selected_inputs":pins}))?;
    let key = recovery::branch(selected, "inspection", key)?;
    let root = selected.work.workspace.join(format!("inspection-{key}"));
    let request = command::Request {
        schema_version:"flow.command-request/v1".into(), route:command::Route::OptiflowReadOnly,
        provider_executable:NativePath::from_path(executable), source_root:source.root.clone(),
        run_directory:NativePath::from_path(&root.join("run")),
    };
    Ok(jobs::Job {
        id:"inspection".into(), key, root,
        input:jobs::Input::Inspection(Box::new(Binding { request, provider, source })),
    })
}

impl Binding {
    fn check(&self, plan: &command::Plan) -> Result<(), Error> {
        plan.validate()?;
        if plan.request != self.request || plan.source_scope != self.source
            || plan.provider != self.provider || !plan.effects.source_read_only
            || plan.effects.network_granted || plan.effects.source_mutation_granted {
            return Err(error(Code::StalePlan, "inspection scope or released provider changed"));
        }
        Ok(())
    }

    pub(super) fn prepare(&self, root: &Path, token: &dyn CancellationSignal) -> Result<(), Error> {
        let plan = command::plan(&self.request, token)?;
        self.check(&plan)?;
        write(&root.join("inspection-plan.json"), &bytes(&plan)?)
    }

    pub(super) fn observe(&self, root: &Path, item: &mut Value, token: &dyn CancellationSignal)
        -> Result<(), Error>
    {
        let file = root.join("inspection-plan.json");
        let raw = command::read_document(&file, 32_768)?;
        let plan = command::Plan::from_json_slice(&raw)?;
        self.check(&plan)?;
        if raw != bytes(&plan)? { return Err(invalid("inspection plan bytes changed")); }
        item["plan"] = json!(file);
        item["command_plan_sha256"] = json!(plan.plan_sha256);
        item["source_mutation_granted"] = json!(false);
        item["directory_contents_reobserved"] = json!(false);
        let run = root.join("run");
        match fs::symlink_metadata(&run) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                item["state"] = json!("awaiting_approval_or_run");
                return Ok(());
            }
            Ok(m) if m.is_dir() => {}
            _ => return Err(invalid("inspection run must be a private directory")),
        }
        let status = command::status(&run, token)?;
        if status.plan_sha256 != plan.plan_sha256 || status.source_mutation_authority {
            return Err(error(Code::StalePlan, "inspection record no longer matches this plan"));
        }
        item["next_action"] = json!(status.next_action);
        if status.state == command::State::Complete && status.operation_record_complete {
            let receipt = status.receipt.ok_or_else(|| invalid("missing inspection evidence"))?;
            if receipt.source != self.source || receipt.provider != self.provider {
                return Err(error(Code::StalePlan, "inspection receipt belongs to a different source"));
            }
            item["state"] = json!("accepted");
            item["acceptance_sha256"] = json!(hash(&receipt)?);
            item["duplicate_logical_bytes"] = json!(receipt.duplicate_logical_bytes);
        } else {
            item["state"] = json!("recovery_required");
        }
        Ok(())
    }
}
