//! One explicit project journey over independently pinned owner observations.
use super::*;
use std::time::Instant;
pub const REQUEST_SCHEMA:&str="flow.upscale-preflight-request/v1";
pub const REPORT_SCHEMA:&str="flow.upscale-preflight/v1";
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resume{pub plan:journey::Plan,pub native_run_directory:NativePath}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema_version:String,pub project:Project,pub output_directory:NativePath,
    pub trusted_unconfined:bool,
    #[serde(default="capture_default")]pub source_capture_bytes:u64,
    #[serde(default)]pub resume:Option<Resume>,
}
fn capture_default()->u64{67_108_864}
impl Request{
    pub fn validate(&self)->Result<(),Error>{
        self.project.validate()?;native::path(&self.output_directory)?;
        if self.schema_version!=REQUEST_SCHEMA||!(8192..=268_435_456).contains(&self.source_capture_bytes){
            return Err(error(Code::InvalidInput,"supported bounded upscale preflight selection required"));
        }
        if !self.trusted_unconfined{return Err(error(Code::ApprovalRequired,
            "explicit trusted-unconfined acknowledgement is required for provider/source observation"));}
        if let Some(resume)=&self.resume{resume.plan.validate()?;native::path(&resume.native_run_directory)?;}
        Ok(())
    }
}
#[derive(Debug,Serialize)]
pub struct Report{
    pub schema_version:String,pub project_sha256:String,pub directory:NativePath,
    pub owner_request:FilePin,pub provider:FilePin,pub descriptor:FilePin,pub source:FilePin,
    pub state:String,pub contract_observation:FilePin,pub doctor:FilePin,pub compatibility:Option<FilePin>,
    pub resources:Option<FilePin>,pub remaining:Option<FilePin>,
    pub findings:Vec<Finding>,pub target_geometry:Option<Value>,
    pub elapsed_milliseconds:u64,pub maximum_elapsed_milliseconds:u64,
    pub source_capture_bytes_per_phase:u64,pub provider_invoked:bool,pub media_inspected:bool,
    pub ready_to_process:bool,pub media_processing_performed:bool,pub acquisition_performed:bool,
    pub approvals_generated:bool,pub native_qualified:bool,pub effect_basis:String,
}
#[derive(Debug,Serialize)]
pub struct Finding{pub phase:String,pub severity:String,pub detail:String,pub next_action:String}
fn notes(findings:&mut Vec<Finding>,phase:&str,rows:&Value){
    if let Some(rows)=rows.as_array(){for row in rows{
        if findings.len()==32{break;}
        let text=|key:&str|row[key].as_str().unwrap_or("").chars().take(512).collect::<String>();
        findings.push(Finding{phase:phase.into(),severity:row["severity"].as_str().unwrap_or("information").chars().take(32).collect(),
            detail:if row["message"].is_string(){text("message")}else{text("detail")},next_action:text("next_action")});
    }}
}
fn target_summary(value:&Value)->Result<Option<Value>,Error>{
    if value.is_null(){return Ok(None);}
    let status=value["status"].as_str().filter(|s|["disabled","already_target","above_target","execute"].contains(s))
        .ok_or_else(||refuse("target owner status invalid"))?;
    let dimension=|field:&str|value[field].as_u64().filter(|v|*v>0&&*v<=u32::MAX as u64).ok_or_else(||refuse("target owner geometry invalid"));
    let scale=if value["output_scale"].is_null(){None}else{
        Some(value["output_scale"].as_u64().filter(|v|(2..=4).contains(v)).ok_or_else(||refuse("target owner scale invalid"))?)
    };
    if (status=="execute")!=scale.is_some(){return Err(refuse("target owner scale/status disagree"));}
    Ok(Some(json!({"status":status,"effective_width":dimension("effective_width")?,
        "effective_height":dimension("effective_height")?,"output_scale":scale,
        "reason":value["reason"].as_str().unwrap_or("").chars().take(512).collect::<String>()})))
}
fn refuse(message:&str)->Error{error(Code::ProviderRefused,message)}
fn false_field(value:&Value,key:&str)->Result<(),Error>{
    if value[key]!=false{return Err(refuse("owner report omitted/changed its no-authority effect boundary"));}Ok(())
}
fn schema(value:&Value,expected:&str)->Result<(),Error>{
    if value["schema"]!=expected{return Err(refuse("preflight owner schema differs from the selected source contract"));}Ok(())
}
fn source_matches(value:&Value,source:&FilePin)->Result<(),Error>{
    if value["source_sha256"]!=source.sha256||value["source_byte_count"]!=source.byte_count{
        return Err(refuse("owner observation does not bind the current selected original"));
    }Ok(())
}
fn doctor(value:&Value)->Result<bool,Error>{
    schema(value,"aniflow.managed-source-prerequisites/v1")?;
    for field in ["source_probed","gpu_observed","acquisition_performed","application_outputs_created","native_qualified"]{false_field(value,field)?;}
    let tools=value["tools"].as_array().filter(|v|v.len()==2).ok_or_else(||refuse("both mandatory owner tool observations required"))?;
    for role in ["ffmpeg","ffprobe"]{
        if tools.iter().filter(|tool|tool["role"]==role).count()!=1{return Err(refuse("mandatory tool roles are ambiguous"));}
    }
    value["all_tools_compatible"].as_bool().ok_or_else(||refuse("mandatory-tool compatibility state missing"))
}
fn compatibility(value:&Value,source:&FilePin,probe:&Value)->Result<bool,Error>{
    schema(value,"aniflow.read-only-source-compatibility/v1")?;
    for field in ["decoded_pcm_acceptance_performed","source_snapshot_created","conversion_performed","processing_authorized","native_qualified"]{false_field(value,field)?;}
    if value["ffprobe"]!=*probe{return Err(refuse("source observation used another selected probe"));}
    match value["state"].as_str(){
        Some("profile_observed")=>{
            source_matches(&value["observation"],source)?;
            if value["observation"]["ffprobe_sha256"]!=probe["sha256"]{return Err(refuse("source probe bytes differ"));}
            Ok(true)
        }
        Some("refused"|"unavailable") if value["observation"].is_null()=>Ok(false),
        _=>Err(refuse("source profile observation has no recognized bounded state")),
    }
}
fn cpu_storage_selection(storage:&Value,settings:&Value)->bool{
    if storage["selected"]["backend"]=="cpu"{return true;}
    let target=&storage["selected"]["target_geometry"];
    storage["selected"]["backend"]=="target_bypass_no_neural_selection"
        &&settings.get("upscale_target").is_some_and(|v|!v.is_null())
        &&target["status"].as_str().is_some_and(|v|["already_target","above_target"].contains(&v))
        &&target["output_scale"].is_null()&&storage["selected"]["roles"].as_array().is_some_and(Vec::is_empty)
}
fn spatial_matches(value:&Value,settings:&Value)->Result<(),Error>{
    let policy=&value["native_policy"];let storage=&value["inspection"]["storage"];
    if native::managed::spatial::is_cpu(settings){
        schema(&storage["operator"],"aniflow.cpu-operator-preflight-report/v1")?;
        let tile=settings["spatial_backend"].get("tile_size").and_then(Value::as_u64).unwrap_or(64);
        if policy["spatial_backend"]!="cpu_realesrgan"||!policy["selected_gpu_id"].is_null()
            ||policy["selected_tile_size"]!=tile||!cpu_storage_selection(storage,settings){
            return Err(refuse("resource owner result does not bind the explicit CPU backend/tile without a GPU"));
        }
    }else if !policy["spatial_backend"].is_null(){
        return Err(refuse("resource owner result substituted an unselected spatial backend"));
    }
    Ok(())
}
fn spatial_resource_identity(value:&Value,source:&FilePin,probe:&Value,compatible:&Value,settings:&Value)->Result<bool,Error>{
    schema(value,"aniflow.managed-source-resource-review/v1")?;
    spatial_matches(value,settings)?;
    for field in ["processing_authorized","output_reuse_authorized","configuration_changed","native_qualified"]{false_field(value,field)?;}
    let policy=&value["native_policy"];let storage=&value["inspection"]["storage"];
    for field in ["acquisition_performed","processing_authorized","application_outputs_created","native_qualified"]{false_field(storage,field)?;}
    let selected=&storage["operator"]["source_observation"];
    source_matches(selected,source)?;
    if selected["ffprobe_sha256"]!=probe["sha256"]{return Err(refuse("resource observation used changed probe bytes"));}
    for field in ["width","height","frame_count"]{
        if selected[field]!=compatible["observation"][field]{return Err(refuse("source geometry changed between owner observations"));}
    }
    let sha=policy["configuration_sha256"].as_str().filter(|s|release_cohort::is_digest(s))
        .ok_or_else(||refuse("resource configuration binding missing"))?;
    if storage["configuration_sha256"]!=sha||value["inspection"]["advice"]["configuration_sha256"]!=sha{
        return Err(refuse("resource reports disagree about effective owner configuration"));
    }
    let findings=|v:&Value|->Result<bool,Error>{
        Ok(v.as_array().ok_or_else(||refuse("owner findings missing"))?.iter().any(|f|f["severity"]=="blocker"))
    };
    let blocked=findings(&policy["findings"])?||findings(&value["inspection"]["advice"]["findings"])?;
    Ok(blocked)
}
fn capacity_blocked(value:&Value)->Result<bool,Error>{
    let capacity=&value["capacity_comparison"];
    if !capacity["schema"].as_str().is_some_and(|s|["aniflow.filesystem-storage-comparison/v1","aniflow.filesystem-storage-comparison/v2"].contains(&s)){
        return Err(refuse("current native filesystem comparison family required"));
    }
    false_field(capacity,"processing_authorized")?;
    let rows=capacity["filesystems"].as_array().ok_or_else(||refuse("native capacity placement results required"))?;
    Ok(capacity["all_placements_observed"]!=true||rows.is_empty()||rows.iter().any(|row|row["planning_fits"]!=true))
}
fn resources(value:&Value,source:&FilePin,probe:&Value,compatible:&Value,settings:&Value)->Result<bool,Error>{
    Ok(spatial_resource_identity(value,source,probe,compatible,settings)?||capacity_blocked(value)?)
}
fn temporal_allowance(value:&Value,settings:&Value)->Result<(),Error>{
    schema(value,"aniflow.rife-storage-allowance/v1")?;
    for field in ["actual_clock_validated","files_observed","memory_measured","processing_authorized","native_qualified"]{false_field(value,field)?;}
    false_field(&value["resources"],"memory_limit_enforced")?;
    let device=settings["interpolation"].get("device_id").and_then(Value::as_i64).unwrap_or(-1);
    if value["selected_device_id"]!=device{return Err(refuse("temporal owner substituted a different RIFE device"));}
    let n=value["source_frame_count"].as_u64().filter(|n|*n>0&&*n<=50000)
        .ok_or_else(||refuse("bounded temporal source cardinality required"))?;
    if value["output_frame_count"]!=n*2||!value["declared_child_additional_bytes"].is_u64(){
        return Err(refuse("temporal owner omitted its derived count or full child allowance"));
    }
    Ok(())
}
fn temporal_caches(value:&Value,settings:&Value)->Result<(),Error>{
    schema(value,"aniflow.managed-temporal-cache-demand/v1")?;
    if value["selections_reobserved"]!=true{return Err(refuse("current temporal/spatial cache selections required"));}
    for field in ["existing_occupancy_subtracted","allocated_blocks_measured","acquisition_performed","cleanup_authority","reservation"]{false_field(value,field)?;}
    let caches=value["caches"].as_array().filter(|v|v.len()==2).ok_or_else(||refuse("both selected cache roles required"))?;
    for(role,expected)in [("spatial",&settings["tools"]),("temporal",&settings["interpolation"]["tools"])]{
        let selected=caches.iter().filter(|c|c["role"]==role).collect::<Vec<_>>();
        if selected.len()!=1{return Err(refuse("temporal/spatial cache role coverage is ambiguous"));}
        let review=&selected[0]["review"];schema(review,"aniflow.managed-cache-demand/v1")?;
        if review["cache_directory"]!=expected["cache_directory"]{return Err(refuse("cache result changed a selected protected root"));}
        for field in ["acquisition_performed","cleanup_authority","reservation"]{false_field(review,field)?;}
        if review["preparation_approval_required"]!=true{return Err(refuse("capacity cannot bypass dependency preparation approval"));}
    }
    Ok(())
}
fn temporal_resources(value:&Value,source:&FilePin,probe:&Value,compatible:&Value,settings:&Value)->Result<bool,Error>{
    schema(value,"aniflow.managed-temporal-resource-review/v1")?;
    if !temporal_selected(settings){return Err(refuse("unselected temporal resource family"));}
    for field in ["processing_authorized","output_reuse_authorized","configuration_changed","native_qualified"]{false_field(value,field)?;}
    let spatial=&value["spatial"];let policy=&value["temporal"];
    let spatial_blocked=spatial_resource_identity(spatial,source,probe,compatible,settings)?;
    schema(policy,"aniflow.managed-temporal-resource-policy/v1")?;
    if value["configuration_sha256"]!=spatial["native_policy"]["configuration_sha256"]
        ||policy["configuration_sha256"]!=value["configuration_sha256"]{
        return Err(refuse("complete temporal/spatial configuration bindings disagree"));
    }
    for field in ["current_frames_observed","measured_host_memory","processing_authorized","native_qualified"]{false_field(policy,field)?;}
    if policy["original_clock_admission_deferred"]!=true{return Err(refuse("resource declaration cannot replace native clock admission"));}
    let blocked=|rows:&Value|->Result<bool,Error>{Ok(rows.as_array().ok_or_else(||refuse("complete temporal findings required"))?
        .iter().any(|f|f["severity"]=="blocker"))};
    let native_blocked=spatial_blocked||blocked(&policy["findings"])?||blocked(&value["findings"])?;
    if policy["allowance"].is_null()||value["managed_cache_composition_complete"]!=true{return Ok(true);}
    temporal_allowance(&policy["allowance"],settings)?;
    temporal_caches(&value["managed_caches"],settings)?;
    if policy["allowance"]["source_frame_count"]!=compatible["observation"]["frame_count"]{
        return Err(refuse("temporal allowance used another source cardinality"));
    }
    let target=&spatial["inspection"]["storage"]["selected"]["target_geometry"];
    let scale=if target.is_null(){settings.get("output_scale").and_then(Value::as_u64).unwrap_or(4)}
        else{target["output_scale"].as_u64().unwrap_or(1)};
    for field in ["width","height"]{
        let source=compatible["observation"][field].as_u64().ok_or_else(||refuse("source dimensions unavailable"))?;
        let expected=source.checked_mul(scale).ok_or_else(||refuse("temporal geometry binding overflow"))?;
        if policy["allowance"][field]!=expected{return Err(refuse("RIFE costs used different accepted spatial dimensions"));}
    }
    Ok(native_blocked||policy["allowance"]["minimum_reservation_fits_selected_limit"]!=true||capacity_blocked(value)?)
}
fn temporal_contracts(schemas:&[Value],resume:bool)->bool{
    ["managed-temporal-resource-review-v1","managed-temporal-cache-demand-v1","rife-storage-allowance-v1",
        "filesystem-storage-observation-v2","filesystem-storage-comparison-v2"].iter()
        .all(|name|schemas.iter().any(|s|s["name"]==*name))
        &&(!resume||schemas.iter().any(|s|s["name"]=="managed-temporal-resume-resource-review-v1"))
}
fn remaining(value:&Value,settings:&Value)->Result<bool,Error>{
    let cpu=native::managed::spatial::is_cpu(settings);
    let temporal=temporal_selected(settings);
    schema(value,if temporal{"aniflow.managed-temporal-resume-resource-review/v1"}else if cpu{"aniflow.managed-cpu-resume-resource-review/v1"}else{"aniflow.managed-resume-resource-review/v1"})?;
    for field in ["processing_authorized","output_reuse_authorized","cleanup_authority","native_qualified"]{false_field(value,field)?;}
    if cpu{
        schema(&value["remaining"],"aniflow.cpu-storage-remaining-report/v1")?;
        schema(&value["native_resources"],"aniflow.cpu-resource-report/v1")?;
        for field in ["processing_authorized","native_qualified"]{false_field(&value["remaining"],field)?;}
        false_field(&value["native_resources"],"native_qualified")?;
    }
    let mut temporal_blocked=false;
    if temporal{
        temporal_blocked=value["temporal"]["minimum_reservation_fits_selected_limit"]!=true;
        if value["spatial_backend"]!=if cpu{"cpu_realesrgan"}else{"upscayl_vulkan"}{
            return Err(refuse("temporal remaining result changed selected spatial backend"));
        }
        if !cpu{
            schema(&value["remaining"],"aniflow.upscayl-storage-remaining-report/v1")?;
            schema(&value["native_resources"],"aniflow.upscayl-resource-report/v1")?;
        }
        false_field(value,"temporal_checkpoint_credit_applied")?;
        temporal_allowance(&value["temporal"],settings)?;
        if !value["temporal_configuration_sha256"].as_str().is_some_and(release_cohort::is_digest)
            ||value["future_rife_additional_allowance_bytes"]!=value["temporal"]["declared_child_additional_bytes"]{
            return Err(refuse("remaining report omitted frozen temporal identity or full future costs"));
        }
        if value["native_resources"]["configuration_sha256"]!=value["remaining"]["verified"]["current_configuration_sha256"]{
            return Err(refuse("remaining spatial credit/resources bind different child configurations"));
        }
    }
    Ok(temporal_blocked||capacity_blocked(value)?)
}
fn temporal_selected(settings:&Value)->bool{settings.get("interpolation").is_some_and(|v|!v.is_null())}
fn remaining_ms(started:Instant,maximum:u64,token:&dyn CancellationSignal)->Result<u64,Error>{
    cancelled(token)?;
    maximum.checked_sub(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX))
        .filter(|value|*value>0).ok_or_else(||error(Code::RecoveryRequired,"preflight deadline exhausted; preserve evidence"))
}
/// Creates one fresh private evidence packet and invokes only fixed read-only
/// provider commands. No acquisition, transform, media approval or ordinary-plan effect.
pub fn observe(request:&Request,token:&dyn CancellationSignal)->Result<Report,Error>{
    request.validate()?;cancelled(token)?;let started=Instant::now();
    let selected=draft(&request.project,token)?;
    let root=native::path(&request.output_directory)?;
    let source_row=selected.preview.selected_rows.first().ok_or_else(||refuse("selected native provider missing"))?;
    let provider=source_row.provider.clone();let descriptor=source_row.descriptor.clone();
    let mut protected=configuration(&request.project.aniflow_configuration)?;
    protected.extend([native::path(&request.project.workspace)?,native::path(&request.project.video)?,
        native::path(&request.project.installation.root)?]);
    protected.extend(request.project.tool_directories.iter().map(native::path).collect::<Result<Vec<_>,_>>()?);
    let mut resume_pin=None;let mut native_run=None;
    if let Some(resume)=&request.resume{
        resume.plan.require_current(token)?;
        if resume.plan.native.provider!=provider||resume.plan.native.descriptor!=descriptor
            ||resume.plan.native.sources!=vec![selected.preview.source.clone()]{
            return Err(error(Code::StalePlan,"resume plan does not select this installed provider/source"));
        }
        let run=native::path(&resume.native_run_directory)?;
        let owner_root=native::path(&resume.plan.native.request.run_directory)?;
        if run==owner_root||!run.starts_with(&owner_root)||run.canonicalize().ok().as_deref()!=Some(run.as_path()){
            return Err(error(Code::InvalidInput,"exact current native run below the selected Flow run required"));
        }
        protected.extend([owner_root,native::path(&resume.plan.preparation.directory)?]);
        resume_pin=Some(native::managed::owner_packet_for_preflight(&resume.plan.preparation,&selected.owner,token)?);
        native_run=Some(run);
    }
    if protected.iter().any(|path|overlap(&root,path)){
        return Err(error(Code::InvalidInput,"preflight output overlaps protected input/cache/tools or reserved workspace"));
    }
    create(&root)?;
    let result=(||{
        command::write_document(&root.join("owner-request.json"),&selected.owner)?;
        let owner_request=FilePin::observe(&NativePath::from_path(&root.join("owner-request.json")),262_144,token)?;
        let owner_file=root.join("owner-request.json");
        let prospective_run=native::path(&request.project.workspace)?;
        let inputs=native::preflight::Inputs{provider:&provider,owner_request:&owner_file,
            prospective_run:&prospective_run,evidence:&root,
            tool_directories:&request.project.tool_directories,source_capture_bytes:request.source_capture_bytes,
            owner_preparation:resume_pin.as_ref().map(|(path,sha)|(path.as_path(),sha.as_str())),native_run:native_run.as_deref()};
        let maximum=request.project.limits.timeout_ms;
        let invoke=|phase|native::preflight::invoke(&inputs,phase,remaining_ms(started,maximum,token)?,token);
        let description=invoke(native::preflight::Phase::Contract)?;
        let running=description.result;
        let expected:Value=command::strict_json::decode(&command::read_document(&native::path(&descriptor.path)?,16_777_216)?,16_777_216)?;
        if running!=expected{return Err(error(Code::StalePlan,"running owner descriptor differs from installed exact bytes"));}
        let required=["managed-source-resource-review-v1","managed-cache-demand-v1","read-only-source-compatibility-v1"];
        let schemas=running["schemas"].as_array().ok_or_else(||refuse("owner schema inventory missing"))?;
        if required.iter().any(|name|!schemas.iter().any(|schema|schema["name"]==*name))
            ||(request.project.aniflow_configuration.get("upscale_target").is_some_and(|v|!v.is_null())
                &&!schemas.iter().any(|schema|schema["name"]=="music-video-target-bypass-mode-v1"))
            ||(resume_pin.is_some()&&!temporal_selected(&request.project.aniflow_configuration)
                &&!schemas.iter().any(|schema|schema["name"]==if native::managed::spatial::is_cpu(&request.project.aniflow_configuration){
                    "managed-cpu-resume-resource-review-v1"
                }else{"managed-resume-resource-review-v1"})){
            return Err(error(Code::Unavailable,"selected provider lacks current preflight contracts; select a matching reviewed cohort"));
        }
        let tool_observation=invoke(native::preflight::Phase::Doctor)?;
        let tools=tool_observation.result;
        let mut state="unavailable";let mut profile=None;let mut resource=None;let mut retained=None;let mut media_inspected=false;
        let mut findings=vec![];let mut target_geometry=None;
        if let Some(rows)=tools["tools"].as_array(){
            for tool in rows{
                if tool["state"]!="compatible"&&findings.len()<32{
                    findings.push(Finding{phase:"doctor".into(),severity:"blocker".into(),
                        detail:tool["diagnostic"].as_str().unwrap_or("Mandatory tool unavailable").chars().take(512).collect(),
                        next_action:"Select current exact FFmpeg/ffprobe8.0.1 files, then repeat preflight in a new private output.".into()});
                }
            }
        }
        if doctor(&tools)?{
            let tool=|role:&str|tools["tools"].as_array().and_then(|rows|rows.iter().find(|row|row["role"]==role))
                .ok_or_else(||refuse("owner tool observation missing"));
            for role in ["ffmpeg","ffprobe"]{
                let entry=tool(role)?;let selected_path=absolute_value(&request.project.aniflow_configuration[role])?;
                let actual=FilePin::observe(&NativePath::from_path(&selected_path),536_870_912,token)?;
                if entry["state"]!="compatible"||entry["observed_version"]!="8.0.1"
                    ||entry["pin"]["executable"]!=utf8(&selected_path)?||entry["pin"]["sha256"]!=actual.sha256||entry["pin"]["version"]!="8.0.1"{
                    return Err(refuse("mandatory owner tool report does not bind the selected current file/version"));
                }
            }
            let probe=tool("ffprobe")?["pin"].clone();
            let observed=invoke(native::preflight::Phase::Compatibility)?;media_inspected=true;
            notes(&mut findings,"compatibility",&observed.result["diagnostics"]);
            if compatibility(&observed.result,&selected.preview.source,&probe)?{
                if temporal_selected(&request.project.aniflow_configuration)&&!temporal_contracts(schemas,resume_pin.is_some()){
                    // An older pinned provider keeps its bounded source observations;
                    // it cannot gain new cost capabilities from current Flow source.
                    state="unavailable";
                    if findings.len()<32{findings.push(Finding{phase:"resources".into(),severity:"warning".into(),
                        detail:"The selected pinned provider lacks complete temporal fresh/cache or remaining contracts; no partial temporal cost is inferred.".into(),
                        next_action:"Retain this evidence and select a matching reviewed Aniflow cohort with temporal resource contracts before repeating preflight.".into()});}
                }else{
                let capacity=invoke(native::preflight::Phase::Resources)?;
                let temporal=temporal_selected(&request.project.aniflow_configuration);
                let blocked=if temporal{temporal_resources(&capacity.result,&selected.preview.source,&probe,&observed.result,&request.project.aniflow_configuration)?}
                    else{resources(&capacity.result,&selected.preview.source,&probe,&observed.result,&request.project.aniflow_configuration)?};
                state=if blocked{"blocked"}else{"pending_native_checks"};
                let spatial=if temporal{&capacity.result["spatial"]}else{&capacity.result};
                notes(&mut findings,"resources",&spatial["native_policy"]["findings"]);
                notes(&mut findings,"resources",&spatial["inspection"]["advice"]["findings"]);
                if temporal{
                    notes(&mut findings,"temporal",&capacity.result["temporal"]["findings"]);
                    notes(&mut findings,"temporal_cache",&capacity.result["findings"]);
                }
                target_geometry=target_summary(&spatial["inspection"]["storage"]["selected"]["target_geometry"])?;
                resource=Some(capacity.envelope);
                if resume_pin.is_some(){
                    let remaining=invoke(native::preflight::Phase::Remaining)?;
                    if remaining.result["preparation_receipt_sha256"]!=resume_pin.as_ref().map(|(_,sha)|sha.as_str()).unwrap_or("")
                        ||remaining.result["configuration_sha256"]!=request.resume.as_ref().expect("selected resume").plan.native.configuration.sha256{
                        return Err(refuse("remaining owner result does not bind the exact retained preparation/configuration"));
                    }
                    if self::remaining(&remaining.result,&request.project.aniflow_configuration)?{state="blocked";}
                    if temporal{
                        let plan=&request.resume.as_ref().expect("selected resume").plan;
                        plan.native.configuration.current(131_072,token)?;
                        let frozen:Value=command::strict_json::decode(&command::read_document(&native::path(&plan.native.configuration.path)?,131_072)?,131_072)?;
                        if remaining.result["temporal_configuration_sha256"]!=hash(&frozen["recipe"]["interpolation_run"])?{
                            return Err(refuse("remaining report does not bind the retained native RIFE configuration"));
                        }
                    }
                    retained=Some(remaining.envelope);
                }
                }
            }else{state="blocked";}
            profile=Some(observed.envelope);
        }
        for pin in std::iter::once(&description.envelope).chain(std::iter::once(&tool_observation.envelope))
            .chain(profile.iter()).chain(resource.iter()).chain(retained.iter()){
            pin.current(16_777_216,token)?;
        }
        owner_request.current(262_144,token)?;provider.current(536_870_912,token)?;descriptor.current(16_777_216,token)?;
        selected.preview.source.current(request.project.limits.max_input_bytes,token)?;
        if hash(&draft(&request.project,token)?.preview)?!=hash(&selected.preview)?{
            return Err(error(Code::StalePlan,"project selection changed during preflight"));
        }
        remaining_ms(started,maximum,token)?;
        let report=Report{schema_version:REPORT_SCHEMA.into(),project_sha256:selected.preview.project_sha256.clone(),
            directory:NativePath::from_path(&root),owner_request,provider:provider.clone(),descriptor:descriptor.clone(),
            source:selected.preview.source.clone(),state:state.into(),contract_observation:description.envelope,doctor:tool_observation.envelope,
            compatibility:profile,resources:resource,remaining:retained,findings,target_geometry,
            elapsed_milliseconds:u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            maximum_elapsed_milliseconds:maximum,source_capture_bytes_per_phase:request.source_capture_bytes,
            provider_invoked:true,media_inspected,ready_to_process:false,media_processing_performed:false,
            acquisition_performed:false,approvals_generated:false,native_qualified:false,
            effect_basis:"fixed owner commands and current pins; trusted-unconfined effects are declarations, not OS isolation or publisher/native qualification".into()};
        command::write_document(&root.join("preflight.json"),&report)?;
        Ok(report)
    })();
    result.map_err(|mut error:Error|{error.recovery_directory=Some(NativePath::from_path(&root));error})
}

