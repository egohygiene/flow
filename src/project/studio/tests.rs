use super::*;

const CONFIG: &[u8] = include_bytes!("../../../examples/publishing/studio.json");
const WORK: &[u8] = include_bytes!("../../../examples/publishing/work.json");

fn example() -> Value {
    serde_json::from_slice(WORK).unwrap()
}

fn project(work: &Value) -> Result<Value, Error> {
    cascade(CONFIG, &serde_json::to_vec(work).unwrap())
}

#[test]
fn one_selection_projects_independent_branches_without_installation() {
    let mut work = example();
    let full = project(&work).unwrap();
    let from_file = super::super::cascade::preview(CONFIG, WORK).unwrap();
    assert_eq!(full["steps"], from_file["steps"]);
    assert_eq!(from_file["selection_file_sha256"], command::hash(WORK));
    assert_eq!(full["required_artifacts"], json!(["clean_master","lyrics_bundle","audio_bundle","variant:logo"]));
    assert_eq!(full["steps"][3]["depends_on"], json!(["clean_master"]));
    assert_eq!(full["installation_selected"], false);
    assert_eq!(full["publication_authorized"], false);
    assert!(!full.to_string().contains("/synthetic/"));
    work["audio"] = Value::Null;
    work["manual_srt"] = Value::Null;
    let video = project(&work).unwrap();
    assert_eq!(video["required_artifacts"], json!(["clean_master","variant:logo"]));
    assert_eq!(video["steps"][1], full["steps"][3]);
    work["video"] = Value::Null;
    work["variants"] = json!([]);
    assert!(project(&work).is_err());
    work["audio"] = json!("/synthetic/mix.wav");
    assert_eq!(project(&work).unwrap()["required_artifacts"], json!(["audio_bundle"]));
}

#[test]
fn unknown_effects_unsafe_names_and_unsatisfied_dependencies_fail_closed() {
    for (field, bad) in [
        ("variants",json!(["missing"])), ("variants",json!(["logo","logo"])),
        ("video",Value::Null), ("workspace",json!("/synthetic")),
        ("manual_srt",json!("/synthetic/auto.txt")), ("upload",json!(true)),
        ("metadata",json!(["id","name","en"])), ("destinations",json!(["archive","archive"])),
    ] {
        let mut work = example();
        work[field] = bad;
        assert!(project(&work).is_err(),"{field}");
    }
    let duplicate = String::from_utf8(WORK.to_vec()).unwrap().replacen('{', "{\"audio\":null,", 1);
    assert!(cascade(CONFIG, duplicate.as_bytes()).is_err());
    for role in ["captioned", "clean_share", "future"] {
        let mut config: Value = serde_json::from_slice(CONFIG).unwrap();
        config["finishes"][0]["variants"][0]["role"] = json!(role);
        assert!(cascade(&serde_json::to_vec(&config).unwrap(), WORK).is_err());
    }
}

#[test]
fn distinct_ids_cannot_claim_the_same_portable_filename() {
    let mut config: Value = serde_json::from_slice(CONFIG).unwrap();
    let mut second = config["finishes"][0].clone();
    second["variants"][0]["id"] = json!("second");
    second["variants"][0]["output_path"] = json!("LOGO.mp4");
    config["finishes"].as_array_mut().unwrap().push(second);
    let mut work = example();
    work["variants"] = json!(["logo","second"]);
    assert!(cascade(&serde_json::to_vec(&config).unwrap(), &serde_json::to_vec(&work).unwrap()).is_err());
}
