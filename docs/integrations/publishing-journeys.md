# One source and finishing configuration

Source draft under [#88](https://github.com/egohygiene/flow/issues/88).
All compiler/build/test/native/media/install/CI/release controls are **NOT RUN**.

`flow.publishing-journey/v1` combines an existing ordinary source/import native
plan and complete explicit finishing settings. It covers accepted existing-video
import or managed source/upscale preparation without requiring upscaling for an
already accepted video. It retains original inputs and independent native owners.
The older `flow.publishing-project/v1` manual-SRT pilot is unchanged.

## Fixed phases

1. Prepare the source through existing import or managed upscale owners. Embed
   that ordinary `flow.native-plan/v1` as `source`; for an upscale journey use
   its existing `native` plan after managed preparation. Dependency preparation
   and its own approval stay with those owners.
2. Resolve a reusable preset plus work selection into one project. Preview reads
   exact selected files/installation and shows whether the source is accepted.
3. Export the embedded source plan, review/approve it and use existing native
   run/status/resume. Completed source work is reused by its exact current plan.
4. Prepare finishing after source acceptance. The project observes the unique
   retained clean master/original, binds those native ids/locators and writes a
   fresh private configuration, finishing plan and digest-bound record.
5. Review/approve the new finishing plan separately. Existing run/status/resume
   and [finishing variant acceptance](finishing-variants.md) own this phase.
   Final audio/creative/release review remains separate.

No next-stage file hash, review or approval is guessed before it exists.
No new runtime workflow engine is used.

## Configuration

See [project schema](../../schemas/publishing-journey-v1.schema.json),
[preset schema](../../schemas/publishing-journey-preset-v1.schema.json) and
[selection schema](../../schemas/publishing-journey-selection-v1.schema.json).

The reusable preset contains installation, complete native finishing settings,
optional exact row selection, explicit tool directories and Flow limits.
The selection contains work metadata, embedded source plan, optional exact manual
SRT pin, fresh publishing workspace and optional whole finishing-settings override.
The source and finishing must use the same exact installed Aniflow artifact,
descriptor and cohort; provider substitution is refused.

`examples/publishing/journey-preset.json.in` is an **inert synthetic logo-only
starting point** copied from the native v6 example. Its paths/hashes and pending
installation digest must be replaced with observed selections. It is not runtime,
license, source acceptance, native QC or release evidence. No current work is
claimed to be reviewed by that example. Full native settings must be materialized;
this adapter does not invent defaults. Use the native version matching your
requested combination: clean, text/PNG branding, reviewed captions and/or share.

Only requested variants are generated. For share selections the explicit
exclusive cap must be at most `105000000` bytes; actual native accepted final-file
bytes must be smaller. Clean archival master remains retained input.
Caption variants require an exact manually supplied SRT and genuine native lyric
delivery plus preview/declaration. Project preparation correlates the SRT input
digest; native owners independently validate those records. No recognition,
automatic timing or fabricated approval is added. Without captions use
`manual_srt: null`, `captions: null`, `caption_review: null`.

## Inspect the cascade before creating a workspace

Once you have filled the preset and work documents, run either command.

~~~sh
flow project-cascade --preset /private/preset.json --selection /private/song.json --format json
task project:cascade PRESET=/private/preset.json SELECTION=/private/song.json
~~~

The command reads those two files only. The `flow.publishing-cascade/v1`
result identifies their bytes, the effective project, required artifacts,
selected inputs and pending reviews. It works with both the journey and
[manual-SRT preset](publishing-presets.md) formats. Use the right pair.
Expected output paths are relative members. Keep the preview private.

In the manual-SRT project, selecting audio adds a Renderflow audio bundle.
In the journey, selecting a captioned share adds manual SRT, caption review
and the exclusive byte limit to that child of the clean master. A logo-only
sibling keeps its own inputs. No variant is selected implicitly. Empty choices,
colliding delivery paths and ambiguous brand inputs stop the preview.
Only the native owners can validate media, model settings and review evidence.
An optional member can be omitted from a package only with its status visible.

Compare `result.project_sha256` with the resolution's project hash before
continuing. A changed digest calls for a new preview. The dependency list
does not execute any command or authorize any destination. Use
`cargo test --locked --lib project::cascade` for the synthetic controls.

## Commands for later local verification

These are source-authored instructions and were **not executed**:

```sh
flow project-resolve --preset /private/preset.json --selection /private/song.json --output /private/project.json --format json
flow project-preview --project /private/project.json --format json
flow project-source-plan --project /private/project.json --output /private/source-plan.json --format json
flow approve --plan /private/source-plan.json --approved-by szmyty --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate --output /private/source-approval.json --format json
flow run --plan /private/source-plan.json --approval /private/source-approval.json --format json
flow project-prepare --project /private/project.json --format json
```

Preparation reports `finishing_plan`, `workspace` and `record_sha256`.
Use the existing `flow approve` and `flow run` with that exact finishing plan
and a new approval. `flow project-status --workspace <absolute workspace>
--record-sha256 <observed record digest> --format json` reobserves the saved
project/parent/configuration/plan and retained finishing state without launching
a provider or refreshing native QC. Native recovery still names its exact
retained native run. A failed preparation keeps its partial directory and requires
a new workspace; it never overwrites or adopts an older bundle.

Release-qualified execution uses the existing independent released-evidence
boundary. These commands acknowledge source-candidate execution only; the project
does not install or qualify a provider, publish, sign or issue OTS proofs.
