//! Authored synthetic transport/authority controls; NOT RUN; no image/native IO.
use super::*;
pub(crate) fn fixture()->Review{
    let p=|v:&str|NativePath::from_path(Path::new(v));
    let pin=|v:&str,hash:&str,n:u64|FilePin{path:p(v),sha256:hash.repeat(64),byte_count:n};
    let s=Selection{schema_version:"flow.optiflow-png-selection/v1".into(),cohort:pin("/synthetic/evidence/cohort","c",100),
        row_id:"synthetic-png".into(),provider:pin("/synthetic/bin/optiflow","d",100),descriptor:pin("/synthetic/evidence/descriptor","e",100),
        source:pin("/synthetic/source/image.png","a",100),oxipng:pin("/synthetic/bin/oxipng","f",100),
        state_directory:p("/synthetic/native-state"),retention_directory:p("/synthetic/originals"),workspace:p("/synthetic/flow-png"),
        maximum_file_bytes:1024,reserve_bytes:1024,timeout_ms:1000};
    let set="/synthetic/native-state/candidates/synthetic-set";
    let candidate=Candidate{schema_version:"flow.optiflow-png-candidate/v1".into(),selection_sha256:s.sha256().unwrap(),
        set_id:"synthetic-set".into(),directory:p(set),marker:pin(&format!("{set}/candidate-artifact-set.json"),"b",100),
        evidence:pin(&format!("{set}/evidence.json"),"c",100),candidate:pin(&format!("{set}/candidate.png"),"d",80),
        source_blake3:"e".repeat(64),candidate_blake3:"f".repeat(64),encoded_logical_reduction_bytes:20,native_status:Value::Null};
    let body=json!({"operation":"replace_validated_png.v1",
        "source":{"path":s.source.path,"blake3":candidate.source_blake3,"size_bytes":100,"identity":{"filesystem_id":"source"}},
        "candidate":{"path":candidate.candidate.path,"blake3":candidate.candidate_blake3,"size_bytes":80,"identity":{"filesystem_id":"state"}},
        "candidate_set":candidate.directory,"state":{"path":s.state_directory},"retention":{"path":s.retention_directory,"identity":{"filesystem_id":"source"}},
        "limits":{"maximum_file_bytes":1024,"free_space_reserve_bytes":1024,"journal_budget_bytes":1048576},
        "encoded_logical_reduction_bytes":20,"original_disposition":"retain_for_restore","qualification":"unqualified_source_checkpoint"});
    let mut r=Review{schema_version:"flow.optiflow-png-review/v1".into(),plan_sha256:String::new(),row_subject_sha256:"a".repeat(64),
        selection:s,candidate,native_plan:pin("/synthetic/flow-png/attempt-0001/native-replacement-plan.json","e",100),
        native_intent:json!({"schema":"optiflow.replacement-plan.v1","fingerprint":blake(&body).unwrap(),"body":body})};
    reseal(&mut r);r
}
fn reseal(r:&mut Review){
    r.native_intent["fingerprint"]=json!(blake(&r.native_intent["body"]).unwrap());
    r.plan_sha256.clear();r.plan_sha256=sha(r).unwrap();
}
#[test]fn changed_disposition_or_self_claimed_qualification_never_changes_restorable_scope(){
    let good=fixture();assert!(good.validate().is_ok());
    let mut bad=good.clone();bad.native_intent["body"]["original_disposition"]=json!("discard_after_durable_replacement");reseal(&mut bad);
    assert!(bad.validate().is_err());
    let mut bad=good;bad.native_intent["body"]["qualification"]=json!("qualified");reseal(&mut bad);
    assert!(bad.validate().is_err());
}
#[test]fn encoded_size_equality_and_wrong_retention_refuse_even_after_rehash(){
    let mut bad=fixture();bad.candidate.candidate.byte_count=100;bad.candidate.encoded_logical_reduction_bytes=0;
    bad.native_intent["body"]["candidate"]["size_bytes"]=json!(100);bad.native_intent["body"]["encoded_logical_reduction_bytes"]=json!(0);
    reseal(&mut bad);assert!(bad.validate().is_err());
    let mut bad=fixture();bad.native_intent["body"]["retention"]["path"]=json!(NativePath::from_path(Path::new("/foreign/retained")));
    reseal(&mut bad);assert!(bad.validate().is_err());
}
#[test]fn unknown_journal_phase_or_changed_authority_is_not_a_current_transition(){
    let r=fixture();let event=json!({"schema":"optiflow.replacement-event.v1","plan_fingerprint":r.native_intent["fingerprint"],
        "sequence":0,"authorization_id":"a".repeat(64),"phase":"planned"});
    assert!(validate_events(&r,&json!([event])).is_ok());
    let mut bad=event.clone();bad["phase"]=json!("force_replace");assert!(validate_events(&r,&json!([bad])).is_err());
    let mut second=event.clone();second["sequence"]=json!(1);second["phase"]=json!("staged");second["authorization_id"]=json!("b".repeat(64));
    assert!(validate_events(&r,&json!([event,second])).is_err());
}
#[test]fn generation_approval_cannot_deserialize_as_replacement_or_finalization(){
    let generation=json!({"schema_version":"flow.optiflow-png-generation-approval/v1","selection_sha256":"a".repeat(64),
        "approved_by":"synthetic","trusted_unconfined":true,"source_preserving_generation_only":true,
        "admission":{"schema_version":"flow.verified-release-admission/v1","binding_sha256":"b".repeat(64),
            "row_subject_sha256":"c".repeat(64),"policy_sha256":"d".repeat(64)}});
    assert!(serde_json::from_value::<Approval>(generation.clone()).is_err());
    assert!(serde_json::from_value::<finalization::Authorization>(generation).is_err());
}

#[test]fn claimed_pass_flags_cannot_hide_changed_samples_metadata_or_unsupported_frames(){
    let facts=json!({"width":10,"height":10,"bit_depth":8,"color_type":6,"frames":1,
        "complete_decode":true,"animation_chunks":false,"unknown_unsafe_to_copy_chunks":false,"decoded_bytes":400,
        "ihdr_digest":{"algorithm":"blake3-256","value":"a".repeat(64)},
        "decoded_samples_digest":{"algorithm":"blake3-256","value":"b".repeat(64)},
        "non_idat_chunks_digest":{"algorithm":"blake3-256","value":"c".repeat(64)}});
    let good=json!({"validation":{"source_png":facts,"candidate_png":facts,
        "independent_byte_validation":true,"exact_decoded_samples":true,
        "ordered_non_idat_chunks_preserved":true,"strict_encoded_reduction":true}});
    assert!(preservation(&good).is_ok());
    for key in ["decoded_samples_digest","non_idat_chunks_digest"]{
        let mut bad=good.clone();bad["validation"]["candidate_png"][key]["value"]=json!("d".repeat(64));
        assert!(preservation(&bad).is_err());
    }
    let mut bad=good.clone();bad["validation"]["candidate_png"]["frames"]=json!(2);
    assert!(preservation(&bad).is_err());
    let mut bad=good;bad["validation"]["source_png"]["bit_depth"]=json!(16);
    assert!(preservation(&bad).is_err());
}
