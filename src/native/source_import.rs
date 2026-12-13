//! Finite translation of one existing-video import. Native media acceptance stays Aniflow's.
use super::*;
pub(super) const PROFILE: &str = "source-video-import-v1";
const DOMAIN: &str = "flow.aniflow-source-import-acceptance/v1";
const ARTIFACT: &str = "imported_archival_master";
fn text<'a>(v:&'a Value,key:&str)->Result<&'a str,Error>{
    v.get(key).and_then(Value::as_str).ok_or_else(||error(Code::ProviderRefused,"source import string field missing"))
}
fn object<'a>(v:&'a Value,keys:&[&str])->Result<&'a serde_json::Map<String,Value>,Error>{
    let o=v.as_object().ok_or_else(||error(Code::InvalidInput,"source import object required"))?;
    if o.len()!=keys.len()||keys.iter().any(|k|!o.contains_key(*k)){
        return Err(error(Code::InvalidInput,"closed source import record required"));
    }Ok(o)
}
fn local(v:&Value,key:&str)->Result<PathBuf,Error>{
    path(&NativePath::from_path(Path::new(text(v,key)?)))
}
fn config(request:&Request)->Result<Value,Error>{
    let v:Value=command::strict_json::decode(&command::read_document(&path(&request.configuration)?,65_536)?,65_536)?;
    object(&v,&["schema","source_video","configuration","provider_executable"])?;
    object(&v["configuration"],&["schema","tools","audio"])?;
    if v["schema"]!="aniflow.source-video-import-request/v1"
        ||v["configuration"]["schema"]!="aniflow.source-video-import-configuration/v1"
        ||!matches!(v["configuration"]["audio"].as_str(),Some("aac_stream1"|"no_audio"))
        ||request.inputs.len()!=1||local(&v,"source_video")?!=path(&request.inputs[0])?
        ||local(&v,"provider_executable")?!=path(&request.provider_executable)?
        ||v["configuration"]["tools"]["schema"]!="aniflow.video-assembly-configuration/v1"
        ||!v["configuration"]["tools"]["delivery_metadata"].is_object(){
        return Err(error(Code::InvalidInput,"exact one-source import request/provider/audio/metadata selection required"));
    }
    Ok(v)
}
pub(super) fn validate_configuration(request:&Request,token:&dyn CancellationSignal)->Result<(),Error>{
    let v=config(request)?;
    let root=path(&request.run_directory)?;
    for name in ["ffmpeg","ffprobe"]{
        let tool=&v["configuration"]["tools"][name];
        object(tool,&["executable","version","sha256"])?;
        let file=local(tool,"executable")?;
        if tool["version"]!="8.0.1"||!tool["sha256"].as_str().is_some_and(release_cohort::is_digest)
            ||file.starts_with(&root)||root.starts_with(&file)
            ||!request.tool_directories.iter().any(|d|path(d).ok().as_deref()==file.parent()){
            return Err(error(Code::InvalidInput,"import tools require exact pins and explicit protected tool directories outside output"));
        }
        let pin=FilePin::observe(&NativePath::from_path(&file),536_870_912,token)?;
        if tool["sha256"]!=pin.sha256{return Err(error(Code::StalePlan,"source import tool bytes changed"));}
    }
    Ok(())
}
fn args(phase:&str)->Vec<OsString>{
    ["--output","json","video","import-source",phase].into_iter().map(OsString::from).collect()
}
const REQUEST_CONTRACT: &[u8] = include_bytes!("../../schemas/provider-snapshots/aniflow/source-video-import-request-v1.schema.json");
pub(super) fn validate_descriptor(descriptor:&Value)->Result<(),Error>{
    let sha=release_cohort::sha256(REQUEST_CONTRACT);
    if !descriptor["schemas"].as_array().is_some_and(|rows|rows.iter().any(|s|
        s["name"]=="source-video-import-request-v1"&&s["sha256"]==sha)){
        return Err(error(Code::Unavailable,"selected Aniflow descriptor does not advertise this exact owned import request contract"));
    }Ok(())
}
/// Expand only defaults supplied by the byte-pinned owner snapshot. No native
/// validator, media rule or provider default is independently reinvented.
fn normalized(selected:&Value)->Result<Value,Error>{
    let schema:Value=serde_json::from_slice(REQUEST_CONTRACT)
        .map_err(|_|error(Code::Unavailable,"owned import request snapshot malformed"))?;
    let properties=schema["$defs"]["tools"]["properties"].as_object()
        .ok_or_else(||error(Code::Unavailable,"owned import tool contract unavailable"))?;
    let mut result=selected.clone();
    let tools=result["configuration"]["tools"].as_object_mut()
        .ok_or_else(||error(Code::InvalidInput,"native import tools object required"))?;
    for (name,property) in properties{
        if !tools.contains_key(name){
            if let Some(default)=property.get("default"){tools.insert(name.clone(),default.clone());}
        }
    }Ok(result)
}
fn validate_intent(plan:&Plan,intent:&Value,selected:&Value)->Result<String,Error>{
    let payload=&intent["payload"];
    let sha=text(intent,"intent_sha256")?;
    let source=&plan.sources[0];
    if intent["schema"]!="aniflow.source-video-import-intent/v1"||!release_cohort::is_digest(sha)
        ||digest(payload)?!=sha||payload["source_sha256"]!=source.sha256
        ||payload["source_bytes"].as_u64()!=Some(source.byte_count)
        ||local(&payload["request"],"source_video")?!=path(&source.path)?
        ||local(&payload["request"],"provider_executable")?!=path(&plan.provider.path)?
        ||normalized(selected)?!=payload["request"]{
        return Err(error(Code::ProviderRefused,"native import intent differs from selected source/provider/configuration"));
    }
    Ok(sha.into())
}
fn validate_plan(plan:&Plan,native:&Value)->Result<String,Error>{
    let sha=text(native,"plan_sha256")?;
    let p=&native["payload"];
    let inputs=p["inputs"].as_array().ok_or_else(||error(Code::ProviderRefused,"import native inputs missing"))?;
    if native["schema"]!="aniflow.pipeline-plan/v1"||!release_cohort::is_digest(sha)
        ||digest(p)?!=sha||p["pipeline_name"]!="source-video-import"||inputs.len()!=1
        ||inputs[0]["id"]!="source_video"||inputs[0]["content_sha256"]!=plan.sources[0].sha256
        ||inputs[0]["byte_count"].as_u64()!=Some(plan.sources[0].byte_count)
        ||inputs[0]["file_count"]!=1
        ||!p["stages"].as_array().is_some_and(|s|s.len()==1&&s[0]["id"]=="source_video_import"
            &&s[0]["provider_lock"]["payload"]["provider"]["id"]=="org.egohygiene.aniflow.source-video-import"){
        return Err(error(Code::ProviderRefused,"native import plan source/profile/identity differs"));
    }Ok(sha.into())
}
fn validate_status(plan:&Plan,status:&Value,intent:&Value,run:&Path)->Result<(),Error>{
    let report=&status["report"];
    if status["schema"]!="aniflow.source-video-import-observation/v1"
        ||local(status,"run_directory")?!=run||report["schema"]!="aniflow.source-video-import-report/v1"
        ||report["operation"]["intent"]!=*intent||report["publication_authority"]!="none"
        ||report["media"]["native_qualified"]!=false
        ||report["media"]["full_decode_observed"]!=true||report["media"]["complete_clock_preserved"]!=true
        ||report["media"]["audio_packets_preserved"]!=true
        ||report["media"]["source"]["source_sha256"]!=plan.sources[0].sha256
        ||report["media"]["source"]["source_size_bytes"].as_u64()!=Some(plan.sources[0].byte_count)
        ||report["frames"]["source_decoded_rgb8_sha256"]!=report["frames"]["master_decoded_rgb8_sha256"]
        ||!report["frames"]["source_decoded_rgb8_sha256"].as_str().is_some_and(release_cohort::is_digest){
        return Err(error(Code::ProviderRefused,"native import observation lacks exact current source/frame/clock/audio acceptance"));
    }Ok(())
}
fn artifact(completion:&Value,native_sha:&str,status:&Value)->Result<(PathBuf,String,u64),Error>{
    let values=completion["artifacts"].as_array().ok_or_else(||error(Code::ProviderRefused,"import completion artifacts missing"))?;
    if completion["schema"]!="aniflow.final-video-handoff/v1"||completion["plan_sha256"]!=native_sha
        ||completion["publication_authority"]!="none"||completion["proof_state"]!="not_asserted"
        ||values.len()!=1{
        return Err(error(Code::ProviderRefused,"native import completion scope differs"));
    }
    for field in ["completion_id","plan_sha256","run_manifest_sha256","delivery_acceptance_sha256"]{
        if !completion[field].as_str().is_some_and(release_cohort::is_digest){
            return Err(error(Code::ProviderRefused,"native import completion digest missing"));
        }
    }
    let a=&values[0];let report=&status["report"];let sha=text(a,"sha256")?;
    let size=a["byte_count"].as_u64().filter(|n|*n>0).ok_or_else(||error(Code::ProviderRefused,"import master size missing"))?;
    let locator=local(a,"locator")?;
    if a["artifact_id"]!=ARTIFACT||a["variant"]!="clean_archival_master"||a["video_codec"]!="ffv1"
        ||a["pixel_format"]!="bgr0"||!release_cohort::is_digest(sha)
        ||a["private_report_sha256"]!=status["report_sha256"]
        ||report["output_sha256"]!=sha||report["output_bytes"].as_u64()!=Some(size)
        ||local(status,"candidate_path")?!=locator{
        return Err(error(Code::ProviderRefused,"only the new accepted FFV1 imported master may be projected"));
    }Ok((locator,sha.into(),size))
}
fn status(context:&Context<'_>,label:&str,run:&Path)->Result<Value,Error>{
    let mut a=args("status");a.extend(["--run-directory".into(),run.as_os_str().to_owned()]);
    aniflow::invoke(context,label,"video_source_import_status",&a)
}
pub(super) fn execute(context:&Context<'_>,resume:Option<&Path>)->Result<Receipt,Error>{
    validate_configuration(&context.plan.request,context.token)?;
    let selected=config(&context.plan.request)?;
    let descriptor=aniflow::invoke(context,"contract","release_contract",
        &["--output".into(),"json".into(),"release-contract".into()])?;
    let pinned:Value=read(&path(&context.plan.descriptor.path)?)?;
    if descriptor!=pinned{return Err(error(Code::Unavailable,"running import provider descriptor differs from selected pin"));}
    validate_descriptor(&descriptor)?;
    let mut i=args("intent");i.extend(["--request".into(),path(&context.plan.configuration.path)?.into_os_string()]);
    let intent=aniflow::invoke(context,"import-intent","video_source_import_intent",&i)?;
    let intent_sha=validate_intent(context.plan,&intent,&selected)?;
    let mut p=args("plan");p.extend(["--request".into(),path(&context.plan.configuration.path)?.into_os_string()]);
    let native_plan=aniflow::invoke(context,"plan","video_source_import_plan",&p)?;
    let native_sha=validate_plan(context.plan,&native_plan)?;
    write(&context.evidence.join("native-plan.json"),&native_plan)?;
    write(&context.evidence.join("native-intent.json"),&intent)?;
    let mut a=args(if resume.is_some(){"resume"}else{"run"});
    a.extend(["--request".into(),path(&context.plan.configuration.path)?.into_os_string()]);
    if let Some(run)=resume{
        context.require_native_run(run)?;
        let original:Value=read(&context.root.join("attempt-0000/native-plan.json"))?;
        let saved:Value=read(&run.join("plan/plan.json"))?;
        if original!=native_plan||saved!=native_plan{return Err(error(Code::RecoveryRequired,"import resume source/config/tools/native plan changed"));}
        a.extend(["--run-directory".into(),run.as_os_str().to_owned()]);
    }else{a.extend(["--output-directory".into(),context.native_root().into_os_string()]);}
    write(&context.evidence.join("transform-started.json"),&serde_json::json!({
        "schema_version":"flow.native-transform-attempt/v1","plan_sha256":context.plan.plan_sha256,
        "native_intent_sha256":intent_sha,"resume":resume.map(NativePath::from_path)}))?;
    let outcome=aniflow::invoke(context,"run",if resume.is_some(){"video_source_import_resume"}else{"video_source_import_run"},&a)?;
    let run=local(&outcome,"run_directory")?;
    context.require_native_run(&run)?;
    if outcome["schema"]!="aniflow.pipeline-run-outcome/v1"||outcome["plan_sha256"]!=native_sha
        ||resume.is_some_and(|expected|expected!=run){return Err(error(Code::ProviderRefused,"native import returned a different run/plan"));}
    let saved:Value=read(&run.join("plan/plan.json"))?;
    if saved!=native_plan{return Err(error(Code::ProviderRefused,"native import persisted a different plan"));}
    let before=status(context,"status-before",&run)?;
    validate_status(context.plan,&before,&intent,&run)?;
    let completion=aniflow::invoke(context,"completion","video_completion",
        &["--output".into(),"json".into(),"video".into(),"completion".into(),run.as_os_str().to_owned()])?;
    let entry=artifact(&completion,&native_sha,&before)?;
    let outputs=context.observe_artifacts(vec![entry])?;
    let after=status(context,"status-after",&run)?;
    if before!=after{return Err(error(Code::RecoveryRequired,"native import acceptance changed during observation"));}
    let evidence=serde_json::json!({"schema_version":DOMAIN,"native_plan":native_plan,"native_intent":intent,
        "native_status":after,"native_completion":completion,"source_pins":context.plan.sources,
        "scope":"native imported-master acceptance; foreign history and baked marks remain unattested; no creative/publication/release authority"});
    context.finish(&run,&intent_sha,&evidence,outputs)
}
pub(super) fn validate_retained(plan:&Plan,receipt:&Receipt,v:&Value)->Result<(),Error>{
    let selected=config(&plan.request)?;
    let run=path(&receipt.native_run)?;
    if v["schema_version"]!=DOMAIN||v["source_pins"]!=serde_json::to_value(&plan.sources).map_err(|_|error(Code::InvalidInput,"source pin encoding"))?
        ||validate_intent(plan,&v["native_intent"],&selected)?!=receipt.native_intent_sha256{
        return Err(error(Code::RecoveryRequired,"retained imported-master source/intent differs"));
    }
    let native_sha=validate_plan(plan,&v["native_plan"])?;
    validate_status(plan,&v["native_status"],&v["native_intent"],&run)?;
    let (file,sha,size)=artifact(&v["native_completion"],&native_sha,&v["native_status"])?;
    let saved:Value=read(&run.join("plan/plan.json"))?;
    let report_file=run.join("artifacts/source-video-import/private.json");
    let report_raw=command::read_document(&report_file,67_108_864)?;
    let report:Value=command::strict_json::decode(&report_raw,67_108_864)?;
    if saved!=v["native_plan"]||report!=v["native_status"]["report"]
        ||release_cohort::sha256(&report_raw)!=v["native_status"]["report_sha256"]
        ||receipt.artifacts.len()!=1||path(&receipt.artifacts[0].path)?!=file
        ||receipt.artifacts[0].sha256!=sha||receipt.artifacts[0].byte_count!=size{
        return Err(error(Code::RecoveryRequired,"retained imported master/report/native plan changed"));
    }Ok(())
}
pub(super) fn inventory(receipt:&Receipt,v:&Value)->Result<Vec<ArtifactDescription>,Error>{
    if v["schema_version"]!=DOMAIN||receipt.artifacts.len()!=1{
        return Err(error(Code::RecoveryRequired,"imported-master inventory requires one accepted output"));
    }
    let a=&v["native_completion"]["artifacts"][0];let file=&receipt.artifacts[0];
    if a["artifact_id"]!=ARTIFACT||a["variant"]!="clean_archival_master"
        ||local(a,"locator")?!=path(&file.path)?||a["sha256"]!=file.sha256
        ||a["byte_count"].as_u64()!=Some(file.byte_count){
        return Err(error(Code::RecoveryRequired,"imported-master role/identity changed"));
    }
    Ok(vec![ArtifactDescription {artifact_id:ARTIFACT.into(),purpose:"clean_archival_master".into(),file:file.clone()}])
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn only_owned_defaults_expand_and_explicit_metadata_is_exact(){
        let selected=serde_json::json!({"configuration":{"audio":"no_audio","tools":{
            "schema":"aniflow.video-assembly-configuration/v1","minimum_free_bytes":100,
            "delivery_metadata":{"schema":"aniflow.delivery-metadata-policy/v1","mode":"minimal","approved":{}}
        }}});
        let expanded=normalized(&selected).unwrap();
        assert_eq!(expanded["configuration"]["tools"]["minimum_free_bytes"],100);
        assert_eq!(expanded["configuration"]["tools"]["preset"],"slow");
        assert_eq!(expanded["configuration"]["tools"]["delivery_metadata"],selected["configuration"]["tools"]["delivery_metadata"]);
        let mut changed=expanded.clone();
        changed["configuration"]["tools"]["delivery_metadata"]["approved"]["title"]=serde_json::json!("unreviewed");
        assert_ne!(normalized(&selected).unwrap(),changed);
        assert!(normalized(&serde_json::json!({"configuration":{"tools":[]}})).is_err());
    }
    #[test]
    fn raw_h264_or_another_role_cannot_be_promoted_to_an_accepted_imported_master(){
        let sha="a".repeat(64);let report="b".repeat(64);let output="c".repeat(64);
        let status=serde_json::json!({"report_sha256":report,"candidate_path":"/private/native/master.mp4",
            "report":{"output_sha256":output,"output_bytes":100}});
        let completion=serde_json::json!({"schema":"aniflow.final-video-handoff/v1",
            "completion_id":sha,"plan_sha256":sha,"run_manifest_sha256":sha,"delivery_acceptance_sha256":sha,
            "publication_authority":"none","proof_state":"not_asserted","artifacts":[{
                "artifact_id":ARTIFACT,"variant":"clean_archival_master","video_codec":"ffv1","pixel_format":"bgr0",
                "locator":"/private/native/master.mp4","sha256":output,"byte_count":100,"private_report_sha256":report}]});
        artifact(&completion,&sha,&status).unwrap();
        for (field,value) in [("video_codec","h264"),("variant","destination_copy"),("artifact_id","raw_source")] {
            let mut bad=completion.clone();bad["artifacts"][0][field]=serde_json::json!(value);
            assert!(artifact(&bad,&sha,&status).is_err(),"{field}");
        }
        let mut bad=completion;bad["publication_authority"]=serde_json::json!("approved");
        assert!(artifact(&bad,&sha,&status).is_err());
    }
    #[test]
    fn import_arguments_preserve_paths_as_separate_values(){
        let mut a=args("resume");a.extend(["--request".into(),"/private/曲 title/request.json".into()]);
        assert_eq!(a.iter().map(|v|v.to_string_lossy()).collect::<Vec<_>>(),
            ["--output","json","video","import-source","resume","--request","/private/曲 title/request.json"]);
    }
}
