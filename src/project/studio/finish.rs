//! A finishing member consumes one accepted clean master and its own assets.
use super::*;
use super::jobs::{Binding, Input, Job, branch_key};

impl Binding<'_> {
    pub(super) fn finishes(&self, source: &native::Plan) -> Result<Vec<Job>, Error> {
        let p = &self.selection.studio;
        let w = &self.selection.work;
        if w.variants.is_empty() { return Ok(Vec::new()); }
        let installation = p.installation.as_ref().ok_or_else(|| invalid("missing installation"))?;
        let row = select_row(&self.installed, &self.cohort, Tool::Aniflow, "finishing-variants-v9",
                             p.finishing_row.as_deref(), "finishing")?;
        if row.provider != source.provider || row.descriptor != source.descriptor
            || self.installed.cohort.sha256 != source.request.cohort_sha256
            || self.installed.cohort.path != source.request.cohort {
            return Err(error(Code::StalePlan, "source and finishing require the same installed artifact"));
        }
        let parent = native::source_master(source, self.token)?;
        let mut jobs = Vec::new();
        for id in &w.variants {
            cancelled(self.token)?;
            let settings = self.selection.finish(id)?;
            let manual = if settings.captions.is_some() {
                let path = w.manual_srt.as_ref().ok_or_else(|| invalid("missing manual SRT"))?;
                Some(FilePin::observe(&NativePath::from_path(path), 16_777_216, self.token)?)
            } else { None };
            // Only input locators are taken from this projection. The native owner
            // receives the final output locator after the media key is known.
            let config = settings.request(&row.provider.path, &w.workspace, &parent)?;
            let mut assets = Vec::new();
            for path in native::finishing_selected_paths(&config)? {
                if path != native::path(&parent.native_run)? && overlap(&path, &w.workspace) {
                    return Err(invalid("keep branding, fonts, tools and review evidence outside studio state"));
                }
            }
            for file in native::finishing_inputs(&config, &parent.master)?.iter().skip(1) {
                assets.push(FilePin::observe(file, p.limits.max_input_bytes, self.token)?);
            }
            if let Some(captions) = &settings.captions {
                let dir = captions["lyrics_delivery_directory"].as_str()
                    .ok_or_else(|| invalid("explicit lyric delivery required"))?;
                let receipt = NativePath::from_path(&Path::new(dir).join("lyrics-delivery.json"));
                assets.push(FilePin::observe(&receipt, 16_777_216, self.token)?);
            }
            let policy = finish_policy(settings, &parent, &source.plan_sha256,
                                       &assets, manual.as_ref(), &w.metadata.language);
            let key = branch_key(self.selection, &row, &self.installed.cohort, &parent.master, &policy)?;
            let key = recovery::branch(self.selection, &format!("variant:{id}"), key)?;
            let root = w.workspace.join(format!("finish-{id}-{key}"));
            let project = journey::Project {
                schema_version: "flow.publishing-journey/v1".into(), metadata: w.metadata.clone(),
                installation: installation.clone(), source: source.clone(), manual_srt: manual,
                finishing: settings.clone(), finishing_row: Some(row.row_id.clone()),
                workspace: NativePath::from_path(&root), tool_directories: p.tool_directories.clone(),
                limits: p.limits.clone(),
            };
            project.validate()?;
            journey::lyric_binding(&project)?;
            jobs.push(Job { id: format!("variant:{id}"), key, root, input: Input::Finish(Box::new(project)) });
        }
        Ok(jobs)
    }
}

pub(super) fn finish_policy(settings: &journey::Finishing, parent: &native::SourceMaster,
                            plan: &str, assets: &[FilePin], manual: Option<&FilePin>, language: &str) -> Value {
    json!({"settings":settings, "parent":parent, "source_plan_sha256":plan,
           "assets":assets, "manual_srt":manual, "caption_language":manual.map(|_| language)})
}

pub(super) fn reopen(project: &journey::Project, root: &Path, token: &dyn CancellationSignal)
    -> Result<(PathBuf, native::Plan), Error>
{
    let record = FilePin::observe(&NativePath::from_path(&root.join("record.json")), 16_777_216, token)?;
    let retained = journey::status(root, &record.sha256, token)?;
    let saved = journey::Project::from_json_slice(
        &command::read_document(&root.join("project.json"), 16_777_216)?)?;
    // Keep the historical record intact. Only handoff-only labels can differ.
    let mut expected = project.clone();
    expected.metadata.title.clone_from(&saved.metadata.title);
    if expected.manual_srt.is_none() {
        expected.metadata.language.clone_from(&saved.metadata.language);
    }
    if retained.project_sha256 != hash(&saved)? || bytes(&saved)? != bytes(&expected)? {
        return Err(error(Code::StalePlan, "finishing project no longer matches this selection"));
    }
    let file = native::path(&retained.finishing_plan.path)?;
    let raw = command::read_document(&file, 16_777_216)?;
    if command::hash(&raw) != retained.finishing_plan.sha256 {
        return Err(error(Code::StalePlan, "finishing plan changed during observation"));
    }
    let plan = native::Plan::from_json_slice(&raw)?;
    plan.require_current(token)?;
    record.current(16_777_216, token)?;
    Ok((file, plan))
}
