//! Source-authored adversarial controls. NOT RUN in this sprint.
use super::*;
use serde_json::json;

fn fixture() -> (OwnerPlan, OwnerStatus) {
    let selection = Selection { id:"share".into(),role:"clean_share".into(),required:true,
        output_path:PathBuf::from("song share.mp4"),destinations:vec![],audio:"preserve_exact".into() };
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
            output_path:PathBuf::from("/synthetic/native/deliveries/song share.mp4"),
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

#[test]
fn native_portable_member_refusals_happen_before_provider_execution() {
    for name in ["曲.mp4", "dir\\share.mp4", "dir//share.mp4", "./share.mp4",
        "con.mp4", "DIR/Lpt9.mp4", "bad./share.mp4", "bad /share.mp4",
        "/share.mp4", "../share.mp4", "share.MP4", "share\u{1b}.mp4"] {
        assert!(output_key(Path::new(name)).is_err(), "{name:?}");
    }
    for name in ["song share.mp4", "dir/clip-01.mp4", "companion.mp4", "com0.mp4"] {
        assert!(output_key(Path::new(name)).is_ok(), "{name:?}");
    }
}
#[test]
fn file_directory_aliases_are_refused_in_either_selection_order() {
    let row = |id: &str, name: &str| json!({"id":id,"role":"clean_share","required":true,
        "output_path":name,"destinations":[],"audio":"preserve_exact"});
    for values in [vec![row("first","share.mp4"),row("second","SHARE.mp4/clip.mp4")],
        vec![row("first","share.mp4/clip.mp4"),row("second","SHARE.mp4")]] {
        let config = json!({"project":{"variants":values}});
        assert!(selections(&config).is_err());
        assert!(paths(&config).is_err());
    }
}
#[test]
fn unicode_source_and_asset_roots_are_not_sanitized() {
    let config = json!({"provider_executable":"/tools 作品/aniflow",
        "project":{"video_run_directory":"/source 曲/native","variants":[{
            "id":"share","role":"clean_share","required":true,
            "output_path":"deliveries/song share.mp4","destinations":[],"audio":"preserve_exact"}]},
        "captions":{"font":{"file":"/fonts 作品/font.otf"}}});
    let protected = paths(&config).unwrap();
    assert!(protected.contains(&PathBuf::from("/source 曲/native")));
    assert!(protected.contains(&PathBuf::from("/fonts 作品/font.otf")));
}
