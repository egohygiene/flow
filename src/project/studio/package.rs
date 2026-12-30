//! A private copy of the accepted studio selection. No invocation or upload.
use super::*;
use std::time::{Duration, Instant};

const MAX_DOCUMENT: u64 = 16_777_216;
const MAX_MEMBER: u64 = 68_719_476_736;
const MAX_TOTAL: u64 = 1_099_511_627_776;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CopyRecord {
    path: String,
    stage: String,
    artifact_id: String,
    purpose: String,
    plan_sha256: Option<String>,
    acceptance_sha256: Option<String>,
    parent_master_sha256: Option<String>,
    byte_count: u64,
    sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: String,
    visibility: String,
    catalog_sha256: String,
    metadata: pilot::Metadata,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    handoff: Option<handoff::Details>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    studio_plan_sha256: Option<String>,
    requested_destinations: Vec<Destination>,
    files: Vec<CopyRecord>,
    total_bytes: u64,
    current_qc_performed: bool,
    publication_authorized: bool,
    release_qualified: bool,
}

fn changed() -> Error {
    error(Code::StalePlan, "studio package or selected inventory changed")
}

// Never turn a source filename, title or artifact ID into a path component.
// The extension preserves usability. The native purpose determines the role.
fn relative(index: usize, stage: &str, purpose: &str, extension: &str) -> Result<String, Error> {
    let ext = extension.to_ascii_lowercase();
    let (label, known) = match (stage, purpose) {
        (s, "hevc_copy") if s.starts_with("hevc:") && ext == "mp4" => ("hevc", true),
        ("artwork", "operator_artwork") if matches!(ext.as_str(), "png"|"jpg"|"jpeg"|"webp") => ("cover", true),
        ("clean_master", "clean_archival_master") => ("master", true),
        ("clean_master", "destination_copy") => ("video", matches!(ext.as_str(), "mkv"|"mov"|"mp4"|"webm")),
        ("audio_bundle", "domain_publication") => ("audio", matches!(ext.as_str(),
            "wav"|"aif"|"aiff"|"flac"|"mp3"|"opus"|"aac"|"m4a"|"ogg"|"alac")),
        ("lyrics_bundle", "domain_publication") => ("lyrics", matches!(ext.as_str(),
            "srt"|"vtt"|"lrc"|"txt"|"ttml"|"ass"|"scc"|"sbv")),
        (s, p) if s.starts_with("variant:") && p.starts_with("finishing_")
            && p.len() <= 72 && p.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') =>
            (&p["finishing_".len()..], matches!(ext.as_str(), "mp4"|"mov"|"webm"|"mkv")),
        _ => return Err(changed()),
    };
    let folder = if purpose == "clean_archival_master" { "archive" }
        else if known { "candidates" } else { "support" };
    let ext = match ext.as_str() {
        "mkv"|"mov"|"mp4"|"webm"|"wav"|"aif"|"aiff"|"flac"|"mp3"|"opus"|"aac"|"m4a"|"ogg"|"alac"
        |"srt"|"vtt"|"lrc"|"txt"|"ttml"|"ass"|"scc"|"sbv"|"json"|"xml"|"png"|"jpg"|"jpeg"|"webp" => ext.as_str(),
        _ => "bin",
    };
    Ok(format!("{folder}/{:03}-{label}.{ext}", index + 1))
}

