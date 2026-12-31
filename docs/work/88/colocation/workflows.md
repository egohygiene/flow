# Workflow review for the first import

[Resume the migration](../CHECKPOINT.md) · [Source inventory](sources.json)

Run the local reader from the trusted control checkout after the
[fresh-clone check](README.md#rehearse-in-one-command). Use Node 20+,
Python 3 and the same sources and candidate paths.

```sh
task suite:layout:workflows SUITE_PARENT="$SUITE_PARENT" CANDIDATE_ROOT="$CANDIDATE_ROOT"
```

The task verifies the selected source and candidate trees, calls the
existing [budget reader](../../../../scripts/ci_budget.py) once per root
with both opt-ins disabled, checks coverage and repeats the layout check.
All four pinned owners share identical Git objects for that reader,
`ci/budget-policy.json` and the expression linter wrapper. Only the control
checkout's reader runs. The task never invokes Actions, evaluates external
expressions or installs a linter.

## What changes at import

GitHub discovers workflows under the repository root's `.github/workflows/`.
Keep component workflows in their original subtrees for mechanical parity.
They will be inactive there. Repository settings, secrets, environments,
branch protection, Pages and scheduled triggers require separate review.

| Owner | Files | Job definitions | Covered by budget reader | Manual release files | Scheduled files |
| --- | ---: | ---: | ---: | ---: | ---: |
| Flow | 2 | 4 | 4 | 0 | 0 |
| Renderflow | 8 | 17 | 16 | 1 | 2 |
| Optiflow | 8 | 19 | 15 | 1 | 2 |
| Aniflow | 6 | 10 | 5 | 2 | 1 |

These are source counts from the pinned workflow blobs. A matrix job
counts once. Runner minutes, actual eligibility, hosted success and native
qualification are unknown. The [routing table](../../../../tools/colocation/workflow-map.mjs)
names each file and keeps manual exclusions separate from eligible checks.
The report also retains each owner's artifact retention warnings.

## How to route the work

1. Keep Flow's root CI and one inexpensive root expression lint check.
   Run each owner's existing checker against its own workflow directory
   before any replacement. Retain the four separate Cargo roots. Root
   lint alone does not cover nested workflow files. Reconcile Renderflow
   commit policy separately from the project build.
2. Route PR checks from changed project paths. Shared contracts,
   configuration, root task, lock policy or provider boundary changes
   require a suite comparison. Use `working-directory` for shell steps
   and explicit paths for actions, caches, artifacts and manifests.
   Preserve each minimum Rust version and toolchain. Include the project
   and lockfile in cache keys, job names and artifact names.
3. Keep Renderflow benchmarks and conformance, Optiflow adversarial and
   security checks, and Aniflow corpus schedules paused at the root. Keep
   `FLOW_SUITE_HOSTED_CI` and `FLOW_SUITE_SCHEDULED_CI` separately scoped.
   Reconcile Aniflow's corpus failures before scheduling. Do not forward
   Renderflow's branch-specific `canonical-planner-fix.yml` writer.
4. Keep the Optiflow Identity check separate until the exact root gitlink
   registration and nonrecursive checkout are reviewed. Its current
   recursive checkout cannot be adopted unchanged. Retain Optiflow docs
   and Aniflow release contract checks as source checks only.
5. Split Renderflow docs validation and Optiflow site validation from
   deployment. Choose a single root Pages source and approved routes before
   restoring any write permissions. Check base URLs, environment policy,
   public-source capture assumptions and redirects using a fresh clone.
6. Keep Renderflow and Optiflow releases plus Aniflow release candidate
   and release workflows manual. Preserve the ten job definitions in those
   files for review. Check package URLs, tag namespaces, immutable assets,
   signing identities, attestation permissions and rollback per owner.
   Do not inherit publication authority from a successful build.

In isolated V8 the 24 file hashes matched the four pinned trees and the
review table covered every observed job name using simulated budget rows.
Seventeen contract assertions passed. The Python reader, workflow syntax,
actual triggers, deployment and release checks remain unverified here.
