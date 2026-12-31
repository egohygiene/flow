---
schema: aether.architecture-document/v1
id: flow-decisions
title: Flow Decisions
kind: architecture-document
version: 0.23.0
status: draft
owners:
  - egohygiene
created: 2026-08-13
updated: 2026-12-31
governed_by:
  - architecture-decisions
depends_on:
  - flow-principles
  - flow-epistemology
  - flow-foundations
  - flow-system
  - flow-architecture
related:
  - flow-methodology
  - flow-roadmap
supersedes: []
---

# Flow Decisions

## Deliberate pilot pause continuation

The existing proposed native-cohort boundary now includes an explicit partial
pause after a nonfinal accepted stage, exact retained plan/authority/native
receipt/start-marker bindings, and ordinary explicit continuation. A boundary
already crossed by later native work refuses rather than inventing a historical
stop. Retained pause inspection is read-only; actual direct-provider, native
reuse/failure, host and release proof remains unperformed. The proposal remains
unratified.

## Pilot recovery continuation

The proposed native-cohort boundary now documents shared start-marker checks
and per-stage read-only inspection over the existing two-holon manual-SRT pilot.
No new orchestration engine, serialized release authority, automatic adoption or
uncertain native replay is introduced. The older restore-and-assess scenario
and all actual standalone/released-provider proof obligations remain retained.


## Local summary consumer continuation

Proposed ADR0017 now includes a separate bounded native local-summary profile.
Exact selected text/deployment/catalog/preparation pins, explicit loopback/AI
effects and ordinary per-plan approval feed the existing Renderflow runtime.
Readback preserves candidate-only authority and never retries inference.
The proposal remains unratified; native/semantic/host/release checks are NOT RUN.


## Imported-video adapter continuation

The proposed native-cohort boundary in ADR0017 now includes one finite existing-video import translation through the ordinary pinned runner and separate exact approval. Native Aniflow acceptance and retained Flow evidence remain distinct from creative/native/host/release qualification. Existing proposed status is unchanged.


## Complete temporal resource continuation

Proposed ADR0020 now covers consuming complete Aniflow temporal source/cache/remaining report families through the existing pinned runner, while retaining unavailable behavior for old providers. Exact configuration, independent cache/device and no-authority protocol boundaries remain. The proposal is unratified/null; source integration and authored controls are not executed native qualification.


## Temporal project and CPU report continuation

Proposed ADR-0020 now includes explicit matching v2 project/preset/selection
transport for optional RIFE and distinct CPU retained-capacity reports over the
existing runner. V1's no-interpolation contract remains. Combined temporal
capacity cannot be inferred from spatial reports. The proposal remains
unratified/null; neither source commits nor draft PRs establish acceptance.


## Purpose

This document indexes significant suite decisions and preserves their context,
trade-offs, and review triggers.

## Decision governance

Record decisions that alter capability ownership, dependency direction, public
contracts, safety invariants, provenance policy, workspace/release structure, or
long-lived operational behavior. Routine implementation choices do not require
an ADR.

## Storage mode

Indexed ADR records. Suite decisions live below `governance/decisions/`; holon-
specific decisions live in each holon's `DECISIONS.md` until their volume
justifies separate ADRs.

## Status definitions

- **Proposed:** ready for review but not governing.
- **Accepted:** governs new work.
- **Superseded:** retained for lineage but no longer governs.
- **Deprecated:** discouraged during a transition with a named replacement.

## Decision index

