//! Explicit nonsecret configuration precedence for preparation profiles.
//! This module performs no environment/file/service observation or invocation.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BudgetPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_mib: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_bytes: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub schema_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<Mode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_schema_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modality: Option<Modality>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structured_output: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budgets: Option<BudgetPatch>,
}
impl Patch {
    pub fn empty() -> Self {
        Self {
            schema_version: "flow.ai-profile-patch/v1".into(),
            profile_id: None,
            mode: None,
            provider_id: None,
            model_id: None,
            runtime_revision: None,
            model_revision: None,
            template_sha256: None,
            output_schema_sha256: None,
            modality: None,
            structured_output: None,
            budgets: None,
        }
    }
    pub fn from_json_slice(raw: &[u8]) -> Result<Self, ValidationError> {
        if raw.len() > 16_384 {
            return Err(error("AI profile patch exceeds16KiB"));
        }
        let wire: serde_json::Value = serde_json::from_slice(raw)
            .map_err(|_| error("closed nonsecret AI profile patch required"))?;
        let Some(object) = wire.as_object() else {
            return Err(error("AI profile patch must be an object"));
        };
        if object.values().any(serde_json::Value::is_null)
            || object.get("budgets").is_some_and(|v|
                !v.is_object() || v.as_object().is_some_and(|b|
                    b.values().any(serde_json::Value::is_null)))
        {
            return Err(error("present patch values must be non-null typed fields"));
        }
        let patch: Self = serde_json::from_slice(raw)
            .map_err(|_| error("closed nonsecret AI profile patch required"))?;
        patch.validate()?;
        Ok(patch)
    }
    fn validate(&self) -> Result<(), ValidationError> {
        if self.schema_version != "flow.ai-profile-patch/v1"
            || serde_json::to_vec(self).map_err(|_| error("AI patch encoding"))?.len() > 16_384
        {
            return Err(error("unknown or oversized AI profile patch"));
        }
        if self.profile_id.as_ref().is_some_and(|v| !id(v))
            || [&self.provider_id, &self.model_id, &self.runtime_revision, &self.model_revision]
                .into_iter().any(|v| v.as_ref().is_some_and(|s| !name(s)))
            || [&self.template_sha256, &self.output_schema_sha256]
                .into_iter().any(|v| v.as_ref().is_some_and(|s| !pin(s)))
        {
            return Err(error("AI patch needs bounded portable identities and exact pins"));
        }
        if let Some(b) = &self.budgets {
            for (value, maximum) in [
                (b.input_bytes, 1_048_576),
                (b.output_bytes, 1_048_576),
                (b.context_tokens, 131_072),
                (b.output_tokens, 131_072),
                (b.deadline_ms, 300_000),
                (b.memory_mib, 1_048_576),
                (b.working_bytes, 137_438_953_472),
            ] {
                if value.is_some_and(|n| n == 0 || n > maximum) {
                    return Err(error("AI patch budget exceeds supported field bounds"));
                }
            }
        }
        Ok(())
    }

