//! Source-authored synthetic framing/refusal controls. NOT RUN.
//! These fixtures never construct VerifiedEvidence or authorize real mutation.
use super::*;
fn p(path:&str)->NativePath{NativePath::from_path(Path::new(path))}
pub(crate) fn fixture()->Plan{
    let dir=|path:&str,volume:&str,id:&str|json!({"path":p(path),"identity":{
        "platform":"linux","filesystem_id":volume,"file_id":id,"link_count":Some(1)},
        "mode":448,"uid":1000,"gid":1000});
    let file=|name:&str,id:&str|json!({"directory":dir("/synthetic/source","source-volume","dir"),
        "path":p(name),"identity":{"platform":"linux","filesystem_id":"source-volume","file_id":id,"link_count":1},
        "size_bytes":4,"modified_unix_ns":1,"changed_unix_ns":1,"mode":384,"uid":1000,"gid":1000,"blake3":"d".repeat(64)});
    let body=json!({"created_at":"2026-12-15T00:00:00Z","producer_version":"0.2.0",
        "selection":"explicit_operator_paths","evidence_policy_fingerprint":"e".repeat(64),
        "roots":[dir("/synthetic/source","source-volume","dir")],"subtrees":[dir("/synthetic/source","source-volume","dir")],
        "quarantine":dir("/synthetic/quarantine","quarantine-volume","q"),
        "state":dir("/synthetic/native-state","state-volume","s"),
        "bounds":{"max_actions":1,"max_in_flight_files":1,"max_in_flight_bytes":1024,"free_space_reserve_bytes":1024,"journal_budget_bytes":65536},
        "actions":[{"action_id":"action-000001","operation":"quarantine_exact_duplicate.v1","keeper":file("/synthetic/source/keep.bin","keep"),
            "candidate":file("/synthetic/source/duplicate.bin","candidate"),"topology":"cross_filesystem"}]});
    let file_pin=|path:&str,hash:&str|FilePin{path:p(path),sha256:hash.repeat(64),byte_count:123};
    let row=Row{id:"synthetic-optiflow-mutation".into(),tool:Tool::Optiflow,interface:Interface::FlowRoute,
        target:native::host_target().unwrap_or("unsupported").into(),profile:PROFILE.into(),input:"explicit_exact_plan".into(),
        output:"restorable_native_journal".into(),effects:["read_originals","quarantine_originals","restore_originals",
            "write_native_journal","direct_provider","trusted_unconfined"].map(str::to_owned).to_vec(),
        implementation:release_cohort::Implementation::Implemented,
        artifact:Some(release_cohort::Artifact{version:"0.2.0".into(),source_revision:"1".repeat(40),name:"synthetic-only".into(),
            sha256:"a".repeat(64),byte_count:123,release_url:"https://github.com/egohygiene/optiflow/releases/download/SYNTHETIC-ONLY/never-published".into()}),
        contracts:vec![release_cohort::Contract{identifier:"optiflow.release-contract/v1".into(),sha256:"b".repeat(64)}],
        requirements:vec![],owner_issue:"https://github.com/egohygiene/flow/issues/88".into(),next_action:"synthetic framing only".into()};
    let mut plan=Plan{schema_version:"flow.optiflow-transaction-plan/v1".into(),plan_sha256:String::new(),
        row_subject_sha256:release_cohort::subject(&row).unwrap(),row,
        request:Request{schema_version:"flow.optiflow-transaction-request/v1".into(),
            cohort:file_pin("/synthetic/evidence/cohort.json","c"),row_id:"synthetic-optiflow-mutation".into(),
            provider:file_pin("/synthetic/bin/optiflow","a"),descriptor:file_pin("/synthetic/evidence/descriptor.json","b"),
            native_plan:file_pin("/synthetic/evidence/native-plan.json","f"),workspace:p("/synthetic/flow-output"),timeout_ms:1000},
        native_intent:json!({"schema":"optiflow.execution-plan.v1","fingerprint":blake(&body).unwrap(),"body":body})};
    reseal(&mut plan);plan
}
fn reseal(plan:&mut Plan){
    plan.native_intent["fingerprint"]=json!(blake(&plan.native_intent["body"]).unwrap());
    plan.row_subject_sha256=release_cohort::subject(&plan.row).unwrap();
    plan.plan_sha256.clear();plan.plan_sha256=sha(plan).unwrap();
}
#[test]fn v011_and_candidate_effects_cannot_enter_mutation_even_with_new_digests(){
    if native::host_target().is_none(){return;}
    let plan=fixture();assert!(plan.validate().is_ok());
    let mut old=plan.clone();old.row.artifact.as_mut().unwrap().version="0.1.1".into();reseal(&mut old);
    assert!(old.validate().is_err());
    let mut old=plan;old.native_intent["body"]["producer_version"]=json!("0.1.1");reseal(&mut old);
    assert!(old.validate().is_err());
}
#[test]fn source_and_evidence_scope_never_widen_or_overlap_silently(){
    let mut plan=fixture();plan.request.workspace=p("/synthetic/source/output");reseal(&mut plan);assert!(plan.validate().is_err());
    let mut plan=fixture();plan.request.provider.path=p("/synthetic/source/optiflow");reseal(&mut plan);assert!(plan.validate().is_err());
    let mut plan=fixture();plan.native_intent["body"]["bounds"]["max_in_flight_files"]=json!(2);reseal(&mut plan);assert!(plan.validate().is_err());
    let mut plan=fixture();plan.row.effects.push("delete_originals".into());reseal(&mut plan);assert!(plan.validate().is_err());
}
#[test]fn dry_run_or_other_authority_cannot_stand_for_live_journal(){
    let plan=fixture();let auth=json!({"authorization_id":"b".repeat(64)});
    let run="synthetic-run";
    let mut journal=json!({"schema":"optiflow.execution-recovery-report.v3","run_id":run,"mutation":{
        "schema":"optiflow.execution-mutation.v2","run_id":run,"plan_fingerprint":plan.native_intent["fingerprint"],
        "authorization_id":auth["authorization_id"],"dry_run":false,
        "namespace":p(&format!("/synthetic/quarantine/{}",plan.native_intent["fingerprint"].as_str().unwrap()))},
        "actions":[{"action_id":"action-000001","state":"quarantined"}]});
    assert!(validate_journal(&plan,&auth,run,&journal).is_ok());
    journal["mutation"]["dry_run"]=json!(true);assert!(validate_journal(&plan,&auth,run,&journal).is_err());
    journal["mutation"]["dry_run"]=json!(false);journal["mutation"]["authorization_id"]=json!("c".repeat(64));
    assert!(validate_journal(&plan,&auth,run,&journal).is_err());
}
#[test]fn partial_or_foreign_envelope_never_reports_transaction_completion(){
    let envelope=json!({"schema":"optiflow.command-result.v1","command":"apply","outcome":{"class":"partial_success","exit_code":3},
        "coverage":{"status":"partial"},"artifacts":[],"diagnostics":[],"result":{"dry_run":false}});
    let captured=crate::runner::NativeCapture{code:Some(3),stdout:serde_json::to_vec(&envelope).unwrap(),stderr:vec![]};
    assert!(decode_capture(&captured,"apply").is_err());
    let mut envelope=envelope;envelope["outcome"]=json!({"class":"success","exit_code":0});envelope["coverage"]=Value::Null;
    envelope["command"]=json!("scan");
    let captured=crate::runner::NativeCapture{code:Some(0),stdout:serde_json::to_vec(&envelope).unwrap(),stderr:vec![]};
    assert!(decode_capture(&captured,"apply").is_err());
}
#[test]fn cli_does_not_offer_unqualified_candidate_mutation_override(){
    let args=["transaction-approve","--plan","/plan","--native-approval","/native-approval","--approved-by","operator",
        "--allow-restorable-quarantine","true","--output","/approval","--acknowledge-unqualified-candidate"]
        .into_iter().map(OsString::from).collect();
    assert!(crate::command::delivery::parse(args).is_err());
}
