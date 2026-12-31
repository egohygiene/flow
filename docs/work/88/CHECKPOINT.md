# Flow migration checkpoint

**Phase B · preserve and rehearse.** The current writable sources are the
four repositories below. Next, [run the private rehearsal](colocation/README.md#rehearse-in-one-command)
with `task suite:rehearse`. Reuse an existing capture via `task suite:replay`.
Inspect ref changes, the separate Identity backup and fresh clone evidence
before any cleanup. The December 31 snapshot follows the seven merges through #244.
Re-query upstream work before choosing final pins. This evidence commit
and any subsequent review branches will cause expected inventory drift.

[Suite owner #88](https://github.com/egohygiene/flow/issues/88) ·
[ordered migration checklist](https://github.com/egohygiene/flow/issues/88#issuecomment-8233848828) ·
[FFmpeg #192](https://github.com/egohygiene/flow/issues/192)

## Resume here

| Writable source at capture | Proposed location within `incomprisllc/flow` | Branches including main | Tags | Releases |
| --- | --- | ---: | ---: | ---: |
| [Flow](https://github.com/egohygiene/flow/tree/c686464e0bf0870d712df2e55f5137f992e6a596) | `.` | 164 | 0 | 0 |
| [Renderflow](https://github.com/egohygiene/renderflow/tree/9450a0c033228706e90470aaa7586cdc9d1e45c7) | `projects/renderflow` | 117 | 1 | 0 |
| [Optiflow](https://github.com/egohygiene/optiflow/tree/d0cc0b2e9e0f060ec5f90475d4571290c9fee915) | `projects/optiflow` | 162 | 2 | 2 |
| [Aniflow](https://github.com/egohygiene/aniflow/tree/7fb0d49716add7d8ae4d38a930b641377466e64a) | `projects/aniflow` | 237 | 0 | 0 |

The [inventory](colocation/sources.json) pins repository IDs, commits, trees,
licenses, build roots, lockfiles, workflows, release assets and known failures.
The ref digest is SHA-256 of the UTF-8 lines `<full ref> <object id>\n` for
all advertised heads and tags, sorted by full ref in byte order. Use the
annotated tag object itself. The peeled commit is recorded independently.

- **A · Current work.** Flow #225–229, Renderflow #552–557 and Flow #230–237
  merged. Flow #238–244 also merged in order. Both parents and the tree
  matched for each merge. All four PR queues were empty at capture. The HEVC checks and
  [native trials](../192/README.md) remain open. Keep [Studio refresh](studio-refresh.md),
  temporal continuity, final variant evidence, fault tests, real provider
  installs and release qualification on #88. Carry the [prior requirements](source-reconciliation-20261215/README.md)
  and their evidence forward, including administratively closed items.
- **B · Recovery.** Of 676 non-default branches, 634 tips were in main history
  and 11 more matched merged PR heads. Recheck these before cleanup. Keep
  25 other history tips with equivalent trees and six distinct trees for
  separate review. Preserve Identity's pinned commit separately. Back up
  GitHub issues, comments, PR references and releases independently.
  [Preserve and recheck the six release files](colocation/README.md#preserve-release-files-separately)
  independently of the source mirrors. Download verification remains open.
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
  for trusted code and cached dependencies. Run [Studio in the clone](colocation/README.md#exercise-studio-in-the-import)
  to check profile selection, invalidation and recovery with synthetic inputs.
  Rehearse [one HEVC route](../192/README.md#rehearse-a-single-checkout-candidate)
  with the checked-out tools on generated clips. Extend typed profiles
  and record effective native settings and their origins. The
  [root preview](../../integrations/studio-refresh.md#save-a-selection-for-the-suite)
  accepts one private folder, explicit paths and a prior result with its hash. Keep private inputs outside the checkout.
- **F–G · Hosting.** Verify name availability, team and app access, visibility,
  remotes, package URLs, tag namespaces, release assets, workflow permissions,
  Pages, links and redirects. [Review nested workflow routing](colocation/workflows.md)
  and the four local budget reports before enabling any root jobs.
  Prefer transferring the existing Flow repository.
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
ran in isolated V8 on those entries. It matched 4,947 paths, 66,057,646
logical bytes, 24 executables and one gitlink. The fourteen HEVC merges
and seven migration merges had zero observed Actions runs. Reconstructing
all 881 directory trees reproduced the published IDs. The expected
four-project tree is `b7e7a9f06b36b9bc38f79dc9a27a15af5119381f`. In isolated V8, 32 ref assertions passed
and the ref comparator reproduced the four digests from 680 heads and
three tag objects. In-memory checks passed 19 package and compiler,
17 projection and 18 candidate assertions. A simulated Git adapter exercised
three success and seven refusal paths for the checkout driver. The cloud
workspace failed to start. Another 21 in-memory assertions checked the
standalone build commands, CLI help and detection of source or tool drift.
The HEVC contract tests passed 326 assertions in V8. Nine simulated
build-driver scenarios covered the standalone run, software, two hardware
refusals and five invalid inputs or changed results. These checks used
simulated processes. The post-merge work adds 21 in-memory assertions
for the backup, restore and clone checks. Five simulated capture scenarios
and eleven simulated restore cases passed. The Studio wrapper passed
16 in-memory assertions and the checked-in Studio fixture rejected nine
mutations in isolated V8. No local mirror, bundle restore,
Cargo build, native provider run, hosting
transfer, publication or release was verified. The destination lookup
returned 404, which leaves availability and transfer access unresolved.
