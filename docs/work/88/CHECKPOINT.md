# Flow migration checkpoint

**Phase B · preserve and rehearse.** The current writable sources are the
four repositories below. Next, take fresh private mirrors, compare all branch
and tag tips, and [verify independent restores](colocation/README.md#verify-four-self-contained-branch-and-tag-bundles)
with `task suite:restore:verify` before any cleanup. Re-query
open work and reconcile this review stack before choosing final import pins.
The December 30, 2026 snapshot deliberately predates its own commit.

[Suite owner #88](https://github.com/egohygiene/flow/issues/88) ·
[ordered migration checklist](https://github.com/egohygiene/flow/issues/88#issuecomment-8233848828) ·
[FFmpeg #192](https://github.com/egohygiene/flow/issues/192)

## Resume here

| Writable source at capture | Proposed location within `incomprisllc/flow` | Branches including main | Tags | Releases |
| --- | --- | ---: | ---: | ---: |
| [Flow](https://github.com/egohygiene/flow/tree/d2b16654777e042c08292124a9642ed7044c9f19) | `.` | 157 | 0 | 0 |
| [Renderflow](https://github.com/egohygiene/renderflow/tree/9450a0c033228706e90470aaa7586cdc9d1e45c7) | `projects/renderflow` | 117 | 1 | 0 |
| [Optiflow](https://github.com/egohygiene/optiflow/tree/d0cc0b2e9e0f060ec5f90475d4571290c9fee915) | `projects/optiflow` | 162 | 2 | 2 |
| [Aniflow](https://github.com/egohygiene/aniflow/tree/7fb0d49716add7d8ae4d38a930b641377466e64a) | `projects/aniflow` | 237 | 0 | 0 |

The [inventory](colocation/sources.json) pins repository IDs, commits, trees,
licenses, build roots, lockfiles, workflows, release assets and known failures.
The ref digest is SHA-256 of the UTF-8 lines `<full ref> <object id>\n` for
all advertised heads and tags, sorted by full ref in byte order. Use the
annotated tag object itself. The peeled commit is recorded independently.

- **A · Current work.** Flow #225–229, Renderflow #552–557 and Flow #230–237
  merged. All four PR queues were empty at capture. The HEVC checks and
  [native trials](../192/README.md) remain open. Keep [Studio refresh](studio-refresh.md),
  temporal continuity, final variant evidence, fault tests, real provider
  installs and release qualification on #88. Carry the [prior requirements](source-reconciliation-20261215/README.md)
  and their evidence forward, including administratively closed items.
- **B · Recovery.** Of 669 non-default branches, 627 tips were in main history
  and 11 more matched merged PR heads. Recheck these before cleanup. Keep
  25 other history tips with equivalent trees and six distinct trees for
  separate review. Preserve Identity's pinned commit separately. Back up
  GitHub issues, comments, PR references, releases and assets independently.
  A branch count or checksum cannot restore any files.
- **C · Architecture.** Review [ADR-0022](../../architecture/governance/proposals/ADR-0022-source-colocation.md)
  and the Identity gitlink exception. ADR-0004 still governs active work.
  Keep each tool's libraries, CLI, validation and build ownership intact.
- **D · Import.** Freeze writes briefly, refresh the pins and record any
  intervening changes. On a migration branch, graft each complete project
  tree under its prefix. Keep original commits reachable as merge parents
  where supported. Compare every path, mode, type and object before separate
  commits for root submodule registration, path fixes or packaging.
  Run `task suite:layout:smoke` on synthetic repositories first. Use
  [the isolated checkout task](colocation/README.md#create-an-isolated-checkout)
  for a private rehearsal after backup verification. Never publish that copy.
  [Check the four-parent import](colocation/README.md#check-a-mechanical-import)
  with `task suite:layout:verify` and run frozen Cargo metadata in that
  candidate. Check Renderflow's compiler separately from Flow's root pin.
  Preserve licenses, fixtures, branding, documentation and local guidance.
  Exclude untracked files, caches, generated build outputs, secrets and
  machine-specific state. Stop for review if any appear in tracked sources.
- **E · Entry point.** Prove all four independent builds, standalone CLIs
  and one root selection. Use [the standalone build task](colocation/README.md#exercise-standalone-builds)
  for trusted code and cached dependencies. Rehearse [one HEVC route](../192/README.md#rehearse-a-single-checkout-candidate)
  with the checked-out tools on generated clips. Extend typed profiles
  and record effective native
  settings and their origins. Keep private inputs outside the checkout.
- **F–G · Hosting.** Verify name availability, team and app access, visibility,
  remotes, package URLs, tag namespaces, release assets, workflow permissions,
  Pages, links and redirects. Prefer transferring the existing Flow repository.
  Check a fresh clone and restore before switching writes. Record the exact
  canonical revision and paths here. Only then map outstanding work, post
  migration notices and archive predecessors. Keep their history accessible.
  If verification fails, leave the old owners active. After cutover, freeze
  writes and preserve any new changes before reversing remotes and ownership.
  Never let both copies accept independent changes.
- **H · Pilot.** Use one authorized selection in the existing private Desk.
  Reconcile actual master versions and publication history first. Inspect,
  plan, prepare, validate, interrupt, resume, recheck unaffected results and
  export evidence. Keep a clean original and review missing items, retained
  bytes and peak workspace. Record observed publication separately in the
  authorized catalog. Keep private media, credentials and evidence out of
  public issues. Beacon and the wider business repositories stay separate.

## Evidence and limits

GitHub reads checked branch heads, issues, PRs, tags, release metadata, recent
workflow failures and complete recursive trees. The [layout comparator](colocation/README.md)
ran in isolated V8 on those entries. It matched 4,937 paths, 65,988,947
logical bytes, 24 executables and one gitlink. The fourteen HEVC merges
had zero observed Actions runs. In isolated V8, 32 ref assertions passed
and the ref comparator reproduced the four digests from 673 heads and
three tag objects. In-memory checks passed 19 package and compiler,
17 projection and 18 candidate assertions. A simulated Git adapter exercised
three success and seven refusal paths for the checkout driver. The cloud
workspace failed to start. Another 21 in-memory assertions checked the
standalone build commands, CLI help and detection of source or tool drift.
The HEVC contract tests passed 326 assertions in V8. Nine simulated
build-driver scenarios covered the standalone run, software, two hardware
refusals and five invalid inputs or changed results. These checks used
simulated processes. No local mirror, bundle restore, Cargo build, native provider run, hosting
transfer, publication or release was verified. The destination lookup
returned 404, which leaves availability and transfer access unresolved.