#[cfg(test)]
mod tests{
    use super::*;
    fn source()->FilePin{FilePin{path:NativePath::from_path(Path::new("/selected/source.mp4")),sha256:"a".repeat(64),byte_count:9}}
    fn probe()->Value{json!({"executable":"/selected/ffprobe","version":"8.0.1","sha256":"b".repeat(64)})}
    fn compatible()->Value{json!({"schema":"aniflow.read-only-source-compatibility/v1","state":"profile_observed",
        "ffprobe":probe(),"observation":{"source_sha256":"a".repeat(64),"source_byte_count":9,
            "ffprobe_sha256":"b".repeat(64),"width":16,"height":16,"frame_count":2},
        "decoded_pcm_acceptance_performed":false,"source_snapshot_created":false,"conversion_performed":false,
        "processing_authorized":false,"native_qualified":false})}
    #[test]fn success_does_not_replace_source_or_effect_checks(){
        let mut value=compatible();assert!(compatibility(&value,&source(),&probe()).unwrap());
        value["observation"]["source_sha256"]=json!("c".repeat(64));assert!(compatibility(&value,&source(),&probe()).is_err());
        let mut value=compatible();value["native_qualified"]=json!(true);assert!(compatibility(&value,&source(),&probe()).is_err());
        let mut value=compatible();value["ffprobe"]["sha256"]=json!("c".repeat(64));assert!(compatibility(&value,&source(),&probe()).is_err());
    }
    #[test]fn ambiguous_tool_roles_and_fabricated_target_success_refuse(){
        let value=json!({"schema":"aniflow.managed-source-prerequisites/v1","source_probed":false,"gpu_observed":false,
            "acquisition_performed":false,"application_outputs_created":false,"native_qualified":false,
            "all_tools_compatible":true,"tools":[{"role":"ffprobe"},{"role":"ffprobe"}]});
        assert!(doctor(&value).is_err());
        assert!(target_summary(&json!({"status":"ready","effective_width":16,"effective_height":16,"output_scale":null})).is_err());
        assert!(target_summary(&json!({"status":"execute","effective_width":16,"effective_height":16,"output_scale":null})).is_err());
    }
    #[test]fn private_summary_is_bounded_for_unicode_owner_notes(){
        let rows=json!([{"message":"曲".repeat(5000),"next_action":"x".repeat(5000),"severity":"warning"}]);
        let mut findings=vec![];for _ in 0..40{notes(&mut findings,"resources",&rows);}
        assert_eq!(findings.len(),32);
        assert!(findings.iter().all(|n|n.detail.chars().count()<=512&&n.next_action.chars().count()<=512));
    }

    #[test]fn cpu_resource_reports_cannot_substitute_vulkan_or_claim_a_gpu(){
        let settings=json!({"spatial_backend":{"backend":"cpu_realesrgan","tile_size":96}});
        let report=json!({"native_policy":{"spatial_backend":"cpu_realesrgan","selected_gpu_id":null,"selected_tile_size":96},
            "inspection":{"storage":{"operator":{"schema":"aniflow.cpu-operator-preflight-report/v1"},"selected":{"backend":"cpu"}}}});
        assert!(spatial_matches(&report,&settings).is_ok());
        let mut altered=report.clone();altered["native_policy"]["selected_gpu_id"]=json!(0);assert!(spatial_matches(&altered,&settings).is_err());
        let mut altered=report.clone();altered["inspection"]["storage"]["operator"]["schema"]=json!("aniflow.upscayl-operator-preflight-report/v1");
        assert!(spatial_matches(&altered,&settings).is_err());
        let mut altered=report.clone();altered["native_policy"]["selected_tile_size"]=json!(64);assert!(spatial_matches(&altered,&settings).is_err());
        assert!(spatial_matches(&report,&json!({})).is_err());
    }

    #[test]fn cpu_bypass_requires_observed_target_and_empty_neural_roles(){
        let settings=json!({"spatial_backend":{"backend":"cpu_realesrgan"},"upscale_target":{"mode":"exact"}});
        let storage=json!({"selected":{"backend":"target_bypass_no_neural_selection","roles":[],
            "target_geometry":{"status":"already_target","output_scale":null}}});
        assert!(cpu_storage_selection(&storage,&settings));
        assert!(!cpu_storage_selection(&storage,&json!({"spatial_backend":{"backend":"cpu_realesrgan"}})));
        let mut changed=storage.clone();changed["selected"]["target_geometry"]["status"]=json!("execute");assert!(!cpu_storage_selection(&changed,&settings));
        let mut changed=storage.clone();changed["selected"]["target_geometry"]["output_scale"]=json!(2);assert!(!cpu_storage_selection(&changed,&settings));
        let mut changed=storage;changed["selected"]["roles"]=json!([{"role":"runtime"}]);assert!(!cpu_storage_selection(&changed,&settings));
    }
    #[test]fn remaining_families_cannot_cross_backends_or_hide_missing_capacity(){
        let settings=json!({"spatial_backend":{"backend":"cpu_realesrgan"}});
        let mut report=json!({"schema":"aniflow.managed-cpu-resume-resource-review/v1",
            "processing_authorized":false,"output_reuse_authorized":false,"cleanup_authority":false,"native_qualified":false,
            "remaining":{"schema":"aniflow.cpu-storage-remaining-report/v1","processing_authorized":false,"native_qualified":false},
            "native_resources":{"schema":"aniflow.cpu-resource-report/v1","native_qualified":false},
            "capacity_comparison":{"schema":"aniflow.filesystem-storage-comparison/v1","processing_authorized":false,"all_placements_observed":true,"filesystems":[{"planning_fits":true}]}});
        assert!(!remaining(&report,&settings).unwrap());assert!(remaining(&report,&json!({})).is_err());
        report["capacity_comparison"]["all_placements_observed"]=json!(false);assert!(remaining(&report,&settings).unwrap());
        report["remaining"]["schema"]=json!("aniflow.upscayl-storage-remaining-report/v1");assert!(remaining(&report,&settings).is_err());
        assert!(!temporal_selected(&json!({})));assert!(!temporal_selected(&json!({"interpolation":null})));
        assert!(temporal_selected(&json!({"interpolation":{"schema":"aniflow.managed-rife/v1"}})));
    }

    fn temporal_settings()->Value{json!({"output_scale":2,"spatial_backend":{"backend":"cpu_realesrgan"},
        "tools":{"cache_directory":"/spatial-cache"},
        "interpolation":{"tools":{"cache_directory":"/rife-cache"},"device_id":-1}})}
    fn cache_fixture()->Value{
        let review=|path:&str|json!({"schema":"aniflow.managed-cache-demand/v1","cache_directory":path,
            "preparation_approval_required":true,"acquisition_performed":false,"cleanup_authority":false,"reservation":false});
        json!({"schema":"aniflow.managed-temporal-cache-demand/v1","selections_reobserved":true,
            "existing_occupancy_subtracted":false,"allocated_blocks_measured":false,"acquisition_performed":false,
            "cleanup_authority":false,"reservation":false,
            "caches":[{"role":"spatial","review":review("/spatial-cache")},{"role":"temporal","review":review("/rife-cache")}]})
    }
    fn temporal_fixture()->Value{
        let observed=compatible()["observation"].clone();
        json!({"schema":"aniflow.managed-temporal-resource-review/v1","configuration_sha256":"d".repeat(64),
            "processing_authorized":false,"output_reuse_authorized":false,"configuration_changed":false,"native_qualified":false,
            "spatial":{"schema":"aniflow.managed-source-resource-review/v1","processing_authorized":false,
                "output_reuse_authorized":false,"configuration_changed":false,"native_qualified":false,
                "native_policy":{"configuration_sha256":"d".repeat(64),"spatial_backend":"cpu_realesrgan",
                    "selected_gpu_id":null,"selected_tile_size":64,"findings":[]},
                "inspection":{"storage":{"configuration_sha256":"d".repeat(64),"acquisition_performed":false,
                    "processing_authorized":false,"application_outputs_created":false,"native_qualified":false,
                    "selected":{"backend":"cpu","target_geometry":null},
                    "operator":{"schema":"aniflow.cpu-operator-preflight-report/v1","source_observation":observed}},
                    "advice":{"configuration_sha256":"d".repeat(64),"findings":[]}}},
            "temporal":{"schema":"aniflow.managed-temporal-resource-policy/v1","configuration_sha256":"d".repeat(64),
                "current_frames_observed":false,"measured_host_memory":false,"processing_authorized":false,
                "native_qualified":false,"original_clock_admission_deferred":true,"findings":[],
                "allowance":{"schema":"aniflow.rife-storage-allowance/v1","selected_device_id":-1,
                    "source_frame_count":2,"output_frame_count":4,"width":32,"height":32,"declared_child_additional_bytes":128,
                    "minimum_reservation_fits_selected_limit":true,
                    "actual_clock_validated":false,"files_observed":false,"memory_measured":false,
                    "processing_authorized":false,"native_qualified":false,"resources":{"memory_limit_enforced":false}}},
            "managed_cache_composition_complete":true,"managed_caches":cache_fixture(),"findings":[],
            "capacity_comparison":{"schema":"aniflow.filesystem-storage-comparison/v2","processing_authorized":false,
                "all_placements_observed":true,"filesystems":[{"planning_fits":true}]}})
    }
    #[test]fn complete_temporal_binding_does_not_accept_changed_source_device_geometry_or_cache(){
        let v=temporal_fixture();let settings=temporal_settings();
        assert!(!temporal_resources(&v,&source(),&probe(),&compatible(),&settings).unwrap());
        for(pointer,replacement)in [
            ("/temporal/allowance/output_frame_count",json!(2)),
            ("/temporal/allowance/width",json!(16)),
            ("/temporal/allowance/selected_device_id",json!(0)),
            ("/temporal/configuration_sha256",json!("e".repeat(64))),
            ("/managed_caches/caches/1/review/cache_directory",json!("/other-cache")),
            ("/spatial/inspection/storage/operator/source_observation/source_sha256",json!("c".repeat(64))),
            ("/temporal/allowance/processing_authorized",json!(true))]{
            let mut changed=v.clone();*changed.pointer_mut(pointer).unwrap()=replacement;
            assert!(temporal_resources(&changed,&source(),&probe(),&compatible(),&settings).is_err());
        }
        let mut pending=v.clone();pending["temporal"]["allowance"]=Value::Null;
        assert!(temporal_resources(&pending,&source(),&probe(),&compatible(),&settings).unwrap());
        let mut pending=v;pending["managed_cache_composition_complete"]=json!(false);
        assert!(temporal_resources(&pending,&source(),&probe(),&compatible(),&settings).unwrap());
    }
    #[test]fn old_provider_inventory_cannot_gain_new_temporal_or_resume_capability(){
        let mut rows=vec![json!({"name":"managed-source-resource-review-v1"})];assert!(!temporal_contracts(&rows,false));
        rows.extend(["managed-temporal-resource-review-v1","managed-temporal-cache-demand-v1","rife-storage-allowance-v1",
            "filesystem-storage-observation-v2","filesystem-storage-comparison-v2"].into_iter().map(|name|json!({"name":name})));
        assert!(temporal_contracts(&rows,false));assert!(!temporal_contracts(&rows,true));
        rows.push(json!({"name":"managed-temporal-resume-resource-review-v1"}));assert!(temporal_contracts(&rows,true));
    }

}