| ID | Title | Status | Accepted | Supersedes | Review trigger |
| --- | --- | --- | --- | --- | --- |
| [ADR-0001](decisions/ADR-0001-holonic-monorepo.md) | Consolidate the suite as nested holons | Superseded | 2026-08-13 | Separate-repository constraint in the original Flow issue | Superseded by ADR-0004 |
| [ADR-0002](decisions/ADR-0002-provenance-preserving-derivatives.md) | Preserve source evidence and issue honest derivative claims | Accepted | 2026-08-13 | None | Standards, legal requirements, or supported signing model materially change |
| [ADR-0003](decisions/ADR-0003-docs-first-initialization.md) | Initialize Flow with architecture before implementation | Accepted | 2026-08-13 | None | Architecture is accepted and adapter planning begins |
| [ADR-0004](decisions/ADR-0004-federated-suite-contracts.md) | Keep holons federated behind versioned contracts | Accepted | 2026-08-21 | ADR-0001 | A required capability cannot be composed through a released interface |
| [ADR-0005](decisions/ADR-0005-federated-extension-authority.md) | Separate extension declarations from operator authority | Accepted | 2026-09-12 | None | A required execution mode cannot preserve the same trust and evidence boundary |
| [ADR-0006](decisions/ADR-0006-bounded-process-transport.md) | Bound process transport with a deterministic JSON Lines transcript | Accepted | 2026-09-16 | None | A released provider or real runner cannot preserve the profile's framing or termination semantics |
| [ADR-0007](decisions/ADR-0007-root-confined-artifact-acceptance.md) | Accept artifacts through root-confined host observations | Accepted | 2026-09-20 | None | A released adapter cannot preserve the root, locator, or deterministic content-identity profile |
| [ADR-0008](decisions/ADR-0008-locked-execution-subjects.md) | Require exact locked package and executable subjects | Accepted | 2026-09-21 | None | Authenticity evidence, launch-time file binding, or transitive runtime identity changes the subject boundary |
| [ADR-0009](decisions/ADR-0009-process-authority-isolation.md) | Bind process authority to explicit isolation evidence | Accepted | 2026-09-21 | None | A real sandbox, authenticated host evidence, or new authority dimension changes the preflight boundary |
| [ADR-0010](decisions/ADR-0010-bounded-direct-process-supervision.md) | Bound direct provider launch and supervision | Accepted | 2026-09-21 | None | Sandbox enforcement, descriptor-bound launch, process-tree containment, or durable interruption changes the runner boundary |
| [ADR-0011](decisions/ADR-0011-durable-run-state.md) | Persist prepared intent and acceptance in immutable local snapshots | Proposed | Pending review | None | Migration, distributed writers, automatic recovery, authenticated state, or stronger durability changes the boundary |
| [ADR-0012](decisions/ADR-0012-fresh-graph-assessment.md) | Require fresh prerequisite evidence for durable graph execution | Proposed | Pending review | None | Scheduling, cross-plan reuse, or concurrent artifact mutation changes the assessment boundary |
| [ADR-0013](decisions/ADR-0013-optiflow-native-read-only-adapter.md) | Pin Optiflow v0.1.1 behind a native read-only adapter | Proposed | Pending review | None | A released mutation contract, native protocol revision, or generic graph composition changes this boundary |
| [ADR-0014](decisions/ADR-0014-operational-observability.md) | Keep operational observability separate from domain evidence | Proposed | Pending review | None | Pilot feasibility, exported data, shared-package selection or external mapping stability changes |
| [ADR-0015](decisions/ADR-0015-ai-preparation.md) | Separate local AI preparation bytes from invocation readiness | Proposed | Pending review | None | Runtime-native identity, released adoption, credentials or hardware/egress proof changes |
| [ADR-0016](decisions/ADR-0016-product-command-delivery.md) | Deliver product commands through existing released adapters | Proposed | Pending review | None | Additional released routes, graph execution or native recovery changes the command boundary |
| [ADR-0017](decisions/ADR-0017-native-release-cohorts.md) | Observe native release cohorts without promoting declarations | Proposed | Pending review | None | Published provider contracts, qualification evidence or stronger host trust changes the boundary |
| [ADR-0018](decisions/ADR-0018-authenticated-release-admission.md) | Admit independently authenticated released native rows | Proposed | Pending review | None | Native report producer, verifier trust, release metadata or host/runtime policy changes |
| [ADR-0019](decisions/ADR-0019-publisher-runtime-and-delivery-scope.md) | Separate publisher trust, runtime readiness and delivery review | Proposed | Pending review | None | Bootstrap trust, refreshed proof scope or review/package ownership changes |
| [ADR-0020](decisions/ADR-0020-frozen-managed-upscale-journey.md) | Separate managed preparation, upscale projects and distribution evidence | Proposed | Pending review | None | Effect, packet, project or Homebrew boundary changes |

## Active decisions

[ADR-0017](decisions/ADR-0017-native-release-cohorts.md) is proposed with #72 for
release cohort evidence and native CLI translation. It has not been ratified.

[ADR-0014](decisions/ADR-0014-operational-observability.md) is proposed with #15.
It records the suite operational observability boundary and remains pending
maintainer review and the two CLI pilots. Existing ADR statuses are unchanged.

ADR-0011 is proposed with Flow #49 and remains subject to maintainer review.
Its implementation merged in PR #63. ADR-0012 is proposed with Flow #64, the
first bounded checkpoint under #31. ADR-0013 is proposed with Flow #50 for
the first independently verified released-provider integration.

The indexed ADRs are authoritative. Summaries in other documents must link back
to them rather than recreate rationale.

## Deprecated and superseded decisions

ADR-0001's monorepo direction is superseded by ADR-0004. Holon independence,
typed contracts, deterministic planning, safe subprocesses, validation, and
recovery remain governing constraints.

## Repository placement under review

