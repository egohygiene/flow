//! Explicit upscale-only authoring over installed selection and managed/native owners.
//! Publishing project v1 still requires its supplied manual SRT.
use super::*;
pub mod journey;
pub mod readiness;
pub mod paths;
pub mod preflight;
const PROJECT_SCHEMA:&str="flow.upscale-project/v1";
const PROJECT_SCHEMA_V2:&str="flow.upscale-project/v2";
const RECORD_SCHEMA:&str="flow.upscale-project-record/v1";
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rows {pub source:Option<String>,pub preparation:Option<String>}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub schema_version:String,pub project_id:String,pub installation:Installation,
    pub video:NativePath,pub workspace:NativePath,pub aniflow_configuration:Value,
    #[serde(default)]pub allow_download:bool,
    pub tool_directories:Vec<NativePath>,pub limits:native::Limits,pub rows:Rows,
}
fn identifier(id:&str)->Result<(),Error>{
    if id.is_empty()||id.len()>96||!id.bytes().all(|b|b.is_ascii_alphanumeric()||b"._-".contains(&b)){
        return Err(error(Code::InvalidInput,"bounded upscale project identifier required"));
    }Ok(())
}
fn absolute_value(value:&Value)->Result<std::path::PathBuf,Error>{
    let text=value.as_str().ok_or_else(||error(Code::InvalidInput,"explicit absolute FFmpeg/cache path required"))?;
    native::path(&NativePath::from_path(Path::new(text)))
}
pub(crate) fn configuration(value:&Value)->Result<Vec<std::path::PathBuf>,Error>{
    let object=value.as_object().ok_or_else(||error(Code::InvalidInput,"managed source configuration object required"))?;
    let allowed=["schema","tools","source_selection","ffmpeg","ffprobe","tool_pins","spatial_backend","output_scale","upscale_target","interpolation","delivery_crf","preset",
        "upscayl_gpu_id","upscayl_tile_size","maximum_source_pixels","maximum_source_bytes","maximum_video_output_bytes","maximum_capture_bytes","maximum_output_frame_bytes","maximum_output_pixels",
        "maximum_input_frame_bytes","maximum_frames","maximum_total_frame_bytes","frames_per_chunk","chunk_timeout_milliseconds",
        "maximum_working_bytes","minimum_free_bytes"];
    if object.keys().any(|k|!allowed.contains(&k.as_str()))
        ||value["schema"]!="aniflow.managed-music-video/v1"
        ||value.get("output_scale").is_some_and(|v|!v.as_u64().is_some_and(|n|(2..=4).contains(&n)))
        ||value.get("delivery_crf").is_some_and(|v|!v.as_u64().is_some_and(|n|n<=51))
        ||value.get("preset").is_some_and(|v|!v.as_str().is_some_and(|s|["slow","medium","fast"].contains(&s))) {
        return Err(error(Code::InvalidInput,"upscale project selects the closed managed configuration family"));
    }
    let tools=value["tools"].as_object().ok_or_else(||error(Code::InvalidInput,"explicit managed tool settings required"))?;
    if tools.keys().any(|k|!["cache_directory","offline","no_download","upscayl","rife"].contains(&k.as_str())){
        return Err(error(Code::InvalidInput,"unknown managed tool settings"));
    }
    for role in ["upscayl","rife"] {
        if let Some(selected)=tools.get(role) {
            let selected=selected.as_object().ok_or_else(||error(Code::InvalidInput,"managed role object required"))?;
            if selected.keys().any(|k|!["executable","model_directory","model_param","model_weights","version","model"].contains(&k.as_str())){
                return Err(error(Code::InvalidInput,"unknown managed role setting; use the owner model key"));
            }
        }
    }
    let mut protected=vec![absolute_value(&value["ffmpeg"])?,absolute_value(&value["ffprobe"])?,absolute_value(&value["tools"]["cache_directory"])?];
    // This is closed transport/locator validation. Aniflow owns exact version,
    // executable/settings agreement, banner and native prerequisite admission.
    if let Some(pins)=value.get("tool_pins").filter(|v|!v.is_null()) {
        let pins=pins.as_object().ok_or_else(||error(Code::InvalidInput,"tool_pins must be a closed object or null"))?;
        if pins.len()!=2||pins.keys().any(|k|!["ffmpeg","ffprobe"].contains(&k.as_str())) {
            return Err(error(Code::InvalidInput,"tool_pins needs exactly ffmpeg and ffprobe records"));
        }
        for role in ["ffmpeg","ffprobe"] {
            let pin=pins.get(role).and_then(Value::as_object)
                .ok_or_else(||error(Code::InvalidInput,"expected tool pin must be an object"))?;
            if pin.len()!=3||pin.keys().any(|k|!["executable","version","sha256"].contains(&k.as_str()))
                || !pin.get("sha256").and_then(Value::as_str).is_some_and(release_cohort::is_digest)
                || !pin.get("version").and_then(Value::as_str).is_some_and(|v|!v.is_empty()&&v.len()<=256&&!v.chars().any(char::is_control)) {
                return Err(error(Code::InvalidInput,"expected tool pin needs closed executable/version/SHA-256 fields"));
            }
            protected.push(absolute_value(&Value::Object(pin.clone())["executable"])?);
        }
    }
    for role in ["upscayl","rife"] {
        for field in ["executable","model_directory","model_param","model_weights"] {
            if let Some(value)=value["tools"][role].get(field).filter(|v|!v.is_null()) {protected.push(absolute_value(value)?);}
        }
    }
    protected.extend(native::managed::spatial::protected(value)?);
    if bytes(value)?.len()>131_072{return Err(error(Code::InvalidInput,"managed project configuration exceeds128KiB"));}
    Ok(protected)
}
impl Project {
    pub fn from_json_slice(raw:&[u8])->Result<Self,Error>{
        if raw.len()>262_144{return Err(error(Code::InvalidInput,"upscale project exceeds256KiB"));}
        let value:Self=command::strict_json::decode(raw,262_144)?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<(),Error>{
        identifier(&self.project_id)?;self.limits.validate()?;
        if ![PROJECT_SCHEMA,PROJECT_SCHEMA_V2].contains(&self.schema_version.as_str())||!release_cohort::is_digest(&self.installation.receipt_sha256)
            ||self.tool_directories.len()>32{return Err(error(Code::InvalidInput,"upscale project family or installation bounds"));}
        if self.schema_version==PROJECT_SCHEMA&&!self.aniflow_configuration["interpolation"].is_null(){
            return Err(error(Code::InvalidInput,"upscale project v1 does not select interpolation; choose v2 explicitly"));
        }
        let workspace=native::path(&self.workspace)?;
        let mut protected=configuration(&self.aniflow_configuration)?;
        for selected in [&self.installation.root,&self.video].into_iter().chain(self.tool_directories.iter()) {
            protected.push(native::path(selected)?);
        }
        if protected.iter().any(|selected|overlap(&workspace,selected)){
            return Err(error(Code::InvalidInput,"upscale workspace must be separate from originals, installation, cache and tools"));
        }
        for selected in [&self.rows.source,&self.rows.preparation].into_iter().flatten() {
            if selected.is_empty()||selected.len()>4096{return Err(error(Code::InvalidInput,"explicit bounded upscale row selection required"));}
        }
        Ok(())
    }
    pub fn sha256(&self)->Result<String,Error>{self.validate()?;hash(self)}
}
/// Pure authoring projection. Does not require an installed cohort or observe media/tools.
pub fn owner_request(project:&Project)->Result<Value,Error>{
    project.validate()?;
    Ok(json!({"schema":"aniflow.managed-source-preparation-request/v1",
        "source_video":utf8(&native::path(&project.video)?)?,
        "configuration":project.aniflow_configuration,"allow_download":project.allow_download}))
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    pub schema_version:String,pub preset_id:String,pub installation:Installation,
    pub aniflow_configuration:Value,pub tool_directories:Vec<NativePath>,
    pub limits:native::Limits,pub rows:Rows,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub schema_version:String,pub project_id:String,pub video:NativePath,pub workspace:NativePath,
    #[serde(default)]pub allow_download:bool,
    /// Whole owner configuration replacement; no ambient or recursive merge.
    pub aniflow_configuration:Option<Value>,
}
#[derive(Debug,Serialize)]
pub struct Resolution {
    pub schema_version:String,pub preset_sha256:String,pub selection_sha256:String,
    pub project_sha256:String,pub project:Project,pub owner_configuration_replaced:bool,
    pub provider_invoked:bool,pub approvals_generated:bool,
}
pub fn resolve(preset_bytes:&[u8],selection_bytes:&[u8])->Result<Resolution,Error>{
    if preset_bytes.len()>262_144||selection_bytes.len()>262_144{return Err(error(Code::InvalidInput,"upscale preset/selection bound"));}
    let preset:Preset=command::strict_json::decode(preset_bytes,262_144)?;
    let selection:Selection=command::strict_json::decode(selection_bytes,262_144)?;
    let project_schema=match (preset.schema_version.as_str(),selection.schema_version.as_str()){
        ("flow.upscale-project-preset/v1","flow.upscale-project-selection/v1")=>PROJECT_SCHEMA,
        ("flow.upscale-project-preset/v2","flow.upscale-project-selection/v2")=>PROJECT_SCHEMA_V2,
        _=>return Err(error(Code::InvalidInput,"upscale preset/selection versions must match explicitly")),
    };
    identifier(&preset.preset_id)?;
    let project=Project{schema_version:project_schema.into(),project_id:selection.project_id.clone(),installation:preset.installation.clone(),
        video:selection.video.clone(),workspace:selection.workspace.clone(),
        aniflow_configuration:selection.aniflow_configuration.clone().unwrap_or_else(||preset.aniflow_configuration.clone()),
        allow_download:selection.allow_download,tool_directories:preset.tool_directories.clone(),limits:preset.limits.clone(),rows:preset.rows.clone()};
    project.validate()?;
    Ok(Resolution{schema_version:"flow.resolved-upscale-project/v1".into(),preset_sha256:hash(&preset)?,selection_sha256:hash(&selection)?,
        project_sha256:hash(&project)?,project,owner_configuration_replaced:selection.aniflow_configuration.is_some(),provider_invoked:false,approvals_generated:false})
}
#[derive(Debug,Clone,Serialize)]
pub struct Preview {
    pub schema_version:String,pub project_sha256:String,pub source:FilePin,pub cohort:FilePin,
    pub selected_rows:Vec<SelectedRow>,pub owner_configuration_sha256:String,
    pub allow_download:bool,pub provider_invoked:bool,pub media_inspected:bool,
    pub native_qualified:bool,pub domain_validation:String,
}
struct Draft {preview:Preview,request:native::managed::Request,owner:Value}
fn draft(project:&Project,token:&dyn CancellationSignal)->Result<Draft,Error>{
    project.validate()?;cancelled(token)?;
    let workspace=native::path(&project.workspace)?;
    let parent=workspace.parent().ok_or_else(||error(Code::InvalidInput,"upscale parent required"))?;
    if parent.canonicalize().ok().as_deref()!=Some(parent)||!fs::metadata(parent).is_ok_and(|m|m.is_dir()) {
        return Err(error(Code::InvalidInput,"existing canonical upscale parent required"));
    }
    let installation=distribution::selected_installation(&native::path(&project.installation.root)?,&project.installation.receipt_sha256,token)?;
    if Some(installation.target.as_str())!=native::host_target(){return Err(error(Code::Unavailable,"upscale installation targets another host"));}
    let cohort=Cohort::from_json_slice(&command::read_document(&native::path(&installation.cohort.path)?,1_048_576)?)
        .map_err(|_|error(Code::InvalidInput,"installed upscale cohort invalid"))?;
    let source=select_row(&installation,&cohort,Tool::Aniflow,"music-video-source-v1",project.rows.source.as_deref(),"source")?;
    let preparation=select_row(&installation,&cohort,Tool::Aniflow,native::managed::PROFILE,project.rows.preparation.as_deref(),"preparation")?;
    if source.provider!=preparation.provider||source.descriptor!=preparation.descriptor {
        return Err(error(Code::InvalidInput,"upscale rows must share one exact physical Aniflow artifact"));
    }
    let source_pin=FilePin::observe(&project.video,project.limits.max_input_bytes,token)?;
    let owner=owner_request(project)?;
    let request=native::managed::Request{schema_version:native::managed::REQUEST_SCHEMA.into(),
        cohort:installation.cohort.path.clone(),cohort_sha256:installation.cohort.sha256.clone(),
        source_row_id:source.row_id.clone(),preparation_row_id:preparation.row_id.clone(),
        provider_executable:source.provider.path.clone(),release_descriptor:source.descriptor.path.clone(),source:project.video.clone(),
        owner_request:NativePath::from_path(&workspace.join("owner-request.json")),
        workspace:NativePath::from_path(&workspace.join("preparation")),run_directory:NativePath::from_path(&workspace.join("run")),
        tool_directories:project.tool_directories.clone(),limits:project.limits.clone()};
    request.validate()?;
    Ok(Draft{preview:Preview{schema_version:"flow.upscale-project-preview/v1".into(),project_sha256:hash(project)?,source:source_pin,
        cohort:installation.cohort,selected_rows:vec![source,preparation],owner_configuration_sha256:hash(&project.aniflow_configuration)?,
        allow_download:project.allow_download,provider_invoked:false,media_inspected:false,native_qualified:false,
        domain_validation:"Aniflow validates complete managed settings before explicit dependency preparation; preview is declaration/file selection only".into()},request,owner})
}
pub fn preview(project:&Project,token:&dyn CancellationSignal)->Result<Preview,Error>{Ok(draft(project,token)?.preview)}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {schema_version:String,project:Project,project_sha256:String,source:FilePin,cohort:FilePin,owner_request:FilePin,preparation_plan:FilePin}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prepared {
    pub schema_version:String,pub workspace:NativePath,pub record_sha256:String,pub project_sha256:String,
    pub preparation_plan:NativePath,pub media_run_directory:NativePath,pub state:String,
}
/// Writes only a fresh private configuration bundle. No provider, model acquisition or media.
pub fn prepare(project:&Project,token:&dyn CancellationSignal)->Result<Prepared,Error>{
    let draft=draft(project,token)?;let root=native::path(&project.workspace)?;create(&root)?;
    write(&root.join("project.json"),&bytes(project)?)?;write(&root.join("owner-request.json"),&bytes(&draft.owner)?)?;
    let plan=native::managed::prepare(&draft.request,token)?;
    write(&root.join("preparation-plan.json"),&bytes(&plan)?)?;
    let record=Record{schema_version:RECORD_SCHEMA.into(),project:project.clone(),project_sha256:hash(project)?,
        source:draft.preview.source,cohort:draft.preview.cohort,
        owner_request:FilePin::observe(&draft.request.owner_request,262_144,token)?,
        preparation_plan:FilePin::observe(&NativePath::from_path(&root.join("preparation-plan.json")),16_777_216,token)?};
    record.source.current(project.limits.max_input_bytes,token)?;plan.require_current(token)?;
    write(&root.join("record.json"),&bytes(&record)?)?;
    fs::File::open(&root).and_then(|f|f.sync_all()).map_err(|_|error(Code::Io,"upscale project synchronization"))?;
    let marker=command::read_document(&root.join("record.json"),16_777_216)?;
    status(&project.workspace,&release_cohort::sha256(&marker),token)
}
pub fn status(workspace:&NativePath,record_sha256:&str,token:&dyn CancellationSignal)->Result<Prepared,Error>{
    if !release_cohort::is_digest(record_sha256){return Err(error(Code::InvalidInput,"exact upscale record digest required"));}
    let root=native::path(workspace)?;let raw=command::read_document(&root.join("record.json"),16_777_216)?;
    if release_cohort::sha256(&raw)!=record_sha256{return Err(error(Code::StalePlan,"upscale record changed"));}
    let record:Record=command::strict_json::decode(&raw,16_777_216).map_err(|_|error(Code::RecoveryRequired,"upscale record malformed"))?;
    record.project.validate()?;
    if record.schema_version!=RECORD_SCHEMA||record.project.workspace!=*workspace||hash(&record.project)?!=record.project_sha256
        ||native::path(&record.owner_request.path)?!=root.join("owner-request.json")
        ||native::path(&record.preparation_plan.path)?!=root.join("preparation-plan.json") {
        return Err(error(Code::StalePlan,"upscale record identity/scope differs"));
    }
    let current=draft(&record.project,token)?;
    if current.preview.source!=record.source||current.preview.cohort!=record.cohort
        ||command::read_document(&root.join("project.json"),262_144)?!=bytes(&record.project)?
        ||command::read_document(&root.join("owner-request.json"),262_144)?!=bytes(&current.owner)? {
        return Err(error(Code::StalePlan,"upscale original/configuration/installation changed"));
    }
    record.owner_request.current(262_144,token)?;record.preparation_plan.current(16_777_216,token)?;
    let plan=native::managed::Plan::from_json_slice(&command::read_document(&root.join("preparation-plan.json"),16_777_216)?)?;
    plan.require_current(token)?;
    if plan.request!=current.request||plan.source!=record.source||command::read_document(&root.join("record.json"),16_777_216)?!=raw {
        return Err(error(Code::StalePlan,"upscale preparation plan or marker changed"));
    }
    Ok(Prepared{schema_version:"flow.upscale-project-status/v1".into(),workspace:workspace.clone(),record_sha256:record_sha256.into(),
        project_sha256:record.project_sha256,preparation_plan:record.preparation_plan.path,
        media_run_directory:plan.request.run_directory,state:"configured_unqualified".into()})
}
#[cfg(test)]
mod tests {
    use super::*;
    fn selected()->Project {
        let p=|s:&str|NativePath::from_path(Path::new(s));
        Project{schema_version:PROJECT_SCHEMA.into(),project_id:"passionate".into(),
            installation:Installation{root:p("/installed"),receipt_sha256:"a".repeat(64)},video:p("/media/passionate.mp4"),
            workspace:p("/project/.cache/flow/passionate"),allow_download:false,tool_directories:vec![],limits:native::Limits::default(),
            rows:Rows{source:None,preparation:None},aniflow_configuration:json!({"schema":"aniflow.managed-music-video/v1",
                "tools":{"cache_directory":"/cache/aniflow"},"ffmpeg":"/tools/ffmpeg","ffprobe":"/tools/ffprobe",
                "output_scale":4,"interpolation":null})}
    }
    #[test]fn plain_upscale_needs_no_lyrics_metadata_or_captions(){
        let project=selected();let raw=bytes(&project).unwrap();assert!(Project::from_json_slice(&raw).is_ok());
        assert!(!String::from_utf8(raw).unwrap().contains("manual_srt"));
    }
    #[test]fn workspace_cannot_overlap_original_cache_or_tools(){
        let mut project=selected();project.workspace=NativePath::from_path(Path::new("/cache/aniflow/run"));assert!(project.validate().is_err());
        project.workspace=NativePath::from_path(Path::new("/media"));assert!(project.validate().is_err());
    }
    #[test]fn interpolation_and_caption_fields_do_not_sneak_into_upscale_v1(){
        let mut value=serde_json::to_value(selected()).unwrap();value["manual_srt"]=json!("/lyrics.srt");
        assert!(Project::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
        let mut project=selected();project.aniflow_configuration["interpolation"]=json!({});assert!(project.validate().is_err());
    }
    #[test]fn owner_request_can_be_authored_before_installation_without_changing_settings(){
        let mut project=selected();
        project.aniflow_configuration["upscayl_gpu_id"]=json!(1);
        project.aniflow_configuration["upscayl_tile_size"]=json!(64);
        project.aniflow_configuration["maximum_source_pixels"]=json!(16_777_216);
        let before=bytes(&project).unwrap();
        let owner=owner_request(&project).unwrap();
        assert_eq!(owner["source_video"],"/media/passionate.mp4");
        assert_eq!(owner["configuration"],project.aniflow_configuration);
        assert_eq!(owner["allow_download"],false);
        assert_eq!(before,bytes(&project).unwrap());
        assert!(owner.get("approval").is_none());
        assert!(owner["configuration"]["interpolation"].is_null());
    }

    fn with_expected_pins()->Project {
        let mut p=selected();
        p.aniflow_configuration["tool_pins"]=json!({
            "ffmpeg":{"executable":"/tools/ffmpeg","version":"8.0.1","sha256":"b".repeat(64)},
            "ffprobe":{"executable":"/tools/ffprobe","version":"8.0.1","sha256":"c".repeat(64)}});
        p
    }
    #[test]fn expected_pins_are_preserved_in_the_pure_owner_request_and_change_identity(){
        let p=with_expected_pins();let before=bytes(&p).unwrap();
        let owner=owner_request(&p).unwrap();
        assert_eq!(owner["configuration"],p.aniflow_configuration);
        assert_eq!(before,bytes(&p).unwrap());
        assert!(owner.get("approval").is_none());
        let mut changed=p.clone();changed.aniflow_configuration["tool_pins"]["ffmpeg"]["sha256"]=json!("d".repeat(64));
        assert_ne!(hash(&owner).unwrap(),hash(&owner_request(&changed).unwrap()).unwrap());
    }
    #[test]fn no_pins_or_null_retain_legacy_authoring_and_cpu_is_not_silently_selected(){
        let p=selected();assert!(owner_request(&p).is_ok());
        let mut p=p;p.aniflow_configuration["tool_pins"]=Value::Null;
        assert!(owner_request(&p).is_ok());
        p.aniflow_configuration["backend"]=json!("cpu");assert!(p.validate().is_err());
    }
    #[test]fn malformed_or_additional_pin_fields_are_refused_and_all_pin_paths_are_protected(){
        for bad in [json!([]),json!({"ffmpeg":null,"ffprobe":null}),json!({"ffmpeg":{},"ffprobe":{},"rife":{}})] {
            let mut p=selected();p.aniflow_configuration["tool_pins"]=bad;assert!(p.validate().is_err());
        }
        let mut p=with_expected_pins();p.aniflow_configuration["tool_pins"]["ffmpeg"]["allow_changed"]=json!(true);
        assert!(p.validate().is_err());
        let mut p=with_expected_pins();
        // Even a locator that the native owner will later refuse is protected.
        p.aniflow_configuration["tool_pins"]["ffmpeg"]["executable"]=json!("/separate-bound-tool");
        p.workspace=NativePath::from_path(Path::new("/separate-bound-tool/run"));
        assert!(p.validate().is_err());
    }


    fn cpu_project()->Project {
        let mut p=selected();
        p.aniflow_configuration["output_scale"]=json!(2);
        p.aniflow_configuration["spatial_backend"]=json!({"backend":"cpu_realesrgan","tile_size":64,
            "selection":{"source":"local","python":{"executable":"/cpu/prefix/bin/python3","version":"3.11.9","sha256":"d".repeat(64)},
                "runtime":{"root":"/cpu/prefix","sha256":"e".repeat(64),"byte_count":123,"file_count":4,"site_packages":"lib/python3.11/site-packages"},
                "model":"realesrgan_x2plus","weights":"/cpu/models/model.pth","weights_sha256":"f".repeat(64)}});
        p
    }
    #[test]fn cpu_source_request_is_exact_and_changed_model_or_catalog_changes_identity(){
        let p=cpu_project();let original=bytes(&p).unwrap();let owner=owner_request(&p).unwrap();
        assert_eq!(owner["configuration"],p.aniflow_configuration);assert_eq!(bytes(&p).unwrap(),original);
        assert!(owner.get("approval").is_none());assert_eq!(owner["allow_download"],false);
        for field in ["model","weights_sha256"] {
            let mut changed=p.clone();
            changed.aniflow_configuration["spatial_backend"]["selection"][field]=
                if field=="model"{json!("realesrgan_x4plus_anime6b")}else{json!("0".repeat(64))};
            assert_ne!(hash(&owner).unwrap(),hash(&owner_request(&changed).unwrap()).unwrap());
        }
        let mut managed=p.clone();
        managed.aniflow_configuration["spatial_backend"]["selection"]=json!({"source":"managed","catalog":"/catalogs/cpu.json",
            "catalog_sha256":"b".repeat(64),"package_id":"exact-package","package_sha256":"c".repeat(64),"model":"realesrgan_x2plus"});
        let mut changed=managed.clone();changed.aniflow_configuration["spatial_backend"]["selection"]["catalog_sha256"]=json!("d".repeat(64));
        assert_ne!(managed.sha256().unwrap(),changed.sha256().unwrap());
        changed.workspace=NativePath::from_path(Path::new("/catalogs"));assert!(changed.validate().is_err());
    }
    #[test]fn cpu_prefix_and_checkpoint_cannot_overlap_reserved_workspace(){
        for workspace in ["/cpu/prefix/work","/cpu","/cpu/models/model.pth"] {
            let mut p=cpu_project();p.workspace=NativePath::from_path(Path::new(workspace));assert!(p.validate().is_err());
        }
        let mut p=cpu_project();p.aniflow_configuration["spatial_backend"]["selection"]["extra"]=json!(true);
        assert!(p.validate().is_err());
    }

    fn rife()->Value {json!({"schema":"aniflow.managed-rife/v1","tools":{"cache_directory":"/rife-cache",
        "rife":{"executable":"/rife-tools/rife","model_directory":"/rife-models"}},
        "host":{"operating_system":"macos","architecture":"arm64","total_memory_mib":16384,"available_memory_mib":8192},
        "device_id":0,"preset":"conservative"})}
    #[test]fn v2_explicit_temporal_selection_preserves_owner_bytes_and_protects_all_locators(){
        let mut p=cpu_project();p.schema_version=PROJECT_SCHEMA_V2.into();
        p.aniflow_configuration["interpolation"]=rife();
        let original=bytes(&p).unwrap();let owner=owner_request(&p).unwrap();
        assert_eq!(owner["configuration"],p.aniflow_configuration);assert_eq!(bytes(&p).unwrap(),original);
        let mut changed=p.clone();changed.aniflow_configuration["interpolation"]["device_id"]=json!(-1);
        assert_ne!(p.sha256().unwrap(),changed.sha256().unwrap());
        for workspace in ["/rife-cache/run","/rife-tools","/rife-models/run"]{
            let mut changed=p.clone();changed.workspace=NativePath::from_path(Path::new(workspace));assert!(changed.validate().is_err());
        }
        p.schema_version=PROJECT_SCHEMA.into();assert!(p.validate().is_err());
    }
    #[test]fn v2_preset_and_selection_must_match_without_upgrading_v1_or_merging_owner_settings(){
        let mut p=cpu_project();p.schema_version=PROJECT_SCHEMA_V2.into();p.aniflow_configuration["interpolation"]=rife();
        let preset=Preset{schema_version:"flow.upscale-project-preset/v2".into(),preset_id:"explicit-v2".into(),
            installation:p.installation.clone(),aniflow_configuration:p.aniflow_configuration.clone(),
            tool_directories:p.tool_directories.clone(),limits:p.limits.clone(),rows:p.rows.clone()};
        let mut selection=Selection{schema_version:"flow.upscale-project-selection/v2".into(),project_id:p.project_id.clone(),
            video:p.video.clone(),workspace:p.workspace.clone(),allow_download:false,aniflow_configuration:None};
        let resolved=resolve(&bytes(&preset).unwrap(),&bytes(&selection).unwrap()).unwrap();
        assert_eq!(resolved.project.schema_version,PROJECT_SCHEMA_V2);
        assert_eq!(resolved.project.aniflow_configuration,p.aniflow_configuration);
        assert!(!resolved.provider_invoked&&!resolved.approvals_generated&&!resolved.owner_configuration_replaced);
        selection.schema_version="flow.upscale-project-selection/v1".into();
        assert!(resolve(&bytes(&preset).unwrap(),&bytes(&selection).unwrap()).is_err());
        selection.schema_version="flow.upscale-project-selection/v2".into();
        selection.aniflow_configuration=Some(selected().aniflow_configuration);
        let replaced=resolve(&bytes(&preset).unwrap(),&bytes(&selection).unwrap()).unwrap();
        assert!(replaced.owner_configuration_replaced);assert!(replaced.project.aniflow_configuration["interpolation"].is_null());
        assert!(replaced.project.aniflow_configuration["spatial_backend"].is_null());
    }

}
