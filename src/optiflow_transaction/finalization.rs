//! Separate irreversible authority over retained quarantine, never source files.
use super::*;
const NOTICE:&str="permanent_quarantine_file_removal; operator_backup_responsibility";
fn validate_preview(plan:&Plan,auth:&Value,run:&str,value:&Value)->Result<(),Error>{
    closed(value,&["schema","fingerprint","body"])?;
    let b=&value["body"];
    if value["schema"]!="optiflow.execution-finalization-preview.v4"||value["fingerprint"]!=blake(b)?
        ||b["run_id"]!=run||b["plan_fingerprint"]!=plan.native_intent["fingerprint"]
        ||b["execution_approval_id"]!=auth["authorization_id"]||b["producer_version"]!="0.2.0"
        ||b["irreversible_notice"]!=NOTICE||b["quarantine_manifest_digest"]!=blake(&b["entries"])?
    {return Err(error(Code::ApprovalRequired,"exact native irreversible preview/manifest required"));}
    let selected=b["selected_actions"].as_array().ok_or_else(||error(Code::InvalidInput,"explicit finalization actions required"))?;
    let entries=b["entries"].as_array().ok_or_else(||error(Code::InvalidInput,"exact retained-copy manifest required"))?;
    let mut ids=BTreeSet::new();
    if selected.is_empty()||selected.len()!=entries.len()||selected.len()>1000{return Err(error(Code::InvalidInput,"bounded nonempty finalization selection required"));}
    for (id,entry) in selected.iter().zip(entries){
        let id=id.as_str().ok_or_else(||error(Code::InvalidInput,"selected finalization action id"))?;
        if !ids.insert(id)||entry["action_id"]!=id||!plan.native_intent["body"]["actions"].as_array()
            .is_some_and(|a|a.iter().any(|a|a["action_id"]==id&&a["topology"]=="cross_filesystem")){
            return Err(error(Code::InvalidInput,"finalization must name distinct retained cross-volume copies from this exact plan"));
        }
    }Ok(())
}
pub fn preview(plan:&Plan,approval:&Approval,run:&str,actions:&[String],evidence:&VerifiedEvidence,
    token:&dyn CancellationSignal)->Result<FilePin,Error>{
    evidence.admit_optiflow_transaction(plan,true,token)?;
    let root=native::path(&plan.request.workspace)?;let _lock=native::lock(&root,false)?;basis(plan,approval,&root)?;
    let context=attempt(plan,approval,evidence,token,root,false)?;context.contract()?;
    let before=journal(&context,run,"before")?;
    if before["schema"]!="optiflow.execution-recovery-report.v3"||actions.is_empty()||actions.len()>1000
        ||actions.iter().collect::<BTreeSet<_>>().len()!=actions.len()
        ||!actions.iter().all(|id|before["actions"].as_array().is_some_and(|a|a.iter().any(|a|a["action_id"]==*id&&a["state"]=="restored_retained"))){
        return Err(error(Code::RecoveryRequired,"finalization preview requires explicit restored-retained native actions"));
    }
    bind_run(&context,run)?;
    let output=context.directory.join("native-finalization-preview.json");
    let mut args=context.base()?;args.extend(["execution".into(),"finalize".into(),"--run".into(),run.into()]);
    context.documents(&mut args);
    for id in actions{args.extend(["--action".into(),id.into()]);}
    args.extend(["--output".into(),output.as_os_str().to_owned()]);
    let value=context.invoke("preview","execution finalize",&args)?;
    let pin=FilePin::observe(&NativePath::from_path(&output),4_194_304,token)?;
    if read::<Value>(&pin,4_194_304,token)?!=value{return Err(error(Code::StalePlan,"native finalization preview saved different bytes"));}
    validate_preview(plan,&native_approval(plan,&approval.native_approval,token)?,run,&value)?;
    Ok(pin)
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Authorization{
    pub schema_version:String,pub plan_sha256:String,pub restorable_approval_sha256:String,
    pub preview:FilePin,pub native_authorization:FilePin,pub approved_by:String,
    pub irreversible_retained_quarantine:bool,pub admission:Admission,
}
fn validate_authorization(plan:&Plan,approval:&Approval,selected:&Authorization,evidence:&VerifiedEvidence,
    token:&dyn CancellationSignal)->Result<(Value,Value),Error>{
    let native=approval.validate(plan,evidence,token)?;
    let preview:Value=read(&selected.preview,4_194_304,token)?;
    let run=text(&preview["body"],"run_id")?;
    validate_preview(plan,&native,run,&preview)?;
    let authorization:Value=read(&selected.native_authorization,4_194_304,token)?;
    closed(&authorization,&["schema","authorization_id","body"])?;
    let b=&authorization["body"];
    if selected.schema_version!="flow.optiflow-finalization-authorization/v1"
        ||selected.plan_sha256!=plan.plan_sha256||selected.restorable_approval_sha256!=sha(approval)?
        ||!selected.irreversible_retained_quarantine||selected.approved_by.is_empty()||selected.approved_by.len()>256
        ||selected.approved_by.chars().any(char::is_control)
        ||selected.admission!=evidence.admit_optiflow_transaction(plan,true,token)?
        ||authorization["schema"]!="optiflow.execution-finalization-authorization.v4"
        ||authorization["authorization_id"]!=blake(b)?
        ||b["authority"]!="irreversible_retained_quarantine_finalization"
        ||b["preview_fingerprint"]!=preview["fingerprint"]||b["plan_fingerprint"]!=plan.native_intent["fingerprint"]
        ||b["execution_run_id"]!=run||b["quarantine_manifest_digest"]!=preview["body"]["quarantine_manifest_digest"]
        ||b["selected_actions"]!=preview["body"]["selected_actions"]||b["approved_by"]!=selected.approved_by
    {return Err(error(Code::ApprovalRequired,"separate exact irreversible native/Flow authority required"));}
    for pin in [&selected.preview,&selected.native_authorization]{
        if paths(&plan.native_intent)?.iter().any(|p|native::path(&pin.path).is_ok_and(|f|overlap(p,&f))){
            return Err(error(Code::InvalidInput,"finalization authority/preview overlaps source or native state"));
        }
    }Ok((preview,authorization))
}
pub fn authorize(plan:&Plan,approval:&Approval,preview:FilePin,native_authorization:FilePin,approved_by:String,
    irreversible_retained_quarantine:bool,evidence:&VerifiedEvidence,token:&dyn CancellationSignal)->Result<Authorization,Error>{
    let value=Authorization{schema_version:"flow.optiflow-finalization-authorization/v1".into(),
        plan_sha256:plan.plan_sha256.clone(),restorable_approval_sha256:sha(approval)?,preview,native_authorization,
        approved_by,irreversible_retained_quarantine,admission:evidence.admit_optiflow_transaction(plan,true,token)?};
    validate_authorization(plan,approval,&value,evidence,token)?;Ok(value)
}
pub fn commit(plan:&Plan,approval:&Approval,authorization:&Authorization,evidence:&VerifiedEvidence,
    token:&dyn CancellationSignal)->Result<Observation,Error>{
    let (preview,native_auth)=validate_authorization(plan,approval,authorization,evidence,token)?;
    let run=text(&preview["body"],"run_id")?;
    let root=native::path(&plan.request.workspace)?;let _lock=native::lock(&root,false)?;basis(plan,approval,&root)?;
    let context=attempt(plan,approval,evidence,token,root,false)?;context.contract()?;
    let before=journal(&context,run,"before")?;bind_run(&context,run)?;
    if before["schema"]=="optiflow.execution-finalization-status.v4"&&!matches!(before["status"].as_str(),Some("finalized_irreversible"|"partially_finalized")){
        return Err(error(Code::RecoveryRequired,"pending irreversible state requires explicit inspection; no replay"));
    }
    write(&context.directory.join("native-finalization-preview.json"),&preview)?;
    write(&context.directory.join("native-finalization-authorization.json"),&native_auth)?;
    write(&context.directory.join("flow-finalization-authorization.json"),authorization)?;
    evidence.admit_optiflow_transaction(plan,true,token)?;
    marker(&context,"irreversible_retained_quarantine_finalization",Some(run),None)?;
    let mut args=context.base()?;args.extend(["execution".into(),"finalize".into(),"--commit".into()]);
    context.documents(&mut args);
    args.extend(["--preview".into(),context.directory.join("native-finalization-preview.json").into_os_string(),
        "--authorization".into(),context.directory.join("native-finalization-authorization.json").into_os_string()]);
    let value=context.invoke("finalize","execution finalize",&args)?;
    let auth=native_approval(plan,&approval.native_approval,token)?;
    validate_journal(plan,&auth,run,&value)?;
    if value["schema"]!="optiflow.execution-finalization-status.v4"||!matches!(value["status"].as_str(),Some("finalized_irreversible"|"partially_finalized")){
        return Err(error(Code::RecoveryRequired,"native irreversible journal status required"));
    }
    let after=journal(&context,run,"after")?;
    if value!=after{return Err(error(Code::RecoveryRequired,"finalization journal changed during readback"));}
    finish(&context,run,value)
}