impl Manifest {
    fn from_catalog(selected: &Selection, inventory: &catalog::Inventory, expected: &str) -> Result<Self, Error> {
        if inventory.report["catalog_sha256"] != expected { return Err(changed()); }
        if inventory.report["complete"] != true || inventory.report["within_package_limits"] != true
            || inventory.members.is_empty() {
            return Err(invalid("complete accepted studio catalog within package budgets required"));
        }
        let master = inventory.members.iter().find(|m| m.artifact.purpose == "clean_archival_master")
            .map(|m| m.artifact.file.sha256.clone());
        let mut files = vec![];
        for (i, member) in inventory.members.iter().enumerate() {
            let a = &member.artifact;
            let source = native::path(&a.file.path)?;
            let ext = source.extension().and_then(|s| s.to_str()).unwrap_or("");
            files.push(CopyRecord {
                path: relative(i, &member.stage, &a.purpose, ext)?,
                stage: member.stage.clone(), artifact_id: a.artifact_id.clone(), purpose: a.purpose.clone(),
                plan_sha256: member.plan_sha256.clone(), acceptance_sha256: member.acceptance_sha256.clone(),
                parent_master_sha256: if member.stage.starts_with("variant:") || member.stage.starts_with("hevc:") { master.clone() } else { None },
                byte_count: a.file.byte_count, sha256: a.file.sha256.clone(),
            });
        }
        Ok(Self {
            schema_version: if selected.work.handoff.is_some() {
                "flow.studio-package/v2".into()
            } else { "flow.studio-package/v1".into() },
            studio_plan_sha256: if selected.work.handoff.is_some() {
                Some(inventory.report["plan_sha256"].as_str().ok_or_else(changed)?.to_owned())
            } else { None },
            handoff: handoff::details(selected), visibility: "private_review_only".into(),
            catalog_sha256: expected.into(), metadata: selected.work.metadata.clone(),
            requested_destinations: selected.destinations().to_vec(), files,
            total_bytes: inventory.report["total_bytes"].as_u64().ok_or_else(changed)?,
            current_qc_performed: false, publication_authorized: false, release_qualified: false,
        })
    }

    fn membership(&self) -> Result<BTreeSet<String>, Error> {
        let schema = if self.handoff.is_some() { "flow.studio-package/v2" } else { "flow.studio-package/v1" };
        if self.studio_plan_sha256.as_deref().is_some_and(|s| !release_cohort::is_digest(s))
            || self.handoff.is_none() && self.studio_plan_sha256.is_some()
            || self.schema_version != schema || self.visibility != "private_review_only"
            || self.current_qc_performed || self.publication_authorized || self.release_qualified
            || self.files.is_empty() || self.files.len() > 512 || self.total_bytes > MAX_TOTAL
            || !release_cohort::is_digest(&self.catalog_sha256) {
            return Err(changed());
        }
        let mut expected = BTreeSet::from([String::from("manifest.json")]);
        let mut ids = BTreeSet::new();
        let mut total = 0u64;
        let mut masters = self.files.iter().filter(|f| f.purpose == "clean_archival_master");
        let master = masters.next().map(|f| &f.sha256);
        if masters.next().is_some() { return Err(changed()); }
        for (i, f) in self.files.iter().enumerate() {
            let ext = Path::new(&f.path).extension().and_then(|s| s.to_str()).ok_or_else(changed)?;
            let variant = f.stage.strip_prefix("variant:").or_else(|| f.stage.strip_prefix("hevc:"));
            if f.path != relative(i, &f.stage, &f.purpose, ext)?
                || !(1..=MAX_MEMBER).contains(&f.byte_count)
                || f.artifact_id.trim().is_empty() || !ids.insert((&f.stage, &f.artifact_id))
                || !release_cohort::is_digest(&f.sha256)
                || match (&f.plan_sha256, &f.acceptance_sha256) {
                    (Some(plan), Some(receipt)) => f.stage == "artwork"
                        || !release_cohort::is_digest(plan) || !release_cohort::is_digest(receipt),
                    (None, None) => self.handoff.is_none() || f.stage != "artwork"
                        || f.artifact_id != "cover" || f.byte_count > 67_108_864,
                    _ => true,
                }
                || variant.is_some_and(|id| id != f.artifact_id || master.is_none())
                || f.parent_master_sha256.as_ref() != variant.and(master)
                || !expected.insert(f.path.clone()) {
                return Err(changed());
            }
            let (folder, _) = f.path.split_once('/').ok_or_else(changed)?;
            expected.insert(format!("{folder}/"));
            total = total.checked_add(f.byte_count).ok_or_else(changed)?;
        }
        if let Some(h) = &self.handoff {
            h.validate(&self.requested_destinations)?;
            for a in &h.assignments {
                let file = self.files.iter().find(|f| f.stage == a.stage && f.artifact_id == a.artifact_id)
                    .ok_or_else(|| invalid("assignment has no exact accepted studio member"))?;
                if file.path.starts_with("support/") || (file.purpose == "clean_archival_master"
                    && a.destinations.iter().any(|d| *d != Destination::Archive)) {
                    return Err(invalid("support files are private and the clean master is archive-only"));
                }
            }
        }
        if total != self.total_bytes { return Err(changed()); }
        Ok(expected)
    }
}

