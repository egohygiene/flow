# From two documents to a publishing folder

**First milestone** · Hand a creator a private, verified folder containing the
chosen video, optional sidecars and artwork, destination metadata, a list of
missing decisions and a manifest. The creator can post it manually. No account
access is needed to reach this milestone.

This is a proposed integration path for [the roadmap](../../ROADMAP.md).
Commands marked **source** require the matching checkouts. They have separate
host and release requirements. **Proposed** interfaces have no executable
contract yet. Neither issue counts nor a clean pull request establishes readiness.

## What the creator supplies

| Reusable studio preset | Per-work selection | Flow derives or checks |
| --- | --- | --- |
| Installed tool identities, limits and offline policy | Work ID, language, immutable input and new workspace | Exact provider rows, source identity and storage needs |
| Default output roles, branding and caption style | Selected roles, manual SRT and permitted font or image when required | Only selected branches, missing inputs and reviews |
| Quality settings and share ceiling | Finished video or explicit upscale request, optional separate audio | Retained clean master, derivatives and final byte checks |
| Destination profiles and optional proof policy | Selected destinations, reviewed metadata and artwork | Private package, outstanding decisions and handoff record |

**Proposed example** · A normal release chooses a retained clean video, a
branded captioned copy and a small share. Removing the share role removes its
encode. Removing the SRT while a caption role remains selected blocks that role
and explains the missing input. Adding an unrelated file to a folder does nothing.
Program paths, arbitrary shell commands and credentials do not come from work
documents. Explicit overrides replace a whole setting. The resolved preview
shows what changed.

## Inspect a studio selection

The [studio example](studio.md) projects video, manual lyrics, audio and
named variants from one pair of documents. It needs no installed provider
for the dependency preview.

The studio route now has a source implementation through private copy and
readback. Start with `task studio:example`, then run `task studio:check`.
With an actual retained installation, use `studio-plan` and pin its result
for `studio-prepare`. Review and run each selected plan separately. Repeat
after the master completes. Inspect `studio-catalog`, package against its
digest with `studio-package` and keep the resulting digest for `studio-verify`.

