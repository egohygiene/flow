//! Thin product delivery over upscale authoring, managed preparation and native owners.
use super::*;
use crate::{native,project::upscale};
fn text(args:&Arguments,key:&str)->Result<String,Error>{
    args.options.get(key).and_then(|v|v.to_str()).filter(|v|!v.is_empty()&&v.len()<=4096)
        .map(str::to_owned).ok_or_else(||error(Code::Usage,"explicit bounded UTF-8 option required"))
}
fn managed_plan(args:&Arguments)->Result<native::managed::Plan,Error>{
    native::managed::Plan::from_json_slice(&read_document(&path(args,"--plan")?,16_777_216)?)
}
fn upscale_plan(args:&Arguments)->Result<upscale::journey::Plan,Error>{
    upscale::journey::Plan::from_json_slice(&read_document(&path(args,"--plan")?,16_777_216)?)
}
fn pin(args:&Arguments,directory:&str,hash:&str)->Result<native::managed::Pin,Error>{
    Ok(native::managed::Pin{directory:NativePath::from_path(&path(args,directory)?),receipt_sha256:text(args,hash)?})
}
pub(super) fn execute(args:&Arguments,token:&dyn CancellationSignal)->Result<Option<Envelope>,Error>{
    let value=match args.command.as_str(){
        "upscale-paths"=>{
            let optional=|key:&str|if args.options.contains_key(key){path(args,key).map(Some)}else{Ok(None)};
            let settings=upscale::paths::Settings{workspace:optional("--workspace")?,managed_cache_directory:optional("--managed-cache-directory")?,
                config_directory:optional("--config-directory")?,state_directory:optional("--state-directory")?};
            success(&args.command,upscale::paths::resolve(&path(args,"--project-directory")?,&text(args,"--project-id")?,&settings,&upscale::paths::environment())?,Outcome::Complete)?
        },
        "upscale-preflight"=>{
            let input=path(args,"--project")?;let raw=read_document(&input,262_144)?;
            let project=upscale::Project::from_json_slice(&raw)?;
            let root=path(args,"--output-directory")?;
            if root.starts_with(&input)||input.starts_with(&root){
                return Err(error(Code::InvalidInput,"preflight output overlaps project input"));
            }
            let resume=match(args.options.contains_key("--upscale-plan"),args.options.contains_key("--native-run-directory")){
                (false,false)=>None,
                (true,true)=>Some(upscale::preflight::Resume{
                    plan:upscale::journey::Plan::from_json_slice(&read_document(&path(args,"--upscale-plan")?,16_777_216)?)?,
                    native_run_directory:NativePath::from_path(&path(args,"--native-run-directory")?),
                }),
                _=>return Err(error(Code::Usage,"preflight resume requires both exact upscale plan and native run directory")),
            };
            let source_capture_bytes=match args.options.get("--source-capture-bytes"){
                None=>67_108_864,
                Some(value)=>value.to_str().and_then(|s|s.parse::<u64>().ok())
                    .ok_or_else(||error(Code::Usage,"bounded source capture bytes required"))?,
            };
            let request=upscale::preflight::Request{schema_version:upscale::preflight::REQUEST_SCHEMA.into(),
                project,output_directory:NativePath::from_path(&root),
                trusted_unconfined:args.acknowledge_trusted_unconfined,source_capture_bytes,resume};
            let report=upscale::preflight::observe(&request,token)?;
            if read_document(&input,262_144)?!=raw{return Err(error(Code::StalePlan,"project file changed during preflight"));}
            let outcome=if report.state=="pending_native_checks"{Outcome::Partial}else{Outcome::Unavailable};
            success(&args.command,report,outcome)?
        },
        "upscale-readiness"=>{
            let project=upscale::Project::from_json_slice(&read_document(&path(args,"--project")?,262_144)?)?;
            let report=upscale::readiness::observe(&project,token)?;
            let outcome=if report.can_review_dependency_preparation{Outcome::Partial}else{Outcome::Unavailable};
            success(&args.command,report,outcome)?
        },
        "upscale-owner-request"=>{
            cancelled(token)?;
            let input=path(args,"--project")?;
            let raw=read_document(&input,262_144)?;
            let project=upscale::Project::from_json_slice(&raw)?;
            let owner=upscale::owner_request(&project)?;
            let output=path(args,"--output")?;
            let mut protected=vec![input.clone(),native::path(&project.workspace)?,
                native::path(&project.video)?,native::path(&project.installation.root)?];
            protected.extend(upscale::configuration(&project.aniflow_configuration)?);
            protected.extend(project.tool_directories.iter().map(native::path).collect::<Result<Vec<_>,_>>()?);
            for selected in protected {
                if output.starts_with(&selected)||selected.starts_with(&output){
                    return Err(error(Code::InvalidInput,"owner request output overlaps selected input or reserved workspace"));
                }
            }
            cancelled(token)?;
            if read_document(&input,262_144)?!=raw{return Err(error(Code::StalePlan,"upscale project changed during export"));}
            write_document(&output,&owner)?;
            let file=native::FilePin::observe(&NativePath::from_path(&output),262_144,token)?;
            success(&args.command,json!({"schema_version":"flow.upscale-owner-request-export/v1",
                "project_sha256":project.sha256()?,"file":file,"provider_invoked":false,
                "media_inspected":false,"approvals_generated":false}),Outcome::Complete)?
        },
        "upscale-resolve"=>{
            let preset_path=path(args,"--preset")?;let selection_path=path(args,"--selection")?;
            let preset=read_document(&preset_path,262_144)?;let selection=read_document(&selection_path,262_144)?;
            let resolution=upscale::resolve(&preset,&selection)?;
            let output=path(args,"--output")?;let workspace=native::path(&resolution.project.workspace)?;
            let mut protected=vec![preset_path.clone(),selection_path.clone(),workspace,
                native::path(&resolution.project.video)?,native::path(&resolution.project.installation.root)?];
            protected.extend(upscale::configuration(&resolution.project.aniflow_configuration)?);
            protected.extend(resolution.project.tool_directories.iter().map(native::path).collect::<Result<Vec<_>,_>>()?);
            for selected in protected {
                if output.starts_with(&selected)||selected.starts_with(&output){return Err(error(Code::InvalidInput,"resolved project output overlaps selected input or reserved workspace"));}
            }
            if read_document(&preset_path,262_144)?!=preset||read_document(&selection_path,262_144)?!=selection{
                return Err(error(Code::StalePlan,"upscale preset or selection changed"));
            }
            write_document(&output,&resolution.project)?;
            success(&args.command,resolution,Outcome::Complete)?
        },
        "upscale-preview"|"upscale-prepare"=>{
            let project=upscale::Project::from_json_slice(&read_document(&path(args,"--project")?,262_144)?)?;
            if args.command=="upscale-preview"{success(&args.command,upscale::preview(&project,token)?,Outcome::Complete)?}
            else{success(&args.command,upscale::prepare(&project,token)?,Outcome::Complete)?}
        },
        "upscale-project-status"=>success(&args.command,upscale::status(&NativePath::from_path(&path(args,"--workspace")?),&text(args,"--record-sha256")?,token)?,Outcome::Complete)?,
        "managed-approve"=>{
            let plan=managed_plan(args)?;
            let download=match text(args,"--allow-managed-download")?.as_str(){"true"=>true,"false"=>false,_=>return Err(error(Code::Usage,"--allow-managed-download requires true or false"))};
            let approval=native::managed::approve(&plan,text(args,"--approved-by")?,args.acknowledge_trusted_unconfined,args.acknowledge_unqualified_candidate,download)?;
            native::managed::save_document(&plan,&path(args,"--output")?,&approval)?;
            success(&args.command,approval,Outcome::Complete)?
        },
        "managed-run"=>{
            let plan=managed_plan(args)?;
            let approval:native::managed::Approval=strict_json::decode(&read_document(&path(args,"--approval")?,16_384)?,16_384)?;
            success(&args.command,native::managed::run(&plan,&approval,token)?,Outcome::Complete)?
        },
        "managed-status"=>success(&args.command,native::managed::status(&pin(args,"--directory","--receipt-sha256")?,token)?,Outcome::Complete)?,
        "upscale-plan"=>{
            let plan=upscale::journey::plan(&pin(args,"--preparation-directory","--preparation-sha256")?,token)?;
            upscale::journey::save_document(&plan,&path(args,"--output")?,&plan)?;
            success(&args.command,plan,Outcome::Complete)?
        },
        "upscale-approve"=>{
            let plan=upscale_plan(args)?;
            let approval=upscale::journey::approve(&plan,text(args,"--approved-by")?,args.acknowledge_trusted_unconfined,args.acknowledge_unqualified_candidate)?;
            upscale::journey::save_document(&plan,&path(args,"--output")?,&approval)?;
            success(&args.command,approval,Outcome::Complete)?
        },
        "upscale-run"=>{
            let plan=upscale_plan(args)?;
            let approval:upscale::journey::Approval=strict_json::decode(&read_document(&path(args,"--approval")?,16_384)?,16_384)?;
            success(&args.command,upscale::journey::run(&plan,&approval,token)?,Outcome::Complete)?
        },
        "upscale-status"=>{
            let status=upscale::journey::status(&upscale_plan(args)?,token)?;
            let outcome=if status.native.state==native::State::Complete{Outcome::Complete}else{Outcome::RecoveryRequired};
            success(&args.command,status,outcome)?
        },
        "upscale-resume"=>success(&args.command,upscale::journey::resume(&upscale_plan(args)?,&path(args,"--native-run-directory")?,token)?,Outcome::Complete)?,
        _=>return Ok(None),
    };Ok(Some(value))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn parse_values(values:&[&str])->Result<Arguments,Error>{parse(values.iter().map(OsString::from).collect())}
    #[test]fn managed_download_authority_is_explicit_and_scoped(){
        assert!(parse_values(&["managed-approve","--plan","/plan","--approved-by","szmyty","--output","/approval"]).is_err());
        assert!(parse_values(&["upscale-run","--plan","/plan","--approval","/approval","--allow-managed-download","true"]).is_err());
    }
    #[test]fn native_resume_never_guesses_its_locator(){
        assert!(parse_values(&["upscale-resume","--plan","/plan"]).is_err());
        assert!(parse_values(&["upscale-resume","--plan","/plan","--native-run-directory","/exact"]).is_ok());
    }
    #[test]fn approval_flags_do_not_authorize_a_run_command(){
        assert!(parse_values(&["upscale-run","--plan","/plan","--approval","/approval","--acknowledge-trusted-unconfined"]).is_err());
    }
    #[test]fn owner_export_requires_explicit_paths_and_rejects_execution_authority(){
        assert!(parse_values(&["upscale-owner-request","--project","/project.json"]).is_err());
        assert!(parse_values(&["upscale-owner-request","--project","/project.json","--output","/owner.json"]).is_ok());
        assert!(parse_values(&["upscale-owner-request","--project","/project.json","--output","/owner.json","--allow-managed-download","true"]).is_err());
        assert!(parse_values(&["upscale-owner-request","--project","/project.json","--output","/owner.json","--acknowledge-trusted-unconfined"]).is_err());
    }

}

#[cfg(test)]
mod preflight_arguments{
    use super::*;
    fn selected(values:&[&str])->Result<Arguments,Error>{parse(values.iter().map(OsString::from).collect())}
    #[test]fn preflight_requires_output_and_accepts_only_its_selected_read_effect_acknowledgement(){
        assert!(selected(&["upscale-preflight","--project","/project.json"]).is_err());
        assert!(selected(&["upscale-preflight","--project","/project.json","--output-directory","/new",
            "--acknowledge-trusted-unconfined"]).is_ok());
        assert!(selected(&["upscale-readiness","--project","/project.json","--acknowledge-trusted-unconfined"]).is_err());
        assert!(selected(&["upscale-preflight","--project","/project.json","--output-directory","/new",
            "--allow-managed-download","true"]).is_err());
        assert!(selected(&["upscale-preflight","--project","/project.json","--output-directory","/new",
            "--acknowledge-unqualified-candidate"]).is_err());
    }
}
