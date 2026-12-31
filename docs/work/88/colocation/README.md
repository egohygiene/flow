# Flow source preservation

[Flow #88](https://github.com/egohygiene/flow/issues/88#issuecomment-8233848828)
tracks the move to a single writable home. See the [current checkpoint](../CHECKPOINT.md).
This snapshot covers four public main branches after Flow #244 and
Renderflow #557, before the review branches for this update. Re-query
before any import. The [machine-readable map](sources.json) fixes the four Git
commits, root trees, destinations, dependency manifests and launch context.

| Origin | Proposed location | Tracked entries | Minimum Rust | Toolchain file |
| --- | --- | ---: | --- | --- |
| [flow @ c686464e0b](https://github.com/egohygiene/flow/tree/c686464e0bf0870d712df2e55f5137f992e6a596) | `.` | 1045 | 1.85 | 1.85.0 |
| [renderflow @ 9450a0c033](https://github.com/egohygiene/renderflow/tree/9450a0c033228706e90470aaa7586cdc9d1e45c7) | `projects/renderflow` | 1144 | 1.94 | None |
| [optiflow @ d0cc0b2e9e](https://github.com/egohygiene/optiflow/tree/d0cc0b2e9e0f060ec5f90475d4571290c9fee915) | `projects/optiflow` | 673 | 1.89 | stable |
| [aniflow @ 7fb0d49716](https://github.com/egohygiene/aniflow/tree/7fb0d49716add7d8ae4d38a930b641377466e64a) | `projects/aniflow` | 2085 | 1.85 | stable |

A tree identifies every tracked path, mode and Git object. Entry counts
exclude directories and include gitlinks. Bytes count blob sizes per path,
excluding submodule contents. Audit a specific checkout from its root with
`git rev-parse HEAD`, `git rev-parse HEAD^{tree}` and
`git ls-tree -r --full-tree HEAD`. A source checkout must be clean and
the named branch must still match. Keep untracked files and operator data
out of the import. Every source is public and has an MIT root license.
Keep each license, attribution, bundled third-party notice, branding and
fixture-specific license in place. An MIT root is insufficient to clear
third-party artwork, weights, fonts or trademarks.

## Rehearse in one command

From the reviewed Flow control checkout use Node 20+, Git 2.39+ and
Task v3. Run [the offline checks](mac.md) first. For the full rehearsal use
an existing private parent directory outside any repository and an
external private temporary directory. Use two new child paths. Allow
room for five mirrors and bundles, four restored working copies, the
import, a temporary pack and a second full clone. No media is needed.

```sh
task suite:smoke
backup="${PRIVATE_BACKUP_PARENT:?choose private storage}/flow-backup"
run="$PRIVATE_BACKUP_PARENT/flow-run-1"
task suite:rehearse BACKUP_ROOT="$backup" RUN_ROOT="$run"
```

The combined task prints only the final replay JSON on stdout. Its
capture receipt stays in the backup directory. The standalone
`suite:capture` task also prints that receipt when run separately.
The first stage downloads the five public Git histories. The rest runs
offline and does not build or execute imported programs. Preserve
`capture.json`, the mirrors and bundles together. Under the run directory,
`sources/` holds four restored checkouts, `candidate/` holds the four-parent
merge and `clone/` is a fresh local clone using Git transport without
alternates, hard links or a retained remote. Identity stays uninitialized.
Inspect `restore.json`, `import.json`, `clone.json` and finally `summary.json`.
Check [the 42 retained commits](history.md) under `reports[].retained_history`
in the restore report, even if the pinned checkout succeeded.
Only a complete run emits the summary. Check `snapshot_drift` for changes
since the pinned inventory. New review branches are expected. A mismatch
between the downloaded capture and its local restore stops the run.

For new captures, expect `captured_bundle_bytes_verified: true` in the
summary. Replay compares the SHA-256 and byte length of each restored
bundle to the v2 capture before building the candidate, including the
separate Identity history. Legacy v1 captures still replay with a warning
and `false` because they only recorded ref identities. Use a new capture
if you need byte-level evidence. Keep a trusted copy of `capture.json`
separately. These checks cannot authenticate a replaced receipt.

A completed capture can be reused. Retain any partial results and choose
a different new run directory for each independent replay.

```sh
run="$PRIVATE_BACKUP_PARENT/flow-run-2"
task suite:replay BACKUP_ROOT="$backup" RUN_ROOT="$run"
export SUITE_PARENT="$run/sources" CANDIDATE_ROOT="$run/clone"
```

For a successful first run, export those two variables with `run` still
pointing at the first directory. Proceed to [standalone builds](#exercise-standalone-builds)
only after inspecting the checkout. The snapshot proves the selected
revision only. Final upstream reconciliation, assets, access and cutover
remain separate. Do not publish a rehearsal checkout.

## Scope to carry forward

- At observation all four PR queues were empty. [#88](https://github.com/egohygiene/flow/issues/88)
  and [#192](https://github.com/egohygiene/flow/issues/192) were the two open
  issues. Carry forward the [prior scope reconciliation](../source-reconciliation-20261215/README.md)
  and [Studio checks](../studio-refresh.md), including closed predecessors.
  Outstanding provider, Mac, recovery, quality, audit and release checks survive.
- The map lists failures from the last ten main-branch workflow runs per
  repository, including older Flow CI and Aniflow corpus runs. Check the
  stored run IDs against their original commits. Skipped or absent runs
  prove nothing about the pinned revisions. The fourteen HEVC and seven migration merges
  had zero observed Actions runs. Native tests are pending.
- Preserve annotated tags and their peeled commits. Renderflow has a
  v0.2.1 tag without a GitHub release. Optiflow has v0.1.0 and v0.1.1
  releases. Recorded asset IDs, lengths and digests are GitHub metadata.
  Independently download and verify the assets before cutover. Keep release
  namespaces separate to prevent future tag collisions.
- Optiflow's `identity` is a gitlink. Its exact commit resolves in
  egohygiene/identity. Preserve the gitlink and nested declaration and
  plan an explicit root registration for `projects/optiflow/identity`.
  Never substitute Identity's current branch, flatten the link or initialize
  it on behalf of a user.
- Renderflow has its own workspace and relative CLI/API/SDK paths into
  its core. Optiflow's fuzz package uses its own lock and a parent path.
  Run each build from its project root. Review inherited rustup overrides,
  Cargo config, task working directories, repository URLs and root-relative
  test data. Nested GitHub workflows will be inert under `projects/`.
  Retain them for parity and audit required root triggers before activation.

## Preserve and restore

Keep upstream repositories writable during preparation. Before cutover,
freeze changes, reconcile all refs and refresh the map. Preserve a full
mirror and a verified bundle of advertised branches and tags per project
in private storage. Export release assets, issues, PRs, review history,
Pages settings, rules and integration configuration separately. Git does
not retain those records. Keep permission-bearing credentials outside any
inventory. Also preserve the exact Identity commit in a separate mirror.

### Capture the public histories

Use a trusted local checkout of this driver. Select an existing private
parent outside all repositories, with enough space for five full mirrors,
bundles, temporary restores and working copies. Choose a new child path.
This task contacts GitHub over HTTPS. It reads only the four public source
repositories and the separate public Identity asset history. It never
fetches a URL from a submodule declaration or pushes to any remote.

```sh
base="${PRIVATE_BACKUP_PARENT:?choose private storage}/flow-backup"
task suite:capture BACKUP_ROOT="$base"
node tools/colocation/restore.mjs --mirror-parent "$base/mirrors" \
  --bundle-parent "$base/bundles" --with-identity
```

The first step compares advertised branches and tags before and after
each mirror with the local mirror and bundle. `capture.json` records the
observation time, ref digest, bundle length and SHA-256 per repository.
A change requires a fresh capture elsewhere. A capture alone cannot
establish successful recovery. Direct `restore.mjs` reports bundle hashes
independently. Use `suite:replay` for comparison against the receipt.
Protect mirrors as backups. Never push from a mirror.

The second step is offline. In addition to the four suite restores it
checks the exact Optiflow gitlink and declaration against the inventory,
unpacks a separate Identity bundle in a new bare repository, verifies the
pinned commit and tree and checks ancestry. It leaves the submodule
uninitialized. A later Identity main never changes the selection.
The branch snapshot comparison still covers just the four source owners.
Identity is an asset dependency, outside the four-parent merge.
These commands do not back up external Git LFS objects or GitHub metadata.

### Preserve release files separately

Optiflow v0.1.0 and v0.1.1 each published a binary archive, a checksum
file and release evidence. The other three sources had no GitHub releases
at the snapshot. Preserve the six public files separately from Git.

```sh
assets="${PRIVATE_BACKUP_PARENT:?choose private storage}/flow-releases"
task suite:assets:capture ASSET_ROOT="$assets"
task suite:assets:verify ASSET_ROOT="$assets"
```

The capture command needs network access and a **new** directory.
It accepts only the reviewed filenames and tags. Each file must match
the recorded length and SHA-256 before writing and on readback. It
retains the files under their version tags and writes `verified.json`
only after all six checks. On failure keep the partial evidence and use
a separate destination for another attempt. The second command works
offline and reads the actual files again.

The pinned metadata totals 25,244,051 bytes. Both expected checksum
lines match the published checksum-file digests. This metadata check
does not confirm the downloaded bytes. Neither command extracts or
executes a release, verifies a signer, or grants permission to republish.
Refresh release listings separately at the write freeze. Preserve release
notes, approvals and hosting settings outside Git.

### Verify four self-contained branch and tag bundles

From a trusted Flow checkout with Git 2.39+, Node 20+ and Task v3, select
a new location on private storage outside all four source trees. Allow
space for four mirrors, their bundles and one temporary restore at a time.
Use a private system temporary directory outside the mirrors. Confirm the
four upstreams are still current before cloning. This example reads the
network to create fresh mirrors. It never pushes to them.

```sh
(
  set -eu
  umask 077
  base=$(mktemp -d "${PRIVATE_BACKUP_PARENT:?select private storage}/flow.XXXXXXXX")
  printf 'Preserve this directory %s\n' "$base"
  mkdir "$base/mirrors" "$base/bundles"
  for name in flow renderflow optiflow aniflow
  do
    mirror="$base/mirrors/$name.git"
    git clone --mirror "https://github.com/egohygiene/$name.git" "$mirror"
    git -C "$mirror" bundle create "$base/bundles/$name.bundle" --branches --tags
  done
  task suite:restore:verify MIRROR_PARENT="$base/mirrors" BUNDLE_PARENT="$base/bundles"
)
```

To repeat the offline portion on the same immutable files, set `base` to
the private directory printed above. Keep the JSON with the private backup.

```sh
node tools/colocation/restore.mjs --mirror-parent "$base/mirrors" --bundle-parent "$base/bundles"
```

The verifier initializes an empty bare repository for each restore. It
checks bundle prerequisites without alternates, restores branches and tags
only in scratch, runs a full object check and compares exact ref names and
object IDs against the live local mirror. It requires the selected source
commit and tree to survive on main and checks annotated tag targets. The
scratch repository is removed after each attempt. The mirrors and bundles
remain intact. The verifier never opens a working tree or contacts a remote.

- Exit 0 means the restored branch and tag sets match the recorded snapshot.
- Exit 3 from Node means the local restores passed but the dated inventory
  differs. A new review branch or later main commit can cause this. Inspect
  additions, movements and omissions against a fresh remote inventory.
  Preserve both snapshots and reconcile drift before cleanup or cutover.
- Other failures leave recovery unconfirmed. Repair the first failure and
  repeat. Never infer success from an old report or a bundle's existence.

The report omits local paths and ref names. It cannot prove upstream
completeness, recover submodule contents or recover GitHub metadata.
Preserve those separately and verify visibility and access independently.

### Retain the verified source histories

Add `--restore-sources` with a **new** path to restore local working
clones from the same bundles. Only use trusted backups on private storage.
The default verifier still discards its own bare scratch repositories.

```sh
node tools/colocation/restore.mjs --mirror-parent "$base/mirrors" \
  --bundle-parent "$base/bundles" --restore-sources "$base/sources"
```

On success check `retained_pinned_sources` and each `pinned_checkout`.
Set `SUITE_PARENT` to the new source directory. Each working copy has
detached HEAD at its reviewed pin, the original branch and tag set and no
remote. If main advanced, its restored ref retains the later tip and
exit 3 still signals drift. A missing bundle tip or a non-ancestor pin
is a failure. Never reuse a partial destination. Keep failed restores
for diagnosis and retry in another new location. No original clone is
rewritten and the Identity gitlink remains uninitialized.

A working clone can omit upstream refs. Compare with the full mirror before
relying on a bundle. If a source differs, stop and retain both histories.
If a later pilot fails, discard only its disposable rehearsal, keep original
remotes authoritative and reconcile new work before resuming writes.
An eventual hosting transfer needs its own permission, tested restoration
and URL/redirect plan. A public lookup of `incomprisllc/flow` returned
404. Availability, target permissions and redirect support are unknown.

## Projection evidence

The [layout comparator](../../../../tools/colocation/projection.mjs) takes
complete recursive Git listings at these four pinned commits. It joins
each path to its fixed destination and retains the origin, original path,
mode, type, object ID and size. It refuses file/directory collisions,
unexpected gitlinks, unsafe paths, symlink additions and common Unicode
and case collisions. This normalization screen cannot qualify a filesystem.

On December 31 the GitHub trees at all four pins matched fresh recursive
listings. No tree was truncated. An isolated
V8 exercise adapted the GitHub entries into NUL-separated Git records and
compared the projection against a separately prefixed reverse-order listing.
All 4,947 entries matched, totaling 66,057,646 logical blob bytes and 24
executables. The one gitlink landed at `projects/optiflow/identity`.
The Git tree objects were reconstructed from direct child names, modes and
object IDs in Git sort order. All 881 existing directory IDs matched.
Adding the three intact component trees gives the following independent
expectations for the mechanical import.

| Git tree | Expected ID |
| --- | --- |
| `projects/` | `03cd54f557b3a0e837995d2fbcd049f4a420b562` |
| Root | `b7e7a9f06b36b9bc38f79dc9a27a15af5119381f` |

The driver compares both IDs before materializing a checkout. A changed
source tip requires a new inventory, fresh review and regenerated tree IDs.
No root submodule registration was added. No source moved. This comparison
covers path mapping and object identity. It cannot establish that a real
Git client imported, checked out or built the proposed tree.

In isolated V8, 19 boundary, 32 projection and 18 candidate assertions
passed with in-memory adapters. Run the native Node 20+ versions from the
repository root.

```sh
node tools/colocation/test_boundaries.mjs
node tools/colocation/test_projection.mjs
node tools/colocation/test_candidate.mjs
```

The package tests use synthetic metadata. The path tests include a Unicode
name, a space, a modified mode, dropped content, a moved path, a false
submodule ID, a Git traversal and a file/directory collision. All source
paths and object IDs must compare exactly before any separate overlay.

## Disposable Git rehearsal

Use Git 2.39 or newer and Node 18 or newer. Point the command at a private
parent containing complete local clones named `flow`, `renderflow`,
`optiflow` and `aniflow`. Every source commit in the map must already be
available locally. The driver never fetches or checks out content. Use
trusted local clones and a system temporary directory outside the sources.

```sh
node tools/colocation/rehearse.mjs --source-parent "$SUITE_PARENT"
node tools/colocation/rehearse.mjs --source-parent "$SUITE_PARENT" --file-map
node tools/colocation/rehearse.mjs --source-parent "$SUITE_PARENT" --cargo
```

The first command reads the named Git objects, assembles `projects/`
and a temporary root in a new bare Git directory using alternate object
stores, and compares the full candidate listing to the map. It removes
its temporary directory even on comparison failure. The resulting tree
ID is for reproduction only. No permanent tree, branch, initialized
submodule, Git history import or release is created. The second command
adds every original and projected path, mode, object ID and size to stdout.
It includes no blob contents.

Read `head_drift` separately. The rehearsal deliberately uses the pinned
objects, even on a later branch containing this driver. It cannot qualify
new HEADs, untracked work or missing remote branches. Refresh the inventory
and re-run after reconciling any changes. The proposal deliberately leaves
the new root gitmodules file out of parity until the asset exception is
reviewed.

The third command opts into local Cargo metadata on the existing clones.
It compares every inventoried Cargo manifest and lockfile to the original
bytes before and after, checks the owning workspace roots and validates
resolved package names and local paths across all dependency kinds. Use
preinstalled toolchains and trusted Cargo configuration. The frozen,
offline metadata check does not run a build or establish compatibility.
A nested checkout can inherit Flow's 1.85.0 override instead of meeting
Renderflow's 1.94 minimum. Repeat independent builds with explicit
toolchains in a later disposable checkout before adopting the layout.

## Create an isolated checkout

First verify the backups above and try the native smoke fixture. It makes
four temporary local histories with a Unicode filename and an uninitialized
gitlink. It tests backup and restore, drift, a stale bundle, a mismatched
Identity checksum with unchanged refs, a lost archive commit with an
equivalent tree, a later main tip, checkout creation from the restored
pins, independent verification, refusal of an existing directory and
detection of an edit. It uses no media or network.

```sh
task suite:layout:test
task suite:layout:smoke
```

For the real rehearsal, select trusted, complete local source clones with
the four pinned commits and their history. Use a private temporary directory
and an existing private parent outside any Git repository. Allow space for
a bundle of all reachable history plus a full checkout. The destination
itself must be new. The published blob-byte count excludes history, pack
construction, submodule objects and build space.

```sh
export CANDIDATE_ROOT="${PRIVATE_BACKUP_PARENT:?select private storage}/flow-rehearsal"
task suite:layout:create SUITE_PARENT="$SUITE_PARENT" CANDIDATE_ROOT="$CANDIDATE_ROOT"
```

Only `--create-candidate` opts in to writing a checkout. The driver compares
the projected tree first, then creates one local commit with the four
source parents in scratch. It bundles that branch, restores it into a
new repository with no remotes or shared object stores, checks files out
without forcing replacements and runs the verification below. The branch
is `migration/rehearsal`. Commit identity is synthetic and its timestamp
can vary. Compare the tree and the parent IDs across runs.

Only a successful v2 report with `local_rehearsal_only=true` and a verified
candidate records a local import. This is a disposable review branch.
Keep it private. It omits branch and tag namespaces, release assets, GitHub
records and submodule contents. Never push this dated rehearsal as a final
migration. Repeat from refreshed pins and a new location after reconciliation.
Use the driver in the reviewed source checkout, since the dated Flow pin
can carry an earlier inventory. On failure, scratch is removed and any partial
destination is retained for inspection. Select another new directory to
retry. No automatic cleanup targets the source clones or the destination.

An isolated V8 simulation using all four GitHub listings passed creation,
verification and projection. It rejected existing or nested destinations,
shallow history, changed parents, a dirty checkout, a dropped path and a
bundle failure. Native execution of the smoke fixture is pending.

## Check a mechanical import

Run from the reviewed Flow branch containing this verifier. Use a trusted,
dedicated local checkout at `CANDIDATE_ROOT`, outside all four source clones.
Compare the mechanical import before any builds, path edits or registration
of the nested gitlink. The checkout must have no pending, ignored or
untracked files. Keep reports outside the trees.

```sh
task suite:layout:verify SUITE_PARENT="$SUITE_PARENT" CANDIDATE_ROOT="$CANDIDATE_ROOT"
FLOW_RENDERFLOW_TOOLCHAIN=stable node tools/colocation/rehearse.mjs \
  --source-parent "$SUITE_PARENT" --candidate-root "$CANDIDATE_ROOT" --cargo
```

The selected method uses a single local merge commit whose parents are
the exact Flow, Renderflow, Optiflow and Aniflow pins, in that order.
The first command checks a full checkout, immediate parents, object
connectivity, the assembled tree ID and every entry. It rejects a shallow
clone, shared object alternates, hidden index entries, a dirty worktree
and a changed HEAD. It repeats the checkout checks before reporting
`flow.layout-rehearsal/v2`. The old projection-only invocation keeps v1.
Use a real local clone with trusted Git settings. This check cannot detect
every Git configuration trick or replace private backup verification.

The second command also reads all five workspace roots **inside the
candidate**. Each must use a preinstalled stable compiler meeting its
own minimum. The optional `FLOW_RENDERFLOW_TOOLCHAIN` selects an installed
rustup toolchain only for Renderflow. Choose an exact installed version for
repeatability. Check `cargo.compilers` for each lockfile. No sibling
dependency, implicit network setup or change to a lockfile is required.
A compiler version and frozen metadata alone cannot qualify a build.
Use a second disposable copy for builds or further overlays.

## Review the Identity registration

Keep the pinned consumer-relative file under Optiflow. Git also needs
a root declaration for discovery after import. The [proposed additional
file](identity.gitmodules) is inert here. It maps only
`projects/optiflow/identity` to the existing public origin, with automatic
update disabled. It does not replace the existing lock or move the link.

```sh
task suite:layout:identity SUITE_PARENT="$SUITE_PARENT" CANDIDATE_ROOT="$CANDIDATE_ROOT"
```

Run after the mechanical check. The driver reads the pinned Optiflow
consumer lock and nested declaration. It hashes one proposed file in
scratch and compares the resulting Git tree with the inventory, including
every preexisting entry. It verifies the working candidate separately.
No file, commit or submodule appears in that checkout. Inspect
`parity.identity_proposal` for the pin, tree and `applied=false`.

| Object | Reviewed expectation |
| --- | --- |
| Additional root `.gitmodules` | `c4d5847029d1471db5e12296a4a288382633ff75` |
| Tree with only that addition | `3378f9152c4b1fd8a0de155523b77ad30bed871d` |
| Entries after addition | 4,948 including the original gitlink |

This is evidence for [ADR-0022](../../../architecture/governance/proposals/ADR-0022-source-colocation.md).
The Identity exception and final placement still need review. If adopted,
use a separate commit after the unchanged import, refresh the expected IDs
for new source pins and verify discovery in a clean clone. Check the root
gitlink at `projects/optiflow/identity` against the component's lock.
Keep validation and package checks relative to `projects/optiflow/`.
Avoid a recursive suite checkout. Initializing the exact reviewed
dependency and checking generated packages are separate steps. If the
exception is declined, retain the baseline while reviewing an alternative.

## Exercise standalone builds

Only for a trusted candidate, after inspection. This executes local build
scripts and binaries. Install the correct Rust toolchains and prepare
locked dependency caches first. Use a private system temporary directory
outside all checkouts with room for four debug builds. Do not set a custom
Cargo build target. This checks ordinary host binaries.

```sh
FLOW_RENDERFLOW_TOOLCHAIN=stable task suite:layout:build \
  SUITE_PARENT="$SUITE_PARENT" CANDIDATE_ROOT="$CANDIDATE_ROOT"
```

The runner invokes the layout and Cargo verifier before and after the
builds. It builds each CLI with `cargo build --frozen` in its own project
and a new temporary target directory. Renderflow's CLI package is
`renderflow-cli`. Each freshly built binary must print recognizable help
and retain its SHA-256. Check the `flow.standalone-rehearsal/v1` report
for source and tool identities, working compiler versions, upstream drift
and the four help checks. The runner cleans only its temporary targets.
Failure produces no success report. Inspect stderr and repeat from a clean
candidate. Missing locked dependencies can block a build. Offline Cargo
settings do not sandbox arbitrary build scripts.

This check leaves installation, real media, provider compatibility and
release qualification open. In V8, 21 standalone contract assertions
passed with synthetic inputs. Native compilation and invocation are pending.

## Exercise Studio in the import

After inspecting the trusted clone, opt in to four frozen standalone
builds, the Renderflow route example and Flow's existing synthetic Studio
rehearsal. Use the same preinstalled toolchains and private temporary
storage as for the standalone task.

```sh
FLOW_RENDERFLOW_TOOLCHAIN=stable task suite:layout:studio \
  SUITE_PARENT="$SUITE_PARENT" CANDIDATE_ROOT="$CANDIDATE_ROOT"
```

Keep the `flow.candidate-studio/v1` JSON outside the trees. Under
`studio.evidence`, check the five profile observations, saved selection
and explicit override, new processor reachability, resource refusals
and affected branches. The route example runs from `projects/renderflow`.
Both source observations must name the same merge commit. Use the four
parents for the original project revisions. Check the binary, example,
route report and input fixture digests before comparing different runs.

The synthetic pair shares one archive. Its estimates count 248,128
original bytes, 296,628 total retained bytes and 344,128 peak bytes.
These numbers describe the example only. On interruption the preview
recognizes three retained candidates. With a supplied completion it
recognizes four. Missing or modified archive bytes also invalidate the
listening derivative. The independent lyrics and video remain candidates.
A second preview must agree. The exercise never authorizes reuse, runs
a real media provider, interrupts hardware or publishes an artifact.

## Operator entry points

Run at the Flow root. Supply a local parent containing the four clones.
The Cargo variant is for trusted clones with preinstalled toolchains.

```sh
task suite:layout:test
task suite:layout:check SUITE_PARENT="$SUITE_PARENT"
task suite:layout:cargo SUITE_PARENT="$SUITE_PARENT"
```

[Studio selection defaults](../../../integrations/studio-refresh.md#save-a-selection-for-the-suite)
use the existing packet and preset/work contracts through `task suite:preview`.
[Draft ADR-0022](../../../architecture/governance/proposals/ADR-0022-source-colocation.md)
explains which decisions remain open. Keep the four upstreams authoritative
until authorized cutover. A successful projection only permits review.

The Git rehearsal adapter was exercised in V8 using GitHub entry lists and
simulated Git, Cargo and filesystem calls. The harness independently
reassembled the top-level listings, removed one path, then changed a mode
and object. It observed success for unchanged paths and rejection plus
temporary cleanup for both mutations. This is simulated behavior. Native
Git, Cargo, Node CLI and Task invocations still need a local run.
