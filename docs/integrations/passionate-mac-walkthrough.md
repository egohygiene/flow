# Passionate upscale on a Mac: the review and execution journey

The original ten-checkpoint source sprint and the following first-group source
stack are merged. The current [Passionate usability drafts](../work/171/PASSIONATE-USABILITY-20261210.md)
add early prerequisite observation and source/resource advice. Review the exact
new draft heads before using those added commands. Current compiler, tests,
native Mac/GPU/FFmpeg/model/media and Homebrew execution remain **NOT RUN**.
The [earlier sprint ledger](../work/71/UPSCALE-HOMEBREW-SPRINT-20261210.md)
retains its creation-time source/draft snapshots.

## What this journey needs

Plain upscaling selects a video and managed/manual Upscayl model. It does not
need SRT, captions, fonts, a visible watermark, provenance, OTS or publishing
metadata. Those remain separate later production choices. Flow owns selection,
receipts and explicit approvals; Aniflow owns source/timing/audio, model/tool
admission, chunk recovery, lossless master and delivery.

There are two paths to installed bytes. During review, build the reviewed Flow
and Aniflow sources with the existing Rust toolchain and prepared dependencies.
At the coordinated final release, install the actual approved Homebrew formulas
and register their exact files. No tap or working brew install command exists
yet, so a formula name or release checksum is not fabricated here.

Aniflow still requires **exact FFmpeg/ffprobe8.0.1**. Homebrew's moving ffmpeg
formula does not prove that requirement. Curated managed Upscayl objectives are
macOS14+ on Apple Silicon or macOS13+ on Intel. Actual OS/GPU/runtime, Gatekeeper,
codec/model and storage behavior remain unqualified until the native pass.
The current managed source profile uses GPU device0 and no silent CPU fallback.
Keep RIFE/interpolation null for this first upscale.

## Later source-contract check

After source review and explicit permission to execute checks, build both
reviewed sources using the repository's normal Rust1.85 toolchain. Existing
offline dependencies/toolchain are required for an offline build. This sprint
does not install or download them. The ordinary build command in each checkout
is `cargo +1.85.0 build --locked --offline --bin TOOL`, with TOOL set to flow
or aniflow. Use exact reviewed source revisions, not stale main binaries.

Then, from Flow, one explicit synthetic check is:

```sh
task test:upscale:source \
  FLOW_BINARY=/absolute/flow/target/debug/flow \
  ANIFLOW_BINARY=/absolute/aniflow/target/debug/aniflow \
  FLOW_SOURCE_REVISION=ACTUAL_REVIEWED_FLOW_SHA \
  ANIFLOW_SOURCE_REVISION=ACTUAL_REVIEWED_ANIFLOW_SHA \
  TARGET=aarch64-apple-darwin \
  WORK=/absolute/new-private-source-control-directory
```

Use x86_64-apple-darwin on Intel. All revisions and paths are placeholders.
The work parent must exist and be canonical; the work directory must be new.
The harness copies only the supplied executables, creates synthetic nonmedia
and fake tool/model files, selects offline/no-download manual roles and performs
nineteen bounded CLI steps including refusal controls. It never decodes real
video, invokes real FFmpeg/inference, downloads models, runs brew or publishes.
Synthetic version-only shims respond to the new early prerequisite banner calls
and refuse every media/filter/decode/encode call. Their compatibility exercises
the protocol only and does not qualify a real FFmpeg installation.

The final private controls.json appears only after actual successful execution.
There is no generated result from this sprint. Synthetic success would still
leave full unit/schema/conformance and actual Mac/media/native checks pending.

## Obtain an exact retained installation

For the future Homebrew path, follow [the artifact/registration guide](homebrew-upscale.md).
After actual reviewed publication/install, use the real prefixes and exact
adapter FilePins in flow.homebrew-registration-request/v1:

```text
flow brew-register --request /project/brew-registration.json --format json
flow suite-install --request /project/registration/suite-install-request.json --acknowledge-unqualified-candidate --format json
```

Keep the returned exact installation root/receipt SHA256 and use its bin/flow
for the following commands. The existing installer retains exact tool/contract/
license copies outside Homebrew kegs. It does not execute media or authenticate
a publisher merely because a candidate flag is supplied. The earlier reviewed
source-candidate installation path can also provide those exact selections;
do not handwrite a successful receipt or borrow a synthetic control digest.

## Configure the video

Create an existing private parent such as the repository's .cache/flow. Resolve
paths without creating anything:

```sh
flow upscale-paths --project-directory "$PWD" --project-id passionate --format json
```

