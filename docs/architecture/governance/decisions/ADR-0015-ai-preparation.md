---
schema: aether.architecture-document/v1
id: flow-adr-0015
title: Separate local AI preparation bytes from invocation readiness
kind: architecture-document
version: 0.1.0
status: proposed
owners: [egohygiene]
created: 2026-11-10
updated: 2026-11-10
governed_by: [architecture-decisions]
depends_on: [flow-architecture]
related: [flow-decisions, flow-adr-0005, flow-adr-0008, flow-adr-0014]
supersedes: []
---

# ADR-0015: Local AI preparation evidence

Proposed for #80, acceptance pending. Source inclusion or merge does not adopt it.

November 12 source delivery extension: main command AI preparation/doctor and
marker-pinned status reuse the existing setup owner and private bundle contract.
Matched bytes remain partial; no socket/runtime/model acquisition or invocation
authority is added. The separate provisional utility remains compatible.

The current native Renderflow profile declares preparation but does not observe
weight bytes or prove local execution. Define a Flow-owned proposed nonsecret
profile and a separate private deployment/preparation declaration. Read-only
inspection may match explicitly pinned runtime/model/config files, but must
report native model identity, hardware, license review and offline enforcement
as unverified. Matched bytes grant no extension, launch or publication authority.

Reuse existing extension locks, exact subjects, per-invocation effects and secret
handles. No new router, gateway, installer, model format
or shared dependency is justified. Domain adapters retain their own contracts
and adopt only through reviewed immutable releases. Local inspection refuses
remote execution; missing local subjects never imply fallback or acquisition.

The alternative of treating a loopback URL, catalog alias or supplied pin as
ready would conflate declarations with runtime observations. The alternative of
forcing holons to depend on Flow would violate federation. Bounded explicit
file inspection addresses a narrower gap and preserves those boundaries.

Two bounded reads are ordinary observations, not atomic snapshot/launch binding.
Actual runtime-native identity, selected hardware/resource enforcement, egress
isolation, useful inference and credential/configuration handoff remain open.
Seven source-authored cases and closed schemas are uncompiled/unvalidated;
qualification stays deferred to #88 last. No prior ADR status changes.

Additive source checkpoint: explicit selected-file setup derives current pins
and reuses the existing inspector before producing a private preparation. A
portable doctor projects fixed manual actions. A provisional delivery utility
may persist only new private documents; no service/model/native check or
installation is implied. This remains a proposal and does not adopt the suite
profile in a domain holon or create a second configuration resolver.

## Proposed nonsecret configuration selection — December 9, 2026

A narrowly owned pure resolver can supply the existing complete preparation
profile from an explicit base, user/project patches, recognized environment
and explicit invocation settings. It is the one owner for this profile's
precedence, not a general application configuration framework or a competing
domain runtime format. Layer and effective-profile identities remain distinct.
Deployment endpoints/paths, credentials and invocation authority remain in
their existing separate owners.

New command delivery reads only the recognized bounded environment keys and
selected bounded patch documents. The SDK reads no environment/files. Existing
setup/doctor and exact preparation pin validation consume the resolved profile
without rewriting old requests or live locks. No model/service is discovered,
installed or invoked; this remains proposed source with qualification and
released domain adoption pending under #80/#88.
