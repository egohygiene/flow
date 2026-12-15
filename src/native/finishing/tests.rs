//! Source-authored adversarial controls. NOT RUN in this sprint.
use super::*;
use serde_json::json;

fn fixture() -> (OwnerPlan, OwnerStatus) {
    let selection = Selection { id:"share".into(),role:"clean_share".into(),required:true,
        output_path:PathBuf::from("曲 share.mp4"),destinations:vec![],audio:"preserve_exact".into() };
    let mut request = json!({"schema":"aniflow.finishing-coordinator-request/v1",
        "project":{"output_directory":"/synthetic/native/deliveries",
        "share":{"exclusive_maximum_bytes":105000000},"variants":[selection]}});
    request["clean_delivery"] = Value::Null;
    let plan = OwnerPlan {schema:"aniflow.finishing-coordinator-plan/v1".into(),
        coordination_sha256:"a".repeat(64),payload:Payload {request,declared:Value::Null,
        parent_binding_sha256:"b".repeat(64),variants:vec![VariantPlan {
            selection,binding_sha256:"c".repeat(64),owner:Value::Null,native_plan:Value::Null }]}};
    let status = OwnerStatus {schema:"aniflow.finishing-coordinator-status/v1".into(),
        coordination_sha256:plan.coordination_sha256.clone(),parent_binding_sha256:"b".repeat(64),
        variants:vec![VariantStatus {id:"share".into(),role:"clean_share".into(),required:true,
            binding_sha256:"c".repeat(64),state:"accepted".into(),
            child_run_directory:PathBuf::from("/synthetic/native/coordinator/children").join("c".repeat(64)).join("run"),
            output_path:PathBuf::from("/synthetic/native/deliveries/曲 share.mp4"),
            artifact_sha256:Some("d".repeat(64)),artifact_bytes:Some(104999999),failure_category:None}],
        required_ready:true,all_selected_ready:true,
        clean_parent_role:"retained_clean_archival_master; not_a_new_clean_encode".into(),
        creative_approval:"not_recorded_by_fixed_automated_profile".into(),publication_authority:"none".into()};
    (plan,status)
}
#[test]
fn strict_cap_applies_to_final_file_and_cannot_be_rounded_or_relabelled() {
    let (plan,good)=fixture();
    let root=Path::new("/synthetic/native/coordinator");
    assert_eq!(validate_status(&plan,root,&good).unwrap()[0].2,104999999);
    for bytes in [105000000,105000001] {
        let mut changed=good.clone();changed.variants[0].artifact_bytes=Some(bytes);
        assert!(validate_status(&plan,root,&changed).is_err());
    }
    let mut changed=good;changed.variants[0].role="clean".into();
    assert!(validate_status(&plan,root,&changed).is_err());
}
#[test]
fn success_labels_do_not_override_failed_or_foreign_required_children() {
    let (plan,good)=fixture();
    let root=Path::new("/synthetic/native/coordinator");
    for state in ["failed","pending","running"] {
        let mut changed=good.clone();changed.variants[0].state=state.into();
        changed.variants[0].artifact_sha256=None;changed.variants[0].artifact_bytes=None;
        assert!(validate_status(&plan,root,&changed).is_err());
    }
    let mut changed=good.clone();changed.variants[0].child_run_directory=PathBuf::from("/foreign/accepted");
    assert!(validate_status(&plan,root,&changed).is_err());
    let mut changed=good;changed.parent_binding_sha256="e".repeat(64);
    assert!(validate_status(&plan,root,&changed).is_err());
}
#[test]
fn optional_failure_is_retained_without_inventing_its_artifact() {
    let (mut plan,mut status)=fixture();
    let mut optional=plan.payload.variants[0].clone();
    optional.selection.id="branded".into();optional.selection.required=false;
    optional.selection.output_path=PathBuf::from("branded.mp4");
    plan.payload.variants.push(optional);
    let mut failed=status.variants[0].clone();
    failed.id="branded".into();failed.required=false;failed.state="failed".into();
    failed.output_path=PathBuf::from("/synthetic/native/deliveries/branded.mp4");
    failed.artifact_sha256=None;failed.artifact_bytes=None;failed.failure_category=Some("execution".into());
    status.variants.push(failed);status.all_selected_ready=false;
    assert_eq!(validate_status(&plan,Path::new("/synthetic/native/coordinator"),&status).unwrap().len(),1);
    status.all_selected_ready=true;
    assert!(validate_status(&plan,Path::new("/synthetic/native/coordinator"),&status).is_err());
}
#[test]
fn captured_readiness_never_supplies_creative_or_publication_approval() {
    let (plan,good)=fixture();
    let root=Path::new("/synthetic/native/coordinator");
    let mut changed=good.clone();changed.creative_approval="approved".into();
    assert!(validate_status(&plan,root,&changed).is_err());
    let mut changed=good;changed.publication_authority="upload".into();
    assert!(validate_status(&plan,root,&changed).is_err());
}
#[test]
fn traversal_and_duplicate_case_alias_outputs_refuse_before_native_invocation() {
    let config=json!({"project":{"variants":[{"id":"share","role":"clean_share","required":true,
        "output_path":"../share.mp4","destinations":[],"audio":"preserve_exact"}]}});
    assert!(selections(&config).is_err());
    let mut config=config;
    config["project"]["variants"][0]["output_path"]=json!("share.mp4");
    let mut alias=config["project"]["variants"][0].clone();
    alias["id"]=json!("other");alias["output_path"]=json!("SHARE.mp4");
    config["project"]["variants"].as_array_mut().unwrap().push(alias);
    assert!(selections(&config).is_err());
}