Copy [the template](../../examples/passionate-upscale-project.json) to a private
ignored project JSON. Fill the exact installation root/receipt, absolute actual
video, resolved workspace/cache, mandatory FFmpeg/ffprobe paths and selected
model/stream settings. Every REPLACE_WITH value and zero digest must be replaced.

The default curated anime model is selected with tools.upscayl.model =
realesr-animevideov3. Managed setup can acquire its pinned executable/model/
license closure after explicit selection/approval. To reuse the Upscayl app
instead, set explicit executable, model parameter and model weights paths plus
the correct declared version/model. A .param alone is insufficient; the paired
.bin is required. Do not guess a version from a filename. Existing RIFE files
are interpolation models, not the spatial Upscayl model pair.

Check the actual source stream indices during native review. Template0/1 is
only an example, not automatic discovery or guaranteed correct audio selection.
Choose output_scale2,3 or4, CRF0–51 and slow/medium/fast explicitly if changing
defaults. Native resource limits and working/free-space admission remain
Aniflow-owned and must be checked against the actual full video. Defaults are
limits, not a promise of available disk/RAM.

Read-only diagnostics:

```text
flow upscale-readiness --project /project/passionate.json --format json
flow upscale-preview --project /project/passionate.json --format json
```

Readiness exits4 for blockers or9 for pending native checks. Observed file bytes
do not make the result ready to process. Review the exact8.0.1, model/GPU,
stream/timing/audio/geometry and storage requirements in the native session.

## Prepare, approve and run separately

Use the [exact command sequence](upscale-commands.md). In order it performs:
configuration-only prepare; dependency effects approval; selected dependency
preparation/current readback; frozen media plan; separate media approval; run;
current status; and explicit native resume when needed.

For manual/offline roles keep project allow_download false and dependency
approval --allow-managed-download false. For selected managed acquisition,
set project allow_download true deliberately and acknowledge the same selected
effect in the exact preparation approval. Offline/no-download settings still
win. No source command silently turns an absent model into network authority.

Review the frozen plan before media approval. The first real native check
should use a disposable short copy/clip under the existing native qualification
owners, verify picture/audio/timing/model behavior and retained recovery, then
process the full original to separate outputs. Keep the original untouched.
Do not mark the Mac or final suite matrix qualified from a preparation receipt
or synthetic source control.

If interrupted, keep the entire installation, preparation, managed references
and run. Inspect status/evidence and use the exact recorded native run locator
with upscale-resume. Do not delete partial directories or select new tool/model
defaults to force a previous approval to fit.

## Finish gates

After the actual passionate result is verified, reconcile remaining production,
optional quality/provenance and the other suite owners. Full native matrices,
deep audit/refactoring/tests/CI and coordinated immutable releases remain in
Aniflow302 and Flow88 with provider release issues. Publish real assets,
checksums/signatures/SBOMs and reviewed tap formulas only through those owners.

## Review prerequisites and source/storage before acquisition

With the current usability drafts included in the reviewed Aniflow build, use
an `aniflow.managed-source-preparation-request/v1` containing the same absolute
source and managed configuration selected in the Flow project:

```sh
aniflow --output json video prepare-source doctor --request /absolute/private/request.json
aniflow --output json video prepare-source inspect --request /absolute/private/request.json --output-directory /absolute/project/.cache/flow/passionate --output-scale 2
```

The source request is private and preserves selected paths and limits. Its
`allow_download` choice does not make either observer acquire models.
`doctor` runs only exact version calls. `inspect` deliberately runs the
existing bounded FFprobe source scan and filesystem observation, with separate
advice; it does not create the prospective run directory. Aniflow #316–318
must be included; old installed binaries do not gain these commands from a
changed README. Use the same reviewed binary selected in the retained cohort.

If a Flow project has already been configured, its reported private
`owner-request.json` uses this request family. Inspect that exact file. If you
experiment with command-line overrides, copy accepted settings back into the
project and create a fresh configuration/approval; flags cannot rewrite an
existing packet or grant Flow permission to use different settings.

The generic managed default remains 4x in each dimension. The current project
template explicitly selects 2x for an initial upscale. Neither is a claim of
Passionate's dimensions or of actual GPU support. Review the per-generated-video
512 MiB default, PNG/frame-set/work limits and Flow's independent output caps.
Increase finite limits only after reviewing source/storage advice; the RGB24
number is a reference, not actual FFV1/H.264 size. No amount is automatically
raised and no storage is reserved.

Input conversion, CPU backend, exact licensed FFmpeg provisioning and published
Homebrew cohort remain tracked in [Flow171](https://github.com/egohygiene/flow/issues/171).
Actual native/Mac/pilot acceptance and final release work retain their agreed
end-of-sprint order in Flow88 and Aniflow302. Originals remain unchanged.
