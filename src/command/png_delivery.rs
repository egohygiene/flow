//! Thin fixed PNG stage delivery over the independent native owner.
use super::*;
use crate::optiflow_transaction::png;
use transaction_delivery::{evidence,file,text,flag};
pub(super) fn execute(args:&Arguments,token:&dyn CancellationSignal)->Result<Option<Envelope>,Error>{
    if !args.command.starts_with("png-"){return Ok(None);}
    if ["png-preview","png-approve-generation","png-generate","png-review"].contains(&args.command.as_str()){
        let s=png::Selection::from_json_slice(&read_document(&path(args,"--selection")?,262_144)?)?;
        if args.command=="png-preview"{return success(&args.command,png::preview(&s,token)?,Outcome::Complete).map(Some);}
        let e=evidence(args,token)?;
        let result=match args.command.as_str(){
            "png-approve-generation"=>{
                let a=png::approve_generation(&s,text(args,"--approved-by")?,args.acknowledge_trusted_unconfined,&e,token)?;
                png::save_document(&s,&path(args,"--output")?,&a)?;serde_json::to_value(a)
            }
            "png-generate"=>{
                let a:png::GenerationApproval=strict_json::decode(&read_document(&path(args,"--approval")?,262_144)?,262_144)?;
                serde_json::to_value(png::generate(&s,&a,&e,token)?)
            }
            _=>{
                let r=png::review(&s,&e,token)?;
                png::save_document(&s,&path(args,"--output")?,&r)?;serde_json::to_value(r)
            }
        }.map_err(|_|error(Code::InvalidInput,"PNG result encoding"))?;
        return success(&args.command,result,Outcome::Complete).map(Some);
    }
    let r=png::Review::from_json_slice(&read_document(&path(args,"--review")?,8_388_608)?)?;
    let e=evidence(args,token)?;
    if args.command=="png-approve-replacement"{
        let a=png::approve(&r,file(args,"--native-approval",token)?,text(args,"--approved-by")?,
            args.acknowledge_trusted_unconfined,&e,token)?;
        png::save_document(&r.selection,&path(args,"--output")?,&a)?;
        return success(&args.command,a,Outcome::Complete).map(Some);
    }
    if args.command=="png-status"{return success(&args.command,png::status(&r,&e,token)?,Outcome::Complete).map(Some);}
    let a:png::Approval=strict_json::decode(&read_document(&path(args,"--approval")?,262_144)?,262_144)?;
    let result=match args.command.as_str(){
        "png-apply"=>serde_json::to_value(png::apply(&r,&a,&e,token)?),
        "png-restore"=>serde_json::to_value(png::restore(&r,&a,&e,token)?),
        "png-finalize-preview"=>serde_json::to_value(png::finalization::preview(&r,&a,&e,token)?),
        "png-finalize-authorize"=>{
            let selected=png::finalization::authorize(&r,&a,file(args,"--preview",token)?,file(args,"--native-authorization",token)?,
                text(args,"--approved-by")?,flag(args,"--allow-irreversible-finalization")?,&e,token)?;
            png::save_document(&r.selection,&path(args,"--output")?,&selected)?;serde_json::to_value(selected)
        }
        "png-finalize"=>{
            let selected:png::finalization::Authorization=strict_json::decode(&read_document(&path(args,"--authorization")?,262_144)?,262_144)?;
            serde_json::to_value(png::finalization::commit(&r,&a,&selected,&e,token)?)
        }
        _=>return Err(error(Code::Usage,"unknown fixed PNG stage"))
    }.map_err(|_|error(Code::InvalidInput,"PNG result encoding"))?;
    success(&args.command,result,Outcome::Complete).map(Some)
}
