//! Read-only partial-result inspection over the existing fixed pilot.
//! A serialized release admission is never promoted into opaque authority.
use super::*;
use serde_json::{json, Value};

pub const SCHEMA: &str = "flow.pilot-inspection/v1";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State { NotStarted, Complete, RecoveryRequired, Blocked }
#[derive(Debug, Clone, Serialize)]
pub struct StageInspection {
    pub role: String,
    pub tool: Tool,
    pub row_id: String,
    pub row_subject_sha256: String,
    pub profile: String,
    pub provider: FilePin,
    pub descriptor: FilePin,
    pub configuration: FilePin,
    pub inputs: Vec<FilePin>,
    pub effects: Vec<String>,
    pub state: State,
    pub started_marker: Option<FilePin>,
    pub receipt: Option<native::Receipt>,
    pub diagnostic_code: String,
    pub next_action: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Inspection {
    pub schema_version: String,
    pub plan_sha256: String,
    pub saved_plan: FilePin,
    pub authority_declaration: String,
    pub stages: Vec<StageInspection>,
    pub all_native_stages_complete: bool,
    pub independent_holons: usize,
    pub release_qualification_established: bool,
    pub standalone_execution_proven: bool,
    pub interrupted_resume_proven: bool,
    pub execution_authority: bool,
    pub publication_authority: bool,
    pub scope: String,
}
fn declared_mode(approval: &Value) -> Result<&'static str, Error> {
    match approval["schema_version"].as_str() {
        Some("flow.manual-srt-pilot-approval/v1") => Ok("candidate"),
        Some("flow.released-pilot-approval/v1") => Ok("released_declaration_only"),
        _ => Err(error(Code::RecoveryRequired,"unknown pilot authority document")),
    }
}
fn expected_marker(plan: &Plan, index: usize, approval: &Value) -> Result<Value, Error> {
    let stage=plan.stages.get(index).ok_or_else(||error(Code::InvalidInput,"pilot stage index"))?;
    if approval["plan_sha256"]!=plan.plan_sha256
        || approval["stages"].as_array().is_none_or(|a|a.len()!=plan.stages.len()) {
        return Err(error(Code::RecoveryRequired,"pilot authority/stage membership differs"));
    }
    if declared_mode(approval)?=="candidate" {
        Ok(json!({"schema_version":"flow.pilot-stage-start/v1",
            "pilot_plan_sha256":plan.plan_sha256,"stage_plan_sha256":stage.plan.plan_sha256,
            "role":stage.role}))
    }else{
        let admission=&approval["stages"][index]["admission"];
        if !admission.is_object(){return Err(error(Code::RecoveryRequired,"released start admission missing"));}
        Ok(json!({"schema_version":"flow.released-pilot-stage-start/v1",
            "pilot_plan_sha256":plan.plan_sha256,"stage_plan_sha256":stage.plan.plan_sha256,
            "admission":admission}))
    }
}
fn read_marker(root:&Path,index:usize,expected:&Value,token:&dyn CancellationSignal)->Result<Option<FilePin>,Error>{
    let file=root.join(format!("stage-{index:02}-started.json"));
    match fs::symlink_metadata(&file){
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(None),
        Err(_)=>Err(error(Code::Io,"pilot start marker unavailable")),
        Ok(_)=>{
            let pin=FilePin::observe(&NativePath::from_path(&file),16384,token)?;
            let bytes=command::read_document(&file,16384)?;
            if release_cohort::sha256(&bytes)!=pin.sha256
                || serde_json::from_slice::<Value>(&bytes).ok().as_ref()!=Some(expected){
                return Err(error(Code::RecoveryRequired,"pilot started marker differs; preserve state without replay"));
            }
            pin.current(16384,token)?;
            Ok(Some(pin))
        }
    }
}
/// Shared by candidate/released reuse. Missing, foreign or changed markers are
/// not repaired; the caller must reconcile the retained native run explicitly.
pub(super) fn require_started(
    root:&Path,plan:&Plan,index:usize,approval:&Value,token:&dyn CancellationSignal
)->Result<FilePin,Error>{
    read_marker(root,index,&expected_marker(plan,index,approval)?,token)?
        .ok_or_else(||error(Code::RecoveryRequired,"native stage exists without its pilot start marker; explicit reconciliation required"))
}

pub(super) fn validate_existing(plan:&Plan,approval:&Value,token:&dyn CancellationSignal)->Result<(),Error>{
    let root=native::path(&plan.request.run_directory)?;
    for (index,stage) in plan.stages.iter().enumerate(){
        match fs::symlink_metadata(native::path(&stage.plan.request.run_directory)?){
            Ok(_)=>{require_started(&root,plan,index,approval,token)?;}
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{}
            Err(_)=>return Err(error(Code::Io,"pilot existing stage unavailable")),
        }
    }
    Ok(())
}