fn readback(root: &Path, expected: &str, token: &dyn CancellationSignal) -> Result<Manifest, Error> {
    cancelled(token)?;
    if !release_cohort::is_digest(expected) || root.canonicalize().ok().as_deref() != Some(root) {
        return Err(invalid("canonical studio package directory and manifest digest required"));
    }
    let file = root.join("manifest.json");
    let raw = command::read_document(&file, MAX_DOCUMENT)?;
    if command::hash(&raw) != expected { return Err(changed()); }
    let manifest: Manifest = command::strict_json::decode(&raw, MAX_DOCUMENT as usize)?;
    let members = manifest.membership()?;
    if raw != bytes(&manifest)? || crate::delivery::membership(root)? != members { return Err(changed()); }
    for item in &manifest.files {
        cancelled(token)?;
        let pin = FilePin {
            path: NativePath::from_path(&root.join(&item.path)),
            sha256: item.sha256.clone(), byte_count: item.byte_count,
        };
        pin.current(item.byte_count, token)?;
    }
    if crate::delivery::membership(root)? != members || command::read_document(&file, MAX_DOCUMENT)? != raw {
        return Err(changed());
    }
    Ok(manifest)
}

pub(crate) fn verify(root: &Path, expected: &str, token: &dyn CancellationSignal) -> Result<Value, Error> {
    let manifest = readback(root, expected, token)?;
    Ok(json!({
        "schema_version":"flow.studio-verification/v1", "manifest_sha256":expected,
        "catalog_sha256":manifest.catalog_sha256, "file_count":manifest.files.len(),
        "total_bytes":manifest.total_bytes, "membership_and_bytes_verified":true,
        "current_qc_performed":false, "publication_authorized":false, "release_qualified":false,
        "provider_invoked":false
    }))
}

// Local handoff expectations. Current platform admission is a separate check.
fn primary(role: crate::delivery::Role, destination: Destination) -> bool {
    use crate::delivery::Role;
    match destination {
        Destination::Archive => crate::delivery::audio_readiness::audio_role(role),
        Destination::Tiktok => role == Role::VideoDelivery,
        Destination::Soundcloud | Destination::Distrokid =>
            matches!(role, Role::OriginalAudio | Role::AudioDerivative),
    }
}

/// Project only assigned, reverified copies for the readiness owners.
/// Audio checks measure the package location, including after a move.
pub(crate) fn readiness(root: &Path, expected: &str, token: &dyn CancellationSignal)
    -> Result<crate::delivery::ReadinessPackage, Error>
{
    use crate::delivery::{self, Payload, Role, SelectedSource};
    let manifest = readback(root, expected, token)?;
    let details = manifest.handoff.as_ref().ok_or_else(|| invalid("studio handoff required"))?;
    let plan = manifest.studio_plan_sha256.as_ref()
        .ok_or_else(|| invalid("repackage with a retained studio plan digest for readiness checks"))?;
    let mut payloads = vec![];
    let mut selected_sources = vec![];
    for assignment in &details.assignments {
        let file = manifest.files.iter().find(|f| f.stage == assignment.stage
            && f.artifact_id == assignment.artifact_id).ok_or_else(changed)?;
        let role = match (file.stage.as_str(), file.purpose.as_str()) {
            ("clean_master", "clean_archival_master") => Role::CleanMaster,
            ("clean_master", "destination_copy") => Role::VideoDelivery,
            ("audio_bundle", "domain_publication") => Role::AudioDerivative,
            ("lyrics_bundle", "domain_publication") => Role::Lyrics,
            ("artwork", "operator_artwork") => Role::Artwork,
            (s, "hevc_copy") if s.starts_with("hevc:") => Role::VideoDelivery,
            (s, p) if s.starts_with("variant:") && p.starts_with("finishing_") => Role::VideoDelivery,
            _ => return Err(changed()),
        };
        let pin = FilePin {
            path: NativePath::from_path(&root.join(&file.path)),
            sha256:file.sha256.clone(), byte_count:file.byte_count,
        };
        let state = "verified_studio_package_copy".to_owned();
        selected_sources.push(SelectedSource {
            payload_id:assignment.id.clone(), file:pin, source_state:state.clone(),
        });
        payloads.push(Payload {
            id:assignment.id.clone(), role, relative:file.path.clone(), sha256:file.sha256.clone(),
            byte_count:file.byte_count, destinations:assignment.destinations.clone(), source_state:state,
        });
    }
    let missing = manifest.requested_destinations.iter().filter(|d| {
        !payloads.iter().any(|p| p.destinations.contains(d) && primary(p.role, **d))
    }).copied().collect();
    let metadata = hash(&json!({"work":manifest.metadata, "operator":details.metadata}))?;
    let preview = delivery::Preview {
        schema_version:"flow.studio-readiness-input/v1".into(),
        package_subject_sha256:expected.into(), plan_sha256:plan.clone(), metadata_sha256:metadata,
        requested_destinations:manifest.requested_destinations,
        payloads, selected_sources, reviews:delivery::reviews(&[], expected)?,
        missing_destination_payloads:missing,
        missing_metadata:if details.metadata.creators.is_empty() { vec!["creators".into()] } else { vec![] },
        provider_history:"local_studio_copy_only".into(), publishing_authority:false,
        current_platform_compliance_verified:false,
    };
    delivery::validate_payload_ledger(&preview)?;
    let pin = FilePin::observe(&NativePath::from_path(&root.join("manifest.json")), MAX_DOCUMENT, token)?;
    if pin.sha256 != expected { return Err(changed()); }
    Ok(delivery::ReadinessPackage {
        current_root:NativePath::from_path(root), manifest:pin, preview,
    })
}

