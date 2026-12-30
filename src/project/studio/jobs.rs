//! Bind each branch to only its relevant files, settings and installed row.
use super::*;

pub(super) struct Job {
    pub id: String,
    pub key: String,
    pub root: PathBuf,
    pub input: Input,
}

pub(super) enum Input {
    Inspection(Box<inspection::Binding>),
    Finish(Box<journey::Project>),
    Initial {
        request: Box<native::Request>,
        configuration: Vec<u8>,
        source: FilePin,
        provider: FilePin,
        descriptor: FilePin,
    },
}

pub(super) struct Binding<'a> {
    pub selection: &'a Selection,
    pub installed: distribution::InstalledSelection,
    pub cohort: Cohort,
    pub token: &'a dyn CancellationSignal,
}

impl<'a> Binding<'a> {
    pub fn new(selection: &'a Selection, token: &'a dyn CancellationSignal) -> Result<Self, Error> {
        cancelled(token)?;
        let chosen = selection.studio.installation.as_ref()
            .ok_or_else(|| error(Code::Unavailable, "select an installation with its observed receipt digest"))?;
        let installed = distribution::selected_installation(
            &native::path(&chosen.root)?, &chosen.receipt_sha256, token,
        )?;
        let raw = command::read_document(&native::path(&installed.cohort.path)?, 1_048_576)?;
        if command::hash(&raw) != installed.cohort.sha256
            || Some(installed.target.as_str()) != native::host_target() {
            return Err(error(Code::StalePlan, "installed cohort or host differs"));
        }
        let cohort = Cohort::from_json_slice(&raw)
            .map_err(|_| invalid("invalid installed studio cohort"))?;
        Ok(Self { selection, installed, cohort, token })
    }

    pub fn inputs(&self) -> Result<Vec<Job>, Error> {
        let p = &self.selection.studio;
        let w = &self.selection.work;
        let mut jobs = Vec::new();
        if let Some(video) = &w.video {
            let source = p.source.as_ref().ok_or_else(|| invalid("missing video route"))?;
            let row = select_row(&self.installed, &self.cohort, Tool::Aniflow, source.profile(),
                p.rows.video.as_deref(), "clean_master")?;
            let pin = FilePin::observe(&NativePath::from_path(video), p.limits.max_input_bytes, self.token)?;
            let (raw, preparation) = match source {
                Source::Import { audio, tools } => (bytes(&json!({
                    "schema":"aniflow.source-video-import-request/v1", "source_video":utf8(video)?,
                    "configuration":{"schema":"aniflow.source-video-import-configuration/v1",
                                     "tools":tools,"audio":audio},
                    "provider_executable":utf8(&native::path(&row.provider.path)?)?
                }))?, None),
                Source::Recipe { configuration, preparation } => {
                    if let Some(marker) = preparation { marker.current(16_384, self.token)?; }
                    let raw = command::read_document(configuration, 131_072)?;
                    let _: Value = command::strict_json::decode(&raw, 131_072)?;
                    (raw, preparation.clone())
                }
            };
            let policy = json!({"source":source,"configuration_sha256":command::hash(&raw)});
            jobs.push(self.initial(row, pin, &policy, preparation, |_, _| Ok(raw))?);
        }
        if let Some(srt) = &w.manual_srt {
            let row = select_row(&self.installed, &self.cohort, Tool::Renderflow, "canonical-build-v1",
                p.rows.timed_text.as_deref(), "lyrics_bundle")?;
            let pin = FilePin::observe(&NativePath::from_path(srt), p.limits.max_input_bytes.min(16_777_216), self.token)?;
            let policy = json!({"language":w.metadata.language,"profile":"lyrics"});
            let reference = pin.clone();
            jobs.push(self.initial(row, pin, &policy, None, |key, output| {
                bytes(&lyrics_configuration(&reference, &w.metadata.language, key, output)?)
            })?);
        }
        if let Some(track) = &w.audio {
            let settings = p.audio.as_ref().ok_or_else(|| invalid("missing audio options"))?;
            let row = select_row(&self.installed, &self.cohort, Tool::Renderflow, "canonical-build-v1",
                p.rows.audio.as_deref(), "audio_bundle")?;
            let audio = Audio { path: NativePath::from_path(track), format: settings.format.clone(),
                options: NativePath::from_path(&settings.options) };
            let pin = FilePin::observe(&audio.path, p.limits.max_input_bytes, self.token)?;
            let options = FilePin::observe(&audio.options, 1_048_576, self.token)?;
            let raw = command::read_document(&settings.options, 1_048_576)?;
            if command::hash(&raw) != options.sha256 {
                return Err(error(Code::StalePlan, "audio options changed"));
            }
            let _: Value = command::strict_json::decode(&raw, 1_048_576)?;
            let policy = json!({"format":settings.format, "options":options});
            jobs.push(self.initial(row, pin, &policy, None, |_, output| {
                bytes(&audio_configuration(&audio, &options, output)?)
            })?);
        }
        if let Some(scope) = &w.inspection {
            jobs.push(inspection::job(self.selection, scope, self.token)?);
        }
        Ok(jobs)
    }

    fn initial(&self, row: SelectedRow, source: FilePin, policy: &Value,
               preparation: Option<FilePin>, configure: impl FnOnce(&str, &Path) -> Result<Vec<u8>, Error>)
        -> Result<Job, Error>
    {
        let p = &self.selection.studio;
        let key = branch_key(self.selection, &row, &self.installed.cohort, &source, policy)?;
        let key = recovery::branch(self.selection, &row.role, key)?;
        let root = self.selection.work.workspace.join(format!("{}-{key}", row.role));
        let run = root.join("run");
        let configuration = configure(&key, &run.join("native/output"))?;
        let limit = match row.tool {
            Tool::Renderflow => 1_048_576,
            Tool::Aniflow if row.role == "clean_master"
                && matches!(&p.source, Some(Source::Import { .. })) => 65_536,
            _ => 131_072,
        };
        if configuration.is_empty() || configuration.len() > limit {
            return Err(invalid("studio configuration exceeds native owner bounds"));
        }
        let request = native::Request {
            schema_version: native::REQUEST_SCHEMA.into(),
            cohort: self.installed.cohort.path.clone(),
            cohort_sha256: self.installed.cohort.sha256.clone(),
            row_id: row.row_id,
            provider_executable: row.provider.path.clone(),
            release_descriptor: row.descriptor.path.clone(),
            inputs: vec![source.path.clone()],
            configuration: NativePath::from_path(&root.join("configuration.json")),
            run_directory: NativePath::from_path(&run),
            tool_directories: p.tool_directories.clone(),
            limits: p.limits.clone(),
            preparation,
        };
        Ok(Job { id: row.role, key, root, input: Input::Initial {
            request: Box::new(request), configuration, source,
            provider: row.provider, descriptor: row.descriptor,
        } })
    }
}

pub(super) fn branch_key(selection: &Selection, row: &SelectedRow, cohort: &FilePin,
                         source: &FilePin, settings: &Value) -> Result<String, Error> {
    // Title and destinations affect the handoff. They cannot change native media.
    hash(&json!({"schema_version":"flow.studio-branch/v1",
        "flow_version":env!("CARGO_PKG_VERSION"), "work_id":selection.work.metadata.work_id, "row":row, "cohort":cohort,
        "source":source,"settings":settings,"limits":selection.studio.limits,
        "tool_directories":selection.studio.tool_directories}))
}
