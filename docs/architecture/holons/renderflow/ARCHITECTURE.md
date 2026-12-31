---
schema: aether.architecture-document/v1
id: renderflow-architecture
title: Renderflow Architecture
kind: architecture-document
version: 0.3.0
status: draft
owners:
  - egohygiene
created: 2026-08-13
updated: 2026-12-31
governed_by:
  - architecture-architecture
depends_on:
  - renderflow-system
related:
  - flow-architecture
  - renderflow-decisions
supersedes: []
---

# Renderflow Architecture

## Flow native publication translation

Flow consumes the independently built/pinned CLI and
`renderflow.release-contract/v2`, invokes canonical build/dry-run and explicit
graph resume, then observes the native receipt and existing publication verifier.
It retains exact source selection/order, forest/target/receipt bindings, native
validation/fidelity and current payload hashes. Renderflow retains all conversion,
domain validation and native checkpoint logic. No sibling crate dependency,
duplicate planner or release qualification is introduced. Scoped native packages,
AI and custom extension execution remain separately owned routes.

Ordered native collection locators may be normal relative paths under the pinned
configuration's parent. Flow resolves those paths before comparing each member
with the exact absolute selected input, retaining order and digest checks.
Parent traversal is refused; this translates Renderflow's native collection
contract without expanding source scope or granting mutation authority.

## Purpose and scope

Refine the existing workspace shape into durable boundaries for the reusable
engine, delivery CLI, and extension SDK.

## Structural units

- **Core domain:** formats, transforms, graph, optimization policy, plan, build
  state, and domain errors.
- **Core application:** spec validation, registry assembly, planning, cache
  decisions, execution waves, output collection, and build results.
- **Ports/adapters:** filesystem, cache, command runner, renderers, AI providers,
  templates, assets, clock, and events.
- **Plugin SDK:** minimal versioned extension types and executor interface.
- **CLI:** command parsing, configuration locations, presentation, exit mapping,
  watch coordination, and completion.

## Boundary rules

The CLI delegates builds to core. Planner logic is pure with respect to I/O.
Optimization objectives are explicit inputs. Executors do not mutate the graph.
Plugins cannot access private core types. External commands use argv or typed
stdin/stdout modes with declared outputs. AI secrets are resolved from approved
secret sources and never serialized into effective specifications or caches.

### Proposed source placement

Keep the Renderflow workspace, CLI, API, SDK and core together under
`projects/renderflow/` during the proposed import. CLI, API and SDK can
continue referencing their own core. Preserve route and intermediate
validation for documents, images, audio and whole-file video. Temporal
reconstruction stays with Aniflow.
The [suite proposal](../../governance/proposals/ADR-0022-source-colocation.md)
preserves independent builds and forbids direct imports from sibling tools.

## Dependency direction

`renderflow-cli -> renderflow-core -> domain`; adapters implement inward-facing
ports. `renderflow-plugin-sdk` remains a narrow leaf dependency usable without
the CLI. No Aniflow, Optiflow, or Flow orchestration dependency is allowed.

## Communication patterns

Validated specs enter the core; immutable plans, typed events, and structured
results leave it. Content-addressed cache keys include relevant source,
configuration, transform implementation, template, and external tool identity.

## Significant constraints

Parallel waves require deterministic scheduling semantics and collision-free
output paths. Transform cost/quality values are policy inputs, not universal
truth. Remote/non-deterministic transforms require explicit cache and provenance
rules. Plugin compatibility follows semantic versioning and bounded capability.

## Relationship to system inventory

The existing three-crate workspace is aligned with the target shape. Refactoring
should strengthen it rather than introduce a suite-specific facade inside core.

## Assumptions and evidence gaps

Current Rust 1.94 minimum and edition 2021 differ from sibling projects; Flow
must integrate a named Renderflow release without imposing a shared toolchain.

## Open questions

- Should renderer adapters live in core feature modules or separate crates to
  control dependency and toolchain surface?

## Validation

Dependency checks, library examples, plugin compatibility fixtures, planner
property tests, deterministic build tests, and CLI delegation tests enforce the
architecture.
