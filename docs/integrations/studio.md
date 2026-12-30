# Plan one work with a studio preset

To inspect changed processors or compare finite output profiles, use the
[read-only refresh and rehearsal](studio-refresh.md). It has separate
inputs and never grants authority to the native operations below.

## Create a private starter

Use an existing private parent directory and a new output directory.
Select only the inputs you have. This example assumes an MP4 with AAC on
stream 1, manually timed English lyrics and a separate WAV.

~~~sh
flow studio-init --work-id demo --title "Example song" --creator "Example artist" \
  --video "$VIDEO" --video-audio aac_stream1 --manual-srt "$SRT" --language en \
  --audio "$WAV" --output-directory "$NEW_PROJECT" --format json
export PRESET="$NEW_PROJECT/studio.json" WORK="$NEW_PROJECT/work.json"
flow studio --preset "$PRESET" --work "$WORK"
~~~

For a silent video use `--video-audio no_audio`. For a lyrics-only work
select only `--manual-srt` and `--language` along with the required work ID
and output directory. If you have a reviewed processing recipe, use
`--video-configuration "$RECIPE"` in place of the import audio policy.
Add `--preparation "$MARKER"` only for a matching managed recipe.

The command creates `studio.json` and `work.json` plus a conversion profile
for selected WAV audio. It reads the generated files back, creates no run,
and refuses existing directories. Title defaults to the work ID. Language
defaults to `und` unless manual lyrics require an explicit language.
The starter selects archive only, with no assignments. Use the catalog to
assign actual members later.

For live planning, include `--installation-root "$INSTALLATION"` and
`--receipt-sha256 "$RECEIPT_SHA256"` together. For a live movie import also
include `--tools-directory "$TOOLS" --tools-version 8.0.1` after independently
checking both FFmpeg and FFprobe. This records the declared version and
observed file hashes. It never launches programs to guess a version.
Without these inputs you can preview a starter, then configure the missing
installation and tool fields. No example hashes are treated as real.

## Follow the guide

With the source build on PATH, start here and repeat after each decision.

~~~sh
flow studio --preset "$PRESET" --work "$WORK"
~~~

With no installation selected this displays expected branches only. With a
verified installation it reads current evidence. Inspect the proposed plan,
then use the displayed plan digest to prepare missing plans. Review each
plan and its trust requirements before supplying your own reviewer ID. The
guide only prints suggested commands. Each approval and provider run stays
separate. Run the guide again to see which dependent outputs are available.

After all selected branches are accepted, inspect the catalog, set
`PACKAGE` to a fresh private path and supply the displayed catalog digest.
The guide creates and verifies that package and prints the readback command.
Use `--format json` for typed stages, literal argument arrays and any
required operator values. Never evaluate report text as shell input.

From the Flow root, run `task studio:example` with Rust and Task installed.
The preview opens only two synthetic JSON documents. No media, models,
provider installation or account is required. The first Cargo build may need
to download dependencies. The equivalent command without Task is below.

~~~sh
cargo run --locked --bin flow -- project-cascade \
  --preset "$PWD/examples/publishing/studio.json" \
  --selection "$PWD/examples/publishing/work.json" --format json
~~~

[Studio settings](../../examples/publishing/studio.json) contain shared
policy. The [short work file](../../examples/publishing/work.json) selects
the exact inputs and named outputs. Keep any real documents private.

| Change to the work file | Effect |
| --- | --- |
| Keep the example | Plan a clean master, timed lyrics, an audio bundle and a logo version |
| Omit `audio` | Leave the separate audio conversion out. Keep the video's selected audio policy |
| Omit `manual_srt` | Leave lyrics out. A selected captioned variant now fails until the SRT is supplied |
| Set `variants` to `[]` | Keep the selected inputs and skip additional finishing |
| Omit `video` and clear `variants` | Allow audio, lyrics or both without rendering video |
| Supply `destinations` | Replace the preset list for local handoff review |

