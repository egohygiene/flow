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

fn selected_limit(value:&Value,field:&str,default:u64,zero_allowed:bool)->Option<u64>{
    match value.get(field) {
        None=>Some(default),
        Some(value)=>value.as_u64().filter(|number|zero_allowed||*number>0),
    }
}
/// Display overlapping owner/Flow policies without observing media or duplicating
/// the complete native validator. Pending observations never become readiness.
fn resource_checks(project:&Project)->Vec<Check>{
    let value=&project.aniflow_configuration;
    let scale=value.get("output_scale").and_then(Value::as_u64).unwrap_or(4);
    let mut checks=vec![if value.get("upscale_target").is_some_and(|target|!target.is_null()){
        check("spatial_scale","pending_execution",
            "Explicit target policy selected; Aniflow owns oriented dimensions/exact-or-minimum/integer scale or source-bound bypass. Current source geometry is unobserved; no neural asset/device need is inferred.",None)
    }else{check("spatial_scale","pending_execution",&format!(
        "selected {scale}x width and height ({}x pixels); source dimensions, complete native admission and selected backend support remain unobserved; select output_scale=2 explicitly for 2x dimensions",scale*scale),None)}];
    match selected_limit(value,"maximum_video_output_bytes",536_870_912,false) {
        Some(limit)=>checks.push(check("video_output_limit","pending_execution",&format!(
            "selected per-generated-video cap {limit} bytes; a lossless master may exceed it. Flow separately limits each output to {} bytes and selected outputs together to {} bytes. Review both policies using Aniflow source/storage inspection; actual encoded sizes are unknown",
            project.limits.max_output_bytes,project.limits.max_total_output_bytes),None)),
        None=>checks.push(check("video_output_limit","blocked",
            "maximum_video_output_bytes must be a positive unsigned integer; complete finite range/admission remains Aniflow-owned",None)),
    }
    let fields=[
        ("maximum_source_bytes",1_073_741_824,false),
        ("maximum_input_frame_bytes",67_108_864,false),
        ("maximum_output_frame_bytes",67_108_864,false),
        ("maximum_source_pixels",8_400_000,false),
        ("maximum_output_pixels",134_217_728,false),
        ("maximum_frames",100_000,false),
        ("maximum_total_frame_bytes",274_877_906_944,false),
        ("maximum_working_bytes",274_877_906_944,false),
        ("minimum_free_bytes",67_108_864,true),
    ];
    let selected:Option<Vec<_>>=fields.into_iter().map(|(field,default,zero_allowed)|
        selected_limit(value,field,default,zero_allowed).map(|number|format!("{field}={number}"))).collect();
    checks.push(match selected {
        Some(selected)=>check("frame_and_workspace_limits","pending_execution",&format!(
            "{}. These are policies, not observed sizes/free space or reservations. Complete owner bounds, native frame/codec/backend admission and independent cache/retry occupancy still require Aniflow.",
            selected.join("; ")),None),
        None=>check("frame_and_workspace_limits","blocked",
            "source/frame/pixel/count/work limits must be unsigned integers, positive except minimum_free_bytes; complete finite bounds remain Aniflow-owned",None),
    });
    if native::managed::spatial::is_cpu(value){
        let tile=value["spatial_backend"].get("tile_size").and_then(Value::as_u64).unwrap_or(64);
        checks.push(check("spatial_device","pending_execution",&format!(
            "Explicit CPU/FP32 backend, tile {tile}; spatial GPU is not selected. RIFE device selection is independent. Aniflow owns full prefix/interpreter/checkpoint/model-scale admission and actual inference; RSS, speed and visual quality remain unmeasured"),None));
    }else{
        let gpu=selected_limit(value,"upscayl_gpu_id",0,true).filter(|v|*v<=255);
        let tile=selected_limit(value,"upscayl_tile_size",32,false).filter(|v|(32..=4096).contains(v));
        checks.push(match (gpu,tile) {
            (Some(gpu),Some(tile))=>check("spatial_device","pending_execution",&format!(
                "selected Upscayl GPU {gpu}, tile {tile}; these select the native argv, not proven Vulkan usability. Review Aniflow gpu-probe --plan, then explicitly run the tiny probe using the exact prepared configuration. No automatic CPU fallback"),None),
            _=>check("spatial_device","blocked",
                "upscayl_gpu_id must be an unsigned integer0..255 and upscayl_tile_size32..4096; complete model/runtime admission remains Aniflow-owned",None),
        });
    }
    if let Some(temporal)=value.get("interpolation").filter(|v|!v.is_null()){
        checks.push(check("temporal_device_and_capacity","pending_execution",&format!(
            "Explicit RIFE device {}, host memory declarations total={}MiB available={}MiB; these are not observed GPU/RAM. Aniflow owns temporal clock/device/runtime admission. Complete combined source/cache/remaining allowances require matching pinned Aniflow temporal contracts; old providers remain unavailable. These are logical ceilings, not measured memory, reservations or native readiness.",
            temporal["device_id"],
            temporal["host"]["total_memory_mib"],temporal["host"]["available_memory_mib"]),None));
    }
    checks
}

