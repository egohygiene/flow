//! Two-document studio selection over existing provider and finishing contracts.
use super::*;
use std::path::PathBuf;

mod jobs;
mod refresh;
pub(crate) use refresh::preview as refresh_preview;
mod guide;
mod init;
mod recovery;
pub(crate) use recovery::recover;
pub(crate) use init::{Starter, initialize};
pub(crate) use guide::guide;
mod hevc;
mod inspection;
mod handoff;
mod report;
pub(crate) use report::report;
pub(crate) use hevc::export;
mod finish;
mod plan;
mod catalog;
mod package;
pub(crate) use package::{package, readiness, verify};
pub(crate) use catalog::catalog;
pub(crate) use plan::inspect;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Source {
    Import { audio: String, tools: Value },
    Recipe { configuration: PathBuf, preparation: Option<FilePin> },
}

impl Source {
    fn profile(&self) -> &'static str {
        match self {
            Self::Import { .. } => "source-video-import-v1",
            Self::Recipe { .. } => "music-video-source-v1",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AudioSettings {
    format: String,
    options: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Studio {
    schema_version: String,
    preset_id: String,
    installation: Option<Installation>,
    source: Option<Source>,
    hevc: Option<hevc::Settings>,
    optiflow_executable: Option<PathBuf>,
    audio: Option<AudioSettings>,
    #[serde(default)]
    finishes: Vec<journey::Finishing>,
    #[serde(default)]
    rows: RowSelection,
    finishing_row: Option<String>,
    destinations: Vec<Destination>,
    tool_directories: Vec<NativePath>,
    limits: native::Limits,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Work {
    schema_version: String,
    metadata: pilot::Metadata,
    workspace: PathBuf,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    retries: std::collections::BTreeMap<String, String>,
    video: Option<PathBuf>,
    manual_srt: Option<PathBuf>,
    audio: Option<PathBuf>,
    #[serde(default)]
    variants: Vec<String>,
    #[serde(default)]
    hevc: Vec<String>,
    inspection: Option<inspection::Scope>,
    handoff: Option<handoff::SelectionFields>,
    destinations: Option<Vec<Destination>>,
}

struct Selection {
    studio: Studio,
    work: Work,
    preset_file_sha256: String,
    selection_file_sha256: String,
}

fn invalid(reason: &str) -> Error {
    error(Code::InvalidInput, reason)
}

fn named(raw: &[u8], limit: usize, keys: &[&str]) -> Result<Value, Error> {
    let value: Value = command::strict_json::decode(raw, limit)?;
    if !value.is_object() || keys.iter().any(|k| !value[*k].is_null() && !value[*k].is_object()) {
        return Err(invalid("expected named studio records"));
    }
    Ok(value)
}

impl Selection {
    fn read(config: &[u8], work: &[u8]) -> Result<Self, Error> {
        let p = named(config, 262_144, &["installation", "source", "audio", "limits", "rows", "hevc"])?;
        let w = named(work, 131_072, &["metadata", "inspection", "handoff"])?;
        if p["finishes"].as_array().is_some_and(|f| !f.iter().all(Value::is_object)) {
            return Err(invalid("named finishing records required"));
        }
        let selected = Self {
            studio: serde_json::from_value(p).map_err(|_| invalid("closed flow.studio-preset/v1 required"))?,
            work: serde_json::from_value(w).map_err(|_| invalid("closed flow.studio-work/v1 required"))?,
            preset_file_sha256: command::hash(config),
            selection_file_sha256: command::hash(work),
        };
        selected.validate()?;
        Ok(selected)
    }

    fn destinations(&self) -> &[Destination] {
        self.work.destinations.as_deref().unwrap_or(&self.studio.destinations)
    }

    fn finish(&self, id: &str) -> Result<&journey::Finishing, Error> {
        self.studio.finishes.iter().find(|s| s.variants[0]["id"] == id)
            .ok_or_else(|| invalid("unknown finishing member"))
    }

    fn validate(&self) -> Result<(), Error> {
        let (p, w) = (&self.studio, &self.work);
        let destinations = self.destinations();
        if p.schema_version != "flow.studio-preset/v1" || w.schema_version != "flow.studio-work/v1"
            || p.preset_id.is_empty() || p.preset_id.len() > 96
            || !p.preset_id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            || [&w.metadata.work_id, &w.metadata.title, &w.metadata.language].iter()
                .any(|s| s.trim().is_empty() || s.len() > 512 || s.chars().any(char::is_control))
            || destinations.is_empty() || destinations.len() > 4
            || destinations.iter().enumerate().any(|(i,d)| destinations[..i].contains(d))
            || p.tool_directories.len() > 32 || p.finishes.len() > 16
            || w.variants.len() > 16 || w.variants.iter().collect::<BTreeSet<_>>().len() != w.variants.len()
        {
            return Err(invalid("bounded studio identity, destinations and unique members required"));
        }
        p.limits.validate()?;
        hevc::validate(self)?;
        inspection::validate(self)?;
        recovery::validate(self)?;
        handoff::validate(self)?;
        native::path(&NativePath::from_path(&w.workspace))?;
        if w.workspace.parent().is_none() || (w.video.is_none() && w.audio.is_none() && w.manual_srt.is_none()) {
            return Err(invalid("select a private workspace and at least one input"));
        }
        let protect = |file: &Path| -> Result<(), Error> {
            native::path(&NativePath::from_path(file))?;
            if overlap(&w.workspace, file) { return Err(invalid("workspace overlaps a selected input")); }
            Ok(())
        };
        for path in w.video.iter().chain(w.audio.iter()).chain(w.manual_srt.iter()) {
            protect(path)?;
        }
        if let Some(installation) = &p.installation {
            protect(&native::path(&installation.root)?)?;
            if !release_cohort::is_digest(&installation.receipt_sha256) {
                return Err(invalid("exact installation receipt digest required"));
            }
        }
        for path in &p.tool_directories { protect(&native::path(path)?)?; }
        if w.manual_srt.as_ref().is_some_and(|s| s.extension().and_then(|v| v.to_str())
            .is_none_or(|v| !v.eq_ignore_ascii_case("srt"))) {
            return Err(invalid("manual timed lyrics must use .srt"));
        }
        if w.audio.is_some() {
            let audio = p.audio.as_ref().ok_or_else(|| invalid("audio needs conversion settings"))?;
            if audio.format.is_empty() || audio.format.len() > 32
                || !audio.format.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
                return Err(invalid("explicit audio format required"));
            }
            protect(&audio.options)?;
        }
        if w.video.is_some() {
            match p.source.as_ref().ok_or_else(|| invalid("video needs an explicit source route"))? {
                Source::Import { audio, tools } => {
                    if !matches!(audio.as_str(), "aac_stream1" | "no_audio")
                        || tools["schema"] != "aniflow.video-assembly-configuration/v1" {
                        return Err(invalid("explicit import audio policy and assembly tools required"));
                    }
                }
                Source::Recipe { configuration, preparation } => {
                    protect(configuration)?;
                    if let Some(pin) = preparation { protect(&native::path(&pin.path)?)?; }
                }
            }
        } else if !w.variants.is_empty() {
            return Err(invalid("finishing variants require a selected video"));
        }
        let mut ids = BTreeSet::new();
        for setting in &p.finishes {
            let [member] = setting.variants.as_slice() else {
                return Err(invalid("select one independent member per finishing recipe"));
            };
            native::validate_variant_rows(&setting.variants)?;
            if !ids.insert(member["id"].as_str().ok_or_else(|| invalid("missing member id"))?) {
                return Err(invalid("duplicate finishing recipe"));
            }
        }
        let mut members = Vec::new();
        for id in &w.variants {
            let settings = self.finish(id)?;
            let captioned = settings.variants[0]["role"].as_str().is_some_and(|r| r.contains("captioned"));
            settings.validate_selection(captioned && w.manual_srt.is_some())?;
            cascade::variants(settings, "selected")?;
            members.push(settings.variants[0].clone());
        }
        if !members.is_empty() { native::validate_variant_rows(&members)?; }
        Ok(())
    }

    fn summary(&self) -> Result<Value, Error> {
        let mut steps = vec![];
        if self.work.video.is_some() {
            let source = self.studio.source.as_ref().ok_or_else(|| invalid("missing video route"))?;
            let mut master = cascade::row("clean_master", "aniflow", &["video","source"], &[], &["source_plan"]);
            master["source_profile"] = json!(source.profile());
            steps.push(master);
        }
        if self.work.manual_srt.is_some() {
            steps.push(cascade::row("lyrics_bundle", "renderflow", &["manual_srt","language"], &[], &["words","timing"]));
        }
        if self.work.audio.is_some() {
            steps.push(cascade::row("audio_bundle", "renderflow", &["audio","audio_options"], &[], &["audio_plan"]));
        }
        for id in &self.work.variants {
            steps.extend(cascade::variants(self.finish(id)?, "selected")?.into_iter().skip(1));
        }
        for name in &self.work.hevc {
            steps.push(hevc::summary(self, name)?);
        }
        if self.work.inspection.is_some() {
            let mut scan = cascade::row("inspection", "optiflow", &["inspection_directory"],
                &[], &["read_only_scope"]);
            scan["scope"] = json!("entire_explicit_directory");
            scan["source_mutation_granted"] = json!(false);
            steps.push(scan);
        }
        Ok(json!({
            "schema_version":"flow.studio-cascade/v1","preset_id":self.studio.preset_id,
            "preset_file_sha256":self.preset_file_sha256,"selection_file_sha256":self.selection_file_sha256,
            "installation_selected":self.studio.installation.is_some(),
            "required_artifacts":steps.iter().map(|step| &step["id"]).collect::<Vec<_>>(),
            "steps":steps,"requested_destinations":self.destinations(),
            "handoff":self.work.handoff.as_ref().map(|h| json!({
                "artwork_selected":h.artwork.is_some(), "assignments":h.assignments.len(),
                "creator_count":h.metadata.creators.len()
            })),
            "media_inspected":false,"provider_invoked":false,"approval_created":false,
            "publication_authorized":false
        }))
    }
}

pub(super) fn cascade(config: &[u8], work: &[u8]) -> Result<Value, Error> {
    Selection::read(config, work)?.summary()
}

#[cfg(test)]
mod tests;
