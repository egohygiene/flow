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

fn synthetic_pin(path: &str, byte: char) -> FilePin {
    FilePin { path: NativePath::from_path(Path::new(path)), byte_count: 128,
              sha256: byte.to_string().repeat(64) }
}

#[test]
fn branch_identity_uses_exact_files_and_excludes_unrelated_selection_edits() {
    let selected = Selection::read(CONFIG, WORK).unwrap();
    let row = SelectedRow { role: "clean_master".into(), row_id: "test".into(), tool: Tool::Aniflow,
        provider: synthetic_pin("/tools/provider",'a'), descriptor: synthetic_pin("/tools/descriptor",'b') };
    let cohort = synthetic_pin("/state/cohort",'c');
    let source = synthetic_pin("/video.mp4",'d');
    let key = |owner: &Selection, row: &SelectedRow, source: &FilePin, quality| {
        jobs::branch_key(owner, row, &cohort, source, &json!({"quality":quality})).unwrap()
    };
    let initial = key(&selected, &row, &source, 20);
    let mut other = Selection::read(CONFIG, WORK).unwrap();
    other.work.metadata.title = "A new title".into();
    other.work.destinations = Some(vec![Destination::Tiktok]);
    other.work.manual_srt = None;
    other.work.variants.clear();
    assert_eq!(initial, key(&other, &row, &source, 20));
    assert_ne!(initial, key(&other, &row, &source, 19));
    assert_ne!(initial, key(&other, &row, &synthetic_pin("/video.mp4",'e'), 20));
    let mut changed = row.clone();
    changed.provider.sha256 = "f".repeat(64);
    assert_ne!(initial, key(&other, &changed, &source, 20));
    other.work.metadata.work_id = "another-work".into();
    assert_ne!(initial, key(&other, &row, &source, 20));
}

#[test]
fn plan_is_read_only_and_prepare_requires_a_preview_pin() {
    use crate::command::delivery::parse;
    let parse_with = |cmd: &str, extra: &[&str]| {
        let mut argv = vec![cmd, "--preset", "/p", "--selection", "/w"];
        argv.extend_from_slice(extra);
        parse(argv.into_iter().map(Into::into).collect())
    };
    assert!(parse_with("studio-plan", &[]).is_ok());
    assert!(parse_with("studio-catalog", &[]).is_ok());
    assert!(parse_with("studio-catalog", &["--output-directory","/out"]).is_err());
    assert!(parse_with("studio-plan", &["--output","/x"]).is_err());
    assert!(parse_with("studio-package", &[]).is_err());
    assert!(parse_with("studio-package", &["--expect-catalog-sha256",&"a".repeat(64),
        "--output-directory","/out"]).is_ok());
    assert!(parse_with("studio-verify", &[]).is_err());
    assert!(parse_with("studio-prepare", &[]).is_err());
    assert!(parse_with("studio-prepare", &["--expect-plan-sha256",&"a".repeat(64)]).is_ok());
    let selected = Selection::read(CONFIG, WORK).unwrap();
    assert!(matches!(jobs::Binding::new(&selected, &crate::NeverCancelled),
                     Err(Error { code: Code::Unavailable, .. })));
}

#[test]
fn only_declared_media_dependencies_change_the_finishing_policy() {
    let selected = Selection::read(CONFIG, WORK).unwrap();
    let logo = selected.finish("logo").unwrap();
    let parent = native::SourceMaster {
        native_run: NativePath::from_path(Path::new("/native/source")),
        master: synthetic_pin("/original/master.mkv", 'a'),
        master_artifact_id: "master".into(), original_source_id: "source".into(),
        completion_id: "accepted".into(),
    };
    let art = synthetic_pin("/art/logo.png",'b');
    let words = synthetic_pin("/work/manual.srt",'c');
    let policy = |parent, asset, manual, language| {
        finish::finish_policy(logo, parent, &"d".repeat(64), &[asset], manual, language)
    };
    let initial = policy(&parent, art.clone(), None, "en");
    assert_eq!(initial, policy(&parent, art.clone(), None, "de"));
    assert_ne!(initial, policy(&parent, synthetic_pin("/art/logo.png",'e'), None, "en"));
    let mut next = parent.clone();
    next.master.sha256 = "f".repeat(64);
    assert_ne!(initial, policy(&next, art.clone(), None, "en"));
    let mut revised = words.clone();
    revised.sha256 = "a".repeat(64);
    assert_ne!(policy(&parent, art.clone(), Some(&words), "en"),
               policy(&parent, art.clone(), Some(&revised), "en"));
    assert_ne!(policy(&parent, art.clone(), Some(&words), "de"),
               policy(&parent, art, Some(&words), "en"));
}