fn expected_tool_mismatch(settings:&Value,role:&str,sha256:&str)->Option<bool> {
    settings.get("tool_pins").and_then(Value::as_object).and_then(|pins|pins.get(role)).map(|pin|
        pin.get("sha256").and_then(Value::as_str)!=Some(sha256)
        || pin.get("executable")!=settings.get(role))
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
            Ok(pin)=>{
                let expected=expected_tool_mismatch(&project.aniflow_configuration,role,&pin.sha256);
                let mismatch=expected==Some(true);
                check(role,if mismatch{"blocked"}else{"observed"},
                    if mismatch{"current selected tool bytes/locator differ from expected owner pins; explicitly review/rebind through Aniflow; no provider launched"}
                    else if expected.is_some(){"current bytes/locator match expected owner pins; no version banner observed; Aniflow still owns exact8.0.1/filter/source/native admission"}
                    else{"local bytes observed only; use Aniflow prepare-source doctor for exact8.0.1 banners before acquisition; codecs/filters/GPU and media still require native admission"},Some(pin))
            },
            Err(e) if e.code==Code::Cancelled=>return Err(e),
            Err(_)=>check(role,"blocked","select an existing bounded regular canonical file; a current Homebrew ffmpeg formula does not guarantee exact8.0.1",None),
        });
    }
    checks.extend(resource_checks(project));
    if let Ok(source)=FilePin::observe(&project.video,project.limits.max_input_bytes,token){
        let configured=selected_limit(&project.aniflow_configuration,"maximum_source_bytes",1_073_741_824,false);
        checks.push(check("source_byte_limit",if configured.is_some_and(|limit|source.byte_count<=limit){"observed"}else{"blocked"},
            "compares selected file size with the owner-declared limit only; no geometry/stream/timing probe",Some(source)));
    }else{cancelled(token)?;}
    let tools=&project.aniflow_configuration["tools"];
    let offline=tools["offline"]==true||tools["no_download"]==true;
    checks.push(check("managed_dependencies","pending_execution",
        if project.allow_download&&!offline{"explicit preparation may acquire only selected pinned assets after exact approval; no acquisition has occurred"}
        else{"transport is not permitted by this selection; complete exact managed/manual assets must already be available"},None));
    checks.push(check("native_runtime","pending_execution",
        if native::managed::spatial::is_cpu(&project.aniflow_configuration){
            "Explicit CPU needs an exact sealed full CPython prefix and official licensed checkpoint, locally pinned or selected from a real pinned custom catalog. No curated CPU bundle is shipped. Current bytes, relocation/ABI/dependencies, native inference and quality remain Aniflow-owned; CPU target/bypass, distinct CPU-to-RIFE and plain CPU remaining reports are authored; combined temporal source/cache/remaining allowances are authored behind matching provider contracts; actual host/physical peaks remain unmeasured"
        }else{
            "When neural work is selected, curated Upscayl Mac objectives are arm64 macOS14+, Intel macOS13+; Vulkan/MoltenVK, GPU/tile and workload require native qualification. An observed target bypass needs no spatial GPU. Explicit CPU selection is separate and never an automatic fallback"
        },None));
    checks.push(check("media_and_storage","pending_execution",
        "Aniflow owns stream selection, decoded timing/audio, geometry, working-byte/free-space admission and output bounds; declarations are not available disk/RAM or a reservation",None));
    checks.push(check("owner_settings","pending_execution",
        "complete managed settings are validated by Aniflow before explicit acquisition; this diagnostic does not replace owner validation",None));
    let can_review_dependency_preparation=!checks.iter().any(|c|c.state=="blocked");
    Ok(Report{schema_version:"flow.upscale-readiness/v1".into(),project_sha256:hash(project)?,host_target:host.map(str::to_owned),
        checks,can_review_dependency_preparation,ready_to_process:false,native_qualified:false,provider_invoked:false,
        media_inspected:false,selected_download:project.allow_download,cache_written:false})
}

