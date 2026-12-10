//! Whole-value resource selection over the existing publishing project owner.
use super::*;

/// V2 wraps the unchanged v1 project selection and optionally replaces the
/// complete native limits record. It cannot change installation or authority.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionV2 {
    pub schema_version: String,
    pub selection: Selection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<native::Limits>,
}

impl SelectionV2 {
    pub fn from_json_slice(raw: &[u8]) -> Result<Self, Error> {
        if raw.len() > 131_072 {
            return Err(error(Code::InvalidInput, "publishing selection exceeds128KiB"));
        }
        let wire: serde_json::Value = serde_json::from_slice(raw)
            .map_err(|_| error(Code::InvalidInput, "closed resource selection required"))?;
        if !wire.is_object()
            || !wire.get("selection").is_some_and(serde_json::Value::is_object)
            || wire.get("limits").is_some_and(|value| !value.is_object())
        {
            return Err(error(Code::InvalidInput, "selection and present limits must be objects"));
        }
        // Deserialize the original bytes, retaining Serde's duplicate-field
        // refusal instead of normalizing them through Value.
        let value: Self = serde_json::from_slice(raw)
            .map_err(|_| error(Code::InvalidInput, "closed resource selection required"))?;
        value.validate()?;
        Ok(value)
    }

    fn validate(&self) -> Result<(), Error> {
        if self.schema_version != "flow.publishing-project-selection/v2"
            || self.selection.schema_version != "flow.publishing-project-selection/v1"
        {
            return Err(error(Code::InvalidInput, "unknown resource selection version"));
        }
        if let Some(limits) = &self.limits {
            limits.validate()?;
        }
        Ok(())
    }
}

/// Resolve only semantic settings. Existing project preparation, source
/// observation, approvals and native execution continue to own all effects.
pub fn resolve_v2(preset: &Preset, selection: &SelectionV2) -> Result<Resolved, Error> {
    selection.validate()?;
    let mut resolved = resolve(preset, &selection.selection)?;
    if let Some(limits) = &selection.limits {
        resolved.project.limits = limits.clone();
        resolved.project.validate()?;
        resolved.inherited.retain(|field| *field != "limits");
        resolved.overridden.push("limits");
    }
    if bytes(&resolved.project)?.len() > 131_072 {
        return Err(error(Code::InvalidInput, "resolved project exceeds128KiB"));
    }
    resolved.schema_version = "flow.resolved-publishing-project/v2".into();
    resolved.selection_sha256 = hash(selection)?;
    resolved.project_sha256 = hash(&resolved.project)?;
    Ok(resolved)
}

/// The CLI and embedding callers share the same version dispatch. V1 takes
/// the original parser/resolver and retains its original serialized result.
pub fn resolve_selection(preset: &Preset, raw: &[u8]) -> Result<Resolved, Error> {
    if raw.len() > 131_072 {
        return Err(error(Code::InvalidInput, "publishing selection exceeds128KiB"));
    }
    let wire: serde_json::Value = serde_json::from_slice(raw)
        .map_err(|_| error(Code::InvalidInput, "closed publishing selection required"))?;
    if !wire.is_object() {
        return Err(error(Code::InvalidInput, "publishing selection object required"));
    }
    match wire.get("schema_version").and_then(serde_json::Value::as_str) {
        Some("flow.publishing-project-selection/v1") => {
            resolve(preset, &Selection::from_json_slice(raw)?)
        }
        Some("flow.publishing-project-selection/v2") => {
            resolve_v2(preset, &SelectionV2::from_json_slice(raw)?)
        }
        _ => Err(error(Code::InvalidInput, "unknown publishing selection")),
    }
}
