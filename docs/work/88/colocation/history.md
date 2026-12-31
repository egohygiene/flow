# Source histories outside main

[Migration checkpoint](../CHECKPOINT.md) · [Replay a private backup](README.md#rehearse-in-one-command)

This December 31 review covers Flow through [#253](https://github.com/egohygiene/flow/commit/90357168f55755f6627f6ef0320227490c6ea031)
and the three component revisions in [sources.json](sources.json). At that
point the suite had 689 heads including the four main branches. No branch
was deleted. Keep the full mirrors, bundles and capture receipts private.

| Source | Commits reachable from main | Other heads in main history | Merged PR head | Same tree in main history | Distinct tree |
| --- | ---: | ---: | ---: | ---: | ---: |
| Flow | 444 | 171 | 0 | 0 | 1 |
| Renderflow | 815 | 111 | 0 | 2 | 3 |
| Optiflow | 573 | 128 | 9 | 23 | 1 |
| Aniflow | 741 | 233 | 2 | 0 | 1 |

For every non-default branch, compare its commit to main's full ancestry.
For a tip outside that ancestry, first look for an exact head and branch
on a merged PR with its merge commit in main. Otherwise compare the root
tree with all historical main trees. A matching tree can have different
parents and authors. Preserve all **42** commits outside main. The nine
new Flow review heads and the new default branch account for all changes
to the earlier ref inventory through #244.

## Six distinct trees

Compare each branch with its own merge base. Then compare each changed
path with the current main tree by mode and object ID. The counts below
measure exact matches at that path. A mismatch alone says nothing about
whether a later implementation meets a requirement.

| Tip | Exact paths / changed paths | Disposition |
| --- | ---: | --- |
| [Flow #62](https://github.com/egohygiene/flow/commit/7bbe3a0ba272c416b11896182270457519e57339) | 1 / 9 | Keep the old handoff as history. Use the [later acceptance record](../../62/ACCEPTANCE-CLOSEOUT-20261115.md) for the showcase. |
| [Renderflow #531](https://github.com/egohygiene/renderflow/commit/fd9e9e886cbd31994ca309fbf8a67a95799fe0e7) | 3 / 5 | Admission, serialization and shape tests match. Retain the later [SVG module](https://github.com/egohygiene/renderflow/blob/9450a0c033228706e90470aaa7586cdc9d1e45c7/crates/renderflow-core/src/image/svg/mod.rs) and model. |
| [Renderflow #532](https://github.com/egohygiene/renderflow/commit/16eeeaaa10645541dee73e5f7f8508f2d41df2a5) | 3 / 15 | The detached preparation note predates the integrated [viewport code](https://github.com/egohygiene/renderflow/blob/9450a0c033228706e90470aaa7586cdc9d1e45c7/crates/renderflow-core/src/image/svg/viewport.rs) and its tests. Carry forward native qualification. |
| [Renderflow #400](https://github.com/egohygiene/renderflow/commit/e228c4cd52030e98fd1b36f89978f5ea97680c04) | 0 / 4 | An earlier guidance module has a different path. Review the current [magazine candidate owner](https://github.com/egohygiene/renderflow/blob/9450a0c033228706e90470aaa7586cdc9d1e45c7/crates/renderflow-core/src/publication/magazine.rs) before porting any missing behavior. |
| [Optiflow #231](https://github.com/egohygiene/optiflow/commit/064cfabf5c51c841eb5efb15a3444e83ecbe7887) | 1 / 5 | The lock record matches. Follow the current [SVG validation ledger](https://github.com/egohygiene/optiflow/blob/d0cc0b2e9e0f060ec5f90475d4571290c9fee915/docs/work/231/VALIDATION.md) for outstanding checks. |
| [Aniflow source archive](https://github.com/egohygiene/aniflow/commit/16aa7cec698a6de2c6e7945a751400d65e797c89) | 0 / 9 | Preserve separately as reference material. The [reconciliation record](https://github.com/egohygiene/aniflow/blob/7fb0d49716add7d8ae4d38a930b641377466e64a/docs/source-intake/2026-11-13/228-reconciliation.json) refers to this exact commit. Keep the archived scripts out of the product tree. |

The Aniflow archive manifest's SHA-256 matched the reconciliation record.
All seven referenced files matched their recorded Git blob IDs, lengths
and SHA-256 values (105,159 bytes altogether). Only public Git data and
text bytes were read. No archived program was run or licensed for reuse
by this check. Preserve the archive's original owner and links at cutover.

## What to inspect after replay

Read each `reports[].retained_history` entry in `restore.json`. Expected
reachable totals in suite order are **1, 5, 33, 3** with empty `missing`
lists. The verifier walks `git rev-list --branches --tags` after restoring
the refs and checking connectivity. This also catches a commit omitted
from the new backup when an older branch has since moved. A renamed ref
or a new descendant can still retain the commit.

If any ID is missing, keep older backups and locate a mirror or bundle
that still reaches it before any cleanup. A changed ref inventory permits
the pinned local exercise only. Do not infer preservation from an equal
working tree, a closed PR or a successful import. Only the four pinned
source histories enter the local import. Retain the backups independently.

The branch checks used GitHub commit pages, refs, closed PR metadata,
merge bases and complete recursive trees. Live branch targets contained
all 42 IDs. Removing each ID independently from simulated listings produced
the matching missing ID. This is preflight evidence. A real bundle restore
and cutover review are still required.
