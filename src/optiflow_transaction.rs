//! Qualified native transactions are separate from the immutable v0.1.1 adapter.
//! Optiflow owns filesystem comparison, mutation, journal and recovery semantics.
use crate::{CancellationSignal,command::{self,Code,Error},native::{self,FilePin},
    optiflow::NativePath,release_cohort::{self,Cohort,Interface,Row,Tool},
    release_evidence::{Admission,VerifiedEvidence}};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::{collections::BTreeSet,ffi::OsString,fs,path::{Path,PathBuf},time::Instant};
use base64::Engine;
pub mod finalization;
pub mod png;
pub const PROFILE:&str="exact-dedup-transaction-v0.2";
const MAX:u64=8_388_608;
const CONTRACTS:&[(&str,&str)]=&[
    ("execution-v1.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-v1.schema.json")),
    ("execution-mutation-v2.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-mutation-v2.schema.json")),
    ("execution-recovery-report-v3.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-recovery-report-v3.schema.json")),
    ("execution-recovery-event-v3.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-recovery-event-v3.schema.json")),
    ("execution-finalization-preview-v4.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-finalization-preview-v4.schema.json")),
    ("execution-finalization-authorization-v4.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-finalization-authorization-v4.schema.json")),
    ("execution-finalization-status-v4.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-finalization-status-v4.schema.json")),
    ("execution-finalization-event-v4.schema.json",include_str!("../schemas/provider-snapshots/optiflow/execution-finalization-event-v4.schema.json")),
];
pub(crate) fn error(code:Code,text:&str)->Error{Error{code,message:text.into(),recovery_directory:None}}
fn canonical<T:Serialize>(value:&T)->Result<Vec<u8>,Error>{
    serde_json::to_vec(&serde_json::to_value(value).map_err(|_|error(Code::InvalidInput,"transaction encoding"))?)
        .map_err(|_|error(Code::InvalidInput,"transaction encoding"))
}
pub(crate) fn sha<T:Serialize>(value:&T)->Result<String,Error>{Ok(release_cohort::sha256(&canonical(value)?))}
pub(crate) fn blake<T:Serialize>(value:&T)->Result<String,Error>{Ok(blake3::hash(&canonical(value)?).to_hex().to_string())}
pub(crate) fn read<T:for<'de>Deserialize<'de>>(file:&FilePin,maximum:u64,token:&dyn CancellationSignal)->Result<T,Error>{
    file.current(maximum,token)?;
    let bytes=command::read_document(&native::path(&file.path)?,maximum)?;
    if release_cohort::sha256(&bytes)!=file.sha256{return Err(error(Code::StalePlan,"transaction input changed"));}
    command::strict_json::decode(&bytes,maximum)
}
pub(crate) fn write<T:Serialize>(path:&Path,value:&T)->Result<(),Error>{
    crate::project::write(path,&crate::project::bytes(value)?)
}
pub(crate) fn text<'a>(value:&'a Value,key:&str)->Result<&'a str,Error>{
    value[key].as_str().ok_or_else(||error(Code::InvalidInput,"native transaction string missing"))
}
pub(crate) fn location(value:&Value)->Result<PathBuf,Error>{
    let value:NativePath=serde_json::from_value(value.clone()).map_err(|_|error(Code::InvalidInput,"encoded native transaction path required"))?;
    native::path(&value)
}
pub(crate) fn closed(value:&Value,keys:&[&str])->Result<(),Error>{
    let o=value.as_object().ok_or_else(||error(Code::InvalidInput,"closed native transaction object required"))?;
    if o.len()!=keys.len()||keys.iter().any(|k|!o.contains_key(*k)){return Err(error(Code::InvalidInput,"closed native transaction object required"));}Ok(())
}
fn overlap(a:&Path,b:&Path)->bool{a.starts_with(b)||b.starts_with(a)}
fn safe_id(value:&str)->bool{!value.is_empty()&&value.len()<=128&&value.as_bytes()[0].is_ascii_alphanumeric()&&value.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_".contains(&b))}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema_version:String,pub cohort:FilePin,pub row_id:String,pub provider:FilePin,
    pub descriptor:FilePin,pub native_plan:FilePin,pub workspace:NativePath,pub timeout_ms:u64,
}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->Result<Self,Error>{command::strict_json::decode(bytes,262_144)}
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan{
    pub schema_version:String,pub plan_sha256:String,pub row_subject_sha256:String,
    pub request:Request,pub row:Row,pub native_intent:Value,
}
pub(crate) fn valid_row(row:&Row,profile:&str)->bool{
    let (required,allowed):(&[&str],&[&str])=if profile==png::PROFILE{
        (&["read_originals","write_new_outputs","replace_originals","restore_originals","write_native_journal","direct_provider","trusted_unconfined"],
         &["read_originals","write_new_outputs","replace_originals","restore_originals","write_native_journal","direct_provider","trusted_unconfined","finalize_retained_original"])
    }else{
        (&["read_originals","quarantine_originals","restore_originals","write_native_journal","direct_provider","trusted_unconfined"],
         &["read_originals","quarantine_originals","restore_originals","write_native_journal","direct_provider","trusted_unconfined","finalize_retained_quarantine"])
    };
    row.tool==Tool::Optiflow&&row.interface==Interface::FlowRoute&&row.profile==profile
        &&row.implementation==release_cohort::Implementation::Implemented
        &&Some(row.target.as_str())==native::host_target()
        &&row.artifact.as_ref().is_some_and(|a|matches!(a.version.as_str(),"0.2.0"|"v0.2.0"))
        &&required.iter().all(|e|row.effects.iter().any(|v|v.as_str()==*e))
        &&row.effects.iter().all(|e|allowed.contains(&e.as_str()))
}
pub(crate) fn paths(intent:&Value)->Result<Vec<PathBuf>,Error>{
    let b=&intent["body"];
    let mut paths=vec![location(&b["state"]["path"])?,location(&b["quarantine"]["path"])?];
    for key in ["roots","subtrees"]{
        for d in b[key].as_array().ok_or_else(||error(Code::InvalidInput,"explicit native roots/subtrees required"))?{
            paths.push(location(&d["path"])?);
        }
    }
    for action in b["actions"].as_array().ok_or_else(||error(Code::InvalidInput,"explicit native actions required"))?{
        for role in ["keeper","candidate"]{paths.push(location(&action[role]["path"])?);}
    }Ok(paths)
}
fn validate_intent(intent:&Value)->Result<(),Error>{
    closed(intent,&["schema","fingerprint","body"])?;
    let b=&intent["body"];
    closed(b,&["created_at","producer_version","selection","evidence_policy_fingerprint","roots","subtrees",
        "quarantine","state","bounds","actions"])?;
    let actions=b["actions"].as_array().ok_or_else(||error(Code::InvalidInput,"native actions missing"))?;
    let bounds=&b["bounds"];
    closed(bounds,&["max_actions","max_in_flight_files","max_in_flight_bytes","free_space_reserve_bytes","journal_budget_bytes"])?;
    let count=bounds["max_actions"].as_u64().unwrap_or(0);
    for (key,maximum) in [("roots",64),("subtrees",256)]{
        if b[key].as_array().is_none_or(|v|v.is_empty()||v.len()>maximum){
            return Err(error(Code::InvalidInput,"bounded native root/subtree membership required"));
        }
    }
    if intent["schema"]!="optiflow.execution-plan.v1"||intent["fingerprint"]!=blake(b)?
        ||b["producer_version"]!="0.2.0"||b["selection"]!="explicit_operator_paths"
        ||!b["evidence_policy_fingerprint"].as_str().is_some_and(release_cohort::is_digest)
        ||actions.is_empty()||actions.len()>1000||count==0||count>1000||actions.len() as u64>count
        ||bounds["max_in_flight_files"]!=1||bounds["max_in_flight_bytes"].as_u64().is_none_or(|v|v==0||v>1_099_511_627_776)
        ||bounds["free_space_reserve_bytes"].as_u64().is_none_or(|v|v==0||v>1_099_511_627_776)
        ||bounds["journal_budget_bytes"].as_u64().is_none_or(|v|!(65_536..=16_777_216).contains(&v))
    {return Err(error(Code::InvalidInput,"exact bounded v0.2 native execution plan required; v0.1.1 and review plans refuse"));}
    let mut ids=BTreeSet::new();
    for action in actions{
        closed(action,&["action_id","operation","keeper","candidate","topology"])?;
        if action["operation"]!="quarantine_exact_duplicate.v1"||!safe_id(text(action,"action_id")?)
            ||!ids.insert(text(action,"action_id")?.to_owned())
            ||!matches!(action["topology"].as_str(),Some("same_filesystem"|"cross_filesystem"))
        {return Err(error(Code::InvalidInput,"exact native action identity/topology required"));}
    }
    paths(intent)?;
    Ok(())
}
impl Plan{
    pub fn from_json_slice(raw:&[u8])->Result<Self,Error>{let p:Self=command::strict_json::decode(raw,MAX)?;p.validate()?;Ok(p)}
    pub fn validate(&self)->Result<(),Error>{
        let r=&self.request;
        let mut unsigned=self.clone();unsigned.plan_sha256.clear();
        validate_intent(&self.native_intent)?;
        if self.schema_version!="flow.optiflow-transaction-plan/v1"||r.schema_version!="flow.optiflow-transaction-request/v1"
            ||sha(&unsigned)?!=self.plan_sha256||!valid_row(&self.row,PROFILE)||self.row.id!=r.row_id
            ||release_cohort::subject(&self.row).map_err(|_|error(Code::InvalidInput,"transaction row subject"))?!=self.row_subject_sha256
            ||r.timeout_ms==0||r.timeout_ms>86_400_000
            ||self.row.artifact.as_ref().is_none_or(|a|a.sha256!=r.provider.sha256||a.byte_count!=r.provider.byte_count)
            ||!self.row.contracts.iter().any(|c|c.identifier=="optiflow.release-contract/v1"&&c.sha256==r.descriptor.sha256)
        {return Err(error(Code::InvalidInput,"transaction plan/provider/row/effects differ"));}
        for pin in [&r.cohort,&r.provider,&r.descriptor,&r.native_plan]{
            native::path(&pin.path)?;
            if !release_cohort::is_digest(&pin.sha256)||pin.byte_count==0{return Err(error(Code::InvalidInput,"transaction file pin"));}
        }
        let workspace=native::path(&r.workspace)?;
        for pin in [&r.cohort,&r.provider,&r.descriptor,&r.native_plan]{
            let file=native::path(&pin.path)?;
            if paths(&self.native_intent)?.iter().any(|p|overlap(&file,p)){
                return Err(error(Code::InvalidInput,"native mutation scope overlaps provider or immutable input evidence"));
            }
        }
        for protected in paths(&self.native_intent)?.into_iter()
            .chain([&r.cohort.path,&r.provider.path,&r.descriptor.path,&r.native_plan.path].into_iter().map(native::path).collect::<Result<Vec<_>,_>>()?)
        {
            if overlap(&workspace,&protected){return Err(error(Code::InvalidInput,"transaction workspace overlaps source/state/quarantine/provider/evidence"));}
        }
        Ok(())
    }
    pub fn require_current(&self,token:&dyn CancellationSignal)->Result<(),Error>{
        self.validate()?;
        let cohort:Cohort=read(&self.request.cohort,1_048_576,token)?;
        cohort.validate().map_err(|_|error(Code::InvalidInput,"transaction cohort contract invalid"))?;
        if cohort.flow_version!=env!("CARGO_PKG_VERSION")||!cohort.rows.iter().any(|r|r==&self.row){
            return Err(error(Code::StalePlan,"transaction cohort row or Flow version changed"));
        }
        self.request.provider.current(536_870_912,token)?;
        let descriptor:Value=read(&self.request.descriptor,MAX,token)?;
        if descriptor["schema_version"]!="optiflow.release-contract/v1"||descriptor["version"]!="0.2.0"
            ||descriptor["tool"]!="optiflow"||!descriptor["profiles"].as_array().is_some_and(|p|p.iter().any(|p|p["id"]==PROFILE&&p["source_mutation"]==true))
            ||!CONTRACTS.iter().all(|(name,document)|descriptor["schemas"].as_array().is_some_and(|rows|
                rows.iter().any(|row|row["name"]==*name&&row["document"]==*document)))
            ||read::<Value>(&self.request.native_plan,4_194_304,token)?!=self.native_intent
        {return Err(error(Code::StalePlan,"current native version/profile/plan differs"));}
        Ok(())
    }
}
/// Read/hash-only review of an already owner-authored native plan. It never
/// invokes a provider and grants no mutation or qualification authority.
pub fn prepare(request:&Request,token:&dyn CancellationSignal)->Result<Plan,Error>{
    let cohort:Cohort=read(&request.cohort,1_048_576,token)?;
    cohort.validate().map_err(|_|error(Code::InvalidInput,"transaction cohort contract invalid"))?;
    let row=cohort.rows.iter().find(|r|r.id==request.row_id).cloned().ok_or_else(||error(Code::Unavailable,"transaction row missing"))?;
    let mut plan=Plan{schema_version:"flow.optiflow-transaction-plan/v1".into(),plan_sha256:String::new(),
        row_subject_sha256:release_cohort::subject(&row).map_err(|_|error(Code::InvalidInput,"transaction row"))?,
        request:request.clone(),row,native_intent:read(&request.native_plan,4_194_304,token)?};
    plan.plan_sha256=sha(&plan)?;plan.require_current(token)?;
    let root=native::path(&request.workspace)?;
    if fs::symlink_metadata(&root).is_ok(){return Err(error(Code::RecoveryRequired,"fresh transaction evidence workspace required"));}
    Ok(plan)
}
pub fn save_document<T:Serialize>(plan:&Plan,output:&Path,value:&T)->Result<(),Error>{
    plan.validate()?;
    let output=command::absolute(output)?;
    let mut protected=paths(&plan.native_intent)?;
    protected.extend([&plan.request.cohort.path,&plan.request.provider.path,&plan.request.descriptor.path,
        &plan.request.native_plan.path,&plan.request.workspace].into_iter().map(native::path).collect::<Result<Vec<_>,_>>()?);
    if protected.iter().any(|p|overlap(p,&output)){return Err(error(Code::InvalidInput,"transaction evidence output overlaps protected scope"));}
    command::write_document(&output,value)
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval{
    pub schema_version:String,pub plan_sha256:String,pub native_approval:FilePin,pub approved_by:String,
    pub trusted_unconfined:bool,pub restorable_quarantine:bool,pub admission:Admission,
}
fn native_approval(plan:&Plan,pin:&FilePin,token:&dyn CancellationSignal)->Result<Value,Error>{
    let value:Value=read(pin,4_194_304,token)?;
    closed(&value,&["schema","authorization_id","body"])?;
    closed(&value["body"],&["plan_fingerprint","authority","approved_by","approved_at"])?;
    if value["schema"]!="optiflow.execution-approval.v1"||value["authorization_id"]!=blake(&value["body"])?
        ||value["body"]["plan_fingerprint"]!=plan.native_intent["fingerprint"]||value["body"]["authority"]!="quarantine_exact_duplicates"
    {return Err(error(Code::ApprovalRequired,"separate exact native restorable-quarantine approval required"));}
    let p=native::path(&pin.path)?;
    if paths(&plan.native_intent)?.iter().any(|v|overlap(v,&p))||overlap(&p,&native::path(&plan.request.workspace)?){
        return Err(error(Code::InvalidInput,"native approval must be outside source/state/quarantine/workspace"));
    }Ok(value)
}
impl Approval{
    fn validate(&self,plan:&Plan,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Value,Error>{
        plan.require_current(token)?;
        let native=native_approval(plan,&self.native_approval,token)?;
        if self.schema_version!="flow.optiflow-transaction-approval/v1"||self.plan_sha256!=plan.plan_sha256
            ||!self.trusted_unconfined||!self.restorable_quarantine||self.approved_by.is_empty()
            ||self.approved_by.len()>256||self.approved_by.chars().any(char::is_control)
            ||native["body"]["approved_by"]!=self.approved_by
            ||self.admission!=evidence.admit_optiflow_transaction(plan,false,token)?
        {return Err(error(Code::ApprovalRequired,"current qualified evidence and exact separate mutation authority required"));}
        Ok(native)
    }
}
pub fn approve(plan:&Plan,native_approval:FilePin,approved_by:String,trusted_unconfined:bool,
    restorable_quarantine:bool,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Approval,Error>{
    let approval=Approval{schema_version:"flow.optiflow-transaction-approval/v1".into(),plan_sha256:plan.plan_sha256.clone(),
        native_approval,approved_by,trusted_unconfined,restorable_quarantine,
        admission:evidence.admit_optiflow_transaction(plan,false,token)?};
    approval.validate(plan,evidence,token)?;Ok(approval)
}
pub(crate) struct Attempt<'a>{
    plan:&'a Plan,approval:&'a Approval,evidence:&'a VerifiedEvidence,token:&'a dyn CancellationSignal,
    root:PathBuf,pub(crate) directory:PathBuf,started:Instant,
}
impl Attempt<'_>{
    pub(crate) fn invoke(&self,label:&str,command:&str,args:&[OsString])->Result<Value,Error>{
        let native_auth=self.approval.validate(self.plan,self.evidence,self.token)?;
        let saved_plan:Value=command::strict_json::decode(&command::read_document(&self.root.join("native-plan.json"),4_194_304)?,4_194_304)?;
        let saved_auth:Value=command::strict_json::decode(&command::read_document(&self.root.join("native-approval.json"),4_194_304)?,4_194_304)?;
        if saved_plan!=self.plan.native_intent||saved_auth!=native_auth{
            return Err(error(Code::StalePlan,"private native invocation documents changed"));
        }
        let remaining=self.plan.request.timeout_ms.checked_sub(self.started.elapsed().as_millis().try_into().unwrap_or(u64::MAX))
            .filter(|v|*v>0).ok_or_else(||error(Code::RecoveryRequired,"transaction observation deadline exhausted"))?;
        let value=invoke_provider(&self.plan.request.provider,&self.directory,label,command,args,remaining,self.token)?;
        self.plan.require_current(self.token)?;
        Ok(value)
    }
    pub(crate) fn base(&self)->Result<Vec<OsString>,Error>{
        Ok(vec!["--no-config".into(),"--state-directory".into(),location(&self.plan.native_intent["body"]["state"]["path"])?.into_os_string(),"--json".into()])
    }
    pub(crate) fn documents(&self,args:&mut Vec<OsString>){
        args.extend(["--plan".into(),self.root.join("native-plan.json").into_os_string(),
            "--approval".into(),self.root.join("native-approval.json").into_os_string()]);
    }
    fn contract(&self)->Result<(),Error>{
        let mut args=self.base()?;args.push("release-contract".into());
        let descriptor=self.invoke("contract","release-contract",&args)?;
        if descriptor!=read::<Value>(&self.plan.request.descriptor,MAX,self.token)?{
            return Err(error(Code::Unavailable,"running transaction descriptor differs from admitted bytes"));
        }Ok(())
    }
}
pub(crate) fn decode_capture(captured:&crate::runner::NativeCapture,command:&str)->Result<Value,Error>{
    #[derive(Deserialize)]#[serde(deny_unknown_fields)]
    struct Outcome{class:String,exit_code:u8}
    #[derive(Deserialize)]#[serde(deny_unknown_fields)]
    struct Envelope{schema:String,command:String,outcome:Outcome,coverage:Option<Value>,artifacts:Vec<Value>,diagnostics:Vec<Value>,result:Option<Value>}
    let e:Envelope=command::strict_json::decode(&captured.stdout,MAX)?;
    if captured.code!=Some(0)||e.schema!="optiflow.command-result.v1"||e.command!=command
        ||e.outcome.class!="success"||e.outcome.exit_code!=0
        ||e.coverage.as_ref().is_some_and(|c|c["status"]!="complete")
        ||e.diagnostics.iter().any(|d|d["impact"]!="none")
        ||e.artifacts.len()>1024
    {return Err(error(Code::ProviderRefused,"native transaction refused or is partial; inspect retained exact outcome/diagnostics"));}
    e.result.ok_or_else(||error(Code::ProviderRefused,"native transaction result missing"))
}
pub(crate) fn attempt<'a>(plan:&'a Plan,approval:&'a Approval,evidence:&'a VerifiedEvidence,token:&'a dyn CancellationSignal,
    root:PathBuf,first:bool)->Result<Attempt<'a>,Error>{
    approval.validate(plan,evidence,token)?;
    let directory=if first{root.join("attempt-0000")}else{
        (1..=128).map(|i|root.join(format!("attempt-{i:04}"))).find(|p|fs::symlink_metadata(p).is_err())
            .ok_or_else(||error(Code::RecoveryRequired,"retained transaction attempt bound reached"))?
    };
    crate::project::create(&directory)?;
    Ok(Attempt{plan,approval,evidence,token,root,directory,started:Instant::now()})
}
fn basis(plan:&Plan,approval:&Approval,root:&Path)->Result<(),Error>{
    let saved:Plan=command::strict_json::decode(&command::read_document(&root.join("operation-plan.json"),MAX)?,MAX)?;
    let auth:Approval=command::strict_json::decode(&command::read_document(&root.join("operation-approval.json"),MAX)?,MAX)?;
    if saved!=*plan||auth!=*approval{return Err(error(Code::StalePlan,"retained transaction plan/authority differ"));}
    Ok(())
}
fn marker(attempt:&Attempt<'_>,operation:&str,run:Option<&str>,action:Option<&str>)->Result<(),Error>{
    write(&attempt.directory.join("mutation-started.json"),&json!({"schema_version":"flow.optiflow-mutation-attempt/v1",
        "plan_sha256":attempt.plan.plan_sha256,"native_plan_fingerprint":attempt.plan.native_intent["fingerprint"],
        "native_approval_sha256":attempt.approval.native_approval.sha256,"operation":operation,"native_run":run,"action":action}))
}
pub(crate) fn validate_journal(plan:&Plan,approval:&Value,run:&str,value:&Value)->Result<(),Error>{
    if !safe_id(run){return Err(error(Code::InvalidInput,"explicit exact native run id required"));}
    let history=if value["schema"]=="optiflow.execution-finalization-status.v4"{&value["recovery_history"]}else{value};
    if history["schema"]!="optiflow.execution-recovery-report.v3"||history["run_id"]!=run
        ||history["mutation"]["schema"]!="optiflow.execution-mutation.v2"
        ||history["mutation"]["run_id"]!=run||history["mutation"]["plan_fingerprint"]!=plan.native_intent["fingerprint"]
        ||history["mutation"]["authorization_id"]!=approval["authorization_id"]||history["mutation"]["dry_run"]!=false
        ||location(&history["mutation"]["namespace"])?!=location(&plan.native_intent["body"]["quarantine"]["path"])?
            .join(text(&plan.native_intent,"fingerprint")?)
    {return Err(error(Code::RecoveryRequired,"native journal does not bind exact live transaction/authority"));}
    let expected=plan.native_intent["body"]["actions"].as_array().ok_or_else(||error(Code::InvalidInput,"native actions missing"))?;
    let actions=history["actions"].as_array().ok_or_else(||error(Code::RecoveryRequired,"journal action membership missing"))?;
    if actions.len()!=expected.len()||actions.iter().zip(expected).any(|(a,b)|a["action_id"]!=b["action_id"])
        ||value["schema"]=="optiflow.execution-finalization-status.v4"&&value["run_id"]!=run{
        return Err(error(Code::RecoveryRequired,"native journal changed action membership or run"));
    }Ok(())
}
fn journal(context:&Attempt<'_>,run:&str,label:&str)->Result<Value,Error>{
    let mut args=context.base()?;args.extend(["execution".into(),"status".into(),"--run".into(),run.into()]);
    let value=context.invoke(label,"execution status",&args)?;
    let approval=native_approval(context.plan,&context.approval.native_approval,context.token)?;
    validate_journal(context.plan,&approval,run,&value)?;
    Ok(value)
}
fn bind_run(context:&Attempt<'_>,run:&str)->Result<(),Error>{
    let path=context.root.join("native-run.json");
    match fs::symlink_metadata(&path){
        Ok(_)=>{
            let value:Value=command::strict_json::decode(&command::read_document(&path,16_384)?,16_384)?;
            if value["plan_sha256"]!=context.plan.plan_sha256||value["native_run"]!=run{return Err(error(Code::RecoveryRequired,"different native transaction cannot be adopted"));}
        }
        Err(e)if e.kind()==std::io::ErrorKind::NotFound=>write(&path,&json!({"schema_version":"flow.optiflow-native-run/v1","plan_sha256":context.plan.plan_sha256,"native_run":run}))?,
        Err(_)=>return Err(error(Code::Io,"native run binding unavailable")),
    }Ok(())
}
#[derive(Debug,Serialize)]
pub struct Observation{
    pub schema_version:String,pub plan_sha256:String,pub native_run:String,pub journal:Value,
    pub capture:FilePin,pub source_bytes_freshly_verified:bool,pub physical_reclamation_inferred:bool,
    pub publication_authority:bool,
}
fn finish(context:&Attempt<'_>,run:&str,value:Value)->Result<Observation,Error>{
    bind_run(context,run)?;
    write(&context.directory.join("journal-observation.json"),&value)?;
    let capture=FilePin::observe(&NativePath::from_path(&context.directory.join("journal-observation.json")),MAX,context.token)?;
    Ok(Observation{schema_version:"flow.optiflow-transaction-observation/v1".into(),plan_sha256:context.plan.plan_sha256.clone(),
        native_run:run.into(),journal:value,capture,source_bytes_freshly_verified:false,
        physical_reclamation_inferred:false,publication_authority:false})
}
/// Explicit initial quarantine. Native dry-run and live mutation are distinct.
pub fn run(plan:&Plan,approval:&Approval,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Observation,Error>{
    let native_auth=approval.validate(plan,evidence,token)?;
    let root=native::path(&plan.request.workspace)?;
    crate::project::create(&root)?;let _lock=native::lock(&root,true)?;
    let result=(||{
        write(&root.join("operation-plan.json"),plan)?;write(&root.join("operation-approval.json"),approval)?;
        write(&root.join("native-plan.json"),&plan.native_intent)?;write(&root.join("native-approval.json"),&native_auth)?;
        let context=attempt(plan,approval,evidence,token,root.clone(),true)?;context.contract()?;
        let mut dry=context.base()?;dry.push("apply".into());context.documents(&mut dry);dry.push("--dry-run".into());
        let checked=context.invoke("dry-run","apply",&dry)?;
        if checked["schema"]!="optiflow.execution-run.v1"||checked["dry_run"]!=true
            ||checked["plan_fingerprint"]!=plan.native_intent["fingerprint"]
            ||checked["authorization_id"]!=native_auth["authorization_id"]||checked["validation"]["status"]!="validated"
            ||checked["commit"]["source_mutated"]!=false||checked["commit"]["committed_actions"]!=0
        {return Err(error(Code::ProviderRefused,"native dry-run did not validate exact nonmutating authority"));}
        marker(&context,"quarantine",None,None)?;
        let mut apply=context.base()?;apply.push("apply".into());context.documents(&mut apply);
        let mutation=context.invoke("quarantine","apply",&apply)?;
        if mutation["schema"]!="optiflow.execution-mutation.v2"||mutation["dry_run"]!=false
            ||mutation["plan_fingerprint"]!=plan.native_intent["fingerprint"]||mutation["authorization_id"]!=native_auth["authorization_id"]
            ||mutation["status"]!="completed"||mutation["committed_actions"].as_u64()!=plan.native_intent["body"]["actions"].as_array().map(|a|a.len() as u64)
        {return Err(error(Code::RecoveryRequired,"live native quarantine remains incomplete"));}
        let run=text(&mutation,"run_id")?;let value=journal(&context,run,"status")?;
        if value["status"]!="quarantined"{return Err(error(Code::RecoveryRequired,"native journal does not record complete quarantine"));}
        finish(&context,run,value)
    })();
    result.map_err(|mut e|{e.recovery_directory=Some(plan.request.workspace.clone());e})
}
pub fn status(plan:&Plan,approval:&Approval,run:&str,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Observation,Error>{
    let root=native::path(&plan.request.workspace)?;let _lock=native::lock(&root,false)?;basis(plan,approval,&root)?;
    let context=attempt(plan,approval,evidence,token,root,false)?;context.contract()?;
    let value=journal(&context,run,"status")?;finish(&context,run,value)
}
fn recover(plan:&Plan,approval:&Approval,run:&str,action:Option<&str>,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Observation,Error>{
    let root=native::path(&plan.request.workspace)?;let _lock=native::lock(&root,false)?;basis(plan,approval,&root)?;
    let started:Value=command::strict_json::decode(&command::read_document(&root.join("attempt-0000/mutation-started.json"),16_384)?,16_384)?;
    if started["plan_sha256"]!=plan.plan_sha256||started["native_plan_fingerprint"]!=plan.native_intent["fingerprint"]
        ||started["native_approval_sha256"]!=approval.native_approval.sha256{
        return Err(error(Code::RecoveryRequired,"original quarantine attempt marker differs"));
    }
    let context=attempt(plan,approval,evidence,token,root,false)?;context.contract()?;
    let before=journal(&context,run,"before")?;bind_run(&context,run)?;
    if before["schema"]!="optiflow.execution-recovery-report.v3"||before["recovery_authority"]!="bound_v3_context"
        ||before["status"]=="attention_required"{
        return Err(error(Code::RecoveryRequired,"pending/irreversible/ambiguous state requires inspection; no replay"));
    }
    let operation=if let Some(id)=action{
        if !before["actions"].as_array().is_some_and(|v|v.iter().any(|a|a["action_id"]==id&&matches!(a["state"].as_str(),Some("quarantined"|"restored"|"restored_retained")))){
            return Err(error(Code::RecoveryRequired,"restore names one exact eligible action"));
        }"restore"
    }else{
        if before["status"]=="quarantined"{return finish(&context,run,before);}
        if before["status"]!="resumable"{return Err(error(Code::RecoveryRequired,"recorded transaction is not resumable"));}
        "resume"
    };
    marker(&context,operation,Some(run),action)?;
    let mut args=context.base()?;args.extend(["execution".into(),operation.into(),"--run".into(),run.into()]);
    context.documents(&mut args);if let Some(id)=action{args.extend(["--action".into(),id.into()]);}
    let value=context.invoke("recovery",&format!("execution {operation}"),&args)?;
    let auth=native_approval(plan,&approval.native_approval,token)?;validate_journal(plan,&auth,run,&value)?;
    let after=journal(&context,run,"after")?;
    if after!=value{return Err(error(Code::RecoveryRequired,"native journal changed during recovery readback"));}
    finish(&context,run,after)
}
pub fn resume(plan:&Plan,approval:&Approval,run:&str,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Observation,Error>{
    recover(plan,approval,run,None,evidence,token)
}
pub fn restore(plan:&Plan,approval:&Approval,run:&str,action:&str,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Observation,Error>{
    recover(plan,approval,run,Some(action),evidence,token)
}
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use tests::fixture as transaction_fixture;

pub(crate) fn invoke_provider(provider:&FilePin,directory:&Path,label:&str,command:&str,args:&[OsString],
    timeout_ms:u64,token:&dyn CancellationSignal)->Result<Value,Error>{
    provider.current(536_870_912,token)?;
    let captured=crate::runner::capture_native(&native::path(&provider.path)?,args,&[],timeout_ms,MAX,65_536,token)
        .map_err(|_|error(Code::RecoveryRequired,"native operation failed/timed out; preserve owner journal and Flow attempt"))?;
    write(&directory.join(format!("{label}-capture.json")),&json!({"schema_version":"flow.optiflow-native-capture/v1",
        "code":captured.code,"argv":args.iter().map(|a|NativePath::from_path(Path::new(a))).collect::<Vec<_>>(),
        "stdout_base64":base64::engine::general_purpose::STANDARD.encode(&captured.stdout),
        "stderr_base64":base64::engine::general_purpose::STANDARD.encode(&captured.stderr)}))?;
    provider.current(536_870_912,token)?;
    decode_capture(&captured,command)
}
