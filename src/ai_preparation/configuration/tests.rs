use super::*;
use serde_json::json;

fn base() -> Profile {
    Profile::from_json_slice(include_bytes!("../../../docs/ai/examples/preparation-profile.json")).unwrap()
}
fn patch(raw: serde_json::Value) -> Patch {
    Patch::from_json_slice(&serde_json::to_vec(&raw).unwrap()).unwrap()
}
fn selected_model(model: &str) -> Patch {
    patch(json!({"schema_version":"flow.ai-profile-patch/v1","model_id":model}))
}
#[test]
fn complete_precedence_and_field_provenance_are_explicit() {
    let b = base();
    let user = selected_model("user-model");
    let project = selected_model("project-model");
    let environment = Patch::from_environment(&[
        ("FLOW_AI_MODEL_ID".into(), "env-model".into()),
        ("FLOW_AI_CONTEXT_TOKENS".into(), "8192".into()),
    ]).unwrap();
    let explicit = selected_model("cli-model");
    let r = resolve(&b, Some(&user), Some(&project), Some(&environment), Some(&explicit)).unwrap();
    assert_eq!(r.profile.model_id, "cli-model");
    assert_eq!(r.profile.budgets.context_tokens, 8192);
    assert_eq!(r.field_sources.iter().find(|f| f.field == "model_id").unwrap().origin, Origin::Explicit);
    assert_eq!(r.field_sources.iter().find(|f| f.field == "budgets.context_tokens").unwrap().origin, Origin::Environment);
    assert_eq!(r.layers.len(), 5);
    assert!(!r.runtime_or_service_contacted && !r.invocation_authority);
    assert_ne!(r.profile_sha256, b.sha256().unwrap());
}
#[test]
fn no_overrides_preserve_complete_legacy_profile() {
    let b = base();
    let r = resolve(&b, None, None, None, None).unwrap();
    assert_eq!(r.profile, b);
    assert_eq!(r.profile_sha256, b.sha256().unwrap());
    assert!(r.field_sources.iter().all(|f| f.origin == Origin::Base));
}
#[test]
fn shadowed_changes_affect_provenance_but_not_effective_profile() {
    let b = base();
    let explicit = selected_model("selected-model");
    let first = resolve(&b, Some(&selected_model("first")), None, None, Some(&explicit)).unwrap();
    let second = resolve(&b, Some(&selected_model("second")), None, None, Some(&explicit)).unwrap();
    assert_eq!(first.profile_sha256, second.profile_sha256);
    assert_ne!(first.resolution_sha256, second.resolution_sha256);
}
#[test]
fn environment_refuses_unknown_duplicate_secret_and_malformed_values_without_echo() {
    let secret = "private-canary-value";
    for values in [
        vec![("FLOW_AI_API_KEY".into(), secret.into())],
        vec![("FLOW_AI_MODEL_ID".into(), "a".into()), ("FLOW_AI_MODEL_ID".into(), "b".into())],
        vec![("FLOW_AI_OUTPUT_TOKENS".into(), "-1".into())],
        vec![("FLOW_AI_OUTPUT_TOKENS".into(), "+1".into())],
        vec![("FLOW_AI_STRUCTURED_OUTPUT".into(), "yes".into())],
    ] {
        let err = Patch::from_environment(&values).unwrap_err().to_string();
        assert!(!err.contains(secret));
    }
}
#[test]
fn null_positional_unknown_secret_and_duplicate_fields_refuse() {
    for raw in [
        r#"{"schema_version":"flow.ai-profile-patch/v1","model_id":null}"#,
        r#"{"schema_version":"flow.ai-profile-patch/v1","budgets":[]}"#,
        r#"{"schema_version":"flow.ai-profile-patch/v1","endpoint":"http://127.0.0.1"}"#,
        r#"{"schema_version":"flow.ai-profile-patch/v1","budgets":{"attempts":2}}"#,
        r#"{"schema_version":"flow.ai-profile-patch/v1","model_id":"first","model_id":"second"}"#,
        r#"["flow.ai-profile-patch/v1"]"#,
    ] {
        assert!(Patch::from_json_slice(raw.as_bytes()).is_err());
    }
}
#[test]
fn budgets_merge_per_field_and_final_coupled_constraints_still_apply() {
    let b = base();
    let user = patch(json!({"schema_version":"flow.ai-profile-patch/v1","budgets":{"context_tokens":4096}}));
    let explicit = patch(json!({"schema_version":"flow.ai-profile-patch/v1","budgets":{"output_tokens":8192}}));
    assert!(resolve(&b, Some(&user), None, None, Some(&explicit)).is_err());
    let repaired = patch(json!({"schema_version":"flow.ai-profile-patch/v1","budgets":{"context_tokens":16384,"output_tokens":8192}}));
    let r = resolve(&b, Some(&user), None, None, Some(&repaired)).unwrap();
    assert_eq!(r.profile.budgets.context_tokens, 16384);
    assert_eq!(r.profile.budgets.output_tokens, 8192);
    assert_eq!(r.profile.budgets.memory_mib, b.budgets.memory_mib);
    assert_eq!(r.profile.budgets.attempts, 1);
    assert_eq!(r.profile.budgets.concurrency, 1);
}
#[test]
fn overwritten_invalid_ids_or_unbounded_fields_are_not_admitted() {
    assert!(Patch::from_json_slice(br#"{"schema_version":"flow.ai-profile-patch/v1","model_id":"https://secret.invalid"}"#).is_err());
    assert!(Patch::from_json_slice(br#"{"schema_version":"flow.ai-profile-patch/v1","budgets":{"output_bytes":0}}"#).is_err());
    let mut invalid = Patch::empty();
    invalid.model_id = Some("/private/file".into());
    assert!(resolve(&base(), Some(&invalid), None, None, Some(&selected_model("valid"))).is_err());
}
#[test]
fn disabled_and_remote_selection_create_no_readiness_or_invocation_authority() {
    let b = base();
    for mode in [Mode::Disabled, Mode::Remote] {
        let mut p = Patch::empty();
        p.mode = Some(mode);
        let r = resolve(&b, None, None, None, Some(&p)).unwrap();
        let report = inspect(&r.profile, None, &crate::NeverCancelled).unwrap();
        assert_eq!(report.state, if mode == Mode::Disabled { State::Disabled } else { State::Refused });
        assert!(!report.runtime_qualified && !report.invocation_authority);
    }
}
