//! Exact native retained-PNG manifest and distinct irreversible Flow authority.
use super::*;
const NOTICE:&str="permanent_retained_png_original_removal; operator_backup_responsibility";
fn bind_preview(r:&Review,native:&Value,preview:&Value)->Result<(),Error>{
    closed(preview,&["schema","fingerprint","body"])?;
    let b=&preview["body"];
    closed(b,&["plan_fingerprint","replacement_authorization_id","committed_event_blake3","retained_original","published","producer_version","irreversible_notice"])?;
    let retention=native::path(&r.selection.retention_directory)?.join(text(&r.native_intent,"fingerprint")?).join("original");
    if preview["schema"]!="optiflow.png-finalization-preview.v1"||preview["fingerprint"]!=blake(b)?
        ||b["plan_fingerprint"]!=r.native_intent["fingerprint"]||b["replacement_authorization_id"]!=native["authorization_id"]
        ||b["producer_version"]!="0.2.0"||b["irreversible_notice"]!=NOTICE
        ||!b["committed_event_blake3"].as_str().is_some_and(release_cohort::is_digest)
        ||location(&b["retained_original"]["path"])?!=retention
        ||b["retained_original"]["blake3"]!=r.native_intent["body"]["source"]["blake3"]
        ||location(&b["published"]["path"])?!=native::path(&r.selection.source.path)?
        ||b["published"]["blake3"]!=r.candidate.candidate_blake3{
        return Err(error(Code::ApprovalRequired,"exact native retained-original/current-PNG disposal manifest required"));
    }Ok(())
}
fn original_start(r:&Review,a:&Approval)->Result<(),Error>{
    let root=native::path(&r.selection.workspace)?;
    let marker:Value=command::strict_json::decode(&command::read_document(&root.join("replacement-started.json"),16_384)?,16_384)?;
    if marker["plan_sha256"]!=r.plan_sha256||marker["native_approval_sha256"]!=a.native_approval.sha256{
        return Err(error(Code::RecoveryRequired,"exact original Flow PNG replacement must own finalization"));
    }Ok(())
}
pub fn preview(r:&Review,a:&Approval,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<FilePin,Error>{
    let native=approval_native(r,a,e,t)?;e.admit_optiflow_png(&r.selection,Some(r),true,t)?;
    let root=native::path(&r.selection.workspace)?;let _lock=native::lock(&root,false)?;retained_selection(&r.selection)?;original_start(r,a)?;
    let c=context(&r.selection,e,Some(r),t)?;c.contract()?;
    let before=native_status(&c,r,"before")?;
    let last=before.as_array().and_then(|v|v.last()).ok_or_else(||error(Code::RecoveryRequired,"PNG committed event missing"))?;
    if last["phase"]!="committed"||last["authorization_id"]!=native["authorization_id"]{
        return Err(error(Code::RecoveryRequired,"PNG original must be retained under the exact committed native approval"));
    }
    write(&c.directory.join("native-plan.json"),&r.native_intent)?;write(&c.directory.join("native-approval.json"),&native)?;
    let output=c.directory.join("native-finalization-preview.json");
    let mut args=c.base()?;args.extend(["replacement".into(),"finalize-preview".into(),
        "--plan".into(),c.directory.join("native-plan.json").into_os_string(),
        "--approval".into(),c.directory.join("native-approval.json").into_os_string(),"--output".into(),output.as_os_str().to_owned()]);
    let value=c.invoke("preview","replacement finalize-preview",&args,true)?;
    bind_preview(r,&native,&value)?;
    if value["body"]["committed_event_blake3"]!=blake(last)?{
        return Err(error(Code::RecoveryRequired,"PNG committed event changed during disposal preview"));
    }
    let pin=FilePin::observe(&NativePath::from_path(&output),65_536,t)?;
    if read::<Value>(&pin,65_536,t)?!=value{return Err(error(Code::StalePlan,"PNG native preview saved different bytes"));}
    Ok(pin)
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Authorization{
    pub schema_version:String,pub plan_sha256:String,pub restorable_approval_sha256:String,
    pub preview:FilePin,pub native_authorization:FilePin,pub approved_by:String,
    pub irreversible_retained_original:bool,pub admission:Admission,
}
fn validate(r:&Review,a:&Approval,selected:&Authorization,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<(Value,Value),Error>{
    let ordinary=approval_native(r,a,e,t)?;
    let preview:Value=read(&selected.preview,65_536,t)?;bind_preview(r,&ordinary,&preview)?;
    let authorization:Value=read(&selected.native_authorization,16_384,t)?;
    closed(&authorization,&["schema","authorization_id","body"])?;
    closed(&authorization["body"],&["authority","preview_fingerprint","plan_fingerprint","replacement_authorization_id","approved_by","approved_at"])?;
    let b=&authorization["body"];
    if selected.schema_version!="flow.optiflow-png-finalization-authorization/v1"||selected.plan_sha256!=r.plan_sha256
        ||selected.restorable_approval_sha256!=sha(a)?||!selected.irreversible_retained_original
        ||selected.approved_by.is_empty()||selected.approved_by.len()>256||selected.approved_by.chars().any(char::is_control)
        ||selected.admission!=e.admit_optiflow_png(&r.selection,Some(r),true,t)?
        ||authorization["schema"]!="optiflow.png-finalization-authorization.v1"||authorization["authorization_id"]!=blake(b)?
        ||b["authority"]!="irreversible_retained_png_original_disposal"||b["preview_fingerprint"]!=preview["fingerprint"]
        ||b["plan_fingerprint"]!=r.native_intent["fingerprint"]||b["replacement_authorization_id"]!=ordinary["authorization_id"]
        ||b["approved_by"]!=selected.approved_by{
        return Err(error(Code::ApprovalRequired,"separate exact irreversible PNG/native/Flow authority required"));
    }
    for pin in [&selected.preview,&selected.native_authorization]{
        let path=native::path(&pin.path)?;
        if r.selection.protected()?.iter().any(|p|overlap(p,&path)){
            return Err(error(Code::InvalidInput,"PNG finalization evidence overlaps source/state/retention"));
        }
    }Ok((preview,authorization))
}
pub fn authorize(r:&Review,a:&Approval,preview:FilePin,native_authorization:FilePin,approved_by:String,
    irreversible_retained_original:bool,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Authorization,Error>{
    let value=Authorization{schema_version:"flow.optiflow-png-finalization-authorization/v1".into(),plan_sha256:r.plan_sha256.clone(),
        restorable_approval_sha256:sha(a)?,preview,native_authorization,approved_by,irreversible_retained_original,
        admission:e.admit_optiflow_png(&r.selection,Some(r),true,t)?};validate(r,a,&value,e,t)?;Ok(value)
}
pub fn commit(r:&Review,a:&Approval,authorization:&Authorization,e:&VerifiedEvidence,t:&dyn CancellationSignal)->Result<Observation,Error>{
    let (preview,native_authorization)=validate(r,a,authorization,e,t)?;original_start(r,a)?;
    let native_approval=approval_native(r,a,e,t)?;
    let root=native::path(&r.selection.workspace)?;let _lock=native::lock(&root,false)?;retained_selection(&r.selection)?;
    let c=context(&r.selection,e,Some(r),t)?;c.contract()?;
    let before=native_status(&c,r,"before")?;
    let last=before.as_array().and_then(|v|v.last()).ok_or_else(||error(Code::RecoveryRequired,"PNG committed event absent"))?;
    if last["phase"]!="committed"||preview["body"]["committed_event_blake3"]!=blake(last)?
        ||last["authorization_id"]!=native_approval["authorization_id"]{
        return Err(error(Code::RecoveryRequired,"PNG disposal is stale/pending/already recorded; inspect without replay"));
    }
    write(&c.directory.join("native-plan.json"),&r.native_intent)?;write(&c.directory.join("native-approval.json"),&native_approval)?;
    write(&c.directory.join("native-preview.json"),&preview)?;write(&c.directory.join("native-finalization-authorization.json"),&native_authorization)?;
    write(&c.directory.join("flow-finalization-authorization.json"),authorization)?;
    e.admit_optiflow_png(&r.selection,Some(r),true,t)?;
    // The create-only operation latch survives an uncertain native result.
    write(&c.root.join("finalization-started.json"),&json!({"schema_version":"flow.optiflow-png-finalization-start/v1",
        "plan_sha256":r.plan_sha256,"authorization_sha256":sha(authorization)?}))?;
    write(&c.directory.join("mutation-started.json"),&json!({"operation":"irreversible_retained_png_original_disposal",
        "plan_sha256":r.plan_sha256,"authorization_sha256":sha(authorization)?}))?;
    let mut args=c.base()?;args.extend(["replacement".into(),"finalize".into(),"--plan".into(),c.directory.join("native-plan.json").into_os_string(),
        "--approval".into(),c.directory.join("native-approval.json").into_os_string(),"--preview".into(),c.directory.join("native-preview.json").into_os_string(),
        "--authorization".into(),c.directory.join("native-finalization-authorization.json").into_os_string()]);
    let value=c.invoke("finalize","replacement finalize",&args,true)?;
    let after=native_status(&c,r,"after")?;
    let last=after.as_array().and_then(|v|v.last()).ok_or_else(||error(Code::RecoveryRequired,"PNG disposal journal absent"))?;
    if value!=*last||last["phase"]!="cleaned"||last["original_disposal_authorization"]!=native_authorization["authorization_id"]{
        return Err(error(Code::RecoveryRequired,"PNG finalization did not record exact native disposal/cleanup"));
    }finish(&c,r,after)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn rehashed_preview_cannot_select_the_published_source_for_disposal(){
        let r=super::super::tests::fixture();
        let ordinary=json!({"authorization_id":"a".repeat(64)});
        let body=json!({"plan_fingerprint":r.native_intent["fingerprint"],
            "replacement_authorization_id":ordinary["authorization_id"],"committed_event_blake3":"b".repeat(64),
            "retained_original":{"path":r.selection.source.path,"blake3":r.candidate.source_blake3},
            "published":{"path":r.selection.source.path,"blake3":r.candidate.candidate_blake3},
            "producer_version":"0.2.0","irreversible_notice":NOTICE});
        let preview=json!({"schema":"optiflow.png-finalization-preview.v1","fingerprint":blake(&body).unwrap(),"body":body});
        assert!(bind_preview(&r,&ordinary,&preview).is_err());
    }
}
