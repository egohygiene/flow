# Passionate upscale on a Mac: the review and execution journey

The previous native327–331 and Flow175 checkpoints are merged. The
[current source ledger](../work/171/TEMPORAL-CAPACITY-20261213.md) records
integrated332–344/Flow177 plus the new temporal-capacity continuation. Current compiler,
tests, native Mac/CPU/GPU/FFmpeg/model/media and Homebrew execution remains **NOT RUN**.
Review exact draft heads; source packets and formulas are not published,
qualified one-shot installs. The dated ledgers retain historical source evidence.

For the short local path, [install Flow and generate an offline 2× project](studio-mac.md).
The Studio import preview and the managed upscale project have separate
requirements. The native trial below still applies.

## What this journey needs

Plain upscaling selects a video and an explicit spatial backend/model.
Omitting spatial_backend retains managed/manual Upscayl Vulkan. The
[explicit CPU route](managed-cpu-upscale.md) needs exact local prefix/checkpoint
pins or a real reviewed pinned custom catalog/package; no curated CPU bundle
is currently shipped. It does not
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
The managed source profile defaults to GPU0/tile32. Optional upscayl_gpu_id
and upscayl_tile_size select explicit native settings; they do not prove the
GPU/runtime is usable. Explicit CPU selection now passes through Flow's same
preparation/source journey; it does not require or select an Upscayl GPU.
Aniflow owns full CPU prefix/interpreter/checkpoint/native-scale admission.
There is no automatic CPU fallback.
Keep RIFE/interpolation null for this first spatial pilot. Optional interpolation
now uses an explicitly selected v2 project and independent RIFE device/host
settings. Complete temporal capacity is now source-authored behind matching
Aniflow provider contracts; older providers remain unavailable. See the CPU guide.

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
bounded CLI steps including owner-request export/no-clobber/protected-path
and stale-selection refusal controls. It never decodes real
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

This sequence is authored for the later testing session, not executed evidence.
Build the reviewed drafts first; an old installed binary will not gain commands
from updated docs. Export the exact native request before a cohort is available:

```sh
flow upscale-owner-request --project /absolute/private/passionate.json --output /absolute/private/owner-request.json --format json
aniflow --output json video prepare-source ffmpeg-plan
aniflow --output json video prepare-source doctor --request /absolute/private/owner-request.json
aniflow --output json video prepare-source compatibility --request /absolute/private/owner-request.json
aniflow --output json video prepare-source resources --request /absolute/private/owner-request.json --output-directory /absolute/project/.cache/flow/passionate
```

Export reads only the selected project and creates one private no-clobber file.
Its output parent must exist and be canonical. Keep it outside the reserved
workspace, original, installation, cache, tools and project input. It requires
the declared installation fields, but does not require those files to exist.
It generates no approval or native readiness. Doctor makes only version calls;
compatibility/resources deliberately run bounded FFprobe source observations,
not conversion or upscaling. The prospective run directory is not created.

Compatibility reuses native color/precision/HDR/rotation/alpha, exact selected
clock/tail/frame, H.264 coded crop and AAC-LC declaration/packet validators.
Decoded PCM/output acceptance still occurs in the actual native run. Refusals
retain explanations; any input conversion needs a separate selected output and
explicit loss policy. Never relabel unsupported media to bypass admission.

The inert FFmpeg source packet pins FFmpeg8.0.1 and x264 source revisions and
retains GPL notices/source obligations. To write its formula/manifest/guide:

```sh
aniflow --output json video prepare-source ffmpeg-setup --output-directory /absolute/private/new-ffmpeg-source-packet
```

This writes text only. Follow that packet's reviewed local-build guide later.
No source build, Homebrew invocation, binary checksum or published tap is
established by this sprint. Re-run doctor on actual built files before
preparation; ordinary optional subtitle/font/OCIO capabilities are not promised.

