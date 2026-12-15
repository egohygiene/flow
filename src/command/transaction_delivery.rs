//! Thin qualified transaction delivery; no source-candidate mutation path.
use super::*;
use crate::{optiflow_transaction as transaction,release_evidence};
pub(super) fn text(args:&Arguments,key:&str)->Result<String,Error>{
    args.options.get(key).and_then(|v|v.to_str()).map(str::to_owned)
        .ok_or_else(||error(Code::Usage,"explicit transaction option required"))
}
pub(super) fn flag(args:&Arguments,key:&str)->Result<bool,Error>{
    match text(args,key)?.as_str(){"true"=>Ok(true),"false"=>Ok(false),_=>Err(error(Code::Usage,"explicit true or false transaction authority required"))}
}
pub(super) fn evidence(args:&Arguments,token:&dyn CancellationSignal)->Result<release_evidence::VerifiedEvidence,Error>{
    let request=release_evidence::Request::from_json_slice(&read_document(&path(args,"--evidence-request")?,1_048_576)?)?;
    let trust=release_delivery::selected_trust(args,token)?;
    release_evidence::verify(&request,&trust,&path(args,"--verification-directory")?,args.acknowledge_verification_network,token)
}
pub(super) fn file(args:&Arguments,key:&str,token:&dyn CancellationSignal)->Result<crate::native::FilePin,Error>{
    crate::native::FilePin::observe(&NativePath::from_path(&path(args,key)?),4_194_304,token)
}
pub(super) fn execute(args:&Arguments,token:&dyn CancellationSignal)->Result<Option<Envelope>,Error>{
    if !args.command.starts_with("transaction-"){return Ok(None);}
    if args.command=="transaction-plan"{
        let selected=transaction::Request::from_json_slice(&read_document(&path(args,"--request")?,262_144)?)?;
        let plan=transaction::prepare(&selected,token)?;
        transaction::save_document(&plan,&path(args,"--output")?,&plan)?;
        return success(&args.command,plan,Outcome::Complete).map(Some);
    }
    let plan=transaction::Plan::from_json_slice(&read_document(&path(args,"--plan")?,8_388_608)?)?;
    let verified=evidence(args,token)?;
    if args.command=="transaction-approve"{
        let approval=transaction::approve(&plan,file(args,"--native-approval",token)?,text(args,"--approved-by")?,
            args.acknowledge_trusted_unconfined,flag(args,"--allow-restorable-quarantine")?,&verified,token)?;
        transaction::save_document(&plan,&path(args,"--output")?,&approval)?;
        return success(&args.command,approval,Outcome::Complete).map(Some);
    }
    let approval:transaction::Approval=strict_json::decode(&read_document(&path(args,"--approval")?,262_144)?,262_144)?;
    let value=match args.command.as_str(){
        "transaction-run"=>serde_json::to_value(transaction::run(&plan,&approval,&verified,token)?),
        "transaction-status"=>serde_json::to_value(transaction::status(&plan,&approval,&text(args,"--native-run")?,&verified,token)?),
        "transaction-resume"=>serde_json::to_value(transaction::resume(&plan,&approval,&text(args,"--native-run")?,&verified,token)?),
        "transaction-restore"=>serde_json::to_value(transaction::restore(&plan,&approval,&text(args,"--native-run")?,&text(args,"--action")?,&verified,token)?),
        "transaction-finalize-preview"=>{
            let actions:Vec<String>=strict_json::decode(&read_document(&path(args,"--actions")?,262_144)?,262_144)?;
            serde_json::to_value(transaction::finalization::preview(&plan,&approval,&text(args,"--native-run")?,&actions,&verified,token)?)
        }
        "transaction-finalize-authorize"=>{
            let value=transaction::finalization::authorize(&plan,&approval,file(args,"--preview",token)?,
                file(args,"--native-authorization",token)?,text(args,"--approved-by")?,
                flag(args,"--allow-irreversible-finalization")?,&verified,token)?;
            transaction::save_document(&plan,&path(args,"--output")?,&value)?;
            serde_json::to_value(value)
        }
        "transaction-finalize"=>{
            let selected:transaction::finalization::Authorization=strict_json::decode(
                &read_document(&path(args,"--authorization")?,262_144)?,262_144)?;
            serde_json::to_value(transaction::finalization::commit(&plan,&approval,&selected,&verified,token)?)
        }
        _=>return Err(error(Code::Usage,"unknown qualified transaction operation"))
    }.map_err(|_|error(Code::InvalidInput,"transaction result encoding"))?;
    success(&args.command,value,Outcome::Complete).map(Some)
}