    /// Only the explicitly supplied allowlisted nonsecret key/value pairs are
    /// examined. Unknown and duplicate keys refuse; no global environment read.
    pub fn from_environment(values: &[(String, String)]) -> Result<Self, ValidationError> {
        if values.len() > ENVIRONMENT_KEYS.len() {
            return Err(error("bounded recognized AI environment required"));
        }
        let mut patch = Self::empty();
        let mut seen = BTreeSet::new();
        for (key, value) in values {
            if !seen.insert(key) || value.len() > 256 {
                return Err(error("unique bounded AI environment values required"));
            }
            match key.as_str() {
                "FLOW_AI_PROFILE_ID" => patch.profile_id = Some(value.clone()),
                "FLOW_AI_MODE" => patch.mode = Some(serde_json::from_value(serde_json::Value::String(value.clone())).map_err(|_| error("recognized AI environment enum required"))?),
                "FLOW_AI_PROVIDER_ID" => patch.provider_id = Some(value.clone()),
                "FLOW_AI_MODEL_ID" => patch.model_id = Some(value.clone()),
                "FLOW_AI_RUNTIME_REVISION" => patch.runtime_revision = Some(value.clone()),
                "FLOW_AI_MODEL_REVISION" => patch.model_revision = Some(value.clone()),
                "FLOW_AI_TEMPLATE_SHA256" => patch.template_sha256 = Some(value.clone()),
                "FLOW_AI_OUTPUT_SCHEMA_SHA256" => patch.output_schema_sha256 = Some(value.clone()),
                "FLOW_AI_MODALITY" => patch.modality = Some(serde_json::from_value(serde_json::Value::String(value.clone())).map_err(|_| error("recognized AI environment enum required"))?),
                "FLOW_AI_STRUCTURED_OUTPUT" => patch.structured_output = Some(match value.as_str() { "true" => true, "false" => false, _ => return Err(error("AI environment boolean must be true or false")) }),
                "FLOW_AI_INPUT_BYTES" => patch.budgets.get_or_insert_with(BudgetPatch::default).input_bytes = Some(number(value)?),
                "FLOW_AI_OUTPUT_BYTES" => patch.budgets.get_or_insert_with(BudgetPatch::default).output_bytes = Some(number(value)?),
                "FLOW_AI_CONTEXT_TOKENS" => patch.budgets.get_or_insert_with(BudgetPatch::default).context_tokens = Some(number(value)?),
                "FLOW_AI_OUTPUT_TOKENS" => patch.budgets.get_or_insert_with(BudgetPatch::default).output_tokens = Some(number(value)?),
                "FLOW_AI_DEADLINE_MS" => patch.budgets.get_or_insert_with(BudgetPatch::default).deadline_ms = Some(number(value)?),
                "FLOW_AI_MEMORY_MIB" => patch.budgets.get_or_insert_with(BudgetPatch::default).memory_mib = Some(number(value)?),
                "FLOW_AI_WORKING_BYTES" => patch.budgets.get_or_insert_with(BudgetPatch::default).working_bytes = Some(number(value)?),
                _ => return Err(error("unrecognized nonsecret AI environment key")),
            }
        }
        patch.validate()?;
        Ok(patch)
    }
}
fn number(value: &str) -> Result<u64, ValidationError> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error("AI environment budget must be unsigned decimal digits"));
    }
    value.parse().map_err(|_| error("AI environment budget exceeds integer domain"))
}
pub const ENVIRONMENT_KEYS: &[&str] = &[
    "FLOW_AI_PROFILE_ID",
    "FLOW_AI_MODE",
    "FLOW_AI_PROVIDER_ID",
    "FLOW_AI_MODEL_ID",
    "FLOW_AI_RUNTIME_REVISION",
    "FLOW_AI_MODEL_REVISION",
    "FLOW_AI_TEMPLATE_SHA256",
    "FLOW_AI_OUTPUT_SCHEMA_SHA256",
    "FLOW_AI_MODALITY",
    "FLOW_AI_STRUCTURED_OUTPUT",
    "FLOW_AI_INPUT_BYTES",
    "FLOW_AI_OUTPUT_BYTES",
    "FLOW_AI_CONTEXT_TOKENS",
    "FLOW_AI_OUTPUT_TOKENS",
    "FLOW_AI_DEADLINE_MS",
    "FLOW_AI_MEMORY_MIB",
    "FLOW_AI_WORKING_BYTES",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin { Base, User, Project, Environment, Explicit }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerPin {
    pub origin: Origin,
    pub sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldSource {
    pub field: String,
    pub origin: Origin,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resolved {
    pub schema_version: String,
    pub profile: Profile,
    pub profile_sha256: String,
    pub resolution_sha256: String,
    pub layers: Vec<LayerPin>,
    pub field_sources: Vec<FieldSource>,
    pub runtime_or_service_contacted: bool,
    pub invocation_authority: bool,
}
fn apply(
    profile: &mut Profile,
    patch: &Patch,
    origin: Origin,
    fields: &mut BTreeMap<String, Origin>,
) -> Result<(), ValidationError> {
    patch.validate()?;
    if let Some(value) = &patch.profile_id {
        profile.profile_id = value.clone();
        fields.insert("profile_id".into(), origin);
    }
    if let Some(value) = &patch.mode {
        profile.mode = *value;
        fields.insert("mode".into(), origin);
    }
    if let Some(value) = &patch.provider_id {
        profile.provider_id = value.clone();
        fields.insert("provider_id".into(), origin);
    }
    if let Some(value) = &patch.model_id {
        profile.model_id = value.clone();
        fields.insert("model_id".into(), origin);
    }
    if let Some(value) = &patch.runtime_revision {
        profile.runtime_revision = value.clone();
        fields.insert("runtime_revision".into(), origin);
    }
    if let Some(value) = &patch.model_revision {
        profile.model_revision = value.clone();
        fields.insert("model_revision".into(), origin);
    }
    if let Some(value) = &patch.template_sha256 {
        profile.template_sha256 = value.clone();
        fields.insert("template_sha256".into(), origin);
    }
    if let Some(value) = &patch.output_schema_sha256 {
        profile.output_schema_sha256 = value.clone();
        fields.insert("output_schema_sha256".into(), origin);
    }
    if let Some(value) = &patch.modality {
        profile.modality = *value;
        fields.insert("modality".into(), origin);
    }
    if let Some(value) = &patch.structured_output {
        profile.structured_output = *value;
        fields.insert("structured_output".into(), origin);
    }
    if let Some(budgets) = &patch.budgets {
        if let Some(value) = budgets.input_bytes {
            profile.budgets.input_bytes = value;
            fields.insert("budgets.input_bytes".into(), origin);
        }
        if let Some(value) = budgets.output_bytes {
            profile.budgets.output_bytes = value;
            fields.insert("budgets.output_bytes".into(), origin);
        }
        if let Some(value) = budgets.context_tokens {
            profile.budgets.context_tokens = value;
            fields.insert("budgets.context_tokens".into(), origin);
        }
        if let Some(value) = budgets.output_tokens {
            profile.budgets.output_tokens = value;
            fields.insert("budgets.output_tokens".into(), origin);
        }
        if let Some(value) = budgets.deadline_ms {
            profile.budgets.deadline_ms = value;
            fields.insert("budgets.deadline_ms".into(), origin);
        }
        if let Some(value) = budgets.memory_mib {
            profile.budgets.memory_mib = value;
            fields.insert("budgets.memory_mib".into(), origin);
        }
        if let Some(value) = budgets.working_bytes {
            profile.budgets.working_bytes = value;
            fields.insert("budgets.working_bytes".into(), origin);
        }
    }
    Ok(())
}

/// Complete base < user < project < recognized environment < explicit.
/// Base values supply no authority; all effective fields go through the existing
/// complete profile validator. Deployment endpoints/paths/secrets stay separate.
pub fn resolve(
    base: &Profile,
    user: Option<&Patch>,
    project: Option<&Patch>,
    environment: Option<&Patch>,
    explicit: Option<&Patch>,
) -> Result<Resolved, ValidationError> {
    base.validate()?;
    let mut profile = base.clone();
    let mut fields: BTreeMap<String, Origin> = [
        "profile_id",
        "mode",
        "provider_id",
        "model_id",
        "runtime_revision",
        "model_revision",
        "template_sha256",
        "output_schema_sha256",
        "modality",
        "structured_output",
        "budgets.input_bytes",
        "budgets.output_bytes",
        "budgets.context_tokens",
        "budgets.output_tokens",
        "budgets.deadline_ms",
        "budgets.memory_mib",
        "budgets.working_bytes",
        "budgets.attempts",
        "budgets.concurrency",
        "budgets.hard_cost_microunits",
    ].into_iter().map(|name| (name.to_owned(), Origin::Base)).collect();
    let mut layers = vec![LayerPin { origin: Origin::Base, sha256: base.sha256()? }];
    for (origin, selected) in [
        (Origin::User, user),
        (Origin::Project, project),
        (Origin::Environment, environment),
        (Origin::Explicit, explicit),
    ] {
        if let Some(patch) = selected {
            apply(&mut profile, patch, origin, &mut fields)?;
            layers.push(LayerPin { origin, sha256: hash(patch)? });
        }
    }
    profile.validate()?;
    let mut resolved = Resolved {
        schema_version: "flow.ai-profile-resolution/v1".into(),
        profile_sha256: profile.sha256()?,
        profile,
        resolution_sha256: String::new(),
        layers,
        field_sources: fields.into_iter().map(|(field, origin)| FieldSource {field, origin}).collect(),
        runtime_or_service_contacted: false,
        invocation_authority: false,
    };
    resolved.resolution_sha256 = hash(&resolved)?;
    Ok(resolved)
}

#[cfg(test)]
mod tests;