Select one required native variant per finishing recipe in `finishes`. Each
uses the existing [finishing settings](publishing-journeys.md). Duplicate IDs,
colliding portable members, missing dependencies and unknown effects fail
before provider selection. Absolute input paths must sit outside the private
workspace. The example cannot run tools or grant approvals.

The `flow.studio-cascade/v1` result describes expected outputs only. The
[manual pilot](publishing-presets.md) and [journey](publishing-journeys.md)
continue to support their existing documents and commands.

## Check this checkout

Run `task studio:check` on macOS or Linux with Cargo and Node 18 or newer.
This runs the rehearsal's own response tests, focused Rust tests and 18
synthetic command cases against the local debug binary. Expect nine successful
previews, seven input refusals and two missing-installation refusals.
Two additional checks exercise a synthetic handoff report and rejection
of same-size tampering. Temporary documents are removed afterwards. These
cases exercise no codecs.
Without Task, run the following commands in order.

~~~sh
node tools/test_studio_contract.mjs
cargo test --locked --lib project::studio
cargo build --locked --bin flow --target-dir "$PWD/target"
node tools/rehearse_studio.mjs "$PWD/target/debug/flow"
~~~

For the commands below, use this checkout's executable. After the local
build, `export PATH="$PWD/target/debug:$PATH"` selects it in this shell.
Set `PRESET` and `WORK` to the absolute paths of your two private documents.

## Bind the actual files

Use your retained installation's `root` and exact `receipt_sha256` in
`installation`, using the same object as the [manual preset](publishing-presets.md).
Select the correct absolute tool directories and replace all sample data.
Use canonical paths outside your output workspace. The workspace may be a
new directory under an existing parent. Keep it private to one work.

For an existing movie, choose `source.kind` of `import`, explicit
`aac_stream1` or `no_audio`, and the native assembly tools. For a source
recipe use `{"kind":"recipe","configuration":"/private/video.json"}` and
include an exact optional `preparation` marker for a managed configuration.
The audio options use [the existing Renderflow profile](../../examples/publishing/audio-options.json).
Skip the video entirely for an audio-only run.

~~~sh
flow studio-plan --preset "$PRESET" --selection "$WORK" --format json
# Inspect result.stages and set PIN to result.plan_sha256.
flow studio-prepare --preset "$PRESET" --selection "$WORK" \
  --expect-plan-sha256 "${PIN:?review the studio plan first}" --format json
~~~

A pin authorizes preparation of missing plan documents only. Each active
branch has a separate directory keyed by work ID, selected input and
configuration, cohort, provider, descriptor and resource policy. A title
or destination edit changes the handoff selection while preserving those
branch identities. A changed SRT creates a new timed-text plan. Prior
generations remain untouched. Interrupted preparation preserves its directory.
Inspect the partial work and choose a clean workspace for a fresh attempt.

Use the returned plan file with existing `flow approve` and `flow run`
commands. Accepted state requires a current native receipt and artifact
readback. Route incomplete runs through their owner recovery procedure.
Preparation creates no approvals and never invokes a provider.

## Follow a branch through finishing

The first preview lists selected video children as `awaiting_clean_master`.
Prepare the initial plans and inspect them. For one plan you have reviewed,
set `PLAN` to its absolute path and `APPROVAL` to a new file outside provider
inputs and run directories. Only run trusted local candidates.

~~~sh
flow approve --plan "$PLAN" --approved-by "$REVIEWER" \
  --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate \
  --output "$APPROVAL" --format json
flow run --plan "$PLAN" --approval "$APPROVAL" --format json
flow studio-plan --preset "$PRESET" --selection "$WORK" --format json
~~~

After source acceptance, the refreshed preview binds each selected finish to
the exact retained master. Review its new pin and repeat preparation. The
additional plans use [the finishing coordinator](finishing-variants.md).
No new plan runs automatically. A repeat with no missing work writes nothing.

