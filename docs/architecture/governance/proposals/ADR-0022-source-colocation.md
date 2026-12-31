---
schema: aether.architecture-decision/v1
id: flow-adr-0022
title: Colocate suite sources while preserving independent tool contracts
kind: architecture-decision
status: proposed
owners: [egohygiene]
scope: [flow, renderflow, optiflow, aniflow]
governed_by: [architecture-decisions]
supersedes: []
superseded_by: []
related: [adr-0001, adr-0004, flow-system, flow-architecture]
---

# Draft ADR-0022 · Source placement

Proposed December 30, 2026 for maintainer review. No acceptance or transfer
authority has been recorded. [ADR-0004](../decisions/ADR-0004-federated-suite-contracts.md)
remains authoritative. [ADR-0001](../decisions/ADR-0001-holonic-monorepo.md)
remains superseded. Do not restore its original scope implicitly.

## Evidence and intent

[Flow #88](https://github.com/egohygiene/flow/issues/88#issuecomment-8233848828)
records the preference for one configuration and project home. The
[post-merge source inventory](../../../work/88/colocation/README.md)
identifies four repositories, five lockfiles, two Rust editions and
minimum toolchains spanning 1.85 through 1.94. The earlier
[Studio baseline](../../../work/88/studio-refresh.md) describes separate
builds and dependency differences. The local rehearsal and real installed
qualification are outstanding.

## Proposed decision

Keep Flow at the root. Map each complete project to `projects/<name>`
with history references, existing branding, licenses, CLI, library,
Cargo layout, fixtures and release responsibilities. Keep one writable
source per tool at each phase. Test the projection in isolation. Never
synchronize edits bidirectionally between a copy and a live upstream.

Flow owns the root operator tasks, typed selection, process boundaries,
recovery and evidence. Local build paths must stay in their own tool.
Renderflow retains its internal workspace, including CLI/API/SDK access to
core. Optiflow retains the relative path from fuzz to its own root. Keep
separate lockfiles and invoke Cargo from each owning directory. A versioned
installed provider remains usable without a source checkout. Workspace
presence cannot replace release receipts, installation checks or approvals.

Preserve the Optiflow Identity gitlink at its exact commit in rehearsals.
For adoption, separately review an exception to ADR-0004's submodule rule
for that external asset dependency and its proposed root registration.
Until decided, block adoption. A project-to-project submodule is still
forbidden. Keep Beacon, catalog consumers and private data outside scope.

## Transition rule for review

The maintainer selected one checkout and one operator entry point as the
preferred destination. This proposal would replace the separate-repository
requirement in ADR-0004. It keeps that decision's versioned integration
contracts and the ban on sibling engine dependencies. ADR-0001 stays
historical. A shared Git root does not imply a shared Cargo resolver.

| Phase | Writable owner | Allowed verification |
| --- | --- | --- |
| Preparation | Current four repositories | Frozen projections, local restores and isolated layout checks |
| Reviewed import | Current owners under a short write freeze | Mechanical import on a migration branch, then separately reviewed overlays |
| Verified cutover | One canonical path per tool in Flow | Fresh clone, standalone builds, root selection, recovery and consumer replay |

Select the transition when active changes have a coherent checkpoint and
the new baseline is recoverable. Unfinished optional features, native
hardware tests and release gates remain explicit work under #88 and #192.
Only claim the transitions actually verified. Never promote an imported
package, an inferred version or a preserved workflow into a release claim.

Use the [checkpoint](../../../work/88/CHECKPOINT.md) to reconcile both
source and GitHub history. Keep the three component histories and attribution
intact through explicit tree imports with source parents. If a hosting
constraint prevents this, record the missing lineage and the verifiable
snapshot and private restore location identifier in the appropriate
private record. Do not publish private locators. Require independent
metadata and restore checks before selecting a fallback method.

## Alternatives and costs

- Independent repositories retain release isolation and avoid history
  migration. Coordinated changes continue to require several reviews.
- A single Cargo workspace also unifies resolution and target storage.
  It would change lockfile ownership and require toolchain and dependency
  reconciliation before layout parity could be demonstrated.
- One Git repository with independent build roots makes cross-project
  changes reviewable together. It increases clone size and requires
  explicit workflow routing, per-project release tags, issue mapping and
  rollback tests. Nested workflows cannot simply resume at their old paths.

## Acceptance and reversal

1. Reconcile new work, retain source history and bundles, validate exact
   path/mode/object parity, review the Identity exception and prove restore.
2. Test library and CLI builds separately, including Renderflow and Optiflow
   fuzz metadata. Confirm no new dependency direction, then rehearse one
   Studio selection, interruption, replay and hash-checked reuse.
3. Establish one shared configuration through existing typed inputs with
   explicit overrides and effective settings recorded. Prove standalone
   invocations still work. Keep local paths and secrets private.
4. Review nested workflows, Pages links, package identities, release assets,
   OS support, clean clones, rollback and destination access. A future
   transfer of Flow to `incomprisllc/flow` needs separate authorization.
   Keep issue and PR history. Archive former sources only after proving
   their replacement, preserving history and obtaining approval.
5. If accepted, record authority and date, update both ends of ADR-0004
   lineage, retain its dependency constraints and identify the narrow
   asset exception. Update canonical docs, validators and ownership notices
   together. Until then, review remains reversible by dropping the drafts.

Reopen this decision for release coupling, a shared Cargo lock, dependency
exceptions, missing history, owner changes or failed restore drills. If
the pilot fails, keep the original homes active. After a future cutover,
freeze writes and reconcile subsequent commits before reverting remotes.
