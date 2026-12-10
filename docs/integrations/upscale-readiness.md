# Mac prerequisites and configurable local paths

The authored diagnostics are read-only. Current build/native/Mac execution
remains **NOT RUN**.

`flow upscale-readiness --project /project/passionate.json --format json`
observes the selected installed cohort/original and explicit FFmpeg/ffprobe file
bytes. It reports blockers separately from pending owner checks. Exit4 means a
blocking prerequisite, and exit9 means partial declaration/file readiness.
Neither means the video is qualified to process. Full source probing, selected
streams, timing/audio, geometry, model runtime/GPU, exact FFmpeg8.0.1 behavior,
working space/free bytes and actual output still belong to native Aniflow.

The current curated Mac Upscayl objectives are macOS14+ on Apple Silicon and
macOS13+ on Intel, with the selected Vulkan/MoltenVK runtime. These are catalog
requirements, not qualification of this Mac. The managed source path currently
selects GPU device0; it does not expose arbitrary GPU/tile settings or silently
fall back to CPU. Plain upscale keeps RIFE/interpolation disabled. A future
RIFE selection has its own owner requirements.

Homebrew's moving `ffmpeg` formula does not guarantee the required8.0.1.
An executable name, successful installation or a pinned byte hash is insufficient
to prove that requirement. Do not relax it or claim a working install until
the actual exact runtime has completed the deferred native checks.

Resolve local paths without creating anything:

```sh
flow upscale-paths --project-directory "$PWD" --project-id passionate --format json
```

Path selection uses, in order:

| Role | Explicit flag | FLOW environment | Default |
| --- | --- | --- | --- |
| Run workspace | --workspace | FLOW_WORKSPACE | PROJECT/.cache/flow/PROJECT_ID |
| Managed assets | --managed-cache-directory | FLOW_MANAGED_CACHE_DIRECTORY | XDG_CACHE_HOME/aniflow, else HOME/.cache/aniflow |
| Config location | --config-directory | FLOW_CONFIG_DIRECTORY | XDG_CONFIG_HOME/flow, else HOME/.config/flow |
| State location | --state-directory | FLOW_STATE_DIRECTORY | XDG_STATE_HOME/flow, else HOME/.local/state/flow |

A selected relative/empty environment path refuses instead of falling through.
Explicit CLI paths are normalized by product delivery. Every resulting path is
reported with its origin; paths are not created and config files are not loaded.
Copy the selected absolute workspace/cache into the project. Later operations
use those frozen settings, not a fresh environment lookup. Config/state
locations are advisory locations for authoring/retention, not an implicit merge.

The run workspace must stay separate from managed cache/config/state, originals
and installed tools. Preparing the project requires an existing canonical
workspace parent. Source/model byte limits are not available disk/RAM or a
reservation. Keep generated private working records out of Git and public Pages.

## Selected resource policies and later owner observations

Readiness now shows selected dimensional scale (4x means 16x pixels), per-video
cap and per-frame/pixel/frame-set/work limits. It also displays Flow's independent
per-output and total-output ceilings. Malformed or zero positive-only limits
are blockers; well-shaped declarations remain pending execution. No finite
range/codec/GPU/disk or output-size qualification is inferred.

The current Aniflow usability drafts add explicit `video prepare-source doctor`
and `inspect` commands using the same private owner request. Doctor observes
exact tool banners; inspection uses native read-only source/storage observation
and advisory arithmetic. Flow readiness itself remains free of provider launch.
See the [updated walkthrough](passionate-mac-walkthrough.md) for exact scope and
the draft requirement. The new synthetic controls are authored, NOT RUN.
