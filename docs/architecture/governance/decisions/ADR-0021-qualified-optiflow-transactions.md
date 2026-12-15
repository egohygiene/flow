---
schema: aether.architecture-decision/v1
id: flow-adr-0021
title: Separate qualified native transactions from read-only candidates
kind: architecture-decision
status: proposed
owners: [egohygiene]
scope: [flow]
governed_by: [architecture-decisions]
supersedes: []
superseded_by: []
related: [flow-architecture, flow-adr-0010, flow-adr-0011, flow-adr-0013, flow-adr-0017, flow-adr-0018]
---

# ADR-0021: Separate qualified native transactions from read-only candidates

Status: **Proposed**. Date: 2026-12-15. Owner: Ego Hygiene.
Tracks [Flow #88](https://github.com/egohygiene/flow/issues/88).
No ratification, mutation or release qualification is recorded.

## Context and evidence

The historical Optiflow v0.1.1 adapter is read-only. Current source contains
separate execution/mutation/recovery/finalization owners, while its Cargo version
and real native qualification remain gated. Cross-tool source progress must
preserve that separation instead of turning an ordinary candidate acknowledgement
into source mutation authority. Native protocol source is Optiflow
`47a84ad131d7670b6b21ca9f5826d30bb389c1fc`; descriptor inventory is a separate
source dependency, [Optiflow #266](https://github.com/egohygiene/optiflow/pull/266).

## Proposal

Add a distinct finite public SDK/CLI boundary over exact native plan and approval
documents. Require the exact admitted v0.2 artifact, compiled protocol documents
and current opaque authenticated owner/native/host evidence. An additional owner
requirement binds exact selected volume ids/capabilities and same/cross-filesystem
coverage. This document's JSON format cannot itself construct trusted authority.

Reuse the existing bounded process supervisor and private create-only evidence/
lock primitives. Preserve the native journal as sole mutation/recovery owner.
Record a start marker before each mutating call and capture the exact outcome.
Initial dry-run and live quarantine remain different facts. Explicit status,
resume and one-action restore retain native phase semantics; an ambiguous or
irreversible history cannot enter ordinary replay.

Finalization requires the exact native retained-copy manifest/preview, separately
created native irreversible authorization and separate Flow authorization with
current admission again. Ordinary quarantine/restore approval grants no disposal.

## Rationale, trade-offs and consequences

Separating this boundary preserves historical read-only guarantees and avoids
copying filesystem algorithms or a second transaction engine. Exact recent host/
volume qualification is restrictive: missing evidence blocks native calls even
when source exists. Native standalone inspection/recovery remains independently
available; Flow status is explicit read-only native-journal observation and does
not verify current source bytes.

Source candidates and arbitrary deserialized reports are insufficient. This
proposal does not publish v0.2, weaken native refusal gates, claim physical
reclamation or infer backup/disposal/creative/publication authority. Real native
disposable-volume, remount/disconnect/property/recovery and release proof stays
separate. Simulated faults do not become physical-disconnect evidence.

## Review triggers and validation

Review against real supported-host qualification and signed owner reports, native
scope/effect/volume semantics, interruption/ambiguous state and exact finalization
idempotency. Independent native and Flow controls must prove parity before release.
All authored compiler/tests/schema/native/filesystem/CI controls are **NOT RUN**.
Existing accepted records are not superseded and this proposal remains unratified.

## PNG continuation

A separate fixed PNG selection/approval family reuses the same bounded provider
capture and opaque admission owners, with exact additional OxiPNG and independent
validator pins. Native candidate publication and a later independent current
replacement review remain distinct. Source-preserving generation, restorable
replacement and irreversible retained-original disposal each have their own exact
authority documents. Unknown starts are latched and cannot replay as fresh work.

Standalone PNG finalization is a native source dependency over the existing batch
disposal primitive, not a Flow filesystem implementation. Its public native
qualification refusal remains intact. Native plan fields that say unqualified
source remain unchanged; no serialized marker upgrades them into released
authority. The proposal is unratified and all executable controls remain NOT RUN.