#[cfg(test)]
mod resource_policy_tests {
    use super::*;
    fn project()->Project{
        let path=|value:&str|NativePath::from_path(std::path::Path::new(value));
        Project{
            schema_version:"flow.upscale-project/v1".into(),project_id:"synthetic-resource-advice".into(),
            installation:Installation{root:path("/missing-installation"),receipt_sha256:"a".repeat(64)},
            video:path("/missing-source.mp4"),workspace:path("/project/.cache/flow/pilot"),
            aniflow_configuration:json!({"schema":"aniflow.managed-music-video/v1",
                "tools":{"cache_directory":"/missing-cache"},"ffmpeg":"/missing-tools/ffmpeg","ffprobe":"/missing-tools/ffprobe"}),
            allow_download:false,tool_directories:vec![],limits:native::Limits::default(),
            rows:Rows{source:None,preparation:None},
        }
    }
    #[test]
    fn default_scale_and_video_cap_stay_pending_without_any_files(){
        let checks=resource_checks(&project());
        assert_eq!(checks.len(),4);
        assert!(checks.iter().all(|check|check.state=="pending_execution"&&check.file.is_none()));
        assert!(checks[0].detail.contains("4x width and height (16x pixels)"));
        assert!(checks[1].detail.contains("536870912"));
    }
    #[test]
    fn explicit_limits_are_reported_without_changing_owner_settings(){
        let mut selected=project();
        selected.aniflow_configuration["output_scale"]=json!(2);
        selected.aniflow_configuration["maximum_video_output_bytes"]=json!(8_589_934_592_u64);
        selected.aniflow_configuration["maximum_output_pixels"]=json!(8_294_400);
        let before=serde_json::to_vec(&selected.aniflow_configuration).unwrap();
        let checks=resource_checks(&selected);
        assert!(checks[0].detail.contains("2x width and height (4x pixels)"));
        assert!(checks[1].detail.contains("8589934592"));
        assert!(checks[2].detail.contains("maximum_output_pixels=8294400"));
        assert_eq!(before,serde_json::to_vec(&selected.aniflow_configuration).unwrap());
    }
    #[test]
    fn malformed_or_zero_limits_do_not_appear_ready(){
        let mut selected=project();
        selected.aniflow_configuration["maximum_video_output_bytes"]=json!(0);
        selected.aniflow_configuration["maximum_working_bytes"]=json!("unlimited");
        let checks=resource_checks(&selected);
        assert_eq!(checks[1].state,"blocked");assert_eq!(checks[2].state,"blocked");
    }
    #[test]
    fn explicit_device_tile_and_source_pixel_policy_remain_declarations(){
        let mut selected=project();
        selected.aniflow_configuration["upscayl_gpu_id"]=json!(2);
        selected.aniflow_configuration["upscayl_tile_size"]=json!(64);
        selected.aniflow_configuration["maximum_source_pixels"]=json!(16_777_216);
        let checks=resource_checks(&selected);
        assert!(checks[2].detail.contains("maximum_source_pixels=16777216"));
        assert!(checks[3].detail.contains("GPU 2, tile 64"));
        assert_eq!(checks[3].state,"pending_execution");
        selected.aniflow_configuration["upscayl_gpu_id"]=json!(-1);
        assert_eq!(resource_checks(&selected)[3].state,"blocked");
        selected.aniflow_configuration["upscayl_gpu_id"]=json!(0);
        selected.aniflow_configuration["upscayl_tile_size"]=json!(0);
        assert_eq!(resource_checks(&selected)[3].state,"blocked");
    }

}