| Edit | Expected new plans |
| --- | --- |
| Change only title or destination | None. Review the changed handoff separately |
| Replace a PNG and update its selected settings | Only children using that PNG |
| Change words or timing | Lyrics and captioned children after renewed native review |
| Lower a share budget | The selected share with that budget |
| Change the source bytes | The master followed by every selected child |

Use a separate native lyric review and preview when requesting burned captions.
The sidecar conversion alone grants no review. A mismatched lyric delivery
blocks finishing. The caption key includes the SRT, language and delivery
receipt. The final file must be strictly below the selected share cap.

## Inspect the accepted files

```sh
flow studio-catalog --preset "$PRESET" --selection "$WORK" --format json
```

This private report can contain paths. Look at `stages` to find missing plans,
unfinished runs or recovery steps. Only completed branches contribute to
`members`. Flow checks accepted files, IDs, roles and any exclusive share cap.
It does not discover files by globbing the workspace. A failed integrity check
stops the catalog. A legitimate partial run returns `complete: false`.

Keep the reported `catalog_sha256` with the reviewed selection. It changes if
the input documents, plans, membership or receipts change. Check
`within_package_limits` for the aggregate file and byte budgets. Neither a
complete inventory nor a matching digest certifies current quality or grants
publication rights.

## Collect a private review copy

Review every catalog member and the requested destinations. Use a complete
catalog within the configured count and byte limits (up to 512 members).
Set `CATALOG_SHA256` to that catalog's digest and `PACKAGE` to a **fresh absolute
path** under an existing canonical private directory outside the workspace.

```sh
flow studio-package --preset "$PRESET" --selection "$WORK" \
  --expect-catalog-sha256 "$CATALOG_SHA256" --output-directory "$PACKAGE" --format json
```

Flow copies each accepted member, checks the live catalog again, writes
`manifest.json` last and reads the package back. Save the returned
`manifest_sha256` separately. A collision fails without replacement. If the
command fails, preserve any partial directory and use a fresh location after
investigation. A directory by itself is never proof of success.

| Folder | What belongs there |
| --- | --- |
| `archive/` | Clean master for preservation |
| `candidates/` | Recognized video copies, audio and lyric formats for human review |
| `support/` | Other accepted outputs. Unknown extensions become `.bin` |

Folders appear only when needed. The numbered files map back to native IDs,
roles and digests in the manifest. Each finishing member also identifies the
archived master by digest. Metadata, titles, lyrics and media can be private.
Keep the entire folder private. Review each candidate before sharing.

After moving the folder, set `PACKAGE` to its new absolute path and use the
saved digest. No installation, source tree or provider is required beyond the
Flow executable for this readback.

```sh
flow studio-verify --directory "$PACKAGE" --manifest-sha256 "$MANIFEST_SHA256" --format json
```

Readback requires exact membership, including directories. Extra files such
as `.DS_Store`, links, missing members and changed bytes fail verification.
This checks integrity against your saved digest. It does not authenticate
the sender, certify loudness, repeat a visual review or grant upload rights.
Use the [pilot delivery commands](../delivery-package.md) for existing pilot
packages. The two manifest formats have independent verification commands.

## Optional HEVC copies

Put the object in [studio-hevc.json](../../examples/publishing/studio-hevc.json)
under `hevc` in the studio preset. Replace the placeholder provider file pin
with the exact trusted Renderflow executable, SHA-256 and byte count. Supply
a private, trusted directory containing ffmpeg and ffprobe. Add
`"hevc": ["software"]` to the work file, or explicitly choose `mac` for
hardware-only VideoToolbox. Omission requests no HEVC copies.

After the clean master is accepted, preview the selected member. Inspect
its provider, tools, input, settings, output and evidence paths before
supplying the reported `approval_sha256` as `HEVC_PIN`.

