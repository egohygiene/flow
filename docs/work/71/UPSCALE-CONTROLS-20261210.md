# Checkpoint 10: source controls and Mac operator handoff

Related owners: Flow #71/#75/#78/#88 and Aniflow #299/#302.
Requires the ordered source stacks documented in the sibling sprint ledger.

Source changes add a bounded duplicate-key reader before new configuration/
Value normalization, seven current-file/effect controls, two JSON controls,
a nineteen-step synthetic CLI/fault harness, task wrappers and private workspace
ignore rules. Existing provider/managed/media/native/install/release owners
remain in charge. No extra runner, background automation or subagent is added.

The harness accepts already-built exact binaries and operator-declared source
revisions, creates a fresh private owned fixture root and uses nonmedia source
and fake tool/model bytes with offline/no-download explicit manual roles.
It captures direct argv with deadlines and finite stdout/stderr limits, retains
diagnostics on failure and writes its final report only after actual success.
It never probes FFmpeg, infers images, decodes video, downloads a model, invokes
Homebrew or publishes. It does not replace real native/publisher qualification.

All compiler, formatting, lint, Rust/Python/Ruby/schema/unit/integration/native/
Mac/GPU/codec/model/media/storage/release/signature/Homebrew/install/CI execution
is **NOT RUN**, explicitly deferred. Only source/JSON syntax/literal-reference
and exact Git storage/tree/mode inspections were performed. There is no actual
controls.json or passing check result from this sprint.

Offline authoring retains the exact Aniflow managed-settings/temporal-selection
schema resources with source/Git blob provenance and compiled descriptor pins.
Register local resources by their original $id; no remote policy fetch or
schema-engine result is implied.
