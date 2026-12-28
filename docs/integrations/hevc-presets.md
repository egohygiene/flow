# Plan two HEVC encodes

[Flow #192](https://github.com/egohygiene/flow/issues/192) starts with discovery
and dry-run planning. To compare the proposed encoders on the same master, run
these commands at the repository root.

```sh
cargo run --locked --bin flow -- ffmpeg-presets --format json
cargo run --locked --bin flow -- ffmpeg-plan --request "$(pwd -P)/examples/hevc-presets.json" --format json
```

The [example](../../examples/hevc-presets.json) uses imaginary paths. Only the
request document is opened. The CLI returns a `flow.command-result/v1` envelope.
A complete result means discovery or planning succeeded. Inspect
`result.contract.execution` (currently `unavailable`), `qualification`
(`unprobed`), `provider_binding` (null) and each step's effective settings.
No provider, media file, output directory or network connection is required.
The plan cannot be passed to `run` as an approval.

## Request and presets

Use a canonical absolute path to a regular UTF-8 JSON document, at most 65,536
bytes. The closed `flow.ffmpeg-pipeline/v1` document has a source and 1–16
ordered steps. Each step supplies an input, output and preset. Use absolute
POSIX MP4 paths up to 4,096 bytes. Spaces and Unicode survive unchanged.
Each input names the source or an exact earlier output. Each output must
be unique and different from the source. A zero-based `depends_on` index
identifies a prior producer. Null means the original. Actual file identity,
case or Unicode aliases and destination existence require provider checks.

| Preset ID, version 1 | Allowed options | Fixed settings |
| --- | --- | --- |
| `hevc-software-quality` | Optional integer `crf` 0–51, default 22 | libx265, slow, yuv420p10le, x265 log level error |
| `hevc-macos-quality` | Required `pixel_format` nv12 (8-bit) or p010le (10-bit), optional integer `quality` 1–100, default 65 | hevc_videotoolbox, hardware required |

These starting values come from the issue. They make no quality equivalence
or host support claim. The planner refuses known reductions in bit depth
between steps. Unknown fields, raw arguments and implicit fallback have no
route. Select a different preset explicitly to request an alternative.

## Provider handoff still required

The plan targets Renderflow's
[whole-file transcode contract](https://github.com/egohygiene/renderflow/blob/3411383a1df07f30633d334514fe814a2990720c/docs/handbrake-adapter.md).
Its existing HandBrake adapter cannot satisfy an FFmpeg request. Aniflow owns
[temporal processing and reconstruction](https://github.com/egohygiene/aniflow/blob/a5e102b29f17b86b74fe178922d4f0a90f5b0238/docs/short-segments.md).
Its [share encode](https://github.com/egohygiene/aniflow/blob/a5e102b29f17b86b74fe178922d4f0a90f5b0238/src/video_assembly/media/share.rs)
has its own H.264 size budget. It can supply a completed file independently.

For the first FFmpeg binding, keep the following requirements visible.

1. Probe the exact tool and initialize the selected encoder, control and pixel
   format. Require hardware on the selected Mac. Preserve original file and
   output identities. Stop if the output already exists.
2. Require a single progressive, unrotated, square-pixel H.264 or HEVC video
   in MP4, limited-range BT.709 SDR with no depth reduction. Reject odd
   dimensions until an explicit aspect-preserving policy is qualified. The
   requested even-size scale expression is an identity for admitted inputs.
3. Allow zero or more compatible AAC and mov_text streams. Copy all of them.
   Refuse chapters, cover art, data tracks and any metadata the route cannot
   preserve. Never silently drop streams or change containers.
4. Use bounded, shell-free arguments and clean up the temporary candidate
   on interruption. Check the full decode, timing, dimensions, aspect, color,
   pixel format, stream copies, metadata, hvc1 and faststart before publication.
   Require atomic publication without replacement, provenance and receipts.
   Record software and actual macOS hardware results separately.

## Local checks

```sh
cargo test --locked --lib command::ffmpeg_presets
```

The tests cover planning and the command envelope. Media, hardware, failure
cleanup, accepted receipts and publication remain open in #192 and the suite's
[final qualification](https://github.com/egohygiene/flow/issues/88).