/// Read the portable copy and assignments after the readiness owner has
/// verified the package against the same digest.
pub(super) fn copy_fields(root: &Path, expected: &str) -> Result<Value, Error> {
    let raw = command::read_document(&root.join("manifest.json"), MAX_DOCUMENT)?;
    if command::hash(&raw) != expected { return Err(changed()); }
    let manifest: Manifest = command::strict_json::decode(&raw, MAX_DOCUMENT as usize)?;
    if manifest.schema_version != "flow.studio-package/v2" {
        return Err(invalid("studio-report requires a v2 Studio handoff package"));
    }
    let h = manifest.handoff.ok_or_else(changed)?;
    let mut unassigned = vec![];
    for f in &manifest.files {
        if !h.assignments.iter().any(|a| a.stage == f.stage && a.artifact_id == f.artifact_id) {
            unassigned.push(&f.path);
        }
    }
    Ok(json!({
        "catalog_sha256":manifest.catalog_sha256, "metadata":manifest.metadata,
        "operator":h.metadata, "unassigned":unassigned, "file_count":manifest.files.len(),
        "total_bytes":manifest.total_bytes
    }))
}

fn protect(selected: &Selection, preset: &Path, work: &Path, root: &Path) -> Result<(), Error> {
    native::path(&NativePath::from_path(root))?;
    let w = &selected.work;
    let p = &selected.studio;
    let separate = |path: &Path| {
        if overlap(path, root) { Err(invalid("studio package must be separate from inputs and generated state")) }
        else { Ok(()) }
    };
    for path in [preset, work, w.workspace.as_path()] { separate(path)?; }
    for path in w.video.iter().chain(w.audio.iter()).chain(w.manual_srt.iter()) { separate(path)?; }
    if let Some(installation) = &p.installation { separate(&native::path(&installation.root)?)?; }
    for dir in &p.tool_directories { separate(&native::path(dir)?)?; }
    if let Some(audio) = &p.audio { separate(&audio.options)?; }
    if let Some(scan) = &w.inspection { separate(&scan.directory)?; }
    if let Some(art) = w.handoff.as_ref().and_then(|h| h.artwork.as_ref()) {
        separate(&native::path(&art.path)?)?;
    }
    if let Some(Source::Recipe { configuration, preparation }) = &p.source {
        separate(configuration)?;
        if let Some(pin) = preparation { separate(&native::path(&pin.path)?)?; }
    }
    Ok(())
}

