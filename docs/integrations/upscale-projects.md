# Upscale-only Flow projects

This authored path targets a plain video upscale such as passionate. It uses
the separate `flow.upscale-project/v1` family; no SRT, subtitle/font,
watermark, title/artist metadata, certificate, OTS or publishing destination is
required. Existing lyric/publishing contracts remain unchanged.

Start from [the project template](../../examples/passionate-upscale-project.json).
Every REPLACE_WITH path and the zero receipt digest is a placeholder. Select an
actual installed suite receipt/cohort containing both current Aniflow profiles,
an absolute original video, and an existing canonical parent for a fresh
workspace. An installation location or descriptor by itself does not establish
native support or a published release. Explicit FFmpeg/ffprobe must satisfy
Aniflow's exact8.0.1 owner requirement. Model/cache selection remains Aniflow's.

The managed owner configuration is inline. Its generic output-scale default is4
and accepts2–4; the current Passionate template explicitly selects2 for an
initial upscale. CRF defaults to18 and the encoding preset defaults to slow.
Upscale-only v1 keeps interpolation null. Select source video/audio stream
indices explicitly; the template's0/1 is only an example. Use the owner's
no-audio/discard selection when appropriate, rather than assuming every file
has the same streams. Preparation's `allow_download` defaults false. The template
does not authorize transport; both selection and the later exact preparation
approval are required, and owner offline/no-download settings still win.

Preview reads declarations, source and installed file identities, but does not
probe media or claim that deep owner settings are accepted. Configuration
preparation creates only private project/owner-request/preparation-plan files
and a final record marker. The record's returned SHA256 is required for status.
Separate later commands approve/acquire dependencies, recheck the frozen native
configuration, and obtain a media plan/approval before processing.

`flow.upscale-project-preset/v1` plus `flow.upscale-project-selection/v1`
resolve to the same project family. An optional owner configuration in the
selection replaces the entire preset owner configuration. There is no recursive
merge or inherited approval. All fields needed for paths and limits stay
explicit, and resolution performs no provider launch.

Compiler, schema and executable/native/Mac controls are **NOT RUN** under the
user's execution deferral. This template is an authoring aid, not an installation
or qualified media result. See the command walkthrough for current delivery.

## Offline schema authoring

The original managed-settings and temporal-selection schema resources are
retained under schemas/provider-snapshots/aniflow with their source revision/
Git blob identities. Register both local resources by their original $id before
validating these schemas; no implicit schema network fetch is required.
Aniflow still owns complete runtime/domain validation. These snapshots and
the current project schemas were not executed through a schema engine here.

## Selected native readiness settings

Optional upscayl_gpu_id and upscayl_tile_size forward the explicit native device
and tile (defaults0 and32). maximum_source_pixels defaults8400000 independently
from the output-pixel policy. The exact offline owner schema snapshot includes
these fields; Aniflow retains complete bounds/domain validation. Flow never
selects a CPU fallback or raises work/output policies automatically.

`flow upscale-owner-request` exports the same private native request as prepare,
without requiring an installed cohort or source/tool/model files. It validates
the project declaration, retains exact owner settings and writes one fresh
private output outside protected paths/reserved workspace. Read the
[P1–P4 walkthrough](passionate-mac-walkthrough.md#review-prerequisites-and-sourcestorage-before-acquisition)
for the separate doctor, compatibility, native resource and opt-in GPU steps.
The emitted authoring file is not a preparation/status receipt or approval.

Optional upscale_target forwards the native exact/minimum/force policy. The
[explicit project preflight](upscale-preflight.md) surfaces source/target/cache
and optional retained-run findings without changing ordinary preview effects.
A source-bound target bypass has no neural asset requirement; actual indexed/
accepted-frame checks still enforce the selected policy before assembly.
