//! Separate preparation effects and exact owner readback before ordinary native planning.
//! This adapter never upgrades a source candidate into a qualified release.
use super::*;
pub(crate) mod spatial;
pub const REQUEST_SCHEMA:&str="flow.managed-source-preparation-request/v1";
pub const PLAN_SCHEMA:&str="flow.managed-source-preparation-plan/v1";
pub const PROFILE:&str="managed-source-preparation-v1";
const CONTRACT:&str="aniflow.release-contract/v1";
const EVIDENCE:&str="operator_pinned_source_candidate; publication_and_qualification_not_established";

#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema_version:String,pub cohort:NativePath,pub cohort_sha256:String,
    pub source_row_id:String,pub preparation_row_id:String,
    pub provider_executable:NativePath,pub release_descriptor:NativePath,
    pub source:NativePath,pub owner_request:NativePath,
    pub workspace:NativePath,pub run_directory:NativePath,
    pub tool_directories:Vec<NativePath>,pub limits:Limits,
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self,Error>{
        if bytes.len()>262_144{return Err(error(Code::InvalidInput,"managed preparation request bound"));}
        let value:Self=command::strict_json::decode(bytes,262_144)?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<(),Error>{
        self.limits.validate()?;
        if self.schema_version!=REQUEST_SCHEMA||!release_cohort::is_digest(&self.cohort_sha256)
            ||self.source_row_id.is_empty()||self.source_row_id.len()>4096
            ||self.preparation_row_id.is_empty()||self.preparation_row_id.len()>4096
            ||self.source_row_id==self.preparation_row_id||self.tool_directories.len()>32 {
            return Err(error(Code::InvalidInput,"managed preparation identity or bounds"));
        }
        let workspace=path(&self.workspace)?;let run=path(&self.run_directory)?;
        if workspace.starts_with(&run)||run.starts_with(&workspace){
            return Err(error(Code::InvalidInput,"preparation and media run must be disjoint"));
        }
        for selected in [&self.cohort,&self.provider_executable,&self.release_descriptor,&self.source,&self.owner_request]
            .into_iter().chain(self.tool_directories.iter()) {
            let selected=path(selected)?;
            if selected.starts_with(&workspace)||workspace.starts_with(&selected)
                ||selected.starts_with(&run)||run.starts_with(&selected) {
                return Err(error(Code::InvalidInput,"preparation or run overlaps selected inputs/tools"));
            }
        }
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema_version:String,pub plan_sha256:String,pub request:Request,
    pub source_row:Row,pub preparation_row:Row,pub source:FilePin,
    pub provider:FilePin,pub descriptor:FilePin,pub owner_request:FilePin,
    pub download_selected:bool,pub release_evidence:String,
}
impl Plan {
    pub fn from_json_slice(bytes:&[u8])->Result<Self,Error>{
        if bytes.len() as u64>MAX_DOCUMENT{return Err(error(Code::InvalidInput,"managed plan bound"));}
        let value:Self=command::strict_json::decode(bytes,16_777_216)?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<(),Error>{
        self.request.validate()?;let mut unsigned=self.clone();unsigned.plan_sha256.clear();
        if self.schema_version!=PLAN_SCHEMA||digest(&unsigned)?!=self.plan_sha256
            ||self.release_evidence!=EVIDENCE
            ||self.source.path!=self.request.source||self.provider.path!=self.request.provider_executable
            ||self.descriptor.path!=self.request.release_descriptor||self.owner_request.path!=self.request.owner_request
            ||self.source_row.id!=self.request.source_row_id||self.preparation_row.id!=self.request.preparation_row_id {
            return Err(error(Code::StalePlan,"managed plan subject changed"));
        }
        rows(&self.source_row,&self.preparation_row,self.download_selected)?;
        for pin in [&self.source,&self.provider,&self.descriptor,&self.owner_request] {
            if !release_cohort::is_digest(&pin.sha256)||pin.byte_count==0{return Err(error(Code::InvalidInput,"managed preparation file pin"));}
        }
        if self.source_row.artifact.as_ref().is_none_or(|a|a.sha256!=self.provider.sha256||a.byte_count!=self.provider.byte_count)
            ||[&self.source_row,&self.preparation_row].iter().any(|r|!r.contracts.iter().any(|c|c.identifier==CONTRACT&&c.sha256==self.descriptor.sha256)) {
            return Err(error(Code::Unavailable,"preparation executable/descriptor differ from both cohort rows"));
        }
        Ok(())
    }
    pub fn require_current(&self,token:&dyn CancellationSignal)->Result<(),Error>{
        self.validate()?;let current=observe(&self.request,token)?;
        if current!=*self{return Err(error(Code::StalePlan,"managed preparation inputs, effects or dependencies changed"));}
        Ok(())
    }
}
fn rows(source:&Row,preparation:&Row,download:bool)->Result<(),Error>{
    for row in [source,preparation] {
        if row.tool!=Tool::Aniflow||row.interface!=Interface::FlowRoute
            ||row.implementation!=release_cohort::Implementation::Implemented
            ||Some(row.target.as_str())!=host_target() {
            return Err(error(Code::Unavailable,"managed preparation requires implemented same-host Aniflow rows"));
        }
    }
    let required=["read_originals","write_new_outputs","write_managed_cache","retain_managed_packages","direct_provider","trusted_unconfined"];
    if source.profile!="music-video-source-v1"||!validate_effects(source)||preparation.profile!=PROFILE
        ||source.artifact!=preparation.artifact||source.contracts!=preparation.contracts
        ||required.iter().any(|effect|!preparation.effects.iter().any(|e|e.as_str()==*effect))
        ||preparation.effects.iter().any(|e|!required.contains(&e.as_str())&&e!="download_verified_managed_assets")
        ||download&&!preparation.effects.iter().any(|e|e=="download_verified_managed_assets") {
        return Err(error(Code::InvalidInput,"separate exact managed effects and a shared physical Aniflow artifact are required"));
    }
    Ok(())
}
fn absolute_string(value:&Value)->Result<PathBuf,Error>{
    let value=value.as_str().ok_or_else(||error(Code::InvalidInput,"explicit absolute managed path required"))?;
    let p=PathBuf::from(value);path(&NativePath::from_path(&p))?;Ok(p)
}
fn owner_selection(request:&Request)->Result<bool,Error>{
    let bytes=command::read_document(&path(&request.owner_request)?,262_144)?;
    let owner:Value=command::strict_json::decode(&bytes,262_144)?;
    if owner["schema"]!="aniflow.managed-source-preparation-request/v1"
        ||owner["configuration"]["schema"]!="aniflow.managed-music-video/v1"
        ||absolute_string(&owner["source_video"])?!=path(&request.source)?
        ||owner.as_object().is_none_or(|o|o.keys().any(|k|!["schema","source_video","configuration","allow_download"].contains(&k.as_str()))) {
        return Err(error(Code::InvalidInput,"owner request must select exactly this source and managed family"));
    }
    let download=match owner.get("allow_download"){None=>false,Some(v)=>v.as_bool().ok_or_else(||error(Code::InvalidInput,"explicit boolean acquisition selection required"))?};
    let mut protected=vec![absolute_string(&owner["configuration"]["tools"]["cache_directory"])?];
    protected.extend(spatial::protected(&owner["configuration"])?);
    if let Some(rife)=owner["configuration"].get("interpolation").filter(|v|!v.is_null()) {
        protected.push(absolute_string(&rife["tools"]["cache_directory"])?);
    }
    for cache in protected {
        for reserved in [&request.workspace,&request.run_directory,&request.source,&request.owner_request] {
            let reserved=path(reserved)?;
            if cache.starts_with(&reserved)||reserved.starts_with(&cache){return Err(error(Code::InvalidInput,"managed cache must be explicit and disjoint from source/control/output"));}
        }
    }
    Ok(download)
}
fn observe(request:&Request,token:&dyn CancellationSignal)->Result<Plan,Error>{
    request.validate()?;cancelled(token)?;
    for root in [&request.workspace,&request.run_directory] {
        directory(path(root)?.parent().ok_or_else(||error(Code::InvalidInput,"existing preparation/output parent required"))?)?;
    }
    for selected in &request.tool_directories {directory(&path(selected)?)?;}
    let cohort_bytes=command::read_document(&path(&request.cohort)?,1_048_576)?;
    if release_cohort::sha256(&cohort_bytes)!=request.cohort_sha256{return Err(error(Code::StalePlan,"exact cohort digest required"));}
    let cohort=Cohort::from_json_slice(&cohort_bytes).map_err(cohort_error)?;
    if cohort.flow_version!=env!("CARGO_PKG_VERSION"){return Err(error(Code::Unavailable,"cohort Flow version differs"));}
    let select=|id:&str|cohort.rows.iter().find(|r|r.id==id).cloned().ok_or_else(||error(Code::Unavailable,"selected managed cohort row absent"));
    let source_row=select(&request.source_row_id)?;let preparation_row=select(&request.preparation_row_id)?;
    let download_selected=owner_selection(request)?;rows(&source_row,&preparation_row,download_selected)?;
    let descriptor=FilePin::observe(&request.release_descriptor,MAX_DOCUMENT,token)?;
    let description:Value=serde_json::from_slice(&command::read_document(&path(&request.release_descriptor)?,MAX_DOCUMENT)?)
        .map_err(|_|error(Code::InvalidInput,"Aniflow descriptor JSON required"))?;
    if description["schema_version"]!=CONTRACT||description["tool"]!="aniflow"
        ||source_row.artifact.as_ref().is_none_or(|a|description["version"]!=a.version)
        ||[PROFILE,"music-video-source-v1"].iter().any(|id|!description["profiles"].as_array().is_some_and(|p|p.iter().any(|p|p["id"]==*id&&p["source_mutation"]==false))) {
        return Err(error(Code::Unavailable,"pinned descriptor lacks the selected preparation and source profiles"));
    }
    let mut value=Plan {
        schema_version:PLAN_SCHEMA.into(),plan_sha256:String::new(),request:request.clone(),
        source_row,preparation_row,source:FilePin::observe(&request.source,request.limits.max_input_bytes,token)?,
        provider:FilePin::observe(&request.provider_executable,536_870_912,token)?,
        descriptor,owner_request:FilePin::observe(&request.owner_request,262_144,token)?,
        download_selected,release_evidence:EVIDENCE.into(),
    };
    value.plan_sha256=digest(&value)?;value.validate()?;Ok(value)
}
/// Reads pins and declarations only. It neither launches a provider nor creates a directory.
pub fn prepare(request:&Request,token:&dyn CancellationSignal)->Result<Plan,Error>{
    let plan=observe(request,token)?;
    for root in [&request.workspace,&request.run_directory] {
        if fs::symlink_metadata(path(root)?).is_ok(){return Err(error(Code::RecoveryRequired,"fresh preparation and media run required"));}
    }
    plan.require_current(token)?;Ok(plan)
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    pub schema_version:String,pub plan_sha256:String,pub approved_by:String,
    pub trusted_unconfined:bool,pub unqualified_candidate:bool,pub allow_managed_download:bool,
}
impl Approval {
    fn validate(&self,plan:&Plan)->Result<(),Error>{
        if self.schema_version!="flow.managed-source-preparation-approval/v1"||self.plan_sha256!=plan.plan_sha256
            ||self.approved_by.is_empty()||self.approved_by.len()>256||self.approved_by.chars().any(char::is_control)
            ||!self.trusted_unconfined||!self.unqualified_candidate||self.allow_managed_download!=plan.download_selected {
            return Err(error(Code::ApprovalRequired,"exact managed effects approval required; download authority is separate from media processing"));
        }
        Ok(())
    }
}
pub fn approve(plan:&Plan,approved_by:String,trusted_unconfined:bool,unqualified_candidate:bool,allow_managed_download:bool)->Result<Approval,Error>{
    plan.validate()?;let value=Approval{schema_version:"flow.managed-source-preparation-approval/v1".into(),plan_sha256:plan.plan_sha256.clone(),approved_by,trusted_unconfined,unqualified_candidate,allow_managed_download};
    value.validate(plan)?;Ok(value)
}
pub fn save_document<T:Serialize>(plan:&Plan,output:&Path,value:&T)->Result<(),Error>{
    plan.validate()?;let output=command::absolute(output)?;
    for selected in [&plan.request.workspace,&plan.request.run_directory,&plan.request.source,&plan.request.owner_request,
        &plan.request.cohort,&plan.request.provider_executable,&plan.request.release_descriptor].into_iter().chain(plan.request.tool_directories.iter()){
        let selected=path(selected)?;
        if output.starts_with(&selected)||selected.starts_with(&output){return Err(error(Code::InvalidInput,"saved managed document overlaps selected input or reserved tree"));}
    }
    write(&output,value)
}
fn invoke(plan:&Plan,args:&[OsString],command:&str,started:Instant,evidence:Option<(&Path,&str)>,token:&dyn CancellationSignal)->Result<Value,Error>{
    plan.require_current(token)?;
    let elapsed=u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let remaining=plan.request.limits.timeout_ms.checked_sub(elapsed).filter(|v|*v>0)
        .ok_or_else(||error(Code::RecoveryRequired,"managed operation deadline exceeded; preserve retained state"))?;
    let mut environment=vec![];
    if !plan.request.tool_directories.is_empty(){
        environment.push((OsString::from("PATH"),std::env::join_paths(plan.request.tool_directories.iter().map(path).collect::<Result<Vec<_>,_>>()?)
            .map_err(|_|error(Code::InvalidInput,"managed tool PATH encoding"))?));
    }
    let captured=crate::runner::capture_native(&path(&plan.provider.path)?,args,&environment,remaining,MAX_DOCUMENT,65_536,token)
        .map_err(|e|match e{crate::runner::ProcessRunnerError::Cancelled{..}=>error(Code::Cancelled,"managed direct child cancelled; preserve packet/cache"),_=>error(Code::RecoveryRequired,"managed provider refused or exceeded bounds; preserve packet/cache")})?;
    if let Some((root,label))=evidence {
        write_bytes(&root.join(format!("{label}.stdout.json")),&captured.stdout)?;
        write_bytes(&root.join(format!("{label}.stderr")),&captured.stderr)?;
        write(&root.join(format!("{label}.exit.json")),&serde_json::json!({"code":captured.code}))?;
    }
    plan.require_current(token)?;aniflow::decode_capture(&captured,command)
}
fn owner_args(operation:&str)->Vec<OsString>{
    ["--output","json","video","prepare-source",operation].into_iter().map(OsString::from).collect()
}
fn packet_root(plan:&Plan)->Result<PathBuf,Error>{Ok(path(&plan.request.workspace)?.join("native"))}
fn owner_report(plan:&Plan,value:&Value,token:&dyn CancellationSignal)->Result<(FilePin,FilePin),Error>{
    let root=packet_root(plan)?;
    let native_path=|v:&Value|absolute_string(v).map_err(|_|error(Code::ProviderRefused,"native preparation locator missing"));
    if value["schema"]!="aniflow.managed-source-preparation-status/v1"
        ||native_path(&value["artifact"]["directory"])?!=root
        ||!value["artifact"]["receipt_sha256"].as_str().is_some_and(release_cohort::is_digest)
        ||value["state"]!="prepared_unqualified"||value["current_bytes_observed"]!=true
        ||value["media_processing_performed"]!=false||value["native_qualified"]!=false
        ||native_path(&value["source"]["path"])?!=path(&plan.source.path)?
        ||value["source"]["sha256"]!=plan.source.sha256||value["source"]["byte_count"]!=plan.source.byte_count
        ||!value["request_sha256"].as_str().is_some_and(release_cohort::is_digest){
        return Err(error(Code::ProviderRefused,"native preparation status is not current exact unqualified source preparation"));
    }
    let mut pins=vec![];
    for (field,name,maximum) in [("configuration","configuration.json",131_072),("prepared","prepared.json",2_097_152)] {
        if native_path(&value[field]["path"])?!=root.join(name){return Err(error(Code::ProviderRefused,"native preparation member escaped its exact packet"));}
        let pin=FilePin::observe(&NativePath::from_path(&root.join(name)),maximum,token)?;
        if value[field]["sha256"]!=pin.sha256||value[field]["byte_count"]!=pin.byte_count{return Err(error(Code::StalePlan,"native preparation member bytes differ"));}
        pins.push(pin);
    }
    let config:Value=serde_json::from_slice(&command::read_document(&path(&pins[0].path)?,131_072)?)
        .map_err(|_|error(Code::ProviderRefused,"native configuration JSON malformed"))?;
    if config["schema"]!="aniflow.source-music-video-recipe/v1"||!config["extraction"].is_object()
        ||config["recipe"]["schema"]!="aniflow.music-video-recipe/v1" {
        return Err(error(Code::ProviderRefused,"preparation did not freeze the ordinary native source recipe"));
    }
    Ok((pins.remove(0),pins.remove(0)))
}
fn selection(plan:&Plan,configuration:&FilePin)->super::Request {
    super::Request{schema_version:super::REQUEST_SCHEMA.into(),cohort:plan.request.cohort.clone(),
        cohort_sha256:plan.request.cohort_sha256.clone(),row_id:plan.request.source_row_id.clone(),
        provider_executable:plan.provider.path.clone(),release_descriptor:plan.descriptor.path.clone(),
        inputs:vec![plan.source.path.clone()],configuration:configuration.path.clone(),run_directory:plan.request.run_directory.clone(),
        tool_directories:plan.request.tool_directories.clone(),limits:plan.request.limits.clone(),preparation:None}
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {pub directory:NativePath,pub receipt_sha256:String}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {schema_version:String,plan:Plan,approval:Approval,owner:Value,configuration:FilePin,prepared:FilePin,selection:super::Request}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub schema_version:String,pub artifact:Pin,pub source:FilePin,pub configuration:FilePin,pub prepared:FilePin,
    pub selection:super::Request,pub state:String,pub current_owner_readback:bool,pub native_qualified:bool,
}
fn read_status(pin:&Pin,started:Instant,token:&dyn CancellationSignal)->Result<Status,Error>{
    if !release_cohort::is_digest(&pin.receipt_sha256){return Err(error(Code::InvalidInput,"exact Flow preparation receipt digest required"));}
    let root=path(&pin.directory)?;directory(&root)?;
    let bytes=command::read_document(&root.join("receipt.json"),MAX_DOCUMENT)?;
    if release_cohort::sha256(&bytes)!=pin.receipt_sha256{return Err(error(Code::StalePlan,"Flow preparation receipt changed"));}
    let receipt:Receipt=command::strict_json::decode(&bytes,16_777_216).map_err(|_|error(Code::RecoveryRequired,"retained managed preparation receipt malformed"))?;
    receipt.plan.require_current(token)?;receipt.approval.validate(&receipt.plan)?;
    if receipt.schema_version!="flow.managed-source-preparation-receipt/v1"||path(&receipt.plan.request.workspace)?!=root {
        return Err(error(Code::StalePlan,"Flow preparation receipt scope differs"));
    }
    let expected=owner_report(&receipt.plan,&receipt.owner,token)?;
    if expected!=(receipt.configuration.clone(),receipt.prepared.clone())||selection(&receipt.plan,&expected.0)!=receipt.selection {
        return Err(error(Code::StalePlan,"retained configuration or native selection changed"));
    }
    let mut args=owner_args("status");args.extend(["--directory".into(),packet_root(&receipt.plan)?.into_os_string(),
        "--receipt-sha256".into(),receipt.owner["artifact"]["receipt_sha256"].as_str().ok_or_else(||error(Code::ProviderRefused,"owner marker missing"))?.into()]);
    let owner=invoke(&receipt.plan,&args,"video_prepare_source_status",started,None,token)?;
    owner_report(&receipt.plan,&owner,token)?;
    if canonical(&owner)?!=canonical(&receipt.owner)?||command::read_document(&root.join("receipt.json"),MAX_DOCUMENT)?!=bytes {
        return Err(error(Code::StalePlan,"current owner preparation readback or retained receipt changed"));
    }
    Ok(Status{schema_version:"flow.managed-source-preparation-status/v1".into(),artifact:pin.clone(),
        source:receipt.plan.source,configuration:receipt.configuration,prepared:receipt.prepared,selection:receipt.selection,
        state:"prepared_unqualified".into(),current_owner_readback:true,native_qualified:false})
}
/// Launches only the owner's selected dependency preparation and current status.
pub fn run(plan:&Plan,approval:&Approval,token:&dyn CancellationSignal)->Result<Status,Error>{
    approval.validate(plan)?;plan.require_current(token)?;let started=Instant::now();
    for root in [&plan.request.workspace,&plan.request.run_directory] {
        if fs::symlink_metadata(path(root)?).is_ok(){return Err(error(Code::RecoveryRequired,"fresh managed attempt required; do not overwrite retained state"));}
    }
    let root=path(&plan.request.workspace)?;create_directory(&root)?;let evidence=root.join("evidence");create_directory(&evidence)?;
    write(&root.join("plan.json"),plan)?;write(&root.join("approval.json"),approval)?;
    let description=invoke(plan,&["--output".into(),"json".into(),"release-contract".into()],"release_contract",started,Some((&evidence,"descriptor")),token)?;
    let selected:Value=serde_json::from_slice(&command::read_document(&path(&plan.descriptor.path)?,MAX_DOCUMENT)?).map_err(|_|error(Code::InvalidInput,"selected descriptor malformed"))?;
    if canonical(&description)?!=canonical(&selected)?{return Err(error(Code::StalePlan,"running provider descriptor differs from selected bytes"));}
    let mut args=owner_args("run");args.extend(["--request".into(),path(&plan.owner_request.path)?.into_os_string(),"--output-directory".into(),packet_root(plan)?.into_os_string()]);
    let owner=invoke(plan,&args,"video_prepare_source_run",started,Some((&evidence,"prepare")),token)?;
    let (configuration,prepared)=owner_report(plan,&owner,token)?;
    let receipt=Receipt{schema_version:"flow.managed-source-preparation-receipt/v1".into(),plan:plan.clone(),approval:approval.clone(),selection:selection(plan,&configuration),owner,configuration,prepared};
    write(&root.join("receipt.json"),&receipt)?;
    let marker=command::read_document(&root.join("receipt.json"),MAX_DOCUMENT)?;
    read_status(&Pin{directory:NativePath::from_path(&root),receipt_sha256:release_cohort::sha256(&marker)},started,token)
}
/// Rechecks the owner without acquiring, selecting defaults or processing video.
pub fn status(pin:&Pin,token:&dyn CancellationSignal)->Result<Status,Error>{read_status(pin,Instant::now(),token)}
/// Produces the ordinary native plan; media effects still require a distinct native approval.
pub fn bind(pin:&Pin,token:&dyn CancellationSignal)->Result<super::Plan,Error>{
    let status=status(pin,token)?;let plan=super::prepare(&status.selection,token)?;
    if plan.configuration!=status.configuration||plan.sources!=vec![status.source] {
        return Err(error(Code::StalePlan,"prepared source/configuration did not bind to the ordinary native plan"));
    }
    Ok(plan)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preparation_request_rejects_relative_and_overlapping_output_without_a_process(){
        let p=|s:&str|NativePath::from_path(Path::new(s));
        let mut request=Request{schema_version:REQUEST_SCHEMA.into(),cohort:p("/project/cohort.json"),cohort_sha256:"a".repeat(64),
            source_row_id:"source".into(),preparation_row_id:"prepare".into(),provider_executable:p("/tools/aniflow"),release_descriptor:p("/tools/descriptor.json"),
            source:p("/media/passionate.mp4"),owner_request:p("/project/request.json"),workspace:p("/project/preparation"),run_directory:p("/project/run"),
            tool_directories:vec![],limits:Limits::default()};
        assert!(request.validate().is_ok());
        request.run_directory=p("/project/preparation/run");assert!(request.validate().is_err());
        request.run_directory=p("relative");assert!(request.validate().is_err());
    }
    #[test]
    fn legacy_native_request_does_not_accept_the_managed_family(){
        assert!(super::super::Request::from_json_slice(br#"{"schema_version":"flow.managed-source-preparation-request/v1"}"#).is_err());
    }
}

#[cfg(test)]
#[path="managed_controls.rs"]
mod controls;

/// Project preflight reuses current owner readback and the exact retained input;
/// callers cannot substitute a new project selection for a retained preparation.
pub(crate) fn owner_packet_for_preflight(pin:&Pin,expected_owner:&Value,token:&dyn CancellationSignal)
    ->Result<(PathBuf,String),Error>{
    read_status(pin,Instant::now(),token)?;
    let root=path(&pin.directory)?;
    let bytes=command::read_document(&root.join("receipt.json"),MAX_DOCUMENT)?;
    if release_cohort::sha256(&bytes)!=pin.receipt_sha256{return Err(error(Code::StalePlan,"preparation marker changed"));}
    let receipt:Receipt=command::strict_json::decode(&bytes,16_777_216)?;
    let owner:Value=command::strict_json::decode(&command::read_document(&path(&receipt.plan.owner_request.path)?,262_144)?,262_144)?;
    if owner!=*expected_owner{return Err(error(Code::StalePlan,"project selection differs from the retained preparation"));}
    let sha=receipt.owner["artifact"]["receipt_sha256"].as_str()
        .filter(|sha|release_cohort::is_digest(sha)).ok_or_else(||error(Code::ProviderRefused,"exact owner marker missing"))?;
    receipt.plan.require_current(token)?;
    Ok((packet_root(&receipt.plan)?,sha.into()))
}