#[test]
fn caption_and_share_require_their_own_explicit_evidence() {
    let mut p: Value = serde_json::from_slice(CONFIG).unwrap();
    let row = &mut p["finishes"][0];
    row["variants"][0]["role"] = json!("watermarked_captioned_share");
    row["captions"] = json!({"lyrics_delivery_directory":"/synthetic/review"});
    row["caption_review"] = json!({"synthetic":true});
    row["share"] = json!({"synthetic":true});
    row["share_selection"] = json!({"exclusive_maximum_bytes":105000000});
    let raw = serde_json::to_vec(&p).unwrap();
    let plan = cascade(&raw, WORK).unwrap();
    let child = &plan["steps"][3];
    assert_eq!(child["exclusive_maximum_bytes"], 105_000_000);
    assert_eq!(child["depends_on"], json!(["clean_master"]));
    let mut work = example();
    work["manual_srt"] = Value::Null;
    assert!(cascade(&raw, &serde_json::to_vec(&work).unwrap()).is_err());
    p["finishes"][0]["share_selection"]["exclusive_maximum_bytes"] = json!(105_000_001);
    assert!(cascade(&serde_json::to_vec(&p).unwrap(), WORK).is_err());
}

#[test]
fn inventory_requires_exact_stage_roles_pins_and_membership() {
    let selected = Selection::read(CONFIG, WORK).unwrap();
    let pin = synthetic_pin("/tmp/作品.mp4", 'a');
    let mut row = native::ArtifactDescription {
        artifact_id:"logo".into(), purpose:"finishing_watermarked".into(), file:pin.clone(),
    };
    let check = |stage: &str, item: &native::ArtifactDescription| {
        catalog::check_stage(&selected, stage, std::slice::from_ref(&pin), std::slice::from_ref(item))
    };
    check("variant:logo", &row).unwrap();
    assert!(check("clean_master", &row).is_err());
    assert!(check("variant:unexpected", &row).is_err());
    row.artifact_id = "other".into();
    assert!(check("variant:logo", &row).is_err());
    row.purpose = "clean_archival_master".into();
    check("clean_master", &row).unwrap();
    row.purpose = "domain_publication".into();
    check("lyrics_bundle", &row).unwrap();
    assert!(catalog::check_stage(&selected, "lyrics_bundle", &[pin.clone(), pin.clone()],
                                 &[row.clone(), row.clone()]).is_err());
    row.file.sha256 = "b".repeat(64);
    assert!(check("lyrics_bundle", &row).is_err());
    assert!(catalog::check_stage(&selected, "audio_bundle", &[], &[]).is_err());
}

#[test]
fn retained_share_must_be_strictly_below_the_selected_limit() {
    let mut selected = Selection::read(CONFIG, WORK).unwrap();
    let settings = &mut selected.studio.finishes[0];
    settings.variants[0]["role"] = json!("watermarked_share");
    settings.share_selection = Some(json!({"exclusive_maximum_bytes":105_000_000}));
    let check = |size| {
        let mut pin = synthetic_pin("/tmp/copy.mp4", 'a');
        pin.byte_count = size;
        let item = native::ArtifactDescription {
            artifact_id:"logo".into(), purpose:"finishing_watermarked_share".into(), file:pin.clone(),
        };
        catalog::check_stage(&selected, "variant:logo", &[pin], &[item])
    };
    check(104_999_999).unwrap();
    assert!(check(105_000_000).is_err());
    assert!(check(105_000_001).is_err());
}

