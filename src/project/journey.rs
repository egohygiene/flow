//! A fixed source -> finishing materializer. Existing owners execute each phase.
//! No new graph runner, media implementation or implicit approval is introduced.
use super::*;
pub mod preset;
const SCHEMA: &str = "flow.publishing-journey/v1";
const RECORD: &str = "flow.publishing-journey-record/v1";
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finishing {
    pub coordinator_schema: String,
    pub project_schema: String,
    pub delivery: Value,
    pub variants: Vec<Value>,
    pub creator_text: Option<Value>,
    pub creator_image: Option<Value>,
    pub clean_delivery: Option<Value>,
    pub captions: Option<Value>,
    pub caption_review: Option<Value>,
    pub share: Option<Value>,
    pub share_selection: Option<Value>,
    pub watermark_owner_configuration_sha256: Option<String>,
}
impl Finishing {
    pub(super) fn validate_selection(&self, supplied_srt: bool) -> Result<(), Error> {
        if !(1..=9).any(|v| self.coordinator_schema == format!("aniflow.finishing-coordinator-request/v{v}"))
            || !(1..=8).any(|v| self.project_schema == format!("aniflow.finishing-variants-request/v{v}"))
            || self.variants.is_empty() || self.variants.len() > 16 || !self.delivery.is_object()
        { return Err(error(Code::InvalidInput, "finite explicit finishing settings required")); }
        let captioned = self.variants.iter().any(|v| v["role"].as_str().is_some_and(|r| r.contains("captioned")));
        let sharing = self.variants.iter().any(|v| v["role"].as_str().is_some_and(|r| r.ends_with("_share")));
        if captioned != self.captions.is_some() || captioned != self.caption_review.is_some()
            || captioned != supplied_srt
            || sharing != self.share.is_some() || sharing != self.share_selection.is_some()
            || sharing && self.share_selection.as_ref().and_then(|v| v["exclusive_maximum_bytes"].as_u64())
                .is_none_or(|cap| cap == 0 || cap > 105_000_000)
        { return Err(error(Code::InvalidInput, "captions need explicit manual SRT and native review; share needs explicit exclusive cap at most 105000000")); }
        Ok(())
    }
    fn validate(&self, manual_srt: Option<&FilePin>) -> Result<(), Error> {
        self.validate_selection(manual_srt.is_some())?;
        if let Some(srt) = manual_srt {
            if !release_cohort::is_digest(&srt.sha256) || srt.byte_count == 0 || srt.byte_count > 16_777_216
                || native::path(&srt.path)?.extension().and_then(|v| v.to_str()).is_none_or(|v| !v.eq_ignore_ascii_case("srt"))
            { return Err(error(Code::InvalidInput, "exact nonempty manual SRT pin required")); }
        }
        Ok(())
    }
    pub(super) fn request(&self, provider: &NativePath, root: &Path, parent: &native::SourceMaster) -> Result<Value, Error> {
        let mut value = json!({"schema":self.coordinator_schema,"provider_executable":utf8(&native::path(provider)?)?,
            "creator_text":self.creator_text,"share":self.share,
            "project":{"schema":self.project_schema,"video_run_directory":utf8(&native::path(&parent.native_run)?)?,
                "original_source_id":parent.original_source_id,"master_artifact_id":parent.master_artifact_id,
                "output_directory":utf8(&root.join("native/deliveries"))?,"delivery":self.delivery,
                "variants":self.variants,"captions":self.captions,"share":self.share_selection,
                "watermark_owner_configuration_sha256":self.watermark_owner_configuration_sha256}});
        for (name, selected) in [("creator_image",&self.creator_image),("clean_delivery",&self.clean_delivery),
            ("caption_review",&self.caption_review)] {
            if let Some(selected) = selected { value[name] = selected.clone(); }
        }
        if bytes(&value)?.len() > 262_144 { return Err(error(Code::InvalidInput, "native finishing request exceeds 256 KiB")); }
        Ok(value)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub schema_version: String,
    pub metadata: pilot::Metadata,
    pub installation: Installation,
    /// Existing import or source/upscale native plan, including its own preparation.
    pub source: native::Plan,
    pub manual_srt: Option<FilePin>,
    pub finishing: Finishing,
    pub finishing_row: Option<String>,
    pub workspace: NativePath,
    pub tool_directories: Vec<NativePath>,
    pub limits: native::Limits,
}
impl Project {
    pub fn from_json_slice(raw: &[u8]) -> Result<Self, Error> {
        let value: Self = command::strict_json::decode(raw, 16_777_216)?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<(), Error> {
        self.source.validate()?;
        self.limits.validate()?;
        self.finishing.validate(self.manual_srt.as_ref())?;
        if self.schema_version != SCHEMA || self.source.row.tool != Tool::Aniflow
            || !["source-video-import-v1","music-video-source-v1"].contains(&self.source.row.profile.as_str())
            || self.source.sources.len() != 1 || self.tool_directories.len() > 32
            || !release_cohort::is_digest(&self.installation.receipt_sha256)
            || [&self.metadata.work_id,&self.metadata.title,&self.metadata.language].iter()
                .any(|s| s.is_empty() || s.len() > 512 || s.chars().any(char::is_control))
        { return Err(error(Code::InvalidInput, "exact source/identity/installation selection required")); }
        let workspace = native::path(&self.workspace)?;
        let mut protected = vec![native::path(&self.installation.root)?,native::path(&self.source.request.run_directory)?];
        if let Some(pin) = &self.source.request.preparation {
            if let Some(parent) = native::path(&pin.path)?.parent() { protected.push(parent.to_path_buf()); }
        }
        protected.extend(self.source.request.tool_directories.iter().map(native::path).collect::<Result<Vec<_>,_>>()?);
        protected.extend(self.source.sources.iter().map(|s| native::path(&s.path)).collect::<Result<Vec<_>,_>>()?);
        protected.extend([&self.source.provider.path,&self.source.descriptor.path,&self.source.configuration.path]
            .into_iter().chain(self.tool_directories.iter()).map(native::path).collect::<Result<Vec<_>,_>>()?);
        if let Some(srt) = &self.manual_srt { protected.push(native::path(&srt.path)?); }
        // Build a provisional locator-only request to protect every selected
        // tool, PNG, font and existing review directory before writing anything.
        let parent = native::SourceMaster {native_run:self.source.request.run_directory.clone(),
            master:self.source.sources[0].clone(),master_artifact_id:"unresolved".into(),
            original_source_id:"unresolved".into(),completion_id:"unresolved".into()};
        let request = self.finishing.request(&self.source.provider.path,&workspace.join("run"),&parent)?;
        protected.extend(native::finishing_selected_paths(&request)?);
        if protected.iter().any(|p| overlap(&workspace,p)) {
            return Err(error(Code::InvalidInput, "publishing workspace overlaps source, preparation, installation, tools or review evidence"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Preview {
    pub schema_version: String,
    pub project_sha256: String,
    pub source_plan_sha256: String,
    pub source_state: String,
    pub finishing_row: SelectedRow,
    pub manual_srt: Option<FilePin>,
    pub parent: Option<native::SourceMaster>,
    pub provider_invoked: bool,
    pub creative_approval: String,
    pub publication_authority: String,
    pub release_qualified: bool,
    pub next_action: String,
}
fn selected(project: &Project, token: &dyn CancellationSignal) -> Result<SelectedRow, Error> {
    project.validate()?;
    project.source.require_current(token)?;
    if let Some(srt) = &project.manual_srt { srt.current(16_777_216,token)?; }
    let installed = distribution::selected_installation(&native::path(&project.installation.root)?,
        &project.installation.receipt_sha256,token)?;
    let cohort = Cohort::from_json_slice(&command::read_document(&native::path(&installed.cohort.path)?,1_048_576)?)
        .map_err(|_| error(Code::InvalidInput, "installed publishing cohort invalid"))?;
    let row = select_row(&installed,&cohort,Tool::Aniflow,"finishing-variants-v9",
        project.finishing_row.as_deref(),"finishing")?;
    if Some(installed.target.as_str()) != native::host_target()
        || installed.cohort.path != project.source.request.cohort
        || installed.cohort.sha256 != project.source.request.cohort_sha256
        || row.provider != project.source.provider || row.descriptor != project.source.descriptor
    { return Err(error(Code::StalePlan, "source and finishing must select the same exact installed artifact/cohort")); }
    Ok(row)
}
pub fn preview(project: &Project, token: &dyn CancellationSignal) -> Result<Preview, Error> {
    let row = selected(project,token)?;
    let source = native::path(&project.source.request.run_directory)?;
    let parent = match fs::symlink_metadata(&source) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Ok(_) => {
            let observed = native::observe_receipt(&source,&project.source.plan_sha256,token)?;
            if observed.receipt.is_some() { Some(native::source_master(&project.source,token)?) } else { None }
        },
        Err(_) => return Err(error(Code::Io, "cannot inspect source phase"))
    };
    Ok(Preview {schema_version:"flow.publishing-journey-preview/v1".into(),
        project_sha256:hash(project)?,source_plan_sha256:project.source.plan_sha256.clone(),
        source_state:if parent.is_some() {"retained_source_master_accepted"} else {"awaiting_source_execution_or_recovery"}.into(),
        finishing_row:row,manual_srt:project.manual_srt.clone(),parent,provider_invoked:false,
        creative_approval:"not_inferred".into(),publication_authority:"none".into(),release_qualified:false,
        next_action:"export/review source plan and use existing run/resume; once accepted prepare finishing then approve its exact new plan separately".into()})
}
/// Extract only the already frozen source plan. Does not execute or approve it.
pub fn save_source_plan(project: &Project, output: &Path, token: &dyn CancellationSignal) -> Result<FilePin, Error> {
    project.validate()?;
    project.source.require_current(token)?;
    if overlap(&command::absolute(output)?,&native::path(&project.workspace)?) {
        return Err(error(Code::InvalidInput, "source plan output overlaps reserved publishing workspace"));
    }
    let output_absolute=command::absolute(output)?;
    let provisional=native::SourceMaster {native_run:project.source.request.run_directory.clone(),
        master:project.source.sources[0].clone(),master_artifact_id:"unresolved".into(),
        original_source_id:"unresolved".into(),completion_id:"unresolved".into()};
    let config=project.finishing.request(&project.source.provider.path,
        &native::path(&project.workspace)?.join("run"),&provisional)?;
    let mut protected=native::finishing_selected_paths(&config)?;
    protected.push(native::path(&project.installation.root)?);
    if let Some(srt)=&project.manual_srt {protected.push(native::path(&srt.path)?);}
    if protected.iter().any(|p|overlap(&output_absolute,p)) {
        return Err(error(Code::InvalidInput,"source plan output overlaps installation, asset or lyric/preview evidence"));
    }
    native::save_document(&project.source,output,&project.source)?;
    FilePin::observe(&NativePath::from_path(&command::absolute(output)?),16_777_216,token)
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema_version: String,
    project: Project,
    project_sha256: String,
    parent: native::SourceMaster,
    configuration: FilePin,
    native_plan: FilePin,
}
#[derive(Debug, Serialize)]
pub struct Prepared {
    pub schema_version: String,
    pub workspace: NativePath,
    pub project_sha256: String,
    pub record_sha256: String,
    pub finishing_plan: FilePin,
    pub state: String,
    pub provider_invoked: bool,
    pub creative_approval: String,
    pub publication_authority: String,
    pub release_qualified: bool,
}
pub(super) fn lyric_binding(project: &Project) -> Result<(), Error> {
    if let (Some(srt),Some(captions)) = (&project.manual_srt,&project.finishing.captions) {
        let directory = captions["lyrics_delivery_directory"].as_str()
            .ok_or_else(|| error(Code::InvalidInput, "selected native lyric delivery directory required"))?;
        let root = native::path(&NativePath::from_path(Path::new(directory)))?;
        let receipt: Value = command::strict_json::decode(&command::read_document(&root.join("lyrics-delivery.json"),16_777_216)?,16_777_216)?;
        if receipt["input_sha256"] != srt.sha256 {
            return Err(error(Code::StalePlan, "native lyric selection belongs to a different manual SRT"));
        }
        // This correlates the selected input, not genuine native review. The
        // native finishing plan/run reobserves exact lyric and preview owners.
    }
    Ok(())
}
/// Only materializes a finishing configuration and ordinary native plan after
/// current retained source acceptance. No provider/process or approval is run.
pub fn prepare(project: &Project, token: &dyn CancellationSignal) -> Result<Prepared, Error> {
    let preview = preview(project,token)?;
    let parent = preview.parent.ok_or_else(|| error(Code::RecoveryRequired, "finish the existing source phase before preparing finishing"))?;
    lyric_binding(project)?;
    let root = native::path(&project.workspace)?;
    let run = root.join("run");
    let config = project.finishing.request(&preview.finishing_row.provider.path,&run,&parent)?;
    let inputs = native::finishing_inputs(&config,&parent.master)?;
    create(&root)?;
    let result = (|| {
        write(&root.join("project.json"),&bytes(project)?)?;
        write(&root.join("finishing-request.json"),&bytes(&config)?)?;
        let request = native::Request {schema_version:native::REQUEST_SCHEMA.into(),
            cohort:project.source.request.cohort.clone(),cohort_sha256:project.source.request.cohort_sha256.clone(),
            row_id:preview.finishing_row.row_id,provider_executable:preview.finishing_row.provider.path,
            release_descriptor:preview.finishing_row.descriptor.path,inputs,
            configuration:NativePath::from_path(&root.join("finishing-request.json")),
            run_directory:NativePath::from_path(&run),tool_directories:project.tool_directories.clone(),
            limits:project.limits.clone(),preparation:None};
        let plan = native::prepare(&request,token)?;
        write(&root.join("finishing-plan.json"),&bytes(&plan)?)?;
        if native::source_master(&project.source,token)? != parent {
            return Err(error(Code::StalePlan, "source acceptance changed during finishing preparation"));
        }
        let record = Record {schema_version:RECORD.into(),project:project.clone(),project_sha256:hash(project)?,
            parent,configuration:FilePin::observe(&request.configuration,262_144,token)?,
            native_plan:FilePin::observe(&NativePath::from_path(&root.join("finishing-plan.json")),16_777_216,token)?};
        write(&root.join("record.json"),&bytes(&record)?)?;
        let raw=command::read_document(&root.join("record.json"),16_777_216)?;
        status(&root,&release_cohort::sha256(&raw),token)
    })();
    result.map_err(|mut e| { e.recovery_directory=Some(project.workspace.clone());e })
}
pub fn status(root: &Path, record_sha256: &str, token: &dyn CancellationSignal) -> Result<Prepared, Error> {
    let raw = command::read_document(&root.join("record.json"),16_777_216)?;
    if !release_cohort::is_digest(record_sha256) || release_cohort::sha256(&raw) != record_sha256 {
        return Err(error(Code::StalePlan, "exact publishing journey record required"));
    }
    let record: Record = command::strict_json::decode(&raw,16_777_216)?;
    let project = &record.project;
    let row = selected(project,token)?;
    lyric_binding(project)?;
    if record.schema_version != RECORD || record.project_sha256 != hash(project)?
        || native::path(&project.workspace)? != root
        || command::read_document(&root.join("project.json"),16_777_216)? != bytes(project)?
        || native::source_master(&project.source,token)? != record.parent
        || native::path(&record.configuration.path)? != root.join("finishing-request.json")
        || native::path(&record.native_plan.path)? != root.join("finishing-plan.json")
    { return Err(error(Code::StalePlan, "publishing journey parent/project/configuration differs")); }
    record.configuration.current(262_144,token)?;record.native_plan.current(16_777_216,token)?;
    let plan = native::Plan::from_json_slice(&command::read_document(&root.join("finishing-plan.json"),16_777_216)?)?;
    plan.require_current(token)?;
    let expected=project.finishing.request(&plan.provider.path,&root.join("run"),&record.parent)?;
    let selected_config:Value=command::strict_json::decode(&command::read_document(&root.join("finishing-request.json"),262_144)?,262_144)?;
    if selected_config != expected || plan.configuration != record.configuration
        || plan.row.profile != "finishing-variants-v9" || plan.row.id != row.row_id
        || plan.provider != row.provider || plan.descriptor != row.descriptor
        || plan.request.cohort != project.source.request.cohort
        || plan.request.cohort_sha256 != project.source.request.cohort_sha256
        || plan.request.tool_directories != project.tool_directories || plan.request.limits != project.limits
        || plan.request.run_directory != NativePath::from_path(&root.join("run"))
        || plan.request.inputs != native::finishing_inputs(&expected,&record.parent.master)?
    { return Err(error(Code::StalePlan, "materialized finishing selection differs")); }
    let state=if root.join("run").try_exists().map_err(|_| error(Code::Io,"finishing state unavailable"))? {
        let current=native::observe_receipt(&root.join("run"),&plan.plan_sha256,token)?;
        if current.receipt.is_some() {"retained_finishing_accepted; creative_audio_release_review_pending"}
        else {"finishing_recovery_required"}
    } else {"awaiting_separate_finishing_plan_approval"};
    Ok(Prepared {schema_version:"flow.prepared-publishing-journey/v1".into(),workspace:project.workspace.clone(),
        project_sha256:record.project_sha256,record_sha256:record_sha256.into(),finishing_plan:record.native_plan,
        state:state.into(),provider_invoked:false,creative_approval:"not_inferred".into(),
        publication_authority:"none".into(),release_qualified:false})
}
#[cfg(test)]
mod tests;