pub(crate) fn package(
    preset: &Path, work: &Path, expected: &str, root: &Path, token: &dyn CancellationSignal,
) -> Result<Value, Error> {
    let selected = plan::documents(preset, work)?;
    protect(&selected, preset, work, root)?;
    let started = Instant::now();
    let timeout = Duration::from_millis(selected.studio.limits.timeout_ms);
    let bounded = || token.is_cancelled() || started.elapsed() >= timeout;
    let inventory = catalog::inventory(&selected, &bounded)?;
    let manifest = Manifest::from_catalog(&selected, &inventory, expected)?;
    let members = manifest.membership()?;
    let raw = bytes(&manifest)?;
    if raw.len() > MAX_DOCUMENT as usize { return Err(invalid("studio manifest exceeds size limit")); }
    plan::current(&selected, preset, work)?;
    cancelled(&bounded)?;
    create(root)?;
    let result = (|| -> Result<Value, Error> {
        for folder in members.iter().filter_map(|path| path.strip_suffix('/')) {
            create(&root.join(folder))?;
        }
        for (item, member) in manifest.files.iter().zip(&inventory.members) {
            cancelled(&bounded)?;
            let output = root.join(&item.path);
            let dir = output.parent().ok_or_else(changed)?;
            if dir.canonicalize().ok().as_deref() != Some(dir) { return Err(changed()); }
            let copied = distribution::copy_bounded(
                &member.artifact.file, &output, false, selected.studio.limits.max_output_bytes, &bounded,
            )?;
            if copied.sha256 != item.sha256 || copied.byte_count != item.byte_count { return Err(changed()); }
        }
        // Rebind to current inputs and owner receipts before committing the manifest.
        if catalog::inventory(&selected, &bounded)?.report["catalog_sha256"] != expected {
            return Err(changed());
        }
        plan::current(&selected, preset, work)?;
        cancelled(&bounded)?;
        write(&root.join("manifest.json"), &raw)?;
        verify(root, &command::hash(&raw), &bounded)
    })();
    result.map_err(|mut e| {
        e.recovery_directory = Some(NativePath::from_path(root));
        e
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filenames_are_generated_by_role_and_ordinal() {
        assert_eq!(relative(0,"clean_master","clean_archival_master","MKV").unwrap(), "archive/001-master.mkv");
        assert_eq!(relative(1,"variant:logo","finishing_watermarked","mp4").unwrap(), "candidates/002-watermarked.mp4");
        assert_eq!(relative(2,"lyrics_bundle","domain_publication","VTT").unwrap(), "candidates/003-lyrics.vtt");
        assert_eq!(relative(3,"audio_bundle","domain_publication","../x").unwrap(), "support/004-audio.bin");
        assert!(relative(0,"variant:logo","finishing_../bad","mp4").is_err());
    }

    #[test]
    fn verify_is_portable_and_rejects_changed_members_or_authority() {
        let temp = std::env::temp_dir().canonicalize().unwrap()
            .join(format!("flow-studio-copy-{}", std::process::id()));
        create(&temp).unwrap();
        let original = temp.join("first");
        create(&original).unwrap();
        let pin = "a".repeat(64);
        let data = b"1\n00:00:00,000 --> 00:00:00,500\nTest\n";
        let path = "candidates/001-lyrics.srt";
        let mut manifest = Manifest {
            schema_version:"flow.studio-package/v1".into(), visibility:"private_review_only".into(),
            catalog_sha256:pin.clone(),
            metadata:pilot::Metadata {work_id:"test".into(), title:"Example".into(), language:"en".into()},
            handoff:None, studio_plan_sha256:None, requested_destinations:vec![Destination::Archive],
            files:vec![CopyRecord {
                path:path.into(), stage:"lyrics_bundle".into(), artifact_id:"timed".into(),
                purpose:"domain_publication".into(), plan_sha256:Some(pin.clone()), acceptance_sha256:Some(pin.clone()),
                parent_master_sha256:None, byte_count:data.len() as u64, sha256:command::hash(data),
            }],
            total_bytes:data.len() as u64, current_qc_performed:false, publication_authorized:false, release_qualified:false,
        };
        manifest.handoff = Some(handoff::Details {
            metadata:crate::delivery::OperatorMetadata::default(),
            assignments:vec![handoff::Assignment {
                id:"master".into(), stage:"clean_master".into(), artifact_id:"master".into(),
                destinations:vec![Destination::Tiktok],
            }],
        });
        manifest.schema_version = "flow.studio-package/v2".into();
        manifest.requested_destinations.push(Destination::Tiktok);
        assert!(manifest.membership().is_err());
        let old = manifest.files.pop().unwrap();
        manifest.files.push(CopyRecord {
            path:"archive/001-master.mp4".into(), stage:"clean_master".into(), artifact_id:"master".into(),
            purpose:"clean_archival_master".into(), plan_sha256:Some(pin.clone()), acceptance_sha256:Some(pin.clone()),
            parent_master_sha256:None, byte_count:old.byte_count, sha256:old.sha256.clone(),
        });
        assert!(manifest.membership().is_err());
        manifest.handoff.as_mut().unwrap().assignments[0].destinations = vec![Destination::Archive];
        assert!(manifest.membership().is_ok());
        manifest.files[0] = old;
        manifest.handoff = None;
        manifest.requested_destinations.pop();
        manifest.schema_version = "flow.studio-package/v1".into();
        let raw = bytes(&manifest).unwrap();
        let digest = command::hash(&raw);
        create(&original.join("candidates")).unwrap();
        write(&original.join(path), data).unwrap();
        write(&original.join("manifest.json"), &raw).unwrap();
        let root = temp.join("moved");
        fs::rename(&original, &root).unwrap();
        let check = || verify(&root, &digest, &crate::NeverCancelled);
        assert_eq!(check().unwrap()["file_count"], 1);
        assert!(verify(&root, &pin, &crate::NeverCancelled).is_err());
        assert!(verify(&root, &digest, &|| true).is_err());
        assert!(create(&root).is_err());
        assert!(write(&root.join(path), b"replacement").is_err());
        write(&root.join("unexpected"), b"x").unwrap();
        assert!(check().is_err());
        fs::remove_file(root.join("unexpected")).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join(path), root.join("alias")).unwrap();
            assert!(check().is_err());
            fs::remove_file(root.join("alias")).unwrap();
        }
        assert!(check().is_ok());
        fs::write(root.join(path), vec![b'x'; data.len()]).unwrap();
        assert!(check().is_err());
        fs::remove_file(root.join(path)).unwrap();
        assert!(check().is_err());
        manifest.publication_authorized = true;
        assert!(manifest.membership().is_err());
        manifest.publication_authorized = false;
        manifest.files[0].path = "../escape.srt".into();
        assert!(manifest.membership().is_err());
        fs::remove_dir_all(temp).unwrap();
    }
}