#[test]
fn studio_hevc_selects_only_named_presets_from_the_clean_master() {
    let mut p: Value = serde_json::from_slice(CONFIG).unwrap();
    p["hevc"] = serde_json::from_slice(include_bytes!("../../../examples/publishing/studio-hevc.json")).unwrap();
    let mut work = example();
    let preview = |p: &Value, w: &Value| cascade(&serde_json::to_vec(p).unwrap(), &serde_json::to_vec(w).unwrap());
    assert_eq!(preview(&p, &work).unwrap()["steps"].as_array().unwrap().len(), 4);
    work["hevc"] = json!(["software", "mac"]);
    let report = preview(&p, &work).unwrap();
    assert_eq!(report["steps"][4]["id"], "hevc:software");
    assert_eq!(report["steps"][5]["depends_on"], json!(["clean_master"]));
    assert_eq!(report["steps"][5]["preset"]["pixel_format"], "p010le");
    assert!(!report.to_string().contains("/synthetic"));
    for bad in [json!(["mac","mac"]), json!(["typo"])] {
        work["hevc"] = bad;
        assert!(preview(&p, &work).is_err());
    }
    work["hevc"] = json!(["mac"]);
    p["hevc"]["presets"]["mac"]["crf"] = json!(21);
    assert!(preview(&p, &work).is_err());
}

#[test]
fn studio_export_requires_an_explicit_selected_member() {
    let parse = |argv: &[&str]| crate::command::delivery::parse(argv.iter()
        .map(|v| std::ffi::OsString::from(*v)).collect());
    assert!(parse(&["studio-hevc","--preset","/p","--selection","/w"]).is_err());
    assert!(parse(&["studio-hevc","--preset","/p","--selection","/w","--member","mac"]).is_ok());
}

#[test]
fn inspection_is_an_explicit_directory_scope_without_write_authority() {
    let mut p: Value = serde_json::from_slice(CONFIG).unwrap();
    let mut w = example();
    w["video"] = json!("/synthetic/media/song.mp4");
    w["inspection"] = json!({"directory":"/synthetic/media","generation":1});
    let preview = |p: &Value, w: &Value| cascade(&serde_json::to_vec(p).unwrap(), &serde_json::to_vec(w).unwrap());
    assert!(preview(&p, &w).is_err());
    p["optiflow_executable"] = json!("/synthetic/bin/optiflow");
    let report = preview(&p, &w).unwrap();
    assert_eq!(report["steps"][4]["owner"], "optiflow");
    assert_eq!(report["steps"][4]["source_mutation_granted"], false);
    assert_eq!(report["steps"][4]["scope"], "entire_explicit_directory");
    assert!(!report.to_string().contains("/synthetic"));
    for dir in ["/", "/synthetic", "/synthetic/music", "/synthetic/media/../private-work"] {
        w["inspection"]["directory"] = json!(dir);
        assert!(preview(&p, &w).is_err());
    }
    w["inspection"] = json!({"directory":"/synthetic/media","generation":0});
    assert!(preview(&p, &w).is_err());
    w["inspection"] = json!({"directory":"/synthetic/media","generation":2,"delete":true});
    assert!(preview(&p, &w).is_err());
}

#[test]
fn handoff_is_private_and_selects_only_requested_destinations_and_members() {
    let mut w = example();
    w["handoff"] = serde_json::from_slice(include_bytes!("../../../examples/publishing/studio-handoff.json")).unwrap();
    assert!(project(&w).is_err());
    w["destinations"] = json!(["archive","tiktok"]);
    let r = project(&w).unwrap();
    assert_eq!(r["handoff"]["assignments"], 2);
    assert_eq!(r["handoff"]["artwork_selected"], true);
    assert!(!r.to_string().contains("Example artist"));
    assert!(!r.to_string().contains("cover.png"));
    let mut other = w.clone();
    other["handoff"]["metadata"]["description"] = json!("Revised");
    assert_eq!(project(&other).unwrap()["steps"], r["steps"]);
    other["handoff"]["assignments"][1]["id"] = json!("branded");
    assert!(project(&other).is_err());
    w["variants"] = json!([]);
    assert!(project(&w).is_err());
}
