//! Authored composition controls only; no native acceptance or media proof.
use super::*;
fn settings()->Finishing{
    Finishing {coordinator_schema:"aniflow.finishing-coordinator-request/v1".into(),
        project_schema:"aniflow.finishing-variants-request/v1".into(),
        delivery:json!({"explicit_tool_settings":"unchanged"}),
        variants:vec![json!({"id":"share","role":"clean_share","required":true,
            "output_path":"song share.mp4","destinations":[],"audio":"preserve_exact"})],
        creator_text:None,creator_image:None,clean_delivery:None,captions:None,caption_review:None,
        share:Some(json!({"explicit_native_settings":"unchanged"})),
        share_selection:Some(json!({"owner_configuration_sha256":"a".repeat(64),"exclusive_maximum_bytes":105000000})),
        watermark_owner_configuration_sha256:None}
}
#[test]fn optional_lyrics_and_exact_exclusive_share_cap_are_independent(){
    let mut settings=settings();assert!(settings.validate(None).is_ok());
    settings.share_selection.as_mut().unwrap()["exclusive_maximum_bytes"]=json!(105000001);
    assert!(settings.validate(None).is_err());
    settings.share_selection.as_mut().unwrap()["exclusive_maximum_bytes"]=json!(105000000);
    settings.variants[0]["role"]=json!("captioned_share");
    assert!(settings.validate(None).is_err()); // no fabricated SRT/review.
}
#[test]fn dynamic_binding_changes_only_source_owned_locators_and_private_output(){
    let settings=settings();
    let parent=native::SourceMaster {native_run:NativePath::from_path(Path::new("/accepted/native")),
        master:FilePin {path:NativePath::from_path(Path::new("/accepted/master 曲.mkv")),
            sha256:"b".repeat(64),byte_count:1234},
        master_artifact_id:"imported_archival_master".into(),original_source_id:"original".into(),completion_id:"c".repeat(64)};
    let before=bytes(&settings).unwrap();
    let value=settings.request(&NativePath::from_path(Path::new("/installed/aniflow")),
        Path::new("/private/publishing/run"),&parent).unwrap();
    assert_eq!(before,bytes(&settings).unwrap());
    assert_eq!(value["project"]["video_run_directory"],"/accepted/native");
    assert_eq!(value["project"]["output_directory"],"/private/publishing/run/native/deliveries");
    assert_eq!(value["project"]["delivery"],settings.delivery);
    assert_eq!(value["project"]["variants"],json!(settings.variants));
    assert_eq!(value["share"],json!(settings.share));
    assert!(value.get("approval").is_none());
    assert!(value.get("caption_review").is_none());
    let mut parent2=parent;parent2.master_artifact_id="another_exact_master".into();
    let changed=settings.request(&NativePath::from_path(Path::new("/installed/aniflow")),
        Path::new("/private/publishing/run"),&parent2).unwrap();
    assert_ne!(hash(&value).unwrap(),hash(&changed).unwrap());
}
#[test]fn source_plan_delivery_cannot_gain_candidate_or_publication_authority(){
    use crate::command::delivery::parse;
    let args=|values:&[&str]|values.iter().map(std::ffi::OsString::from).collect();
    assert!(parse(args(&["project-source-plan","--project","/project.json","--output","/source-plan.json"])).is_ok());
    assert!(parse(args(&["project-source-plan","--project","/project.json","--output","/source-plan.json",
        "--acknowledge-unqualified-candidate"])).is_err());
}
