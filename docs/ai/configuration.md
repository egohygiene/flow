# Nonsecret AI profile configuration

Relates to #80. The source SDK `ai_preparation::configuration` resolves one
complete existing `Profile` through this precedence:

1. Explicitly supplied complete base (the defaults).
2. Optional selected user patch.
3. Optional selected project patch.
4. Recognized environment patch.
5. Explicit invocation patch.

Each patch is closed `flow.ai-profile-patch/v1`. Omitted leaves inherit;
present nulls, arrays, unknown fields and malformed identities/pins/bounds
refuse. Budget leaves merge individually. Final complete-profile validation
also enforces output/context relationships. Attempts, concurrency and hard-cost
selection remain in the base; the patch cannot change their policy.

```json
{
  "schema_version": "flow.ai-profile-patch/v1",
  "model_id": "operator-selected-model",
  "budgets": {"context_tokens": 8192, "output_tokens": 1024}
}
```

The existing command delivery adds:

```bash
flow ai-profile-resolve --profile /private/base-profile.json --user-config /private/user.json --project-config /private/project.json --explicit-config /private/invocation.json --format json
```

Only `--profile` is required. Locations are explicit; there is no automatic
HOME/XDG search or general configuration-file discovery. Callers can choose
their existing XDG locations. No process environment is read by the SDK.
This new CLI command reads only the seventeen allowlisted `FLOW_AI_*` values,
never enumerating or forwarding the process environment. Other commands keep
their previous behavior. A selected environment value is bounded UTF-8;
unknown supplied SDK keys, duplicates and malformed enum/bool/decimal numbers
refuse with fixed diagnostics that do not echo values.

Allowed environment keys are:
- `FLOW_AI_PROFILE_ID`
- `FLOW_AI_MODE`
- `FLOW_AI_PROVIDER_ID`
- `FLOW_AI_MODEL_ID`
- `FLOW_AI_RUNTIME_REVISION`
- `FLOW_AI_MODEL_REVISION`
- `FLOW_AI_TEMPLATE_SHA256`
- `FLOW_AI_OUTPUT_SCHEMA_SHA256`
- `FLOW_AI_MODALITY`
- `FLOW_AI_STRUCTURED_OUTPUT`
- `FLOW_AI_INPUT_BYTES`
- `FLOW_AI_OUTPUT_BYTES`
- `FLOW_AI_CONTEXT_TOKENS`
- `FLOW_AI_OUTPUT_TOKENS`
- `FLOW_AI_DEADLINE_MS`
- `FLOW_AI_MEMORY_MIB`
- `FLOW_AI_WORKING_BYTES`

The resolution returns the existing complete portable profile, its semantic
SHA-256, ordered layer hashes and a last-writer origin per field. It records
no file paths, endpoint, credentials, raw environment, prompt or media. An
empty environment patch may be recorded by CLI delivery. The resolution hash
uses existing canonical JSON-value/SHA-256 with its own hash field empty.
Shadowed settings can change provenance without changing effective profile
identity. Formatting does not change either semantic input identity.

Embedding callers pass `Resolved.profile` to existing setup/doctor APIs.
For CLI use, retain the resolution and extract `.result.profile` from its normal
command envelope into a fresh private profile file before existing `ai-doctor`
or explicitly selected `ai-prepare` usage. Existing preparation pin checks
refuse a changed profile; no live invocation lock is rewritten.

Mode selection itself neither executes a runtime nor grants authority. Local
inspection continues to refuse remote execution, and disabled operation stays
inert. No installer, download, service contact, paid fallback, secret handling,
provider adapter or shared runtime package is added. Eight pure configuration
controls and one CLI parser control are authored. Compiler/tests/format/lint,
official schema engines and actual runtime/host checks remain **NOT RUN**.
Broader #80 interoperability/model qualification and final #88 remain open.
