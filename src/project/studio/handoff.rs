//! Private operator-supplied metadata and explicit artifact assignments.
use super::*;
use crate::delivery::{self, OperatorMetadata};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assignment {
    pub(super) id: String,
    pub(super) stage: String,
    pub(super) artifact_id: String,
    pub(super) destinations: Vec<Destination>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SelectionFields {
    pub(super) metadata: OperatorMetadata,
    pub(super) assignments: Vec<Assignment>,
    pub(super) artwork: Option<FilePin>,
}

/// Portable fields omit all source locators. Artwork is a separate copied file.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Details {
    pub(super) metadata: OperatorMetadata,
    pub(super) assignments: Vec<Assignment>,
}

impl Details {
    pub(super) fn validate(&self, destinations: &[Destination]) -> Result<(), Error> {
        self.metadata.validate()?;
        if self.assignments.len() > 128 || self.metadata.destination_fields.iter()
            .any(|row| !destinations.contains(&row.destination)) {
            return Err(invalid("bounded handoff with selected destinations required"));
        }
        let mut ids = BTreeSet::new();
        let mut members = BTreeSet::new();
        for item in &self.assignments {
            if !delivery::token(&item.id) || !ids.insert(&item.id)
                || !members.insert((&item.stage, &item.artifact_id))
                || item.artifact_id.trim().is_empty() || item.artifact_id.len() > 256
                || item.artifact_id.chars().any(char::is_control)
                || item.destinations.is_empty() || item.destinations.len() > 4
                || item.destinations.iter().enumerate().any(|(i,d)|
                    !destinations.contains(d) || item.destinations[..i].contains(d)) {
                return Err(invalid("unique handoff IDs, exact members and selected destinations required"));
            }
        }
        Ok(())
    }
}

pub(super) fn details(selected: &Selection) -> Option<Details> {
    selected.work.handoff.as_ref().map(|h| Details {
        metadata:h.metadata.clone(), assignments:h.assignments.clone(),
    })
}

pub(super) fn validate(selected: &Selection) -> Result<(), Error> {
    let w = &selected.work;
    let Some(h) = &w.handoff else { return Ok(()); };
    let details = details(selected).ok_or_else(|| invalid("missing handoff"))?;
    details.validate(selected.destinations())?;
    if let Some(pin) = &h.artwork {
        let path = native::path(&pin.path)?;
        let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "png"|"jpg"|"jpeg"|"webp")
            || overlap(&path, &w.workspace) || !release_cohort::is_digest(&pin.sha256)
            || !(1..=selected.studio.limits.max_input_bytes.min(67_108_864)).contains(&pin.byte_count) {
            return Err(invalid("pin a separate PNG, JPEG or WebP cover of at most 64 MiB"));
        }
    }
    for a in &details.assignments {
        let available = match a.stage.as_str() {
            "clean_master" => w.video.is_some(),
            "lyrics_bundle" => w.manual_srt.is_some(),
            "audio_bundle" => w.audio.is_some(),
            "artwork" => h.artwork.is_some() && a.artifact_id == "cover",
            s => (s == format!("variant:{}", a.artifact_id) && w.variants.contains(&a.artifact_id))
                || (s == format!("hevc:{}", a.artifact_id) && w.hevc.contains(&a.artifact_id)),
        };
        if !available { return Err(invalid("handoff assignment refers to an unselected branch")); }
    }
    Ok(())
}

pub(super) fn artwork(selected: &Selection, token: &dyn CancellationSignal)
    -> Result<Option<catalog::Member>, Error>
{
    let Some(file) = selected.work.handoff.as_ref().and_then(|h| h.artwork.as_ref()) else {
        return Ok(None);
    };
    file.current(67_108_864, token)?;
    Ok(Some(catalog::Member {
        stage:"artwork".into(), plan_sha256:None, acceptance_sha256:None,
        artifact:native::ArtifactDescription {
            artifact_id:"cover".into(), purpose:"operator_artwork".into(), file:file.clone(),
        },
    }))
}
