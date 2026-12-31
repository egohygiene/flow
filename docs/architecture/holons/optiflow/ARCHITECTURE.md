---
schema: aether.architecture-document/v1
id: optiflow-architecture
title: Optiflow Architecture
kind: architecture-document
version: 0.2.0
status: draft
owners:
  - egohygiene
created: 2026-08-13
updated: 2026-12-31
governed_by:
  - architecture-architecture
depends_on:
  - optiflow-system
related:
  - flow-architecture
  - optiflow-decisions
supersedes: []
---

# Optiflow Architecture

## Purpose and scope

Define a reusable evidence and planning engine with mutation isolated behind an
explicit, verifiable boundary.

## Structural units

- **Domain:** observations, identity, relationships, opportunities, plans,
  preconditions, effects, and result semantics.
- **Application:** scan, analyze, report, plan, and future guarded-apply use cases.
- **Ports:** filesystem, metadata probe, hashing, persistence, clock, event sink,
  and typed transformation capability.
- **Adapters:** local filesystem, SQLite, ffprobe, suite contracts, and future
  action executors.
- **Delivery:** public library facade and thin CLI.

## Boundary rules

Discovery cannot mutate. Analysis cannot emit actions. Planning cannot execute.
Application cannot proceed on stale or uncontained targets. Persistence models
do not leak as public types. A transformation adapter returns new artifacts; a
separate policy decides what collection action may follow.

### Proposed source placement

Keep collection observation, relationship evidence, planning and explicit
optimization policy under `projects/optiflow/` during the proposed import.
Preserve the separate fuzz workspace and its parent package reference.
The external Identity gitlink requires its own registration review.
The [suite proposal](../../governance/proposals/ADR-0022-source-colocation.md)
preserves independent builds and forbids direct imports from sibling tools.

## Dependency direction

`optiflow-cli -> optiflow public API -> application -> domain`; adapters
implement domain/application ports. Shared contracts are allowed at the public
edge; no Aniflow or Renderflow dependency is allowed.

## Communication patterns

Use immutable run/report/plan/result documents, transactional local state,
streaming hashes, deterministic ordering, direct structured probes, and atomic
artifact writes.

## Significant constraints

Traversal must handle symlinks, mount boundaries, hidden trees, special files,
concurrent changes, permissions, spaces, and Unicode. Content hashing must be
streaming and staged. Removable/network filesystem behavior cannot assume WAL
semantics or stable device identity.

## Relationship to system inventory

Each subsystem has one directional role from evidence acquisition toward
proposal and, eventually, guarded action. Reverse shortcuts are prohibited.

## Assumptions and evidence gaps

The initial library extraction must preserve v0.1.0 JSON and state compatibility
or provide explicit migrations.

## Open questions

- How should planner policies be versioned and serialized independently from
  executable action implementations?

## Validation

Architecture tests enforce non-mutation dependencies and the thin CLI; contract
tests prove stable plans and refusal on changed targets.

## Separately qualified transaction translation

The immutable released read-only adapter retains its scope. A distinct
transaction boundary may consume exact independently released native execution
plans and restorable approvals. Flow owns selection/effect scope, current
authenticated artifact/host/volume/capability admission, separate authority and
bounded process/capture records. Optiflow retains source equality, properties,
capacity, journal, quarantine, resume, restore and finalization algorithms.

Recorded native status remains historical state, distinct from fresh source
observation. Ambiguous transitions require inspection; unknown mutation is never
replayed as a fresh apply. Irreversible retained-quarantine finalization has its
own exact preview/manifest/native authorization and a separate Flow authority.
No source-candidate acknowledgement can admit mutation, and no compatibility
declaration can qualify a native implementation.

## Fixed PNG transaction composition

The PNG bridge retains separate source-preserving production, independent current
native validation, exact restorable approval, replacement/status/restore and
irreversible retained-original finalization. Native image/metadata/sample/property/
filesystem/journal owners are reused. Flow binds exact provider/validator/asset
facts, finite effects and stage-specific authority; a generated candidate cannot
imply original replacement or disposal. A retained original pin stays historical
after replacement, while native recovery revalidates actual current objects.
