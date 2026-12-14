//! Native local summary translation. Renderflow owns capture, inference and review.
use super::*;
use std::net::SocketAddr;

pub(super) const PROFILE: &str = "publication-summary-local-v1";
const CONFIG_SCHEMA: &str = "flow.renderflow-summary-configuration/v1";
const ACCEPTANCE_SCHEMA: &str = "flow.renderflow-summary-acceptance/v1";
const SCOPE: &str = "retained byte and candidate relationships only; no fresh inference, semantic review, runtime attestation or publication authority";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    schema_version: String,
    recipe: FilePin,
    runtime_profile: FilePin,
    catalog: FilePin,
    /// Select the native contract explicitly, never an implicit portable-profile downgrade.
    acknowledge_native_budget_scope: bool,
}
fn configuration(request: &Request, token: &dyn CancellationSignal) -> Result<Configuration, Error> {
    let bytes = command::read_document(&path(&request.configuration)?, 65536)?;
    let value: Configuration = serde_json::from_slice(&bytes)
        .map_err(|_| error(Code::InvalidInput, "closed native summary configuration required"))?;
    if value.schema_version != CONFIG_SCHEMA || !value.acknowledge_native_budget_scope {
        return Err(error(Code::InvalidInput, "explicit native summary budget contract required"));
    }
    for (pin, maximum) in [(&value.recipe,65536),(&value.runtime_profile,65536),(&value.catalog,2_097_152)] {
        pin.current(maximum, token)?;
        let selected = path(&pin.path)?;
        let root = path(&request.run_directory)?;
        if selected.starts_with(&root) || root.starts_with(&selected) {
            return Err(error(Code::InvalidInput,"summary output overlaps nested configuration"));
        }
    }
    Ok(value)
}
fn document(pin: &FilePin, maximum: u64) -> Result<Value, Error> {
    let value: Value = serde_json::from_slice(&command::read_document(&path(&pin.path)?, maximum)?)
        .map_err(|_| error(Code::InvalidInput,"native summary JSON required"))?;
    if !value.is_object() {
        return Err(error(Code::InvalidInput,"native summary JSON object required"));
    }
    Ok(value)
}
fn array<'a>(value: &'a Value, key: &str, maximum: usize) -> Result<&'a Vec<Value>, Error> {
    value.get(key).and_then(Value::as_array).filter(|a| !a.is_empty() && a.len()<=maximum)
        .ok_or_else(|| error(Code::ProviderRefused,"bounded summary membership required"))
}
fn string<'a>(value: &'a Value, key: &str) -> Result<&'a str, Error> {
    value.get(key).and_then(Value::as_str)
        .ok_or_else(||error(Code::ProviderRefused,"native summary string required"))
}
fn local_profile(value: &Value) -> Result<(), Error> {
    if value["schema_version"] != "renderflow.ai-runtime-profile/v1"
        || !matches!(value["mode"].as_str(),Some("disabled"|"local_only"))
        || value.get("credential_env").is_some_and(|v| !v.is_null())
        || value["budgets"].get("max_cost_microunits").is_some_and(|v| !v.is_null())
    {
        return Err(error(Code::Unavailable,
            "only exact native disabled/local profiles without credentials or hard-cost promises are supported; portable context/memory/disk guarantees are not translated"));
    }
    if value["mode"]=="local_only" {
        let endpoint=string(value,"endpoint")?.trim_end_matches('/');
        let (scheme,authority)=endpoint.split_once("://")
            .ok_or_else(||error(Code::InvalidInput,"literal loopback endpoint required"))?;
        let socket:SocketAddr=authority.parse()
            .map_err(|_|error(Code::InvalidInput,"literal loopback endpoint and port required"))?;
        if !matches!(scheme,"http"|"https") || !socket.ip().is_loopback()
            || socket.port()==0 || value["local_service_egress_disabled"]!=true
        {
            return Err(error(Code::InvalidInput,"explicit local service egress declaration required"));
        }
    }
    Ok(())
}
pub(super) fn validate_configuration(request: &Request, token: &dyn CancellationSignal) -> Result<(), Error> {
    let config=configuration(request,token)?;
    let profile=document(&config.runtime_profile,65536)?;
    local_profile(&profile)?;
    let recipe=document(&config.recipe,65536)?;
    if recipe["schema_version"]!="renderflow.publication-summary/v1" {
        return Err(error(Code::InvalidInput,"native summary recipe required"));
    }
    let sources=array(&recipe,"sources",8)?;
    if sources.len()!=request.inputs.len() {
        return Err(error(Code::InvalidInput,"summary recipe/selection cardinality differs"));
    }
    let recipe_path=path(&config.recipe.path)?;
    let parent=recipe_path.parent().ok_or_else(||error(Code::InvalidInput,"recipe parent required"))?;
    for (source,input) in sources.iter().zip(&request.inputs) {
        let relative=string(source,"path")?;
        if !crate::publisher_report::safe_member(relative)
            || parent.join(relative)!=path(input)?
        {
            return Err(error(Code::InvalidInput,"summary exact ordered source selection required"));
        }
        let observed=FilePin::observe(input,1_048_576,token)?;
        if source["sha256"]!=observed.sha256
            || (profile["mode"]=="local_only" && source["approved_for_ai"]!=true)
        {
            return Err(error(Code::InvalidInput,"summary source pin or explicit AI permission differs"));
        }
    }
    if profile["mode"]=="local_only" {
        let marker=request.preparation.as_ref().ok_or_else(||error(Code::Unavailable,
            "local summary requires an exact retained preparation marker; matched bytes do not attest runtime identity"))?;
        if profile["preparation_reference"]!=format!("sha256:{}",marker.sha256) {
            return Err(error(Code::InvalidInput,"native deployment must reference the exact preparation marker"));
        }
    }
    Ok(())
}
pub(super) fn valid_effects(row: &Row) -> bool {
    ["read_originals","write_new_outputs","ai","loopback_network"].iter()
        .all(|e|row.effects.iter().any(|v|v.as_str()==*e))
        && row.effects.iter().all(|e|["read_originals","write_new_outputs","ai","loopback_network","direct_provider","trusted_unconfined"].contains(&e.as_str()))
}
pub(super) fn validate_descriptor(value: &Value) -> Result<(), Error> {
    let profile=value["profiles"].as_array().and_then(|a|a.iter().find(|p|p["id"]==PROFILE))
        .ok_or_else(||error(Code::Unavailable,"summary native descriptor profile missing"))?;
    if profile["source_mutation"]!=false
        || !profile["schemas"].as_array().is_some_and(|a|["renderflow.publication-summary/v1","renderflow.ai-runtime-profile/v1","renderflow.summary-status/v1"].iter().all(|s|a.iter().any(|v|v.as_str()==Some(*s))))
    {
        return Err(error(Code::Unavailable,"summary native status/runtime schemas not advertised"));
    }
    Ok(())
}
fn invoke(context:&Context<'_>, label:&str, args:&[OsString])->Result<Value,Error>{
    let captured=context.invoke(label,args)?;
    if captured.code!=Some(0) {
        return Err(error(Code::RecoveryRequired,
            "summary native command did not complete; preserve outcome and never replay an uncertain model call"));
    }
    let value:Value=serde_json::from_slice(&captured.stdout)
        .map_err(|_|error(Code::ProviderRefused,"native summary JSON missing"))?;
    if !value.is_object(){return Err(error(Code::ProviderRefused,"native summary object missing"));}
    Ok(value)
}
fn work(request:&Request)->Result<PathBuf,Error>{Ok(path(&request.run_directory)?.join("native/summary"))}
fn native_plan(plan:&Plan,config:&Configuration,value:&Value)->Result<String,Error>{
    let profile=document(&config.runtime_profile,65536)?;
    let sources=array(value,"sources",8)?;
    if value["schema_version"]!="renderflow.summary-plan/v1"
        || value["profile"]["schema_version"]!="renderflow.ai-profile-plan/v1"
        || !matches!(value["profile"]["status"].as_str(),Some("disabled"|"declared_ready"))
        || value["profile"]["runtime_qualified"]!=false
        || value["profile"]["mode"]!=profile["mode"]
        || value["profile"]["profile_id"]!=profile["id"]
        || !value["recipe_sha256"].as_str().is_some_and(release_cohort::is_digest)
        || !value["profile"]["profile_sha256"].as_str().is_some_and(release_cohort::is_digest)
        || sources.len()!=plan.sources.len()
    {
        return Err(error(Code::Unavailable,"native summary plan is not the selected available profile"));
    }
    for (source,pin) in sources.iter().zip(&plan.sources){
        if source["sha256"]!=pin.sha256 || source["size_bytes"].as_u64()!=Some(pin.byte_count) {
            return Err(error(Code::ProviderRefused,"native summary captured source differs"));
        }
    }
    digest(value)
}
fn entries(plan:&Plan, report:&Value, root:&Path, receipt_bytes:&[u8])->Result<Vec<(PathBuf,String,u64)>,Error>{
    let receipt:Value=serde_json::from_slice(receipt_bytes)
        .map_err(|_|error(Code::RecoveryRequired,"native summary receipt malformed"))?;
    let manifest_sha=release_cohort::sha256(receipt_bytes);
    let state=string(report,"status")?;
    if report["schema_version"]!="renderflow.summary-status/v1"
        || report["receipt_sha256"]!=manifest_sha
        || report["review_required"]!=true || report["semantics_verified"]!=false
        || report["runtime_qualified"]!=false || report["publication_approved"]!=false
        || report["scope"]!=SCOPE || !matches!(state,"disabled"|"awaiting_review")
        || receipt["schema_version"]!="renderflow.summary-bundle/v1"
        || receipt["status"]!=report["status"] || receipt["candidate_id"]!=report["candidate_id"]
        || receipt["runtime_qualified"]!=false || receipt["publication_approved"]!=false
        || receipt["files"]!=report["files"]
    {
        return Err(error(Code::ProviderRefused,"summary receipt/state/authority differs"));
    }
    let files=array(report,"files",2)?;
    let expected:BTreeSet<&str>=if state=="awaiting_review"{["outcome.json","candidate.json"].into_iter().collect()}else{["outcome.json"].into_iter().collect()};
    if files.len()!=expected.len() || files.iter().map(|f|string(f,"path")).collect::<Result<BTreeSet<_>,_>>()?!=expected {
        return Err(error(Code::ProviderRefused,"native summary exact bundle membership differs"));
    }
    let dependencies=report["dependencies"].as_array()
        .ok_or_else(||error(Code::ProviderRefused,"summary dependencies missing"))?;
    if dependencies.len()!=usize::from(state=="awaiting_review"){
        return Err(error(Code::ProviderRefused,"summary candidate CAS membership differs"));
    }
    let mut result=vec![(root.join("bundle/summary-receipt.json"),manifest_sha,receipt_bytes.len()as u64)];
    for (members,parent) in [(files,root.join("bundle")),(dependencies,root.join("cas"))] {
        for file in members {
            let relative=string(file,"path")?;
            let sha=string(file,"sha256")?;
            let count=file["size_bytes"].as_u64()
                .ok_or_else(||error(Code::ProviderRefused,"native summary file size missing"))?;
            if !crate::publisher_report::safe_member(relative)||!release_cohort::is_digest(sha)||count==0||count>plan.request.limits.max_output_bytes {
                return Err(error(Code::ProviderRefused,"native summary file pin bounds"));
            }
            result.push((parent.join(relative),sha.into(),count));
        }
    }
    Ok(result)
}
pub(super) fn execute(context:&Context<'_>,resume:Option<&Path>)->Result<Receipt,Error>{
    validate_configuration(&context.plan.request,context.token)?;
    let config=configuration(&context.plan.request,context.token)?;
    let actual=invoke(context,"summary-contract",&["release-contract".into()])?;
    let pinned:Value=read(&path(&context.plan.descriptor.path)?)?;
    if actual!=pinned{return Err(error(Code::Unavailable,"running summary descriptor differs"));}
    validate_descriptor(&actual)?;
    let root=work(&context.plan.request)?;
    let retained_plan;
    if let Some(selected)=resume {
        context.require_native_run(selected)?;
        if selected!=root{return Err(error(Code::RecoveryRequired,"summary resume root differs"));}
        retained_plan=read::<Value>(&context.root.join("attempt-0000/native-summary-plan.json"))?;
        let marker:Value=read(&context.root.join("attempt-0000/summary-generation-started.json"))?;
        if marker!=serde_json::json!({"schema_version":"flow.summary-generation-attempt/v1","plan_sha256":context.plan.plan_sha256,"native_intent_sha256":digest(&retained_plan)?}){
            return Err(error(Code::RecoveryRequired,"summary initial attempt identity differs"));
        }
    }else{
        create_directory(&root)?;
        let args=vec!["summary".into(),"plan".into(),"--recipe".into(),path(&config.recipe.path)?.into_os_string(),
            "--profile".into(),path(&config.runtime_profile.path)?.into_os_string(),"--catalog".into(),path(&config.catalog.path)?.into_os_string()];
        retained_plan=invoke(context,"summary-plan",&args)?;
        let intent=native_plan(context.plan,&config,&retained_plan)?;
        write(&context.evidence.join("native-summary-plan.json"),&retained_plan)?;
        write(&context.evidence.join("summary-generation-started.json"),&serde_json::json!({
            "schema_version":"flow.summary-generation-attempt/v1","plan_sha256":context.plan.plan_sha256,"native_intent_sha256":intent}))?;
        let mut args=args;args[1]="generate".into();
        args.extend(["--store".into(),root.join("cas").into_os_string(),"--output-dir".into(),root.join("bundle").into_os_string()]);
        invoke(context,"summary-generate",&args)?;
    }
    let intent=native_plan(context.plan,&config,&retained_plan)?;
    // A missing final receipt remains uncertain. Never issue a second generation.
    let bytes=command::read_document(&root.join("bundle/summary-receipt.json"),65536)?;
    let sha=release_cohort::sha256(&bytes);
    let report=invoke(context,"summary-status",&["summary".into(),"status".into(),"--output-root".into(),root.join("bundle").into_os_string(),
        "--receipt-sha256".into(),sha.into(),"--store".into(),root.join("cas").into_os_string()])?;
    if report["plan"]!=retained_plan{
        return Err(error(Code::ProviderRefused,"summary result differs from initial native plan"));
    }
    let outputs=context.observe_artifacts(entries(context.plan,&report,&root,&bytes)?)?;
    if command::read_document(&root.join("bundle/summary-receipt.json"),65536)?!=bytes{
        return Err(error(Code::RecoveryRequired,"summary native receipt changed"));
    }
    context.finish(&root,&intent,&serde_json::json!({"schema_version":ACCEPTANCE_SCHEMA,
        "native_plan":retained_plan,"native_status":report,"source_pins":context.plan.sources,
        "scope":"review-required supporting text only; no semantic, media, publication or release approval"}),outputs)
}
pub(super) fn validate_retained(plan:&Plan,receipt:&Receipt,value:&Value)->Result<(),Error>{
    let root=work(&plan.request)?;
    let config=configuration(&plan.request,&crate::NeverCancelled)?;
    if value["schema_version"]!=ACCEPTANCE_SCHEMA
        || path(&receipt.native_run)?!=root
        || value["source_pins"]!=serde_json::to_value(&plan.sources).map_err(|_|error(Code::InvalidInput,"summary source encoding"))?
        || native_plan(plan,&config,&value["native_plan"])?!=receipt.native_intent_sha256
        || value["native_status"]["plan"]!=value["native_plan"]
        || value["scope"]!="review-required supporting text only; no semantic, media, publication or release approval"
    {
        return Err(error(Code::RecoveryRequired,"retained summary acceptance differs"));
    }
    let bytes=command::read_document(&root.join("bundle/summary-receipt.json"),65536)?;
    let expected=entries(plan,&value["native_status"],&root,&bytes)?;
    if expected.len()!=receipt.artifacts.len() || expected.iter().zip(&receipt.artifacts).any(|((file,sha,count),pin)|
        path(&pin.path).ok().as_deref()!=Some(file.as_path())||sha!=&pin.sha256||*count!=pin.byte_count){
        return Err(error(Code::RecoveryRequired,"retained summary artifact membership differs"));
    }
    Ok(())
}
pub(super) fn inventory(receipt:&Receipt)->Vec<ArtifactDescription>{
    receipt.artifacts.iter().enumerate().map(|(i,file)|ArtifactDescription{
        artifact_id:format!("summary_supporting_document_{i}"),purpose:"supporting_document".into(),file:file.clone()
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remote_credentials_and_portable_budget_contracts_are_never_downgraded() {
        assert!(local_profile(&serde_json::json!({"schema_version":"flow.ai-profile/v1","mode":"local_only"})).is_err());
        assert!(local_profile(&serde_json::json!({"schema_version":"renderflow.ai-runtime-profile/v1","mode":"remote"})).is_err());
        for endpoint in ["http://localhost:11434","http://127.0.0.1:11434/path","https://example.com"]{
            assert!(local_profile(&serde_json::json!({"schema_version":"renderflow.ai-runtime-profile/v1","mode":"local_only","endpoint":endpoint,"local_service_egress_disabled":true})).is_err());
        }
    }
    #[test]
    fn local_policy_requires_explicit_egress_declaration_and_rejects_hard_cost() {
        let mut p=serde_json::json!({"schema_version":"renderflow.ai-runtime-profile/v1","mode":"local_only","endpoint":"http://127.0.0.1:11434","local_service_egress_disabled":true});
        local_profile(&p).unwrap();
        p["budgets"]=serde_json::json!({"max_cost_microunits":1});
        assert!(local_profile(&p).is_err());
        p["budgets"]=serde_json::json!({});
        p["local_service_egress_disabled"]=serde_json::json!(false);
        assert!(local_profile(&p).is_err());
    }
    #[test]
    fn incomplete_descriptor_does_not_enable_a_summary_route() {
        assert!(validate_descriptor(&serde_json::json!({"profiles":[{"id":PROFILE,"source_mutation":false}]})).is_err());
        validate_descriptor(&serde_json::json!({"profiles":[{"id":PROFILE,"source_mutation":false,"schemas":["renderflow.publication-summary/v1","renderflow.ai-runtime-profile/v1","renderflow.summary-status/v1"]}]})).unwrap();
    }
    fn local_fixture() -> (crate::test_workspace::Workspace, Request, Configuration) {
        let root=crate::test_workspace::Workspace::new().unwrap();
        let p=|name:&str|NativePath::from_path(&root.path().join(name));
        let text=b"Original synthetic comic text.";
        fs::write(root.path().join("comic.txt"),text).unwrap();
        fs::write(root.path().join("recipe.json"),serde_json::to_vec(&serde_json::json!({
            "schema_version":"renderflow.publication-summary/v1","id":"synthetic",
            "sources":[{"id":"comic","path":"comic.txt","sha256":release_cohort::sha256(text),
                "ranges":[{"start":0,"end":text.len()}],"kind":"authored_script",
                "approved_for_ai":false,"approval_reference":""}]
        })).unwrap()).unwrap();
        fs::write(root.path().join("profile.json"),br#"{"schema_version":"renderflow.ai-runtime-profile/v1","id":"disabled","mode":"disabled"}"#).unwrap();
        fs::write(root.path().join("catalog.json"),b"{}").unwrap();
        let config=Configuration{schema_version:CONFIG_SCHEMA.into(),
            recipe:FilePin::observe(&p("recipe.json"),65536,&crate::NeverCancelled).unwrap(),
            runtime_profile:FilePin::observe(&p("profile.json"),65536,&crate::NeverCancelled).unwrap(),
            catalog:FilePin::observe(&p("catalog.json"),65536,&crate::NeverCancelled).unwrap(),
            acknowledge_native_budget_scope:true};
        fs::write(root.path().join("config.json"),serde_json::to_vec(&config).unwrap()).unwrap();
        let request=Request{schema_version:REQUEST_SCHEMA.into(),cohort:p("cohort.json"),
            cohort_sha256:"a".repeat(64),row_id:"synthetic".into(),provider_executable:p("provider"),
            release_descriptor:p("descriptor.json"),inputs:vec![p("comic.txt")],
            configuration:p("config.json"),run_directory:p("new-run"),tool_directories:vec![],
            limits:Limits::default(),preparation:None};
        (root,request,config)
    }
    #[test]
    fn nested_configuration_change_is_refused_before_another_native_call() {
        let (root,request,_)=local_fixture();
        validate_configuration(&request,&crate::NeverCancelled).unwrap();
        fs::write(root.path().join("profile.json"),b"changed").unwrap();
        assert!(validate_configuration(&request,&crate::NeverCancelled).is_err());
        assert!(!root.path().join("new-run").exists());
    }
    #[test]
    fn source_selection_cannot_widen_or_replace_recipe_membership() {
        let (root,mut request,_)=local_fixture();
        fs::write(root.path().join("other.txt"),b"different source").unwrap();
        request.inputs[0]=NativePath::from_path(&root.path().join("other.txt"));
        assert!(validate_configuration(&request,&crate::NeverCancelled).is_err());
        assert!(!root.path().join("new-run").exists());
    }

}
