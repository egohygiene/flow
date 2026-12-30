# Plan two HEVC encodes

For a first run with generated clips, see the
[local verification checklist](../work/192/README.md).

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

## Probe one route before touching media

Use the new Flow and Renderflow builds from trusted source. The command
below reads the pipeline and hashes the selected programs. Its preview
does not launch them or read the declared media. A single-step request
can omit `--step-index`. Use absolute paths to real binaries.

~~~sh
cargo build --locked --bin flow
(cd ../renderflow && cargo build --locked --package renderflow-cli --bin renderflow)
probe_one() {
  ./target/debug/flow ffmpeg-probe \
    --request "$(pwd -P)/examples/hevc-presets.json" --step-index "$STEP" \
    --provider-executable "$(cd ../renderflow && pwd -P)/target/debug/renderflow" \
    --tools-directory "$(dirname "$(command -v ffmpeg)")" --format json "$@"
}
STEP=0
probe_one
~~~

First verify `result.job` and its tool hashes. For a trusted unconfined
local run, set `PROBE_PIN` to that preview's `result.approval_sha256`
and explicitly approve only that trial.

~~~sh
probe_one --approve-sha256 "${PROBE_PIN:?review the probe preview first}" \
  --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate
~~~

Renderflow receives only the preset and generates two temporary frames.
Flow checks a versioned response with the host, exact preset, encoder,
input format, tool evidence and decoded sample. Inspect `result.status`.
An unavailable route returns exit 4. Read `result.report.reason` when
a valid diagnostic is present. Missing binaries can stop the preview
earlier. Invalid evidence, launch failure or cancellation cannot be a
positive result. Change `STEP` and independently review the alternate
trial. The sample cannot qualify arbitrary files, hardware or quality
defaults. Neither approval nor success transfers to an export.

## Rehearse with disposable media

For a local integration check, use trusted sibling checkouts of Flow, Optiflow
and Renderflow. Use Node 20+, Rust with the locked dependencies available,
and FFmpeg and ffprobe on PATH with libx264, AAC and your selected encoder.
The example builds the development programs into each checkout's own target
directory. Run from the Flow root on a Unix host.

~~~sh
node --test tools/test_hevc_rehearsal.mjs
cargo build --locked --bin flow --target-dir target
cargo build --locked --manifest-path ../renderflow/Cargo.toml -p renderflow \
  --example check_hevc --target-dir ../renderflow/target
node tools/rehearse_hevc.mjs \
  --flow ./target/debug/flow \
  --check-hevc ../renderflow/target/debug/examples/check_hevc \
  --optiflow-bench ../optiflow/scripts/optiflow-bench.mjs \
  --preset software
~~~

Select `software` for libx265. On a Mac, test `macos-nv12` or `macos-p010le`
in a separate invocation. A refusal ends the run. Small synthetic frames may
be unsupported by a particular hardware session. Record that outcome separately.

