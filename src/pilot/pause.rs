//! Explicit accepted-stage boundary, never an interruption or release certificate.
use super::*;
use serde_json::Value;
pub const SCHEMA:&str="flow.pilot-pause/v1";
#[derive(Debug,Clone,Default)]
pub struct RunControl{pub pause_after_role:Option<String>}
fn boundary(roles:&[&str],selected:Option<&str>)->Result<Option<usize>,Error>{
    let Some(selected)=selected else{return Ok(None)};
    let matching=roles.iter().enumerate().filter(|(_,r)|**r==selected).map(|(i,_)|i).collect::<Vec<_>>();
    if matching.len()!=1||matching[0]+1>=roles.len(){
        return Err(error(Code::InvalidInput,"pause requires one existing nonfinal pilot role"));
    }Ok(Some(matching[0]))
}
impl RunControl{
    pub fn validate(&self,plan:&Plan)->Result<(),Error>{plan.validate()?;self.boundary(plan)?;Ok(())}
    pub(super) fn boundary(&self,plan:&Plan)->Result<Option<usize>,Error>{
        boundary(&plan.stages.iter().map(|s|s.role.as_str()).collect::<Vec<_>>(),self.pause_after_role.as_deref())
    }
}
#[derive(Debug)]
pub enum Progress<T>{Complete(T),Paused(Pause)}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accepted{
    pub role:String,pub stage_plan_sha256:String,pub native_receipt_sha256:String,pub started_marker:FilePin,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pause{
    pub schema_version:String,pub plan_sha256:String,pub authority_sha256:String,pub authority_declaration:String,
    pub after_role:String,pub next_role:String,pub accepted_stages:Vec<Accepted>,
    pub next_stage_unstarted_when_recorded:bool,pub final_handoff_committed:bool,
    pub standalone_execution_proven:bool,pub interrupted_resume_proven:bool,
    pub release_qualification_established:bool,pub publication_authority:bool,
}
fn mode(approval:&Value)->Result<&'static str,Error>{
    match approval["schema_version"].as_str(){
        Some("flow.manual-srt-pilot-approval/v1")=>Ok("candidate"),
        Some("flow.released-pilot-approval/v1")=>Ok("released_declaration_only"),
        _=>Err(error(Code::RecoveryRequired,"unknown pilot authority declaration")),
    }
}
fn scope(value:&Pause)->Result<(),Error>{
    if value.schema_version!=SCHEMA||!value.next_stage_unstarted_when_recorded||value.final_handoff_committed
        ||value.standalone_execution_proven||value.interrupted_resume_proven
        ||value.release_qualification_established||value.publication_authority{
        return Err(error(Code::RecoveryRequired,"pause record cannot claim completion, execution proof, qualification or publication"));
    }Ok(())
}
fn shape(value:&Pause,plan:&Plan,index:usize,approval:&Value)->Result<(),Error>{
    scope(value)?;
    if index+1>=plan.stages.len()||value.plan_sha256!=plan.plan_sha256||value.authority_sha256!=sha(approval)?
        ||value.authority_declaration!=mode(approval)?||value.after_role!=plan.stages[index].role
        ||value.next_role!=plan.stages[index+1].role||value.accepted_stages.len()!=index+1{
        return Err(error(Code::RecoveryRequired,"pause plan/authority/boundary membership differs"));
    }
    for(actual,stage)in value.accepted_stages.iter().zip(&plan.stages){
        if actual.role!=stage.role||actual.stage_plan_sha256!=stage.plan.plan_sha256{
            return Err(error(Code::RecoveryRequired,"pause accepted stage order or plan differs"));
        }
    }Ok(())
}
fn absent(path:&Path)->Result<(),Error>{
    match fs::symlink_metadata(path){
        Err(e)if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),
        Err(_)=>Err(error(Code::Io,"pause boundary state unavailable")),
        Ok(_)=>Err(error(Code::RecoveryRequired,"pause boundary was already crossed; preserve later work without inventing a stop")),
    }
}
fn unstarted(plan:&Plan,root:&Path,index:usize)->Result<(),Error>{
    for(i,stage)in plan.stages.iter().enumerate().skip(index+1){
        absent(&native::path(&stage.plan.request.run_directory)?)?;
        absent(&root.join(format!("stage-{i:02}-started.json")))?;
    }
    absent(&root.join("handoff.json"))?;absent(&root.join("released-handoff.json"))
}
fn current(value:&Pause,plan:&Plan,root:&Path,approval:&Value,token:&dyn CancellationSignal)->Result<(),Error>{
    for(i,accepted)in value.accepted_stages.iter().enumerate(){
        cancelled(token)?;
        if inspection::require_started(root,plan,i,approval,token)?!=accepted.started_marker{
            return Err(error(Code::RecoveryRequired,"pause accepted start marker changed"));
        }
        let stage=&plan.stages[i];
        let status=native::observe_receipt(&native::path(&stage.plan.request.run_directory)?,&stage.plan.plan_sha256,token)?;
        let receipt=status.receipt.ok_or_else(||error(Code::RecoveryRequired,"paused accepted native stage is no longer complete"))?;
        if sha(&receipt)?!=accepted.native_receipt_sha256{
            return Err(error(Code::RecoveryRequired,"pause native receipt or accepted payload relationship changed"));
        }
    }Ok(())
}
pub(super) fn validate_existing(plan:&Plan,root:&Path,approval:&Value,token:&dyn CancellationSignal)->Result<Vec<Pause>,Error>{
    let mut values=Vec::new();
    for i in 0..plan.stages.len().saturating_sub(1){
        cancelled(token)?;let path=root.join(format!("pause-after-{i:02}.json"));
        match fs::symlink_metadata(&path){
            Err(e)if e.kind()==std::io::ErrorKind::NotFound=>continue,
            Err(_)=>return Err(error(Code::Io,"pilot pause record unavailable")),
            Ok(_)=>{}
        }
        let pin=FilePin::observe(&NativePath::from_path(&path),65_536,token)?;
        let bytes=command::read_document(&path,65_536)?;
        let value:Pause=serde_json::from_slice(&bytes).map_err(|_|error(Code::RecoveryRequired,"closed bounded pilot pause record required"))?;
        if release_cohort::sha256(&bytes)!=pin.sha256{return Err(error(Code::RecoveryRequired,"pilot pause changed during read"));}
        shape(&value,plan,i,approval)?;current(&value,plan,root,approval,token)?;pin.current(65_536,token)?;
        values.push(value);
    }Ok(values)
}
pub(super) fn commit(
    plan:&Plan,root:&Path,index:usize,approval:&Value,receipts:&[(String,native::Receipt)],token:&dyn CancellationSignal,
)->Result<Pause,Error>{
    plan.require_current(token)?;cancelled(token)?;
    if index+1>=plan.stages.len()||receipts.len()!=index+1{return Err(error(Code::InvalidInput,"invalid nonfinal pause boundary"));}
    unstarted(plan,root,index)?;
    let mut accepted_stages=Vec::new();
    for(i,(role,receipt))in receipts.iter().enumerate(){
        let stage=&plan.stages[i];
        if *role!=stage.role||receipt.plan_sha256!=stage.plan.plan_sha256{
            return Err(error(Code::RecoveryRequired,"accepted pause receipt belongs to another stage"));
        }
        accepted_stages.push(Accepted{role:role.clone(),stage_plan_sha256:stage.plan.plan_sha256.clone(),
            native_receipt_sha256:sha(receipt)?,started_marker:inspection::require_started(root,plan,i,approval,token)?});
    }
    let value=Pause{schema_version:SCHEMA.into(),plan_sha256:plan.plan_sha256.clone(),authority_sha256:sha(approval)?,
        authority_declaration:mode(approval)?.into(),after_role:plan.stages[index].role.clone(),
        next_role:plan.stages[index+1].role.clone(),accepted_stages,next_stage_unstarted_when_recorded:true,
        final_handoff_committed:false,standalone_execution_proven:false,interrupted_resume_proven:false,
        release_qualification_established:false,publication_authority:false};
    shape(&value,plan,index,approval)?;current(&value,plan,root,approval,token)?;
    validate_existing(plan,root,approval,token)?;unstarted(plan,root,index)?;cancelled(token)?;
    let output=root.join(format!("pause-after-{index:02}.json"));
    match fs::symlink_metadata(&output){
        Err(e)if e.kind()==std::io::ErrorKind::NotFound=>command::write_document(&output,&value)?,
        Err(_)=>return Err(error(Code::Io,"pilot pause output unavailable")),
        Ok(_)=>{
            let retained:Pause=read(&output)?;
            if retained!=value{return Err(error(Code::RecoveryRequired,"existing pause differs; no overwrite"));}
        }
    }
    let retained=validate_existing(plan,root,approval,token)?;
    if !retained.iter().any(|v|v==&value){return Err(error(Code::RecoveryRequired,"pause commit missing on readback"));}
    unstarted(plan,root,index)?;Ok(value)
}
#[derive(Debug,Clone,Serialize)]
pub struct Observation{
    pub schema_version:String,pub plan_sha256:String,pub records:Vec<Pause>,
    pub execution_authority:bool,pub publication_authority:bool,pub scope:String,
}
/// Current retained receipt/marker relationships only; no provider or verifier.
pub fn inspect(root:&Path,expected:&Plan,token:&dyn CancellationSignal)->Result<Observation,Error>{
    expected.validate()?;cancelled(token)?;
    if native::path(&expected.request.run_directory)?!=root{return Err(error(Code::InvalidInput,"exact pilot pause root required"));}
    let _held=lock(root,false)?;
    let pin=FilePin::observe(&NativePath::from_path(&root.join("pilot-plan.json")),MAX,token)?;
    let saved=Plan::from_json_slice(&command::read_document(&root.join("pilot-plan.json"),MAX)?)?;
    if saved!=*expected{return Err(error(Code::StalePlan,"pause inspection saved plan differs"));}
    let authority:Value=read(&root.join("pilot-approval.json"))?;mode(&authority)?;
    let records=validate_existing(expected,root,&authority,token)?;pin.current(MAX,token)?;
    Ok(Observation{schema_version:"flow.pilot-pause-inspection/v1".into(),plan_sha256:expected.plan_sha256.clone(),records,
        execution_authority:false,publication_authority:false,
        scope:"current retained plan/authority-declaration/native receipt/marker relationships; next-stage absence is historical at pause creation, not current status; no fresh release, standalone or interrupted-resume proof".into()})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn boundary_refuses_last_unknown_or_ambiguous_role_before_execution(){
        assert_eq!(boundary(&["video","timed_text"],Some("video")).unwrap(),Some(0));
        assert!(boundary(&["video","timed_text"],Some("timed_text")).is_err());
        assert!(boundary(&["video","timed_text"],Some("other")).is_err());
        assert!(boundary(&["video","video","timed_text"],Some("video")).is_err());
        assert_eq!(boundary(&["video","timed_text"],None).unwrap(),None);
    }
    #[test]
    fn existing_directory_marker_or_symlink_cannot_be_called_unstarted(){
        let root=crate::test_workspace::Workspace::new().unwrap();let p=root.path().join("later");
        absent(&p).unwrap();fs::write(&p,b"synthetic").unwrap();assert!(absent(&p).is_err());
        fs::remove_file(&p).unwrap();fs::create_dir(&p).unwrap();assert!(absent(&p).is_err());
        #[cfg(unix)]{
            fs::remove_dir(&p).unwrap();std::os::unix::fs::symlink(root.path().join("missing"),&p).unwrap();
            assert!(absent(&p).is_err());
        }
    }
    #[test]
    fn partial_pause_refuses_qualification_resume_or_publish_claims(){
        let mut p=Pause{schema_version:SCHEMA.into(),plan_sha256:"a".repeat(64),authority_sha256:"b".repeat(64),
            authority_declaration:"candidate".into(),after_role:"video".into(),next_role:"timed_text".into(),accepted_stages:vec![],
            next_stage_unstarted_when_recorded:true,final_handoff_committed:false,standalone_execution_proven:false,
            interrupted_resume_proven:false,release_qualification_established:false,publication_authority:false};
        scope(&p).unwrap();p.interrupted_resume_proven=true;assert!(scope(&p).is_err());
        p.interrupted_resume_proven=false;p.publication_authority=true;assert!(scope(&p).is_err());
        p.publication_authority=false;p.release_qualification_established=true;assert!(scope(&p).is_err());
    }
}
