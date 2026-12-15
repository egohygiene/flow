# Deliberately pause between pilot providers

This is an **authored, unrun** source procedure for Flow3. It uses the existing
[manual-SRT pilot](manual-srt-pilot.md) and separate
[released authority](released-pilot.md). Prepare actual source/configuration,
exact provider pins and the appropriate approval first. The pause feature
does not install tools, acquire models, supply approval or qualify a release.

## Candidate source workflow

With a selected reviewed built Flow binary and original pilot plan/approval:

```text
flow pilot-run --plan /absolute/private/pilot-plan.json --approval /absolute/private/pilot-approval.json --pause-after-role video --format json
flow pilot-inspect --plan /absolute/private/pilot-plan.json --run-directory /absolute/private/pilot --format json
flow pilot-pause-status --plan /absolute/private/pilot-plan.json --run-directory /absolute/private/pilot --format json
flow pilot-continue --plan /absolute/private/pilot-plan.json --approval /absolute/private/pilot-approval.json --format json
```

The first command returns **partial / exit9**, not a completed pilot. It saves
`pause-after-00.json` after the video stage is accepted and before timed-text
native state or its start marker exists. Do not connect these commands with
shell `&&` and expect continuation after exit9. The original native run,
stdout/stderr/exit records, accepted payloads and marker stay intact.

The three Task wrappers are:

```text
task pilot:pause FLOW_BIN=/absolute/bin/flow PLAN=/absolute/private/pilot-plan.json APPROVAL=/absolute/private/pilot-approval.json ROLE=video
task pilot:pause:status FLOW_BIN=/absolute/bin/flow PLAN=/absolute/private/pilot-plan.json RUN_DIRECTORY=/absolute/private/pilot
task pilot:continue FLOW_BIN=/absolute/bin/flow PLAN=/absolute/private/pilot-plan.json APPROVAL=/absolute/private/pilot-approval.json
```

The pause Task also returns exit9. A local Task runner may report that nonzero
exit while the JSON result correctly records the deliberate partial boundary.
Real refusal/cancellation errors keep their existing distinct codes.

Available roles come from the exact plan: `video`, `timed_text`, then optional
`audio`. A pause may follow only a uniquely selected **nonfinal** role.
Unknown/final roles refuse before run workspace creation. If a later stage,
later start marker or final handoff already exists, the requested boundary has
been crossed and refuses. It never deletes later work or invents a past stop.
A repeat `pilot-continue --pause-after-role video` may return the same current
saved boundary when later work has still not started. Remove the pause option
to continue normally.

## Released authority remains separately verified

`pilot-run-released` and `pilot-continue-released` accept the same optional
`--pause-after-role video` selection **in addition to all their existing**
evidence-request, root trust policy/verifier, verification-directory and genuine
approval requirements. The original opaque current release evidence is required
for the accepted prefix. A serialized admission or a saved pause is insufficient.
Invalid boundary selection is checked before selected verification effects.

`pilot-pause-status` is a read-only projection for either declared mode. It
checks retained plan/authority declaration, accepted native receipts/current
payload relationships and start markers. It does not invoke a provider/verifier,
authenticate a release declaration or authorize continuation.
Its ordinary success means inspection completed, not the pilot completed.

## Retained record and continuation

The closed [pause](../schemas/pilot-pause-v1.schema.json) and
[inspection](../schemas/pilot-pause-inspection-v1.schema.json) contracts bind
the exact pilot plan, original authority digest, ordered accepted native receipt
digests and durable start-marker pins. No final aggregate handoff is committed
at the boundary. These private records contain local paths and operator/source
relationships and should stay with the private run.

`next_stage_unstarted_when_recorded` describes the boundary when written.
Later continuation may legitimately create the next stage. It is not a claim
that the stage is absent now; use `pilot-inspect` for current per-stage state.
Existing pause records are revalidated before continuation, status and final
handoff. Missing/changed/foreign markers or accepted receipt/payload changes
refuse. An uncertain partial native run still needs its explicit native resume;
accepted completed stages use the existing readback path without rerunning work.

Existing SDK `pilot::run` and `pilot::released::run` keep their complete-handoff
signatures and wire results. Additive `run_controlled`, `RunControl` and
`Progress::Paused|Complete` expose the boundary. There is no new runner,
specialized media code, sibling dependency, forced replay or approval mechanism.

## The later proof session

Retain the before-continuation pause JSON and real provider invocation captures.
After ordinary explicit continuation, re-inspect that same pause and compare
the earlier native receipt/output/start-marker pins and invocation records.
Demonstrate that no new attempt of the accepted expensive stage occurred.
Also run each participating provider independently on a fresh safe fixture;
the composed pilot alone does not prove standalone usability.

This is a deliberate **between-stage** stop. Actual abrupt in-flight process
cancellation, storage failures, stale/tamper cases, native recovery, intended
host installation, real immutable compatible provider rows and independent
final review remain required. A pause record is local retained evidence,
not an external attestation of execution order or proof of successful resume.
Its standalone/resume/release/publication authority flags remain false.

Four meaningful boundary/special-file/forged-authority/CLI controls are authored
**NOT RUN**. Compiler/build/tests/fmt/lint/schema/native/model/media/host/CI/
install/release execution remains deferred. Flow3, the inherited Flow51/52/53
criteria and final Flow88 remain open until their actual evidence is complete.