The script executes the three programs you select. It takes no private media
or custom pipeline. It generates a new Optiflow quick pack in a temporary
directory, then checks both the two-second AAC example and its video-only
control. For each one it requests an ordinary Flow dry run, verifies the
returned provider requirements and settings, and separately invokes the
[Renderflow example](https://github.com/egohygiene/renderflow/blob/7eea5049f13232931af9ef1761cadaffd4027ee6/docs/hevc-candidate-check.md)
on the synthetic source with only the resolved preset. The example discards
the candidate. The script checks the input hashes again, verifies that the
planned destinations stayed absent, and removes its temporary pack on normal
return or handled failure. Forced termination can leave temporary files.

Successful stdout is one `flow.hevc-rehearsal/v1` JSON document with program
and media digests, encoder and probe versions, and both case results. The
program hashes cover the selected entry files. They exclude imported modules,
dynamic libraries and FFmpeg binaries. This development check confers no
execution approval, publication receipt or host qualification. Flow's dry
run remains read-only.

## Preview and approve one local export

Use a trusted checkout with [Renderflow #549](https://github.com/egohygiene/renderflow/pull/549)
and one step from the example. Replace the input and source with the same
absolute MP4 path. Choose an absent output under a trusted existing directory.
Use one absolute directory containing both ffmpeg and ffprobe. This source
route uses a cleared environment with only that directory on PATH. It supports
files up to 1 GiB and a one-hour process bound. A trusted local program can
access your files. The process is unconfined.

~~~sh
cargo build --locked --bin flow
cargo build --locked --manifest-path ../renderflow/Cargo.toml -p renderflow-cli --bin renderflow --target-dir ../renderflow/target
export_one() {
  ./target/debug/flow ffmpeg-export --request "$(pwd -P)/one.json" \
    --provider-executable "$(cd ../renderflow && pwd -P)/target/debug/renderflow" \
    --tools-directory "$(dirname "$(command -v ffmpeg)")" --format json "$@"
}
export_one
~~~

Review `result.job`, including the effective settings, input hash, tool hashes
and output. To approve this exact operation, set `PIN` to the displayed
`result.approval_sha256` and run the following in the same shell.

~~~sh
export_one --approve-sha256 "${PIN:?review the preview first}" \
  --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate
~~~

The only accepted result contains `flow.hevc-result/v1` and a checked
`renderflow.hevc-export/v1` receipt. Flow compares the hashes, preset, paths,
media checks, frame and stream counts, decoded format and retained output
bytes. Keep this JSON alongside the file. If the process exits unexpectedly
or evidence is missing, inspect the file and any staging directory before
retrying. No automatic removal, resume, chain, remote transfer or fallback.

## Request measured evidence

Set `"receipt_version": 2` alongside `preset` in an individual pipeline
step, or set the same field inside the Studio `hevc` settings for its
members. The default is 1. Review the resolved step and new approval
before running. A Studio v2 member gets a separate output and evidence
key. Old accepted outputs keep their existing paths.

Use a Renderflow build with `video encode-hevc --receipt-version 2`.
Flow verifies the ordered tracks, timing bounds, source representation,
encoder, geometry and color on both first receipt and later reuse. A v1
response cannot satisfy a v2 job. If the provider cannot emit that version,
inspect the destination before retrying. Never upgrade evidence by editing
the version field. The report omits tag values and records their preserved
count. It conveys no release or publication permission.

## Execute explicit dependencies

For a multi-step request select one zero-based step at a time. Keep one
existing canonical private evidence directory per request. Include both
flags for the first step as well. The single-step route above remains valid.

~~~sh
export_one --step-index 0 --evidence-directory "$EVIDENCE"
# Review the preview before supplying its approval digest.
export_one --step-index 0 --evidence-directory "$EVIDENCE" \
  --approve-sha256 "$PIN" --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate
export_one --step-index 1 --evidence-directory "$EVIDENCE"
~~~

Use the same request throughout. Flow saves `step-00.json` only after the
provider result and output pass verification. Each dependent preview reopens
the evidence for its ancestors, compares the live input, output, tools and
settings, and binds the parent receipt to the new approval. Sibling steps
may proceed independently. Editing the request invalidates its chain.
Never invent receipts for existing files. Preserve uncertain results and
choose fresh outputs and evidence after investigation.

## Rehearse the product commands on temporary files

From the Flow checkout, build the two binaries as above. Select only trusted
local checkouts and the directory containing the intended ffmpeg and ffprobe.

~~~sh
node --test tools/test_hevc_rehearsal.mjs
node tools/rehearse_hevc.mjs --export-synthetic-only --preset software \
  --flow ./target/debug/flow --renderflow ../renderflow/target/debug/renderflow \
  --optiflow-bench ../optiflow/scripts/optiflow-bench.mjs \
  --tools-directory "$(dirname "$(command -v ffmpeg)")"
~~~

This explicit opt-in authorizes trusted, unconfined candidate processes on
two freshly generated inputs in a new temporary directory. No existing media
path can be supplied. The harness checks the preview against the selected
programs, source and request. Only then does it pass the preview pin to Flow.
A wrong pin must leave the destination absent. A repeat after export must
refuse and preserve the validated bytes. The local files are temporary and
removed on normal completion or handled error. Keep the JSON report and
record hardware and software evidence separately. The case-level
`published` flag means a temporary local link was created. Nothing is sent
to a platform. A forced stop can leave files in the private temporary tree.

## One route with measured receipts

Use trusted, reviewed development builds. This task automatically acknowledges
local unconfined execution for a two-frame probe and two disposable, generated
quick pack exports. It accepts no user video or destination. From the Flow
checkout, with sibling Renderflow and Optiflow checkouts and both FFmpeg tools
on PATH in the same directory, run

```sh
task hevc:contracts
cargo build --locked --bin flow --target-dir target
(cd ../renderflow && cargo build --locked --package renderflow-cli --bin renderflow --target-dir target)
task hevc:rehearse HEVC_PRESET=software \
  FLOW_BIN=./target/debug/flow RENDERFLOW_BIN=../renderflow/target/debug/renderflow \
  OPTIFLOW_BENCH=../optiflow/scripts/optiflow-bench.mjs \
  TOOLS_DIRECTORY="$(dirname "$(command -v ffmpeg)")"
```

Repeat separately on a Mac with `HEVC_PRESET=macos-nv12` and
`HEVC_PRESET=macos-p010le`. To use Node directly, add `--measured` to
the synthetic export command above. It prints a
`flow.hevc-export-rehearsal/v2` report. A valid unavailable probe has
`status: unavailable`, a reason and zero exports. Node exits 4 in that
case. Task may wrap the exit code. Other failures stop the rehearsal.
The command never tries another route automatically.

For measured Node runs, optionally pass `--crf 24` on software or
`--quality 70` on a Mac route. The rehearsal enforces the preset bounds
and compares the override with the plan and receipt. Each case records
source and output byte counts, signed savings and elapsed export time.
See [comparison guidance](../work/192/README.md#compare-settings-on-the-same-route).

The generator receives explicit FFmpeg and ffprobe paths from the selected
tools directory. Its manifest must match the tool digests before the probe,
during each export and at final readback. The report keeps these digests
under `generator`. The standalone discard-only rehearsal also requires the
tool digests, source path, checks and absent output to agree.

A complete report covers a fresh sample and the two known 128×72, 60-frame
inputs, one with AAC and one silent. The rehearsal refuses a probe approval
as an export approval, rechecks tool identities, compares dimensions, color,
duration, codecs and packet measurements, and exercises no-replace behavior.
Record each report separately. A passing sample alone says nothing about
a full export. Neither result confers release qualification.

## Provider responsibilities and outstanding qualification

The plan targets Renderflow's
[whole-file transcode contract](https://github.com/egohygiene/renderflow/blob/3411383a1df07f30633d334514fe814a2990720c/docs/handbrake-adapter.md).
Its existing HandBrake adapter cannot satisfy an FFmpeg request. Aniflow owns
[temporal processing and reconstruction](https://github.com/egohygiene/aniflow/blob/a5e102b29f17b86b74fe178922d4f0a90f5b0238/docs/short-segments.md).
Its [share encode](https://github.com/egohygiene/aniflow/blob/a5e102b29f17b86b74fe178922d4f0a90f5b0238/src/video_assembly/media/share.rs)
has its own H.264 size budget. It can supply a completed file independently.

Verify these requirements before treating a host as qualified.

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

### Cancellation and recovery

With a matching Renderflow build, Flow keeps an empty, private stdin pipe
open for the HEVC CLI. On cancellation or timeout Flow closes the writer
and allows the child up to five seconds to stop the encoder and release
staging. The pipe also closes if Flow exits unexpectedly. This is separate
from authorization and contains no media or command data.

An interrupted export that may already have linked a file requires
reconciliation. Inspect the destination and any private
`.renderflow-hevc-*` stage before retrying. Never remove or replace a
destination just because a receipt is missing. Older providers may ignore
the pipe, and forced termination cannot guarantee cleanup.

## Local checks

```sh
cargo test --locked --lib command::ffmpeg_
cargo test --locked --lib runner::parent_pipe_tests
```

The Rust tests cover planning, the command envelope, approval drift and receipt
validation. Real media, hardware, failure cleanup and local publication trials remain open in #192 and the suite's
[final qualification](https://github.com/egohygiene/flow/issues/88).
