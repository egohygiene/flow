# Per-project limits source checkpoint

Source base: `b118a6961b0d3155b868c857fc3d463389fbd103`.
Issue: https://github.com/egohygiene/flow/issues/78.

Selection v2 wraps unchanged v1 project selection and optionally replaces one
complete validated native limits value. Library and existing CLI share version
dispatch; effective projects remain ordinary v1. V1 dispatch is byte-preserving,
and explicit resource changes enter existing project identity/preparation.

Six additional controls are authored for identity/provenance/inheritance,
v1 compatibility, manual-SRT requirements and malformed/invalid bounds.
Static source/schema/reference/tree readback is limited evidence.
Compiler, tests, formatting/Clippy, official schema engines, CLI/native/media,
resource enforcement and host/release checks are **NOT RUN**.

No provider/media/approval/upload or release is created. #78's broader
orchestration/recovery/review and final #88 criteria remain open. Proposed
ADR-0019 is extended without ratification.

## Draft handoff — 2026-12-09

Draft: https://github.com/egohygiene/flow/pull/162. Review this checkpoint before
stacked https://github.com/egohygiene/flow/pull/163. Both remain unmerged;
implementation, authored controls and broader issue acceptance remain separate.
