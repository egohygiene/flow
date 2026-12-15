# Later Mac source review and test commands

## Additional source checkpoints awaiting review

Aniflow361→362 adds cut-aware temporal/SDR16 finishing and the separate
[private short-clip lab](https://github.com/egohygiene/aniflow/blob/62647aa1849c18abdedded2b57665ee67ccbd730/docs/invisible-watermark-clip-lab.md).
Exact clip source is62647aa1849c18abdedded2b57665ee67ccbd730, stacked on
temporal source42a6fe1398629b07802ab388bd34e985a3365f11.
Neither is a built/qualified provider artifact.

The Flow `codex/3-deliberate-pilot-pause-20261214` checkpoint adds an authored
[pause/continue procedure](../../pilot-pause-and-continue.md) for the later
two-provider session. Its own exact source head comes from its live draft PR.
Keep older pinned source snapshots below as history; deliberately select the
reviewed new source/binary/descriptor/cohort identities before any actual run.
Do not silently replace an immutable provider row or label a source draft released.


This procedure is **authored, not executed**. It is for the separately selected
operator/testing session, after the reviewed draft stacks are integrated or
deliberately selected as source candidates. It does not finish Flow171/Flow3,
qualify a provider, publish a release or provide a working Homebrew tap.

Use a fresh clone and disposable outputs before the intended full video. Keep
the original Passionate video and any private credentials outside the test
outputs. No credentials, real node, model/service start or media work is needed
for the focused source controls below.

## Source choices and repository-local work

The [current ledger](SOURCE-PROGRESS-20261214.md) records exact native source
heads, integration order and the preceding fifteen verified merge commits.
The final Flow183 handoff contains this guide. Its current GitHub PR state
records whether that last source integration is complete. Re-query the reviewed PR heads before the later session.
Do not use old installed binaries with new documentation.

From an existing Flow checkout, these later commands create a private review
tree inside that repository rather than cluttering the home directory:

```sh
FLOW_REVIEW_ROOT="$PWD/.cache/flow-review-20261214"
mkdir -m 700 -p "$FLOW_REVIEW_ROOT"
git clone --single-branch --branch codex/171-retained-private-packet-handoff-20261214 https://github.com/egohygiene/aniflow.git "$FLOW_REVIEW_ROOT/aniflow"
git clone --single-branch --branch codex/171-docling-review-packet-20261214 https://github.com/egohygiene/renderflow.git "$FLOW_REVIEW_ROOT/renderflow"
git clone --single-branch --branch codex/171-candidate-facts-handoff-20261214 https://github.com/egohygiene/flow.git "$FLOW_REVIEW_ROOT/flow"
git -C "$FLOW_REVIEW_ROOT/aniflow" rev-parse HEAD
git -C "$FLOW_REVIEW_ROOT/renderflow" rev-parse HEAD
git -C "$FLOW_REVIEW_ROOT/flow" rev-parse HEAD
```

Cloning intentionally uses network and writes only the new selected checkout
trees. An existing destination refuses; do not delete a retained test directory
to force reuse. If branches were removed after merge, select the reviewed exact
commit from the ledger/PR through a normal fresh checkout instead.

Expected Aniflow tip is
`760499ef4350cc9dc2be3016693565933038c482`; Renderflow tip is
`81f1ca25d53a7e9f3aad907af80e09d81ae8b386`.
For Flow, compare with the exact reviewed head of the PR containing this guide.
Stop on a mismatch and deliberately review the new source; no automatic adoption
of a moved branch is intended. Retain actual source identities with results.

Check that this .cache location is ignored before placing private outputs in it.
The source defaults/recognized configuration support repository-local/XDG paths;
see [the upscale project guide](../../integrations/upscale-projects.md).
The shell variable here only chooses a local review tree. It does not change
HOME, global defaults or overwrite an application's XDG settings.

## Local source installation without global binary changes

Already installed Rust toolchains and cached Cargo dependencies are prerequisites
for these offline Cargo commands. First inspect the installed toolchain list:

```sh
rustup toolchain list
```

Flow/Aniflow declare Rust1.85; Renderflow declares Rust1.94.
Do not invoke an absent toolchain expecting offline installation. Deliberately
install missing toolchains/dependencies in a separately selected online setup
session first. Cargo's offline option does not itself prevent Rustup from trying
to acquire an absent toolchain.

These commands compile the selected source and install only into the new
repository-local root; they are not immutable release installations:

```sh
cargo +1.85.0 install --locked --offline --path "$FLOW_REVIEW_ROOT/aniflow" --root "$FLOW_REVIEW_ROOT/install" --bin aniflow
cargo +1.94.0 install --locked --offline --path "$FLOW_REVIEW_ROOT/renderflow/crates/renderflow-cli" --root "$FLOW_REVIEW_ROOT/install" --bin renderflow
cargo +1.85.0 install --locked --offline --path "$FLOW_REVIEW_ROOT/flow" --root "$FLOW_REVIEW_ROOT/install" --bin flow
```

Do not add --force to replace a retained installation. Use the exact absolute
binaries under this install/bin for the chosen session. Compiler/dependency/
lockfile failures are observations to repair, not grounds to remove --locked,
change toolchains silently or claim installation succeeded.

Optional standalone Optiflow uses its own reviewed checkout and declared
Rust1.89. To review the independent candidate-fact draft264 in the same local
root, the later commands are:

```sh
git clone --single-branch --branch codex/171-pinned-candidate-explanations-20261214 https://github.com/egohygiene/optiflow.git "$FLOW_REVIEW_ROOT/optiflow"
git -C "$FLOW_REVIEW_ROOT/optiflow" rev-parse HEAD
cargo +1.89.0 install --locked --offline --path "$FLOW_REVIEW_ROOT/optiflow" --root "$FLOW_REVIEW_ROOT/install" --bin optiflow
cargo +1.89.0 test --manifest-path "$FLOW_REVIEW_ROOT/optiflow/Cargo.toml" --locked --offline --lib explanation::artifact::tests
cargo +1.89.0 test --manifest-path "$FLOW_REVIEW_ROOT/optiflow/Cargo.toml" --locked --offline --lib artifact_setup_binds_fresh_v3
```

Compare the actual Optiflow head with
`8b3af1f3915cc501a849b446921429ede5e67b95` before compilation/install/testing.
This is the resolved branch head preserving both Optiflow263 and264; original
explanation head aa366fc702e351bb5cc6a4def825a727ba359c71 remains its parent.
The same offline-toolchain and source-selection prerequisites apply.
Unrelated draft263 is not a required input or base; choose/review its comparison
features separately. No mutable sibling source dependency is introduced.

There is no new qualified Homebrew release/tap from this sprint. The future
[Homebrew registration guide](../../integrations/homebrew-upscale.md) requires
actual immutable published assets/checksums and current retained installation/
cohort evidence. Local source install above cannot manufacture that evidence.

## Focused authored controls, only when the test session is selected

The following controls compile test source and exercise the named library
fixtures. They do not constitute the full native or release sweep:

```sh
cargo +1.85.0 test --manifest-path "$FLOW_REVIEW_ROOT/flow/Cargo.toml" --locked --offline --lib native::summary::tests
cargo +1.85.0 test --manifest-path "$FLOW_REVIEW_ROOT/flow/Cargo.toml" --locked --offline --lib pilot::inspection::tests
cargo +1.85.0 test --manifest-path "$FLOW_REVIEW_ROOT/aniflow/Cargo.toml" --locked --offline --lib master_finishing::automatic
cargo +1.85.0 test --manifest-path "$FLOW_REVIEW_ROOT/aniflow/Cargo.toml" --locked --offline --lib master_finishing::ocio
cargo +1.85.0 test --manifest-path "$FLOW_REVIEW_ROOT/aniflow/Cargo.toml" --locked --offline --lib creator_signature::credentials
cargo +1.94.0 test --manifest-path "$FLOW_REVIEW_ROOT/renderflow/Cargo.toml" --locked --offline -p renderflow --lib publication::summary::retained
```

Retain the exact command, actual test count, result and source/toolchain identity.
A zero-test filter is not a passing control. Additional encrypted-signing,
trusted-node, watermark and CLI/schema controls live with their respective
provider source; inspect them before selecting the wider final sweep.
No command above was run in this sprint.

The existing explicit synthetic CLI source harness is an additional later check.
From the reviewed Flow checkout, with already installed Python/Task and all
actual values selected:

```sh
task test:upscale:source \
  FLOW_BINARY="$FLOW_REVIEW_ROOT/install/bin/flow" \
  ANIFLOW_BINARY="$FLOW_REVIEW_ROOT/install/bin/aniflow" \
  FLOW_SOURCE_REVISION=ACTUAL_REVIEWED_FLOW_SHA \
  ANIFLOW_SOURCE_REVISION=760499ef4350cc9dc2be3016693565933038c482 \
  TARGET=aarch64-apple-darwin \
  WORK="$FLOW_REVIEW_ROOT/new-synthetic-controls"
```

Replace ACTUAL_REVIEWED_FLOW_SHA and use x86_64-apple-darwin on Intel.
The harness uses fake version/model/tool fixtures and refuses real media work.
Its result file appears only on actual execution. Synthetic CLI success does not
prove FFmpeg/model/CPU/GPU/native processing or immutable release identity.

## Inspect configuration, then select a short real pilot separately

The following later read-only source command starts no provider and creates no
project run:

```sh
"$FLOW_REVIEW_ROOT/install/bin/flow" upscale-paths --project-directory "$PWD" --project-id passionate --format json
```

Use [the Passionate template](../../../examples/passionate-upscale-project.json)
and [the Mac walkthrough](../../integrations/passionate-mac-walkthrough.md)
for actual installation/cohort/tool/model/source/stream/storage settings.
Replace all placeholder paths/digests. A .param needs its matching .bin; RIFE
interpolation models are distinct from Upscayl spatial models. Real FFmpeg/
ffprobe8.0.1, native licenses/ABI/GPU/CPU/stream/color/storage admission remain.

Readiness/preview alone cannot grant media authority. Follow
[the separate preparation/approval/run/status/resume sequence](../../integrations/upscale-commands.md).
Begin with a separately selected disposable short copy/clip and new outputs;
review actual picture/audio/timing/current receipts before the full original.
Do not change limits, tools/models or retained plans merely to silence a refusal.

For Flow3 use the [manual-SRT pilot](../../manual-srt-pilot.md) and
[all six proof steps](../3/SOURCE-CLOSEOUT-20261214.md). Actual provider rows and
standalone direct native runs must come first. Once a real run is retained, the
new inspection command is:

```text
flow pilot-inspect --plan /absolute/private/pilot-plan.json --run-directory /absolute/private/pilot --format json
```

It reads current saved-stage relationships without replaying, repairing,
authorizing or qualifying a provider. A missing/foreign start marker requires
explicit reconciliation. Retain earlier accepted expensive work.

## Final acceptance and publication

The full fresh-clone compiler/unit/integration/fmt/lint/schema/native/host/media/
resource/recovery/creative/model/crypto/trust sweep, audit/refactor/repairs and
new final polish roadmap remain in existing
[Flow88](https://github.com/egohygiene/flow/issues/88), after remaining source
implementation. Real coordinated tags/releases/checksums/signatures/SBOMs/
package/tap publication follow genuine acceptance and their release owners.

No generated control result, tested Mac installation, actual media output,
approved provider, valid signature, trusted timestamp or public release is
included with this guide.