#[cfg(test)]
pub(super) fn archive_fixture(label: &str) -> (PathBuf, FilePin) {
    let temp = std::env::temp_dir().canonicalize().unwrap()
        .join(format!("flow-studio-{label}-{}", std::process::id()));
    create(&temp).unwrap();
    let first = temp.join("original");
    create(&first).unwrap();
    create(&first.join("archive")).unwrap();
    let content = b"synthetic bytes for receipt tests only";
    let pin = "a".repeat(64);
    let path = "archive/001-master.mp4";
    write(&first.join(path), content).unwrap();
    let manifest = Manifest {
        schema_version:"flow.studio-package/v2".into(), visibility:"private_review_only".into(),
        catalog_sha256:pin.clone(), studio_plan_sha256:Some(pin.clone()),
        metadata:pilot::Metadata {work_id:"test".into(), title:"Example".into(), language:"en".into()},
        requested_destinations:vec![Destination::Archive,Destination::Tiktok],
        handoff:Some(handoff::Details {
            metadata:crate::delivery::OperatorMetadata::default(),
            assignments:vec![handoff::Assignment {
                id:"preserve".into(), stage:"clean_master".into(), artifact_id:"clean".into(),
                destinations:vec![Destination::Archive],
            }],
        }),
        files:vec![CopyRecord {
            path:path.into(), stage:"clean_master".into(), artifact_id:"clean".into(),
            purpose:"clean_archival_master".into(), plan_sha256:Some(pin.clone()), acceptance_sha256:Some(pin),
            parent_master_sha256:None, byte_count:content.len() as u64, sha256:command::hash(content),
        }],
        total_bytes:content.len() as u64, current_qc_performed:false, publication_authorized:false, release_qualified:false,
    };
    write(&first.join("manifest.json"), &bytes(&manifest).unwrap()).unwrap();
    let root = temp.join("moved");
    fs::rename(&first, &root).unwrap();
    let pin = FilePin::observe(&NativePath::from_path(&root.join("manifest.json")),
        MAX_DOCUMENT, &crate::NeverCancelled).unwrap();
    (root, pin)
}