#[cfg(test)]mod expected_pin_tests {
    use super::*;
    #[test]fn mismatched_bytes_or_locator_are_not_observed_as_matching_expected_pins(){
        let mut settings=json!({"ffmpeg":"/tools/ffmpeg","tool_pins":{"ffmpeg":{
            "executable":"/tools/ffmpeg","version":"8.0.1","sha256":"a".repeat(64)}}});
        assert_eq!(expected_tool_mismatch(&settings,"ffmpeg",&"a".repeat(64)),Some(false));
        assert_eq!(expected_tool_mismatch(&settings,"ffmpeg",&"b".repeat(64)),Some(true));
        settings["tool_pins"]["ffmpeg"]["executable"]=json!("/other/ffmpeg");
        assert_eq!(expected_tool_mismatch(&settings,"ffmpeg",&"a".repeat(64)),Some(true));
        settings["tool_pins"]=Value::Null;assert_eq!(expected_tool_mismatch(&settings,"ffmpeg",&"a".repeat(64)),None);
        settings.as_object_mut().unwrap().remove("tool_pins");
        assert_eq!(expected_tool_mismatch(&settings,"ffmpeg",&"a".repeat(64)),None);
    }

    #[test]fn cpu_diagnostics_do_not_invent_a_gpu_or_native_readiness(){
        let mut selected=project();
        selected.aniflow_configuration["spatial_backend"]=json!({"backend":"cpu_realesrgan","tile_size":64,
            "selection":{"source":"managed","catalog":"/catalog/cpu.json","catalog_sha256":"a".repeat(64),
                "package_id":"selected","package_sha256":"b".repeat(64),"model":"realesrgan_x2plus"}});
        selected.aniflow_configuration["output_scale"]=json!(2);
        let rows=resource_checks(&selected);
        let device=rows.iter().find(|row|row.id=="spatial_device").unwrap();
        assert_eq!(device.state,"pending_execution");assert!(device.file.is_none());
        assert!(device.detail.contains("CPU/FP32"));assert!(device.detail.contains("GPU is not selected"));
        assert!(!device.detail.contains("Upscayl GPU"));
    }

    #[test]fn cpu_spatial_selection_does_not_erase_independent_rife_device_or_memory_limits(){
        let mut p=project();p.schema_version="flow.upscale-project/v2".into();
        p.aniflow_configuration["spatial_backend"]=json!({"backend":"cpu_realesrgan"});
        p.aniflow_configuration["interpolation"]=json!({"device_id":0,"host":{"total_memory_mib":16384,"available_memory_mib":8192}});
        let checks=resource_checks(&p);
        let temporal=checks.iter().find(|row|row.id=="temporal_device_and_capacity").unwrap();
        assert_eq!(temporal.state,"pending_execution");assert!(temporal.file.is_none());
        assert!(temporal.detail.contains("capacity remains unavailable"));
        assert!(checks.iter().find(|row|row.id=="spatial_device").unwrap().detail.contains("RIFE device selection is independent"));
    }

}