The generic managed default is4x dimensions and512MiB per generated video;
the Passionate authoring template selects2x. maximum_source_pixels defaults
to8400000 and is distinct from maximum_output_pixels. Upscaling also retains
per-PNG/frame-count/frame-set/work/capture policies and Flow's independent
output caps. Resource review adds the exact native recovery copy/checkpoint/
scratch formulas, assembly's six video-cap allowances and separate validator
temporary filesystem. PNG/encoded output sizes and full native peaks are still
unmeasured; cache and repeated failure occupancy are separately retained work.
Review blockers and finite selected policies; no amount is automatically raised
and no storage is reserved. A smaller cap must still admit the actual outputs.

After explicit dependency preparation returns its exact native configuration,
review a tiny synthetic GPU probe plan and deliberately run it when ready:

```sh
aniflow --output json video prepare-source gpu-probe --configuration /absolute/project/.cache/flow/passionate/preparation/native/configuration.json --output-directory /absolute/project/.cache/flow/gpu-probe-001 --plan
aniflow --output json video prepare-source gpu-probe --configuration /absolute/project/.cache/flow/passionate/preparation/native/configuration.json --output-directory /absolute/project/.cache/flow/gpu-probe-001
```

Plan observes selected bytes/storage/host declarations only. The second command
creates a fresh private workspace, copies selected pinned components, generates
a16x16 PNG, invokes the real selected GPU/model and fully decodes the output.
It uses no source video or download. The root must be absent; retain failures
and choose a new root for a separately selected attempt. Success proves only
this tiny pinned invocation, not workload capacity, quality, full-video/native
qualification or permission to process the original. No probe was run here.

Keep the same selected owner settings in the Flow project and preparation.
Flags used to experiment cannot rewrite a retained packet or approval.
Actual pinned build/Mac/CPU/GPU/full-video/storage/recovery acceptance, a curated
CPU runtime bundle, actual temporal/native capacity qualification, raw export/source conversion and
all retained production scope remain in
[Flow171](https://github.com/egohygiene/flow/issues/171). Final fresh-clone
testing/audit and coordinated release owners remain Flow88 and Aniflow302.

## Current cache/resume/target and one-command preflight drafts

The [five-checkpoint continuation](../work/171/CACHE-RESUME-TARGET-20261210.md)
adds managed-cache capacity, exact retained-run remaining demand, optional target
selection and source-bound no-model bypass with actual native frame rechecks.
The [project preflight guide](upscale-preflight.md) connects these through one
explicit pinned-provider command. Its output must be a fresh private sibling
of the reserved workspace. Ordinary readiness/preview still start no provider.
Targets, cache/recovery and all intended-video results remain unqualified until
the final test/operator pass. For an admitted target bypass, no spatial GPU
probe is applicable; selected mandatory tools/import/assembly and RIFE still
retain their own native acceptance.


## Exact tool bindings and optional finishing

After deliberately selecting the exact FFmpeg8.0.1 tools, Aniflow's
[ffmpeg-bind source interface](https://github.com/egohygiene/aniflow/blob/8d3ce6fb6dab17830056ea3646f88f8d4adbff71/docs/ffmpeg-tool-binding.md)
prepares a fresh owner request with optional expected tool_pins. Preserve these
pins in aniflow_configuration when authoring the Flow project/preset. Do not
rewrite a retained receipt, request or approval after changing executable bytes;
use the explicit native clear/rebind route and generate a fresh journey.

Flow transports pins without modification, protects declared tool locations and
compares selected file bytes in readiness. A matching hash is not an observed
version banner, working filter graph, codec qualification or media approval.
Native doctor/admission remains Aniflow-owned.

Reviewed PNG/caption/share and selected bundles are optional later finishing.
Current accepted-export navigation can reuse a supported retained clean master.
The separate
[CPU native guide](https://github.com/egohygiene/aniflow/blob/8d3ce6fb6dab17830056ea3646f88f8d4adbff71/docs/cpu-upscale.md)
describes exact runtime/checkpoint admission and the native chunk/assembly owner.
The [managed CPU guide](managed-cpu-upscale.md) explains the explicit limited
selector; it is not a generic backend plugin mechanism or an availability claim.
