# HEVC local verification

[Flow #192](https://github.com/egohygiene/flow/issues/192) tracks the two
presets. Keep results for each route separate. This is a source rehearsal.
The [suite review](https://github.com/egohygiene/flow/issues/88) owns
release and installation decisions.

## First local run

Use reviewed, matching development builds in sibling `flow/`, `renderflow/`
and `optiflow/` checkouts. During review the provider stack ends at
[Renderflow #557](https://github.com/egohygiene/renderflow/pull/557).
Use Task v3, Node 20+, Rust toolchains matching both checkouts, and
FFmpeg with ffprobe beside it. Pack preparation needs libx264 and AAC.
The software route also needs 10-bit libx265. Cargo can fetch locked
dependencies if they are missing.

From the Flow root, run one route at a time. Only use trusted checkouts and
programs. This task builds and runs local code and automatically approves
the synthetic probe and temporary exports. It accepts no personal media,
installs no applications and publishes nothing externally.

```sh
task hevc:local HEVC_PRESET=software
```

The task runs the relevant JavaScript and Rust tests, builds both CLIs,
prepares a temporary quick pack, probes a single route, then attempts
two disposable exports. Build and test output goes to stderr. Keep the
JSON on stdout for review. For custom checkout or binary paths use
[the explicit rehearsal](../../integrations/hevc-presets.md#one-route-with-measured-receipts).

On a Mac, repeat separately for each requested hardware input format.

```sh
task hevc:local HEVC_PRESET=macos-nv12
task hevc:local HEVC_PRESET=macos-p010le
```

| Route | Required observation | Initial status |
| --- | --- | --- |
| `software` | libx265 slow, CRF 22, 10-bit decode | Pending |
| `macos-nv12` | VideoToolbox hardware, quality 65, 8-bit decode | Pending |
| `macos-p010le` | VideoToolbox hardware, quality 65, 10-bit decode | Pending |

Inspect `flow.hevc-export-rehearsal/v2`. A complete result requires
`status=complete`, `temporary_exports=2`, unchanged sources and two cases.
The two-frame sample alone is insufficient. A structured `unavailable`
result must name a reason and have zero exports. Keep that result with the
selected route. Do not substitute another route. A failed command with no
valid report is unresolved. Inspect the first failing stage before retrying.
Every report must keep `release_qualified=false`.

## Compare settings on the same route

Each measured case includes `source_bytes`, `output_bytes`, signed
`bytes_saved` and `export_elapsed_ms`. A negative saving means the file
grew. Elapsed time covers the approved Flow export command, including
its own preflight, encoding, validation and local publication. It excludes
building, generating the pack, the independent probe and negative checks.

Change one encoder-specific setting at a time. These are examples for
comparison. They do not change the shipped preset definitions.

```sh
task hevc:local HEVC_PRESET=software HEVC_CRF=24
task hevc:local HEVC_PRESET=macos-p010le HEVC_QUALITY=70
```

Compare only matching source hashes and tool versions on the same host.
Keep runs separate. A two-second clip can grow from container overhead,
and initialization time can dominate. Use representative footage and
a visual review before choosing a default.

## Other checks before closure

Run the provider's opt-in real MP4 tests in Renderflow. These require the
encoders above plus ALAC and mov_text. They are excluded from the default
test run.

```sh
(cd ../renderflow && cargo test --locked --package renderflow --lib video::hevc::native -- --ignored --test-threads=1)
```

| Review area | Evidence to inspect |
| --- | --- |
| Preset selection and overrides | Inspect the [catalog and sample plan](../../integrations/hevc-presets.md). Check CRF and quality bounds independently and reject extra arguments. |
| Actual host support | Keep each report, host model, OS version and selected tool versions together. Confirm explicit hardware initialization on the Mac. |
| Stream handling | Check the silent and AAC cases, both AAC tracks plus timed text, and the specific odd-geometry and ALAC refusals. |
| Media validation | Inspect geometry, decoded depth, limited BT.709 color, ordered tracks, duration and packet deltas, metadata counts, full decode and MP4 checks. |
| Publication and interruption | Verify existing bytes survive, the cancelled candidate disappears and originals stay unchanged. Repeat an interrupted Flow operation on a disposable source. Inspect any retained output before retrying. |
| Receipts and reuse | Match the generator, probe and export hashes and check the stale approval refusal. Exercise a dependent step using [retained evidence](../../integrations/hevc-presets.md). |
| Default review | Compare size, playback, image quality and encode time on representative permitted media before changing defaults. CRF and VideoToolbox quality have different scales. |

The automated run intentionally avoids private masters. Record any
remaining native failures and release review separately before closing
the issue.