~~~sh
flow studio-hevc --preset "$PRESET" --selection "$WORK" --member software --format json
flow studio-hevc --preset "$PRESET" --selection "$WORK" --member software \
  --approve-sha256 "${HEVC_PIN:?review this HEVC job first}" \
  --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate --format json
~~~

The [local HEVC contract](hevc-presets.md) requires an eligible MP4 master
of at most 1 GiB. An unsupported master blocks the selected copy. Remove
that selection to package other outputs. There is no silent remux, size
guarantee or hardware fallback. Retain both the output and evidence in the
workspace. The next catalog checks both before including the copy.

## Optional read-only Optiflow inspection

Set `optiflow_executable` in the preset to the canonical absolute path of
the [pinned Optiflow release](optiflow-v0.1.1-read-only.md). Select an
explicit source directory in the work document.

```json
"inspection": { "directory": "/private/project/media", "generation": 1 }
```

Optiflow reads **the entire directory**, including unselected files.
Keep the workspace, studio documents, tools, package and private records
outside it. The directory must contain a selected input. Omit `inspection`
to skip this branch. Planning checks release bytes without launching it.

Use `studio-prepare` with the reviewed pin as usual. For the resulting
`inspection-plan.json`, use the released command approval below. Inspect
the directory scope before acknowledging trusted local execution.

~~~sh
flow approve --plan "$PLAN" --approved-by "$REVIEWER" \
  --acknowledge-trusted-unconfined --output "$APPROVAL" --format json
flow run --plan "$PLAN" --approval "$APPROVAL" --format json
~~~

The catalog requires complete inspection evidence if selected. It shows a
retained duplicate-byte estimate, never a deletion instruction or a claim of
space saved. Private scan records stay outside the package. A selected input
change creates a new branch. Increment `generation` for a fresh scan when
other files in the directory change. Receipt readback cannot certify the
current contents of unselected files.

## Credits, artwork and destinations

The optional [handoff example](../../examples/publishing/studio-handoff.json)
goes under `handoff` in the **work** file. It assumes
`"destinations": ["archive", "tiktok"]` and the selected logo variant.
Replace example text and pins. To omit artwork, omit both `artwork` and its
assignment. The example is a fragment, never a third required input.

1. Set creators, description, tags and per-destination text. Keep credentials
   and account access outside these documents.
2. Use the stage and artifact ID from `studio-catalog` for each chosen file.
   Supply a unique short `id` for subsequent quality checks. List multiple
   destinations on the same assignment when appropriate. Unassigned files
   remain private. Only the archive can receive a clean master.
3. Pin optional PNG, JPEG or WebP artwork up to 64 MiB. Flow checks the bytes
   and retains the operator-supplied cover without claiming image validation
   or creative review. Check dimensions, content and rights separately.
4. Reopen the catalog and review its new digest before packaging. Metadata
   changes do not alter the input or finishing plans.

Packages with handoff fields use `flow.studio-package/v2` and carry the
metadata in `manifest.json`. Other packages keep v1. The manifest omits
the source locator of the cover. Treat the text and all files as private.

## Get a publishing checklist

For a v2 folder run the following from a checkout with the matching Flow
build on PATH. The digest is the one saved separately at package creation.

~~~sh
task studio:report PACKAGE="$PACKAGE" MANIFEST_SHA256="$MANIFEST_SHA256"
~~~

The direct command returns **exit 9** for a valid report with manual actions
pending. The Task shortcut recognizes this specific outcome. All other
outcomes require investigation. The direct command can also save a private
JSON report at a fresh absolute path outside the package and owner evidence.

~~~sh
flow studio-report --directory "$PACKAGE" --manifest-sha256 "$MANIFEST_SHA256" \
  --output "$REPORT" --format json
~~~

To include historical [audio measurements](../audio-readiness.md) supply
both `--audio-summary "$AUDIO_SUMMARY"` and
`--audio-summary-sha256 "$AUDIO_SUMMARY_SHA256"`. Use the raw summary file,
with its own retained digest. Omission keeps policy selection on the checklist.

