# Try Flow on a Mac

Start in a reviewed Flow checkout with Rust 1.85 or newer, Cargo, Node
18.15 or newer and [Task](https://taskfile.dev/). Use a native Apple
Silicon or Intel terminal. The first Cargo build can fetch the locked
dependencies. For a fully cached build, set `CARGO_NET_OFFLINE=true`.

## Install and check the local CLI

```sh
task studio:mac:install
FLOW="$PWD/.cache/flow/studio/bin/flow"
"$FLOW" version --format json
```

The task runs the portable checks, Studio library tests and local command
rehearsal, copies the debug binary into a new private directory, hashes
the copy and previews a synthetic selection. It writes
`.cache/flow/studio/install.json`. The installer reuses identical bytes.
Move the existing `studio` directory aside before a different build or
after an interrupted install. The same folder contains everything this
installer adds outside Cargo's build and dependency caches.

This is a source installation of Flow only. Your shell profile, global
tools and Homebrew taps stay unchanged. The local install record is for
integrity checks. A retained suite installation has a separate receipt.
The [Homebrew handoff](homebrew-upscale.md) still needs coordinated release
artifacts and platform qualification.

## Start with two seconds of generated media

Use an existing, trusted directory with real FFmpeg and FFprobe files.
For an existing Homebrew FFmpeg installation, resolve the physical bin
directory. A custom tool directory works too. The preview requires
FFmpeg with lavfi, libx264 and AAC. The native import and upscale paths
require exact 8.0.1 tools.

```sh
TOOLS="$(cd "$(brew --prefix ffmpeg)/bin" && pwd -P)"
task studio:rehearse TOOLS="$TOOLS" OUTPUT="$PWD/.cache/flow/synthetic-01"
```

Look for `planned_stages: 3` and `accepted_stages: 0` in
`synthetic-01/summary.json`. This exercises generation and selection.
For the three-provider-stage run with real approvals on generated inputs,
see [the synthetic rehearsal](studio.md#rehearse-before-using-a-private-song).

## Inspect a local MP4

Set `VIDEO` to the absolute physical path of the original. Use a new
`OUTPUT` directory each time. Keep the whole folder private. Generated
JSON can contain absolute paths, checksums and local installation details.

```sh
VIDEO="/absolute/path/to/your-video.mp4"
PILOT="$PWD/.cache/flow/pilot-01"
task studio:mac:pilot VIDEO="$VIDEO" TOOLS="$TOOLS" OUTPUT="$PILOT"
"$FLOW" studio --preset "$PILOT/project/studio.json" --work "$PILOT/project/work.json"
```

The helper hashes the input before and after local inspection. It accepts
one video stream at index 0 with optional AAC at index 1. Other stream
layouts require an explicit separate selection. The helper never drops
streams to make them fit. Read `pilot.json` for stored geometry, duration,
audio policy, tool identities and free bytes at inspection. Space is
unreserved. `preview.json` describes the planned import of an existing
master. No frames are upscaled and no Flow provider is invoked.

## Prepare a separate 2× upscale project

This step requires a trusted installed suite root and the exact SHA-256
of its installation receipt, with Aniflow `managed-source-preparation-v1`
and `music-video-source-v1` rows. Supply the previously retained values
as `INSTALLATION` and `RECEIPT_SHA256`. Use an exact 8.0.1 tool directory.

```sh
UPSCALE="$PWD/.cache/flow/upscale-01"
task studio:mac:upscale VIDEO="$VIDEO" TOOLS="$TOOLS" OUTPUT="$UPSCALE" \
  INSTALLATION="$INSTALLATION" RECEIPT_SHA256="$RECEIPT_SHA256"
```

This writes `upscale.json` using the [plain pilot template](../../examples/passionate-upscale-project.json).
It selects 2× Upscayl, the existing anime model choice, CRF 18, no
interpolation and offline mode with downloads disabled. Tool bytes are
pinned. The run workspace stays inside the pilot folder. Flow resolves
the separate model cache using `FLOW_MANAGED_CACHE_DIRECTORY`, XDG or its
home fallback. The pilot leaves the cache untouched. Review model choice,
storage limits and the source streams before any processing.

Read `readiness.json` and `pilot.json`. An underlying Flow exit of 4
means a blocking prerequisite. The helper preserves the report and fails
the task. A Flow exit of 9 is expected when only native checks remain.
The helper records that status and finishes successfully. Neither result
approves acquisition, a GPU run, encoding or publication. Missing models
still need a separate reviewed setup. Next, follow the
[Mac walkthrough](passionate-mac-walkthrough.md) and
[native preflight](upscale-preflight.md) for the exact project.
