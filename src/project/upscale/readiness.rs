//! Read-only declaration/file diagnostics. No native probe, subprocess or acquisition.
use super::*;
#[derive(Debug,Clone,Serialize)]
pub struct Check {pub id:String,pub state:String,pub detail:String,pub file:Option<FilePin>}
#[derive(Debug,Serialize)]
pub struct Report {
    pub schema_version:String,pub project_sha256:String,pub host_target:Option<String>,
    pub checks:Vec<Check>,pub can_review_dependency_preparation:bool,
    pub ready_to_process:bool,pub native_qualified:bool,pub provider_invoked:bool,
    pub media_inspected:bool,pub selected_download:bool,pub cache_written:bool,
}
fn check(id:&str,state:&str,detail:&str,file:Option<FilePin>)->Check{
    Check{id:id.into(),state:state.into(),detail:detail.into(),file}
}
pub fn observe(project:&Project,token:&dyn CancellationSignal)->Result<Report,Error>{
    project.validate()?;cancelled(token)?;let mut checks=vec![];
    let host=native::host_target();
    checks.push(check("host_target",if host.is_some(){"observed"}else{"blocked"},
        "compiled target only; the OS version, device and selected native tool runtime are not qualified",None));
    checks.push(match preview(project,token){
        Ok(value)=>check("selected_installation_and_original","observed","current installed cohort/provider/descriptor and original bytes selected; publication/native qualification remain separate",Some(value.source)),
        Err(e) if e.code==Code::Cancelled=>return Err(e),
        Err(_)=>check("selected_installation_and_original","blocked","retain/select an exact current suite receipt, both Aniflow rows, current source and canonical workspace parent",None),
    });
    for role in ["ffmpeg","ffprobe"] {
        let selected=absolute_value(&project.aniflow_configuration[role])?;
        let observed=FilePin::observe(&NativePath::from_path(&selected),536_870_912,token);
        checks.push(match observed {
            Ok(pin)=>check(role,"observed","local bytes observed only; exact8.0.1 identity/capabilities and runtime behavior still require the Aniflow native owner",Some(pin)),
            Err(e) if e.code==Code::Cancelled=>return Err(e),
            Err(_)=>check(role,"blocked","select an existing bounded regular canonical file; a current Homebrew ffmpeg formula does not guarantee exact8.0.1",None),
        });
    }
    if let Ok(source)=FilePin::observe(&project.video,project.limits.max_input_bytes,token){
        let configured=project.aniflow_configuration.get("maximum_source_bytes").and_then(Value::as_u64).unwrap_or(1_073_741_824);
        checks.push(check("source_byte_limit",if source.byte_count<=configured{"observed"}else{"blocked"},
            "compares selected file size with the owner-declared limit only; no geometry/stream/timing probe",Some(source)));
    }else{cancelled(token)?;}
    let tools=&project.aniflow_configuration["tools"];
    let offline=tools["offline"]==true||tools["no_download"]==true;
    checks.push(check("managed_dependencies","pending_execution",
        if project.allow_download&&!offline{"explicit preparation may acquire only selected pinned assets after exact approval; no acquisition has occurred"}
        else{"transport is not permitted by this selection; complete exact managed/manual assets must already be available"},None));
    checks.push(check("native_runtime","pending_execution",
        "curated managed Upscayl Mac objectives: arm64 macOS14+, Intel macOS13+; selected Vulkan/MoltenVK runtime and GPU device0 require actual qualification; no automatic CPU fallback",None));
    checks.push(check("media_and_storage","pending_execution",
        "Aniflow owns stream selection, decoded timing/audio, geometry, working-byte/free-space admission and output bounds; declarations are not available disk/RAM or a reservation",None));
    checks.push(check("owner_settings","pending_execution",
        "complete managed settings are validated by Aniflow before explicit acquisition; this diagnostic does not replace owner validation",None));
    let can_review_dependency_preparation=!checks.iter().any(|c|c.state=="blocked");
    Ok(Report{schema_version:"flow.upscale-readiness/v1".into(),project_sha256:hash(project)?,host_target:host.map(str::to_owned),
        checks,can_review_dependency_preparation,ready_to_process:false,native_qualified:false,provider_invoked:false,
        media_inspected:false,selected_download:project.allow_download,cache_written:false})
}
