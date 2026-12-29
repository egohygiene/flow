# Reusable manual-SRT publishing presets

Relates to #78. Reuse explicit installed-provider/configuration settings across
Akashic, Dingus and Exist while selecting each project's video, manual lyrics,
optional audio, metadata and workspace separately. This is configuration
materialization over the existing project/native owners, not another workflow
engine or permission to process/publish those works.

Start with `examples/publishing/preset.json.in` and `selection.json.in`. They
contain placeholder paths and an intentionally unfilled installation digest;
replace them with your exact retained installation and selected local paths.
Do not invent an installation/release or copy a synthetic test digest.

```bash
flow project-resolve --preset /private/manual-amv.json --selection /private/akashic-selection.json --output /private/new-akashic-project.json --format json
task project:resolve PRESET=/private/manual-amv.json SELECTION=/private/akashic-selection.json OUTPUT=/private/new-akashic-project.json
flow project-preview --project /private/new-akashic-project.json --format json
```

Before writing, use [the read-only dependency preview](publishing-journeys.md#inspect-the-cascade-before-creating-a-workspace)
with the same preset and selection. It shows which branches are selected and
leaves all media, installations, approvals and remote destinations untouched.

Resolution writes a fresh ordinary `flow.publishing-project/v1` file and reports
the exact file pin plus semantic preset/selection/effective-project identities.
It reads no media, inspects no provider and creates no approval. Preview and
later explicit preparation obtain current source/provider pins through their
existing owners. Execution, recovery and human review stay separate.

The selection must supply video, manually supplied SRT, metadata and workspace;
audio is explicitly optional. It may replace `destinations`, `rows` or
`video_configuration`. Each override replaces that whole named value. For
example, a supplied `rows` object with `timed_text: null` does not inherit a
hidden preset row. No arbitrary deep merge, automatic lyric detection,
normalization, watermarking, model download, signing or upload is introduced.
Effective configuration changes produce a different project identity; formatting
changes alone are not a new semantic configuration. Retain the reported
resolution when reviewing how a project was assembled.

Three meaningful resolution/refusal regressions are authored, uncompiled/unrun.
No tests/builds/dependencies/validators, product CLI/SDK, native/provider/media,
model or CI execution ran. #78 retains its real released orchestration,
selection/quality/recovery and human-review acceptance. Flow #88 stays last.

## Per-project limits (selection v2)

The unchanged v1 selection inherits the preset's complete native limits. V2
wraps that exact v1 selection and optionally replaces the whole limits record:

```json
{
  "schema_version": "flow.publishing-project-selection/v2",
  "selection": {
    "schema_version": "flow.publishing-project-selection/v1",
    "metadata": {"work_id": "synthetic", "title": "Synthetic example", "language": "en"},
    "video": {"encoding": "utf8", "value": "/synthetic/source.mp4"},
    "manual_srt": {"encoding": "utf8", "value": "/synthetic/manual.srt"},
    "workspace": {"encoding": "utf8", "value": "/synthetic/new-project"}
  },
  "limits": {
    "timeout_ms": 300000,
    "max_input_bytes": 1073741824,
    "max_output_bytes": 1073741824,
    "max_total_output_bytes": 2147483648,
    "max_artifacts": 64
  }
}
```

Use the same `flow project-resolve` command and SDK
`project::preset::resolve_selection` for either input version. Typed callers
can use `SelectionV2` and `resolve_v2`. All paths above are synthetic; they
are not installation or media evidence.

Omit `limits` to inherit. A present value must be a complete non-null object;
partial records, positional arrays, unknown fields and invalid bounds refuse.
The existing native validator owns bounds and the total/per-artifact relation.
This is a complete override within those supported bounds, not a tightening-only
policy or an arbitrary deep merge.

The ordinary effective project remains v1. V2 resolution and command data
identify themselves as v2; v1 inputs retain their exact result shape/bytes.
The resolution records whether limits were inherited or overridden. Actual
effective-limit changes alter project identity and must be freshly prepared
and approved through existing owners. Selection provenance changes even when
an explicit override happens to equal inherited limits; effective project
identity then stays equal. No file/media inspection, resource reservation,
provider invocation, approval generation or new execution authority is added.

Six additional pure controls are authored; all executable checks remain
**NOT RUN** for this source checkpoint. Broader #78 and final #88 criteria stay open.
