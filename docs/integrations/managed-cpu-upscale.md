# Explicit CPU source upscaling through Flow

This is draft source integration, not a qualified install. Review Aniflow
[332](https://github.com/egohygiene/aniflow/pull/332) →
[333](https://github.com/egohygiene/aniflow/pull/333) →
[334](https://github.com/egohygiene/aniflow/pull/334) →
[335](https://github.com/egohygiene/aniflow/pull/335), then336 through344.
Aniflow332–344 and Flow177 are now merged. New native345–348 and a
dependent Flow temporal-capacity continuation remain draft source.
The [current ledger](../work/171/TEMPORAL-CAPACITY-20261213.md) records retained work.

## Selection and ownership

Use flow.upscale-project/v1 for spatial-only selection, or explicitly choose
flow.upscale-project/v2 for optional RIFE. Preset/selection versions must match.
Its aniflow_configuration remains the complete opaque
aniflow.managed-music-video/v1 owner configuration. Omitted/null spatial_backend
keeps existing Vulkan defaults. An explicit object with backend upscayl_vulkan
has the same owner selection. CPU is never an automatic fallback.

For CPU, select backend cpu_realesrgan, tile_size and one selection object:

| source | Required selected inputs | Protected external locators |
| --- | --- | --- |
| local | python executable/version/SHA256; runtime root/SHA256/byte_count/file_count/site_packages; model; weights/SHA256 | interpreter, entire prefix, weights |
| managed | catalog/SHA256; package_id/package_sha256; model | catalog plus existing explicit managed cache |

Exact structures are in
[the pinned owner snapshot](../../schemas/provider-snapshots/aniflow/managed-source-settings-v1.schema.json)
and [native guide](https://github.com/egohygiene/aniflow/blob/e0f3019fa0994544e9d355b45426b4fc4ac17f2a/docs/managed-cpu-journey.md).
All hashes must identify real reviewed bytes; no sample digest or download URL
in these documents is an installable CPU runtime.

Local selection requires a complete sealed nonsymlink CPython3.10–3.12 prefix,
its interpreter inside the prefix and official licensed checkpoint outside it.
An ordinary venv relying on an external mutable base is not admitted.
Native models are realesrgan_x2plus (2x) or realesrgan_x4plus_anime6b (4x);
output_scale must equal the selected native scale. These are PyTorch checkpoints,
not the .bin/.param files in the Upscayl app. The full native validator owns these
requirements; Flow's transport check alone cannot establish them.

Managed selection needs a real custom catalog conforming to the existing
Aniflow managed contract and exact selected package identity. The package uses
the new cpu_realesrgan provider/full-prefix layout and same bounded store.
There is currently **no curated CPU runtime archive or bundled default row**.
Choosing managed cannot manufacture one. Actual closure, ABI/system libraries,
relocation, license/redistribution and host/offline checks remain pending.

## Ordinary journey, separate approvals

Use the same owner-request export, readiness/preview, private preparation,
explicit dependency preparation approval, native binding and separate media
approval described in [the Mac walkthrough](passionate-mac-walkthrough.md).
No new Flow scheduler, model installer or native checkpoint engine is added.
The source/preparation cohort rows must name the same exact reviewed provider;
a stale released/installed binary cannot gain CPU support from these docs.

Flow preserves all owner fields without merge/default injection or fallback.
Configuration/model/prefix/catalog changes alter the immutable journey identity.
Changing them requires a fresh selected request/plan/approval. Reserved source,
workspace, cache and all selected CPU locators must remain disjoint.
Readiness is nonlaunching and never says ready_to_process/native_qualified.

Aniflow's existing preparation owner validates exact mandatory FFmpeg/ffprobe
before acquisition, freezes the selected CPU bytes/native recipe and retains
packages using its existing configuration lifecycle. The source recipe composes
fixed extraction/import, CPU chunk/collect and original-clock lossless master/
delivery assembly. Native current status/resume owns each exact accepted chunk.
This source does not claim a real Passionate inference or quality result.

## Resources and current limits

[Explicit project preflight](upscale-preflight.md) checks CPU report identity,
backend, null GPU and tile. Existing source/filesystem observers estimate fresh
workspace and separately selected catalog/cache acquisition demand. The prefix
stays external/read-only rather than being charged as a repeated chunk copy.
CPU tensor/RSS/performance/ABI/creative quality remains unmeasured.

For an optional plain CPU retained-run query, the existing remaining command
selects the distinct CPU outer/remaining/native-resource report families from
the frozen preparation. Only currently reusable same-run native CPU chunks
receive a single logical future-copy deduction. Native resume independently
revalidates and may require conservative fresh capacity; this report grants no
reuse, reservation or cleanup authority.

Explicit target policy executes only at the selected CPU model factor. An
admitted already/above-target bypass avoids CPU lookup/acquisition and carries
no selected neural roles. CPU-to-RIFE uses its own accepted CPU spatial binding
and versioned original-clock-derived assembly carrier. RIFE device/host-memory
settings are independent of spatial CPU settings and are not observed capacity.

Complete RIFE fresh/cache/remaining accounting is now source-authored.
With a matching exact provider/cohort, Flow preflight binds native temporal
resource families, source and derived geometry/cardinality, selected device
and both protected cache roots. Current logical filesystem allowances include
spatial work, RIFE and derived-frame assembly. A retained run can receive only
verified spatial chunk credit; full future RIFE remains charged.

Older providers retain tool/source observations and unavailable combined costs.
Native plan/run admission and final actual testing remain separate. No logical
estimate proves physical allocation, memory/RSS, retry lifetime or visual
quality. Do not retain conflicting Upscayl spatial/GPU settings for CPU.

The native read-only cpu-package-plan helper can author exact catalog pins from
a supplied existing prefix/model layout and matching ZIP. It does not create
that runtime, approve redistribution/ABI/relocation, install or publish it.

All compiler/build/tests/fmt/lint/schema engines/native/media/model/CPU/GPU/Mac/
host/CI/download/install/Homebrew/tag/release execution remains NOT RUN.
Final fresh-clone testing, whole-suite audit/polish and coordinated actual
release/installation/compatibility evidence retain their established order.