#[cfg(test)]
#[test]
fn audio_readiness_requires_every_assigned_copy_and_revalidates_after_move() {
    use crate::delivery::{self, audio_readiness as audio};
    let (root, pin) = archive_fixture("audio");
    let token = &crate::NeverCancelled;
    assert!(delivery::status(&root, &pin.sha256, token).is_err());
    let current = delivery::readiness_package(&root, &pin.sha256, token).unwrap();
    let media = root.join("archive/001-master.mp4");
    assert_eq!(current.preview.selected_sources[0].file.path, NativePath::from_path(&media));
    assert_eq!(current.preview.missing_destination_payloads, vec![Destination::Tiktok]);
    let mut request = audio::Request {
        schema_version:"flow.audio-readiness-request/v1".into(), package_manifest:pin,
        selections:vec![], timeout_ms:30_000,
    };
    assert!(audio::preview(&request, token).is_err());
    request.selections.push(audio::Selection {
        payload_id:"preserve".into(), destination:Destination::Archive,
        choice:audio::Choice::KeepArchiveMaster { reason:"Preserve unchanged original".into() },
    });
    let summary = audio::preview(&request, token).unwrap();
    assert_eq!(summary.rows[0].state, "archive_master_unchanged");
    assert_eq!(summary.owner_checks_performed, 0);
    assert!(!summary.upload_authority);
    request.selections[0].destination = Destination::Tiktok;
    assert!(audio::preview(&request, token).is_err());
    request.selections[0].destination = Destination::Archive;
    fs::write(media, b"altered").unwrap();
    assert!(audio::preview(&request, token).is_err());
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

#[cfg(test)]
#[test]
fn supporting_material_cannot_satisfy_primary_media() {
    use crate::delivery::Role::*;
    for d in [Destination::Archive,Destination::Soundcloud,Destination::Distrokid,Destination::Tiktok] {
        for role in [Artwork,Lyrics,SupportingDocument] { assert!(!primary(role,d)); }
    }
    assert!(primary(CleanMaster,Destination::Archive));
    assert!(!primary(CleanMaster,Destination::Tiktok));
    assert!(primary(VideoDelivery,Destination::Tiktok));
    assert!(!primary(VideoDelivery,Destination::Soundcloud));
    assert!(primary(AudioDerivative,Destination::Soundcloud));
    assert!(primary(AudioDerivative,Destination::Distrokid));
}

#[cfg(test)]
#[test]
fn publishing_readiness_correlates_studio_checks_and_keeps_review_open() {
    use crate::delivery::{audio_readiness as audio, publishing_readiness as publishing};
    use publishing::ActionKind;
    let (root, pin) = archive_fixture("publishing");
    let token = &crate::NeverCancelled;
    let mut request = publishing::Request {
        schema_version:"flow.publishing-readiness-request/v1".into(),
        package_manifest:pin.clone(), audio_summary:None, timeout_ms:30_000,
    };
    let first = publishing::report(&request, token).unwrap();
    assert!(!first.current_owner_checks_performed && !first.upload_authority);
    assert_eq!(first.missing_metadata, vec!["creators"]);
    assert_eq!(first.missing_destination_payloads, vec![Destination::Tiktok]);
    assert!(first.actions.iter().any(|a| matches!(a.kind, ActionKind::SelectAudioPolicy)));
    assert!(first.actions.iter().any(|a| matches!(a.kind, ActionKind::SelectDestinationPayload)
        && a.destination == Some(Destination::Tiktok)));
    assert!(publishing::save(&request, &root.join("extra.json"), token).is_err());
    let mut summary = audio::preview(&audio::Request {
        schema_version:"flow.audio-readiness-request/v1".into(), package_manifest:pin,
        selections:vec![audio::Selection {
            payload_id:"preserve".into(), destination:Destination::Archive,
            choice:audio::Choice::KeepArchiveMaster { reason:"Untouched archive".into() },
        }], timeout_ms:30_000,
    }, token).unwrap();
    let evidence = |name: &str, value: &audio::Summary| {
        let path = root.parent().unwrap().join(name);
        write(&path, &bytes(value).unwrap()).unwrap();
        FilePin::observe(&NativePath::from_path(&path), MAX_DOCUMENT, token).unwrap()
    };
    request.audio_summary = Some(evidence("audio.json", &summary));
    let report = publishing::report(&request, token).unwrap();
    assert_eq!(report.recorded_audio[0].recorded_state, "archive_master_unchanged");
    assert!(!report.actions.iter().any(|a| matches!(a.kind, ActionKind::SelectAudioPolicy)));
    assert!(report.actions.iter().any(|a| matches!(a.kind, ActionKind::Review)));
    summary.rows[0].sha256 = "0".repeat(64);
    request.audio_summary = Some(evidence("wrong.json", &summary));
    assert!(publishing::report(&request, token).is_err());
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}