This route selects new work using existing native settings. It does not
import an arbitrary prior pilot workspace. Select [optional HEVC copies](studio.md#optional-hevc-copies) and
[read-only Optiflow inspection](studio.md#optional-read-only-optiflow-inspection)
explicitly. Add [credits, artwork and assignments](studio.md#credits-artwork-and-destinations)
for a v2 handoff. A verified v2 folder can now feed the audio setup and
publishing readiness commands. Use [the checklist](studio.md#get-a-publishing-checklist)
to see assigned files, missing decisions and recorded audio in one place.
Real host checks, creative approval and manual submission remain separate.

## Inspect the two source paths today

From a Flow build containing [#196](https://github.com/egohygiene/flow/pull/196),
choose **one matching pair**. The templates contain placeholders. Fill them with
your actual retained installation and selected inputs. A real installation
receipt must come from the installation owner. Use the offline Rust tests
below if no such installation exists.

| Pair | What selects the outputs | What still needs a bridge |
| --- | --- | --- |
| [Manual-SRT preset](publishing-presets.md) and selection v1 or v2 | Video and supplied SRT, plus a Renderflow audio branch only with audio and its options | Does not request all branded or upscale variants |
| [Journey preset and selection](publishing-journeys.md) | An existing import or source plan and 1–16 explicit finishing members | Still requires a native source plan and full settings. Needs a common delivery catalog with the manual path |

~~~sh
flow project-cascade --preset "$PRESET" --selection "$WORK" --format json
~~~

Inspect `result.steps`, `required_artifacts`, `requested_destinations` and
`before_handoff`. This first command reads just the two documents. It cannot
judge whether files, licenses, devices, reviews or tools are usable. Once the
selection looks right, resolve to a new file and inspect the real project.

~~~sh
flow project-resolve --preset "$PRESET" --selection "$WORK" --output "$PROJECT" --format json
flow project-preview --project "$PROJECT" --format json
~~~

The resolution's `result.resolution.project_sha256` must match the cascade's
`result.project_sha256`. Preserve the selected document hashes separately.
Follow the selected owner's preparation and approval steps. The two projects
cannot yet be combined by passing one family's record to the other.

## Target cascade

```mermaid
flowchart TD
    A[Preset + selection] --> B[Resolve and check local inputs]
    B --> C[Aniflow import or selected upscale]
    B --> D[Renderflow manual lyrics or audio targets]
    B --> E[Optional read-only Optiflow inspection]
    C --> F[Accepted clean master]
    F --> G[Aniflow selected variants]
    F --> H[Optional Renderflow whole-file HEVC]
    D --> I[Private artifact catalog]
    E --> I
    F --> I
    G --> I
    H --> I
    I --> J[Select exact files and metadata]
    J --> K[Verify package and final media]
    K --> L[Human review of exact package]
    L --> M[Manual handoff]
    L -. independent authorization .-> N[Future destination adapter]
```

The diagram shows optional paths across both families. A captioned render also
requires a reviewed manual timing and font preview. An import can bypass neural
processing. Each lossy variant starts from an accepted master unless an explicit
compatible dependency is reviewed. A share never quietly consumes another share.

## Implementation order and evidence

| Order | Work and current boundary | Exit evidence |
| --- | --- | --- |
| 1 | **Prove local tools.** Exercise [Optiflow checks](https://github.com/egohygiene/optiflow/pull/293), [Aniflow checks](https://github.com/egohygiene/aniflow/pull/369) and [HEVC](hevc-presets.md) independently. | Keep exact binaries, host, commands, measured times, file counts, sizes, test logs and refusals. Distinguish synthetic contracts from real encoder, GPU and display tests. |
| 2 | **Finish #192.** Exercise [the one-step export](https://github.com/egohygiene/flow/pull/195) and [temporary rehearsal](https://github.com/egohygiene/flow/pull/197). Exercise [explicit chains](hevc-presets.md#execute-explicit-dependencies) with changed and missing parent receipts. | Both AAC and silent clips decode. A wrong pin, odd size, incompatible stream, unsupported encoder, collision or interruption never overwrites a source. Record software and real VideoToolbox separately. |
| 3 | **Prove the studio route.** Run the [two-document guide](studio.md) against a real installation. Exercise import and recipe inputs separately. Compare the retained source and all accepted children with the catalog. | A finished video works without models. A selected upscale follows [managed preparation](managed-source-preparation.md) and [preflight](upscale-preflight.md). The catalog carries producer, role, parent hashes, byte count, output digest, native receipt and required status. No invented downstream pins. |
| 4 | **Prove selective processing.** Bind captioned, branded, share and optional HEVC siblings. Preserve optional [read-only inspection](optiflow-v0.1.1-read-only.md), artwork and reviewed text. | Requested outputs agree with observed members. A missing required member blocks delivery. A failed optional one is visible with a retry action. Rerun and interrupt at every stage. |
| 5 | **Prove the handoff.** Exercise the verified studio handoff with [delivery](../delivery-package.md), [audio checks](../audio-readiness.md) and [publishing readiness](../publishing-readiness.md). | Verify the copied bytes again after moving the folder. Check dimensions, stream inventory, duration, captions, final loudness, true peak, clipping and destination-specific tolerances. Measure the final share after all edits. It must be strictly below 105,000,000 bytes or the smaller chosen ceiling. |
| 6 | **Rehearse with the creator.** Use an authorized short sample on a real Mac, then one complete work. Inspect proposed registration, disk budget, models and font permissions before acquisition. | Compare original and processed samples, sync, visual quality, words, credit, artwork and final metadata. Record actual review decisions. Verify stop, resume, no-clobber and final manual handoff. |
| 7 | **Close suite acceptance.** Reconcile the [retained requirements](../work/88/source-reconciliation-20261215/README.md), audit the repositories, repair findings and rerun the affected checks. | Account for deferred observability, shared contracts, restoration, real storage and cross-volume recovery, and each remaining owner decision. The publishing pilot alone cannot close [#88](https://github.com/egohygiene/flow/issues/88). |
| 8 | **Release and install.** Use [requested coverage](release-coverage.md), [cohorts](release-cohorts.md) and the [Homebrew handoff](homebrew-upscale.md). | Verify native archives, checksums, provenance, tags and release assets per supported host. Exercise clean install, upgrade, rollback and uninstall. Test the released tools together on a clean Mac. Record untested or unavailable rows explicitly. |

## Rerun just what changed

This is the proposed acceptance table for dependency tracking. Cache keys use
exact input bytes, relevant settings, provider identities and owner versions.
Only a current receipt and fresh output readback permit reuse.

| Change | Recompute or review | Keep if still current |
| --- | --- | --- |
| Video source, model, scale or reconstruction | Master, all video descendants, QC and delivery | Unchanged independent lyrics and audio |
| Manual SRT content or timing | Text derivatives, lyric review, captioned children and their QC | Clean master and uncaptioned media |
| Font, styling or watermark asset | Affected styled or branded children, review and QC | Unrelated text, clean and unbranded siblings |
| Share ceiling or HEVC preset | That target and its dependent checks | Master and unrelated encodes |
| Audio, gain, mux or embedded metadata | Every affected final byte stream, loudness, true peak and package | Independent video-only intermediates |
| External copy, destination or artwork | Affected catalog entries, package manifest, policy comparison and approvals | Media with identical bytes and still-valid owner measurements |

## Publishing hooks and remaining decisions

1. **After acceptance**, append a private artifact record. Only a current owner
   receipt can unblock a child. A dry run or process exit cannot do so.
2. **Before packaging**, check the complete required set, copy only selected
   members and verify digests. Keep diagnostics, source paths, credentials and
   private analysis outside the deliverable. Optional proof generation, signing
   and network timestamping each require explicit selection and authority.
3. **Before handoff**, compare the exact manifest with dated destination rules,
   current final-file QC and review receipts. Treat unknowns as outstanding.
   Offer a local folder and paste-ready metadata even without an online adapter.
4. **On an explicitly authorized submission**, bind destination, account,
   manifest hash and operation to one durable request ID. Record intent before
   sending. Save the returned remote ID and URL separately. On an uncertain
   timeout, reconcile remote state before retrying. Never repost a completed
   request. No automatic uploads or arbitrary user shell hooks exist today.

## Start the evidence run

Use trusted sibling checkouts at the selected draft heads. These local commands
are verification targets. Keep failures and skipped checks in the run record.
Use the linked guides for tool versions, environments and disposable directories.

~~~sh
(cd ../optiflow && task media:verify:benchmark)
(cd ../renderflow && cargo test --locked -p renderflow --lib hevc)
cargo test --locked --lib command::ffmpeg_
cargo test --locked --lib project::cascade
task studio:check
node --test tools/test_hevc_rehearsal.mjs
~~~

Continue with [the two actual export cases](hevc-presets.md#rehearse-the-product-commands-on-temporary-files)
and [Aniflow's generated media and QC check](https://github.com/egohygiene/aniflow/pull/369).
The first Mac run should follow the [existing Mac walkthrough](passionate-mac-walkthrough.md).
Homebrew installation and one-command publishing are goals until the corresponding
release and handoff rows have evidence.
