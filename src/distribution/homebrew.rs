//! Freeze selected Homebrew kegs into an ordinary candidate suite-install request.
//! No brew command, download, provider launch, installation or publisher assertion.
use super::*;
use crate::release_cohort::{Artifact,Contract as ContractPin,Implementation,Requirement,Row};
use serde_json::Value;
pub const REGISTRATION_SCHEMA:&str="flow.homebrew-registration-request/v1";
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registration {
    pub schema_version:String,pub target:String,pub flow_prefix:NativePath,pub aniflow_prefix:NativePath,
    pub flow_adapter:FilePin,pub aniflow_adapter:FilePin,
    pub output_directory:NativePath,pub install_directory:NativePath,
}
impl Registration {
    pub fn from_json_slice(raw:&[u8])->Result<Self,Error>{
        if raw.len()>131_072{return Err(error(Code::InvalidInput,"Homebrew registration request bound"));}
        let value:Self=serde_json::from_slice(raw).map_err(|_|error(Code::InvalidInput,"closed Homebrew registration request required"))?;
        if value.schema_version!=REGISTRATION_SCHEMA||Some(value.target.as_str())!=native::host_target(){
            return Err(error(Code::Unavailable,"registration target must be this supported native host"));
        }
        for p in [&value.flow_prefix,&value.aniflow_prefix,&value.output_directory,&value.install_directory]{path(p)?;}
        pin(&value.flow_adapter)?;pin(&value.aniflow_adapter)?;
        Ok(value)
    }
}
fn bad()->Error{error(Code::InvalidInput,"Homebrew adapter, descriptor or target identity differs")}
fn value(pin:&FilePin,token:&dyn CancellationSignal)->Result<Value,Error>{
    pin.current(1_048_576,token)?;
    serde_json::from_slice(&command::read_document(&path(&pin.path)?,1_048_576)?).map_err(|_|bad())
}
fn string<'a>(v:&'a Value,key:&str)->Result<&'a str,Error>{v[key].as_str().ok_or_else(bad)}
fn revision(v:&Value)->Result<String,Error>{
    let value=string(v,"source_revision")?;
    if value.len()!=40||!value.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err(bad());}Ok(value.into())
}
fn selected_asset<'a>(adapter:&'a Value,target:&str)->Result<&'a Value,Error>{
    let assets=adapter["assets"].as_array().filter(|a|!a.is_empty()&&a.len()<=3).ok_or_else(bad)?;
    let selected=assets.iter().filter(|a|a["target"]==target).collect::<Vec<_>>();
    if selected.len()!=1||adapter["publication_performed"]!=false||adapter["native_qualification_established"]!=false{return Err(bad());}
    for item in assets {
        for field in ["archive_sha256","executable_sha256","descriptor_sha256"] {
            if !item[field].as_str().is_some_and(release_cohort::is_digest){return Err(bad());}
        }
    }
    Ok(selected[0])
}
struct Selected {tool:Tool,root:PathBuf,executable:FilePin,descriptor:FilePin,adapter:FilePin,asset:Value,version:String,revision:String}
fn selected(tool:Tool,prefix:&NativePath,adapter_pin:&FilePin,target:&str,token:&dyn CancellationSignal)->Result<Selected,Error>{
    let metadata=value(adapter_pin,token)?;
    let root=fs::canonicalize(path(prefix)?).map_err(|_|error(Code::InvalidInput,"explicit current Homebrew prefix unavailable"))?;
    directory(&root)?;
    let tool_name=name(tool);let schema=if tool==Tool::Flow{"flow.release-contract/v1"}else{"aniflow.release-contract/v1"};
    if metadata["schema"]!=format!("{tool_name}.homebrew-adapter/v1")||metadata["repository"]!=format!("egohygiene/{tool_name}"){return Err(bad());}
    let asset=selected_asset(&metadata,target)?.clone();let revision=revision(&metadata)?;
    if asset["source_revision"]!=revision{return Err(bad());}
    let raw_version=string(&metadata,"version")?;
    let version=if tool==Tool::Aniflow{raw_version.strip_prefix('v').ok_or_else(bad)?}else{raw_version}.to_owned();
    if semver::Version::parse(&version).is_err()||tool==Tool::Flow&&version!=env!("CARGO_PKG_VERSION"){return Err(bad());}
    let executable=FilePin::observe(&NativePath::from_path(&root.join("libexec/bin").join(tool_name)),MAX_FILE,token)?;
    let descriptor=FilePin::observe(&NativePath::from_path(&root.join("libexec/contracts").join(format!("{tool_name}-release-contract-v1.json"))),MAX_JSON,token)?;
    let description:Value=serde_json::from_slice(&command::read_document(&path(&descriptor.path)?,MAX_JSON)?).map_err(|_|bad())?;
    if asset["executable_sha256"]!=executable.sha256||asset["descriptor_sha256"]!=descriptor.sha256
        ||description["schema_version"]!=schema||description["tool"]!=tool_name||description["version"]!=version
        ||description["qualification"]!="not_established_by_contract_description" {return Err(bad());}
    if tool==Tool::Aniflow {
        for id in [native::managed::PROFILE,"music-video-source-v1"] {
            if !description["profiles"].as_array().is_some_and(|a|a.iter().any(|p|p["id"]==id&&p["source_mutation"]==false)){return Err(bad());}
        }
    }else if !["upscale-prepare","managed-run","upscale-plan","upscale-run","upscale-status","brew-register"].iter()
        .all(|command|description["commands"].as_array().is_some_and(|a|a.iter().any(|v|v.as_str()==Some(*command)))){return Err(bad());}
    let expected_archive=if tool==Tool::Flow{format!("flow-v{version}-{target}-homebrew.tar.gz")}else{format!("aniflow-v{version}-{target}.tar.gz")};
    if asset["archive"]!=expected_archive{return Err(bad());}
    Ok(Selected{tool,root,executable,descriptor,adapter:adapter_pin.clone(),asset,version,revision})
}
fn row(selected:&Selected,target:&str,profile:&str,preparation:bool)->Row{
    let tool_name=name(selected.tool);
    let effects=if preparation{vec!["read_originals","write_new_outputs","write_managed_cache","retain_managed_packages",
        "download_verified_managed_assets","direct_provider","trusted_unconfined"]}else{vec!["read_originals","write_new_outputs","direct_provider","trusted_unconfined"]};
    let requirements=if selected.tool==Tool::Aniflow{vec![
        Requirement{id:"exact-ffmpeg".into(),kind:"runtime".into(),constraint:"FFmpeg/ffprobe8.0.1; actual native capability qualification pending".into(),preparation:"select explicit exact local tool paths; a moving formula is insufficient".into()},
        Requirement{id:"managed-runtime".into(),kind:"tool-model".into(),constraint:"exact selected tool/model/license/runtime closure; current retention; native GPU/media/storage qualification separate".into(),preparation:"explicit managed dependency approval before separate media approval".into()}]}else{vec![]};
    Row{id:format!("{tool_name}.{profile}.{target}"),tool:selected.tool,interface:if selected.tool==Tool::Flow{Interface::StandaloneCli}else{Interface::FlowRoute},
        target:target.into(),profile:profile.into(),input:if preparation{"exact managed preparation request"}else{"explicit pinned project/source/configuration"}.into(),
        output:if preparation{"frozen unqualified dependency/configuration packet"}else{"owned output and current acceptance evidence"}.into(),
        effects:effects.into_iter().map(str::to_owned).collect(),implementation:Implementation::Implemented,
        artifact:Some(Artifact{version:selected.version.clone(),source_revision:selected.revision.clone(),name:tool_name.into(),
            sha256:selected.executable.sha256.clone(),byte_count:selected.executable.byte_count,
            release_url:format!("https://github.com/egohygiene/{tool_name}/releases/download/v{}/{}",selected.version,selected.asset["archive"].as_str().unwrap_or(""))}),
        contracts:vec![ContractPin{identifier:if selected.tool==Tool::Flow{"flow.release-contract/v1"}else{"aniflow.release-contract/v1"}.into(),sha256:selected.descriptor.sha256.clone()}],
        requirements,owner_issue:format!("https://github.com/egohygiene/{}/issues/{}",if selected.tool==Tool::Flow{"flow"}else{"aniflow"},if selected.tool==Tool::Flow{71}else{299}),
        next_action:"candidate file identity only; use exact suite installation acknowledgement and separate current native qualification/approval".into()}
}
fn tool(selected:&Selected,row_id:String,token:&dyn CancellationSignal)->Result<SelectedTool,Error>{
    let mut extras=vec![Extra{name:"homebrew-adapter.json".into(),file:selected.adapter.clone()}];
    for file in ["LICENSE","THIRD_PARTY_NOTICES.txt"] {
        let location=selected.root.join("libexec").join(file);
        if fs::symlink_metadata(&location).is_ok(){
            extras.push(Extra{name:file.into(),file:FilePin::observe(&NativePath::from_path(&location),MAX_JSON,token)?});
        }else if file=="LICENSE"{return Err(error(Code::InvalidInput,"packaged product license missing"));}
    }
    Ok(SelectedTool{tool:selected.tool,row_id,executable:selected.executable.clone(),
        contracts:vec![Contract{identifier:if selected.tool==Tool::Flow{"flow.release-contract/v1"}else{"aniflow.release-contract/v1"}.into(),file:selected.descriptor.clone()}],extras})
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {schema_version:String,registration:Registration,flow_root:NativePath,aniflow_root:NativePath,cohort:FilePin,request:FilePin,sources:Vec<FilePin>}
#[derive(Debug,Clone,Serialize)]
pub struct Prepared {
    pub schema_version:String,pub directory:NativePath,pub receipt_sha256:String,pub request:FilePin,
    pub cohort:FilePin,pub installation_performed:bool,pub provider_invoked:bool,pub publisher_authenticated:bool,pub native_qualified:bool,
}
/// Freezes explicit current opt-prefix resolution into immutable physical file pins.
pub fn prepare(registration:&Registration,token:&dyn CancellationSignal)->Result<Prepared,Error>{
    let registration=Registration::from_json_slice(&json(registration)?)?;
    let flow=selected(Tool::Flow,&registration.flow_prefix,&registration.flow_adapter,&registration.target,token)?;
    let ani=selected(Tool::Aniflow,&registration.aniflow_prefix,&registration.aniflow_adapter,&registration.target,token)?;
    let root=path(&registration.output_directory)?;let install=path(&registration.install_directory)?;
    for a in [&root,&install] {
        for b in [&flow.root,&ani.root,&path(&flow.adapter.path)?,&path(&ani.adapter.path)?] {
            if a.starts_with(b)||b.starts_with(a){return Err(error(Code::InvalidInput,"registration/install output overlaps selected Homebrew/source records"));}
        }
    }
    if root.starts_with(&install)||install.starts_with(&root)||fs::symlink_metadata(&install).is_ok(){
        return Err(error(Code::RecoveryRequired,"fresh separate suite installation and registration roots required"));
    }
    let flow_row=row(&flow,&registration.target,"upscale-orchestration-v1",false);
    let source_row=row(&ani,&registration.target,"music-video-source-v1",false);
    let preparation_row=row(&ani,&registration.target,native::managed::PROFILE,true);
    let rows=vec![flow_row.clone(),source_row.clone(),preparation_row];
    let cohort=Cohort{schema_version:release_cohort::COHORT_SCHEMA.into(),
        id:format!("homebrew-candidate-{}-{}-{}",flow.version,ani.version,registration.target),
        flow_version:flow.version.clone(),targets:vec![registration.target.clone()],retained_rows:rows.iter().map(|r|r.id.clone()).collect(),rows};
    cohort.validate().map_err(|_|bad())?;
    let tools=vec![tool(&flow,flow_row.id,token)?,tool(&ani,source_row.id,token)?];
    let cohort_bytes=json(&cohort)?;
    let cohort_pin=FilePin{path:NativePath::from_path(&root.join("cohort.json")),sha256:hash(&cohort_bytes),byte_count:cohort_bytes.len() as u64};
    let request=Request{schema_version:REQUEST_SCHEMA.into(),cohort:cohort_pin.clone(),target:registration.target.clone(),
        install_directory:registration.install_directory.clone(),tools,timeout_ms:120_000,maximum_total_bytes:2_147_483_648};
    request.validate()?;
    let sources=request.sources().into_iter().filter(|pin|pin.path!=cohort_pin.path).cloned().collect::<Vec<_>>();
    for source in &sources{source.current(MAX_FILE,token)?;}
    create(&root)?;write(&root.join("cohort.json"),&cohort_bytes,false)?;
    validate_cohort(&request,token)?;
    let request_bytes=json(&request)?;write(&root.join("suite-install-request.json"),&request_bytes,false)?;
    let request_pin=FilePin{path:NativePath::from_path(&root.join("suite-install-request.json")),sha256:hash(&request_bytes),byte_count:request_bytes.len() as u64};
    for source in &sources{source.current(MAX_FILE,token)?;}
    let record=Record{schema_version:"flow.homebrew-registration/v1".into(),registration,
        flow_root:NativePath::from_path(&flow.root),aniflow_root:NativePath::from_path(&ani.root),cohort:cohort_pin,request:request_pin,sources};
    let record_bytes=json(&record)?;write(&root.join("registration.json"),&record_bytes,false)?;
    status(&NativePath::from_path(&root),&hash(&record_bytes),token)
}
pub fn status(directory:&NativePath,receipt_sha256:&str,token:&dyn CancellationSignal)->Result<Prepared,Error>{
    if !release_cohort::is_digest(receipt_sha256){return Err(bad());}
    let root=path(directory)?;let raw=command::read_document(&root.join("registration.json"),MAX_JSON)?;
    if hash(&raw)!=receipt_sha256{return Err(error(Code::StalePlan,"registration marker changed"));}
    let record:Record=serde_json::from_slice(&raw).map_err(|_|bad())?;
    if record.schema_version!="flow.homebrew-registration/v1"||record.registration.output_directory!=*directory
        ||path(&record.cohort.path)?!=root.join("cohort.json")||path(&record.request.path)?!=root.join("suite-install-request.json")
        ||record.sources.len()>64{return Err(bad());}
    for source in &record.sources{source.current(MAX_FILE,token)?;}
    record.request.current(1_048_576,token)?;record.cohort.current(1_048_576,token)?;
    let request=Request::from_json_slice(&command::read_document(&path(&record.request.path)?,1_048_576)?)?;
    if request.cohort!=record.cohort||request.install_directory!=record.registration.install_directory||request.target!=record.registration.target{
        return Err(error(Code::StalePlan,"registered suite request scope changed"));
    }
    validate_cohort(&request,token)?;
    for source in request.sources(){source.current(MAX_FILE,token)?;}
    if command::read_document(&root.join("registration.json"),MAX_JSON)?!=raw{return Err(error(Code::StalePlan,"registration changed during observation"));}
    Ok(Prepared{schema_version:"flow.homebrew-registration-status/v1".into(),directory:directory.clone(),receipt_sha256:receipt_sha256.into(),
        request:record.request,cohort:record.cohort,installation_performed:false,provider_invoked:false,publisher_authenticated:false,native_qualified:false})
}

#[cfg(test)]
mod tests {
    use super::*;
    fn adapter()->Value{serde_json::json!({"publication_performed":false,"native_qualification_established":false,
        "assets":[{"target":"aarch64-apple-darwin","archive_sha256":"a".repeat(64),"executable_sha256":"b".repeat(64),"descriptor_sha256":"c".repeat(64)}]})}
    #[test]fn metadata_cannot_assert_qualification_or_ambiguous_target(){
        let mut value=adapter();assert!(selected_asset(&value,"aarch64-apple-darwin").is_ok());
        value["native_qualification_established"]=serde_json::json!(true);assert!(selected_asset(&value,"aarch64-apple-darwin").is_err());
        let mut value=adapter();let duplicate=value["assets"][0].clone();value["assets"].as_array_mut().unwrap().push(duplicate);
        assert!(selected_asset(&value,"aarch64-apple-darwin").is_err());
    }
    #[test]fn metadata_requires_exact_hashes_and_full_source_revision(){
        let mut value=adapter();value["assets"][0]["executable_sha256"]=serde_json::json!("short");
        assert!(selected_asset(&value,"aarch64-apple-darwin").is_err());
        assert!(revision(&serde_json::json!({"source_revision":"main"})).is_err());
        assert_eq!(revision(&serde_json::json!({"source_revision":"d".repeat(40)})).unwrap(),"d".repeat(40));
    }
}