[Draft ADR-0022](proposals/ADR-0022-source-colocation.md) records the
[December direction](https://github.com/egohygiene/flow/issues/88#issuecomment-8233848828)
and conditions for changing the placement portion of ADR-0004. ADR-0004
remains accepted. The draft has no acceptance date or supersession effect.
It preserves ADR-0005 extension authority and all provider acceptance gates.
The proposed successor applies only to physical placement and the reviewed
asset registration exception. Record approval, effective revision and
the superseded clauses together. Until then use the [phase record](../../work/88/CHECKPOINT.md)
to distinguish rehearsal from adoption.

## Historical decisions

None beyond the superseded issue constraint.

## Evidence gaps and open questions

Capability-specific library-versus-process adapter selection remains an
implementation decision. Provider compatibility ranges and shared extension
envelope granularity are governed by ADR-0005 and may evolve through additive
contract-set revisions. ADR-0007 closes the portable artifact-binding and
host-observation decision. ADR-0008 closes exact package/executable content
matching while explicitly leaving signatures, publisher authentication,
transparency verification, launch-time file binding, enforced process
isolation, and real process supervision open after ADR-0006's host-neutral
transcript profile. ADR-0009 closes the portable per-invocation authority and
isolation-evidence vocabulary while explicitly leaving operating-system
enforcement and evidence authentication open. ADR-0010 closes the bounded
trusted-unconfined direct-child lifecycle while leaving sandbox enforcement,
authenticated evidence, process-tree containment, descriptor-bound execution,
durable interruption, retry, and resume open.

Those omissions describe the scope of ADR-0010, not an absence of later library
implementation. The durable kernel and graph assessment have since merged;
the native read-only Optiflow adapter and its receipt validation have also
merged. ADR-0011, ADR-0012 and ADR-0013 remain **Proposed / Pending review**.
Implementation or PR merge alone does not accept a proposed decision. Their
original records and the accepted/superseded status of earlier ADRs are retained.

## Expected mandatory-tool transport

Proposed ADR-0020 now records optional expected pin transport, protected locators
and current file identity readiness, plus explicit CPU local/managed locator
transport through the same preparation/source owners. Native domain/banner/
filter/model/prefix/host admission, acquisition and exact resume stay
Aniflow-owned. CPU reports cannot fabricate a GPU or NCNN remaining credit.
The proposal remains unratified/null; source snapshot alignment is not executed
native/schema-engine qualification or release availability.

## Separate transaction proposal

[ADR-0021](decisions/ADR-0021-qualified-optiflow-transactions.md) is **proposed**.
It describes a separate qualified native mutation boundary while preserving the
immutable read-only adapter and native journal ownership. It records no accepted
architecture, mutation execution or real qualification.

## Local HEVC candidate binding

The [video preset boundary](../foundation/ARCHITECTURE.md#video-preset-planning)
keeps planning offline and adds a separately approved single-step CLI bridge.
Renderflow owns validation and exclusive local publication. Flow checks the
receipt against the pinned job and independently hashes the retained output.
This source experiment grants no release, automatic retry or upload authority.

## Preview publication dependencies without running them

[Publishing dependency preview](../foundation/ARCHITECTURE.md#publishing-dependency-preview)
uses the same resolution as project creation. The result is advisory. A preset
cannot introduce executable hooks or confer authority to publish. Native owners
retain admission, execution and output validation.

## Compose studio work from independent owner plans

The [studio selection](../foundation/ARCHITECTURE.md#studio-publishing-selection)
uses one required member per selected finishing recipe. This preserves the
native owner's exact settings and makes independent revalidation possible.
A clean master can feed several children. The existing pilot and journey
documents retain their contracts. A destination remains a local selection.

## Reuse the provider checks across publishing routes

Keep HEVC execution at the existing Renderflow boundary. Flow controls
selection, dependencies and retained acceptance. A separate preview and
approval covers each requested encode, including chained encodes. Recheck
a retained result against its bound inputs, tools and current output.

Use the native Optiflow read-only contract for inspection. Keep studio and
pilot packages distinct and project verified records only for the existing
readiness consumers. An assignment or matching measurement never counts as
creative approval, release qualification or a remote operation.

## Guide one Studio operation at a time

Present a single entry point over the existing selection, planning, catalog
and private package owners. Every suggested command is data. Use bounded
argument arrays and quote literal arguments for display. Require a separate
operator decision for preparation, execution, recovery and packaging.
A local installation or visible output alone never grants authority. Keep
fresh starter files, test media and personal media in disjoint workspaces.

## Refresh selected Studio targets without granting execution

Keep the [extension resolver](../../integrations/extension-contract.md)
and the installed Studio snapshot behind one preview. A reviewed packet
limits the target universe. Operators explicitly choose outputs before
using an existing execution path. A processor declaration cannot become a
shell command. A new lock triggers a new review even when retained media
can be independently reverified. Preserve full native plan and approval
bindings across cohort changes. Record estimates and rehearsal receipts
separately from installation, encoder and release evidence.