For each destination the report lists assigned package-relative files,
selected text, recorded audio and remaining actions. Shared credits,
description, tags and human reviews appear once. Keep unassigned files
private. The report omits automatic source and tool locators. Your text
can still contain private information. Read the [coverage rules](../publishing-readiness.md#studio-destination-coverage)
before treating any file as a candidate for manual upload. Report creation
does not perform fresh QC, change the package or contact a platform.

### Progress and interrupted preparation

Re-run `flow studio --preset "$PRESET" --work "$WORK"` to count accepted
stages. Counts describe retained evidence, so an expensive encode and a
small subtitle conversion each count once. A successful inspection can
still report `needs_attention`. Check the phase and individual stages.

If a preparation stopped before its final document, inspect the indicated
directory. Only an empty directory or known regular intermediate files
qualify. With the current plan digest and the exact interrupted stage ID,
write a fresh work document alongside the original.

```sh
flow studio-recover --preset "$PRESET" --work "$WORK" --stage "$STAGE" \
  --expect-plan-sha256 "$PLAN_SHA256" --output "$NEW_WORK"
flow studio --preset "$PRESET" --work "$NEW_WORK"
```

The new document records the previous branch digest in `retries`. Review
the refreshed plan before preparing. Unrelated accepted stages keep their
keys. Keep both work documents and all prior directories. For another
interruption, start from the newest document and use a new output path.
Serialize operations on the same workspace.

A retained run, approval, link or unexpected file in a partial directory
blocks this shortcut. A present final document still has to validate.
For a run awaiting recovery, inspect the suggested `flow status` command
and use only the owner's recovery procedure. An incomplete HEVC export
requires separate inspection. Recovery never executes a provider, edits
an old attempt or grants approval.

### Rehearse before using a private song

Use Node 18+, a local Rust toolchain, Task and reviewed FFmpeg binaries.
Choose a canonical directory containing real executable files for
`ffmpeg` and `ffprobe`. For Homebrew, resolve the formula's versioned bin
directory first. Use a fresh output directory with an existing parent.
FFmpeg needs lavfi, libx264 and AAC. This exercise generates a two-second
test pattern with a test tone, a separate WAV and two manual SRT cues.

```sh
task studio:check
task studio:rehearse TOOLS="$TOOLS" OUTPUT="$PWD/target/studio-preview"
```

The default runs the selected local FFmpeg tools and previews three Studio
stages without invoking a Flow provider. Check `summary.json` for three
planned and zero accepted stages. Nothing is published.

For a complete local **synthetic** run, first verify a separate candidate
installation and its trusted receipt. It must offer one implemented
Aniflow `source-video-import-v1` row and one Renderflow
`canonical-build-v1` row for this target, with support for the selected
lyrics and audio formats. A recipe-only installation cannot pass this
check. Use FFmpeg and FFprobe 8.0.1. Both acknowledgements below authorize
real local, unconfined execution of those candidate binaries on generated
inputs. Use only tools you trust and an isolated private location.

```sh
node tools/rehearse_studio_media.mjs --execute-synthetic \
  "$PWD/target/debug/flow" "$TOOLS" "$PWD/target/studio-live" \
  "$INSTALLATION" "$RECEIPT_SHA256" \
  --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate
```

The runner simulates one interrupted preparation, checks branch isolation,
binds each approval to an exact generated source, and checks acceptance
after every run. It assigns the imported master, captions and audio to
Archive. It requires a new catalog digest with unchanged media, moves the
package, verifies its membership and bytes, and expects a partial review
report (exit 9). Check `summary.json`, `review.json` and `moved-package/`.
A report still needs operator review. It grants no platform approval or
release qualification. Retain partial output on failure. Each invocation
requires a new directory and takes no personal media arguments.