fn one(
    root:&Path,plan:&Plan,index:usize,approval:&Value,token:&dyn CancellationSignal
)->Result<StageInspection,Error>{
    let stage=&plan.stages[index];
    let mut result=StageInspection{
        role:stage.role.clone(),tool:stage.plan.row.tool,row_id:stage.plan.row.id.clone(),
        row_subject_sha256:stage.plan.row_subject_sha256.clone(),profile:stage.plan.row.profile.clone(),
        provider:stage.plan.provider.clone(),descriptor:stage.plan.descriptor.clone(),
        configuration:stage.plan.configuration.clone(),inputs:stage.plan.sources.clone(),
        effects:stage.plan.row.effects.clone(),state:State::Blocked,started_marker:None,receipt:None,
        diagnostic_code:String::new(),next_action:String::new(),
    };
    let observation=(||->Result<(),Error>{
        cancelled(token)?;
        let expected=expected_marker(plan,index,approval)?;
        result.started_marker=read_marker(root,index,&expected,token)?;
        let native_root=native::path(&stage.plan.request.run_directory)?;
        match fs::symlink_metadata(&native_root) {
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{
                if result.started_marker.is_some(){
                    result.state=State::RecoveryRequired;
                    result.diagnostic_code="pilot.started_stage_missing".into();
                    result.next_action="preserve marker and reconcile lost native state; never replay automatically".into();
                }else{
                    stage.plan.require_current(token)?;
                    result.state=State::NotStarted;
                    result.diagnostic_code="pilot.stage_not_started".into();
                    result.next_action="explicit approved pilot continuation may start this stage once".into();
                }
            }
            Err(_)=>return Err(error(Code::Io,"pilot native stage metadata unavailable")),
            Ok(_)=>{
                if result.started_marker.is_none(){
                    return Err(error(Code::RecoveryRequired,"pilot.untracked_native_stage"));
                }
                let status=native::observe_receipt(&native_root,&stage.plan.plan_sha256,token)?;
                if let Some(receipt)=status.receipt{
                    result.state=State::Complete;
                    result.receipt=Some(receipt);
                    result.diagnostic_code="pilot.retained_native_stage_complete".into();
                    result.next_action="retain exact accepted bytes; proper original authority is still required to continue".into();
                }else{
                    result.state=State::RecoveryRequired;
                    result.diagnostic_code="pilot.partial_native_stage".into();
                    result.next_action="inspect native attempt and explicitly resume its exact run before pilot continuation".into();
                }
            }
        }
        Ok(())
    })();
    if let Err(e)=observation{
        if token.is_cancelled(){return Err(e);}
        result.state=State::Blocked;
        result.diagnostic_code=format!("pilot.stage_observation.{:?}",e.code);
        result.next_action="current pins, start marker or native evidence differ; inspect this stage and preserve accepted results in other stages; no replay authorized".into();
    }
    Ok(result)
}
/// Inspect candidate or released-declaration state without authenticating
/// serialized approvals, contacting providers or initializing missing paths.
/// The expected plan is supplied independently by the caller.
pub fn inspect(root:&Path,expected_plan:&Plan,token:&dyn CancellationSignal)->Result<Inspection,Error>{
    expected_plan.validate()?;
    cancelled(token)?;
    if native::path(&expected_plan.request.run_directory)?!=root{
        return Err(error(Code::InvalidInput,"exact pilot root required"));
    }
    let _held=lock(root,false)?;
    let pin=FilePin::observe(&NativePath::from_path(&root.join("pilot-plan.json")),MAX,token)?;
    let plan=Plan::from_json_slice(&command::read_document(&root.join("pilot-plan.json"),MAX)?)?;
    if plan!=*expected_plan{return Err(error(Code::StalePlan,"saved pilot plan differs from selected plan"));}
    let approval:Value=read(&root.join("pilot-approval.json"))?;
    let mode=declared_mode(&approval)?;
    let mut stages=Vec::new();
    for i in 0..plan.stages.len(){stages.push(one(root,&plan,i,&approval,token)?);}
    pin.current(MAX,token)?;
    cancelled(token)?;
    let holons:std::collections::BTreeSet<_>=stages.iter().map(|s|format!("{:?}",s.tool)).collect();
    Ok(Inspection{
        schema_version:SCHEMA.into(),plan_sha256:plan.plan_sha256.clone(),saved_plan:pin,
        authority_declaration:mode.into(),all_native_stages_complete:stages.iter().all(|s|s.state==State::Complete),
        independent_holons:holons.len(),stages,release_qualification_established:false,
        standalone_execution_proven:false,interrupted_resume_proven:false,
        execution_authority:false,publication_authority:false,
        scope:"exact saved plan and current per-stage marker/native payload relationships only; no provider invocation, approval, authenticated release admission or executed acceptance proof".into(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn started_marker_cannot_be_retargeted_or_silently_repaired(){
        let root=crate::test_workspace::Workspace::new().unwrap();
        let expected=json!({"schema_version":"flow.pilot-stage-start/v1","pilot_plan_sha256":"a".repeat(64),"stage_plan_sha256":"b".repeat(64),"role":"video"});
        let p=root.path().join("stage-00-started.json");
        assert!(read_marker(root.path(),0,&expected,&crate::NeverCancelled).unwrap().is_none());
        fs::write(&p,serde_json::to_vec(&expected).unwrap()).unwrap();
        let original=fs::read(&p).unwrap();
        assert!(read_marker(root.path(),0,&expected,&crate::NeverCancelled).unwrap().is_some());
        let mut foreign=expected;foreign["stage_plan_sha256"]=json!("c".repeat(64));
        assert!(read_marker(root.path(),0,&foreign,&crate::NeverCancelled).is_err());
        assert_eq!(original,fs::read(p).unwrap());
    }
    #[test]
    fn marker_symlinks_and_oversized_documents_are_not_adopted(){
        let root=crate::test_workspace::Workspace::new().unwrap();
        let p=root.path().join("stage-00-started.json");
        fs::write(&p,vec![b'x';16385]).unwrap();
        assert!(read_marker(root.path(),0,&json!({}),&crate::NeverCancelled).is_err());
        #[cfg(unix)]{
            fs::remove_file(&p).unwrap();
            let target=root.path().join("target.json");fs::write(&target,b"{}").unwrap();
            std::os::unix::fs::symlink(&target,&p).unwrap();
            assert!(read_marker(root.path(),0,&json!({}),&crate::NeverCancelled).is_err());
        }
    }
}
