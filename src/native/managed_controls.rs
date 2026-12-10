//! Synthetic current-file/effects controls. No tool or native binary is executed.
use super::*;
use crate::{NeverCancelled,release_cohort::{Artifact,Contract,Implementation},test_workspace::Workspace};
fn fixture()->Option<(Workspace,Request)>{
    let target=host_target()?;let scope=Workspace::new().unwrap();let root=scope.path().canonicalize().unwrap();
    for name in ["source 曲.mp4","aniflow","ffmpeg","ffprobe"]{fs::write(root.join(name),format!("synthetic {name}; not media/tool execution")).unwrap();}
    let p=|name:&str|NativePath::from_path(&root.join(name));
    let descriptor=serde_json::json!({"schema_version":"aniflow.release-contract/v1","tool":"aniflow","version":"0.3.0",
        "profiles":[{"id":PROFILE,"source_mutation":false},{"id":"music-video-source-v1","source_mutation":false}]});
    fs::write(root.join("descriptor.json"),serde_json::to_vec(&descriptor).unwrap()).unwrap();
    let provider=FilePin::observe(&p("aniflow"),536_870_912,&NeverCancelled).unwrap();
    let descriptor=FilePin::observe(&p("descriptor.json"),MAX_DOCUMENT,&NeverCancelled).unwrap();
    let row=|id:&str,profile:&str,effects:Vec<&str>|Row{id:id.into(),tool:Tool::Aniflow,interface:Interface::FlowRoute,target:target.into(),
        profile:profile.into(),input:"synthetic exact source selection".into(),output:"synthetic fixture only".into(),
        effects:effects.into_iter().map(str::to_owned).collect(),implementation:Implementation::Implemented,
        artifact:Some(Artifact{version:"0.3.0".into(),source_revision:"a".repeat(40),name:"aniflow".into(),sha256:provider.sha256.clone(),
            byte_count:provider.byte_count,release_url:"https://github.com/egohygiene/aniflow/fixture-not-a-published-release".into()}),
        contracts:vec![Contract{identifier:CONTRACT.into(),sha256:descriptor.sha256.clone()}],requirements:vec![],
        owner_issue:"https://github.com/egohygiene/aniflow/issues/299".into(),next_action:"synthetic source control; no native or release evidence".into()};
    let rows=vec![row("source","music-video-source-v1",vec!["read_originals","write_new_outputs","direct_provider","trusted_unconfined"]),
        row("prepare",PROFILE,vec!["read_originals","write_new_outputs","write_managed_cache","retain_managed_packages","direct_provider","trusted_unconfined"])];
    let cohort=Cohort{schema_version:release_cohort::COHORT_SCHEMA.into(),id:"synthetic-managed-controls".into(),flow_version:env!("CARGO_PKG_VERSION").into(),
        targets:vec![target.into()],retained_rows:rows.iter().map(|r|r.id.clone()).collect(),rows};
    let bytes=serde_json::to_vec(&cohort).unwrap();fs::write(root.join("cohort.json"),&bytes).unwrap();
    fs::write(root.join("owner.json"),serde_json::to_vec(&serde_json::json!({"schema":"aniflow.managed-source-preparation-request/v1",
        "source_video":root.join("source 曲.mp4"),"configuration":{"schema":"aniflow.managed-music-video/v1",
        "ffmpeg":root.join("ffmpeg"),"ffprobe":root.join("ffprobe"),"tools":{"cache_directory":root.join("cache")}},
        "allow_download":false})).unwrap()).unwrap();
    let request=Request{schema_version:REQUEST_SCHEMA.into(),cohort:p("cohort.json"),cohort_sha256:release_cohort::sha256(&bytes),
        source_row_id:"source".into(),preparation_row_id:"prepare".into(),provider_executable:p("aniflow"),release_descriptor:p("descriptor.json"),
        source:p("source 曲.mp4"),owner_request:p("owner.json"),workspace:p("preparation"),run_directory:p("run"),tool_directories:vec![],limits:Limits::default()};
    Some((scope,request))
}
fn update_cohort(request:&mut Request,update:impl FnOnce(&mut Cohort)){
    let path=path(&request.cohort).unwrap();let mut cohort=Cohort::from_json_slice(&fs::read(&path).unwrap()).unwrap();update(&mut cohort);
    let bytes=serde_json::to_vec(&cohort).unwrap();request.cohort_sha256=release_cohort::sha256(&bytes);fs::write(path,bytes).unwrap();
}
#[test]
fn planning_observes_exact_bytes_without_cache_run_or_packet(){
    let Some((_scope,request))=fixture()else{return};
    let plan=prepare(&request,&NeverCancelled).unwrap();plan.require_current(&NeverCancelled).unwrap();
    assert!(!path(&request.workspace).unwrap().exists());assert!(!path(&request.run_directory).unwrap().exists());
    assert!(!path(&request.workspace).unwrap().parent().unwrap().join("cache").exists());
}
#[test]
fn source_owner_and_executable_changes_make_the_plan_stale(){
    for which in 0..3 {
        let Some((_scope,request))=fixture()else{return};let plan=prepare(&request,&NeverCancelled).unwrap();
        let selected=match which{0=>&request.source,1=>&request.owner_request,_=>&request.provider_executable};
        fs::write(path(selected).unwrap(),b"changed synthetic selected bytes").unwrap();
        assert!(plan.require_current(&NeverCancelled).is_err());
    }
}
#[test]
fn preparation_cannot_borrow_a_different_physical_artifact(){
    let Some((_scope,mut request))=fixture()else{return};
    update_cohort(&mut request,|cohort|cohort.rows[1].artifact.as_mut().unwrap().sha256="e".repeat(64));
    assert!(prepare(&request,&NeverCancelled).is_err());
}
#[test]
fn selected_download_requires_both_declared_effect_and_exact_approval(){
    let Some((_scope,mut request))=fixture()else{return};
    let owner_path=path(&request.owner_request).unwrap();let mut owner:Value=serde_json::from_slice(&fs::read(&owner_path).unwrap()).unwrap();
    owner["allow_download"]=Value::Bool(true);fs::write(&owner_path,serde_json::to_vec(&owner).unwrap()).unwrap();
    assert!(prepare(&request,&NeverCancelled).is_err());
    update_cohort(&mut request,|cohort|cohort.rows[1].effects.push("download_verified_managed_assets".into()));
    let plan=prepare(&request,&NeverCancelled).unwrap();
    assert!(approve(&plan,"operator".into(),true,true,false).is_err());
    assert!(approve(&plan,"operator".into(),true,true,true).is_ok());
    assert!(!path(&request.workspace).unwrap().exists());
}
#[test]
fn bad_approval_refuses_before_attempt_or_child_creation(){
    let Some((_scope,request))=fixture()else{return};let plan=prepare(&request,&NeverCancelled).unwrap();
    let mut approval=approve(&plan,"operator".into(),true,true,false).unwrap();approval.plan_sha256="f".repeat(64);
    assert!(run(&plan,&approval,&NeverCancelled).is_err());assert!(!path(&request.workspace).unwrap().exists());
}
#[test]
fn owner_cache_must_be_explicit_and_separate(){
    let Some((_scope,request))=fixture()else{return};
    let owner_path=path(&request.owner_request).unwrap();let mut owner:Value=serde_json::from_slice(&fs::read(&owner_path).unwrap()).unwrap();
    owner["configuration"]["tools"]["cache_directory"]=serde_json::json!(path(&request.workspace).unwrap());
    fs::write(&owner_path,serde_json::to_vec(&owner).unwrap()).unwrap();assert!(prepare(&request,&NeverCancelled).is_err());
}
#[test]
fn a_report_cannot_promote_preparation_to_media_or_escape_its_packet(){
    let Some((_scope,request))=fixture()else{return};let plan=prepare(&request,&NeverCancelled).unwrap();
    let root=path(&request.workspace).unwrap();create_directory(&root).unwrap();let packet=root.join("native");create_directory(&packet).unwrap();
    fs::write(packet.join("configuration.json"),br#"{"schema":"aniflow.source-music-video-recipe/v1","extraction":{},"recipe":{"schema":"aniflow.music-video-recipe/v1"}}"#).unwrap();
    fs::write(packet.join("prepared.json"),b"synthetic bytes; helper test only").unwrap();
    let config=FilePin::observe(&NativePath::from_path(&packet.join("configuration.json")),131_072,&NeverCancelled).unwrap();
    let prepared=FilePin::observe(&NativePath::from_path(&packet.join("prepared.json")),2_097_152,&NeverCancelled).unwrap();
    let doc=|pin:&FilePin|serde_json::json!({"path":path(&pin.path).unwrap(),"sha256":pin.sha256,"byte_count":pin.byte_count});
    let mut value=serde_json::json!({"schema":"aniflow.managed-source-preparation-status/v1",
        "artifact":{"directory":packet,"receipt_sha256":"a".repeat(64)},"request_sha256":"b".repeat(64),
        "source":{"path":path(&plan.source.path).unwrap(),"sha256":plan.source.sha256,"byte_count":plan.source.byte_count},
        "configuration":doc(&config),"prepared":doc(&prepared),"state":"prepared_unqualified",
        "current_bytes_observed":true,"media_processing_performed":false,"native_qualified":false});
    // Helper structure alone is not end-to-end acceptance: run/status separately invokes current owner status.
    assert!(owner_report(&plan,&value,&NeverCancelled).is_ok());
    value["native_qualified"]=Value::Bool(true);assert!(owner_report(&plan,&value,&NeverCancelled).is_err());
    value["native_qualified"]=Value::Bool(false);value["configuration"]["path"]=serde_json::json!(root.join("outside.json"));
    assert!(owner_report(&plan,&value,&NeverCancelled).is_err());
}
