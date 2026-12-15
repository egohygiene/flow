//! Whole-value reusable selections; no hidden deep merge or execution authority.
use super::*;
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    pub schema_version:String,pub preset_id:String,pub installation:Installation,
    pub finishing:Finishing,pub finishing_row:Option<String>,
    pub tool_directories:Vec<NativePath>,pub limits:native::Limits,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub schema_version:String,pub metadata:pilot::Metadata,pub source:native::Plan,
    pub manual_srt:Option<FilePin>,pub workspace:NativePath,
    pub finishing:Option<Finishing>,pub finishing_row:Option<String>,
}
#[derive(Debug,Serialize)]
pub struct Resolution {
    pub schema_version:String,pub preset_id:String,pub preset_sha256:String,
    pub selection_sha256:String,pub project_sha256:String,pub project:Project,
    pub provider_invoked:bool,pub approval_created:bool,
}
pub fn resolve(preset_bytes:&[u8],selection_bytes:&[u8])->Result<Resolution,Error>{
    let preset:Preset=command::strict_json::decode(preset_bytes,262_144)?;
    let selection:Selection=command::strict_json::decode(selection_bytes,16_777_216)?;
    if preset.schema_version!="flow.publishing-journey-preset/v1"
        ||selection.schema_version!="flow.publishing-journey-selection/v1"
        ||preset.preset_id.is_empty()||preset.preset_id.len()>96
        ||preset.preset_id.chars().any(char::is_control) {
        return Err(error(Code::InvalidInput,"explicit publishing journey preset/selection required"));
    }
    let project=Project {schema_version:SCHEMA.into(),metadata:selection.metadata.clone(),
        installation:preset.installation.clone(),source:selection.source.clone(),
        manual_srt:selection.manual_srt.clone(),workspace:selection.workspace.clone(),
        finishing:selection.finishing.clone().unwrap_or_else(||preset.finishing.clone()),
        finishing_row:selection.finishing_row.clone().or_else(||preset.finishing_row.clone()),
        tool_directories:preset.tool_directories.clone(),limits:preset.limits.clone()};
    project.validate()?;
    Ok(Resolution {schema_version:"flow.publishing-journey-resolution/v1".into(),preset_id:preset.preset_id.clone(),
        preset_sha256:hash(&preset)?,selection_sha256:hash(&selection)?,project_sha256:hash(&project)?,
        project,provider_invoked:false,approval_created:false})
}
