---
schema: aether.architecture-decision/v1
id: flow-adr-0020
title: Separate managed preparation, upscale projects and distribution evidence
kind: architecture-decision
status: proposed
owners: [egohygiene]
scope: [flow, aniflow]
governed_by: [architecture-decisions]
supersedes: []
superseded_by: []
related: [flow-architecture, flow-adr-0019]
---

# ADR-0020: Frozen managed upscale journey

Status: **Proposed / Pending review**. Date: 2026-12-10. Related: Flow #71,
#75, #78 and Aniflow #299, #302. Approval: null. Source changes and PR merge
do not ratify this proposal.

## Context

The convenience managed configuration selects tools/models, while Flow's
ordinary source route intentionally accepts only an exact native recipe. A
publishing project requires timed lyrics; a plain upscale does not. An install
channel also cannot prove codec, model, GPU or publishing readiness.

## Proposed decision

1. Add a separate managed preparation request/plan/approval/receipt family.
   Exact preparation and ordinary source cohort rows share one physical Aniflow
   executable/descriptor, but declare separate effects. Selected managed
   acquisition is explicitly acknowledged in addition to candidate/process
   acknowledgement.
2. Keep package selection, acquisition, complete original package receipt/member
   checks, conservative retention and current status in Aniflow. Flow passes
   fixed argv through its existing bounded direct-child runner, retains exact
   private evidence and obtains fresh owner readback before binding a normal
   native plan. No sibling Rust dependency is introduced.
3. Use a distinct upscale-only project family. Do not make manual SRT optional
   in the established publishing project contract. Video processing uses a
   second approval over the frozen native plan.
4. Distribution adapters must consume actual versioned assets/checksums and
   preserve source, descriptor, cohort and runtime requirements. Homebrew
   generation is not publication, authenticity or native qualification.
   Exact FFmpeg8.0.1 and the selected GPU/model requirements remain visible.

## Consequences and alternatives

The additional preparation step leaves a durable inspectable handoff and keeps
network/cache effects outside a media-only approval. Partial preparation is
retained, not adopted by existence or automatically retried. Opaque pass-through
of convenience JSON into native v1 and implicit install-on-run were rejected
because they would hide selection/effect changes. An exact marker and current
owner status remain necessary; a successful child exit alone is insufficient.

## Review and verification

Review profile identity, duplicate/unknown fields, missing retention, changed
source/model/runtime/license, candidate and network acknowledgement, output
overlap, interrupted preparation, ordinary native binding and no-SRT authoring.
All current executable checks and native/Homebrew qualification are **NOT RUN**
under the user's explicit deferral. No release or policy acceptance is claimed.
