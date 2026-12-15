---
schema: aether.architecture-decision/v1
id: flow-adr-0017
title: Observe native release cohorts without promoting declarations
kind: architecture-decision
status: proposed
owners: [egohygiene]
scope: [flow]
governed_by: [architecture-decisions]
supersedes: []
superseded_by: []
related: [flow-architecture, flow-adr-0010, flow-adr-0013, flow-adr-0016]
---

# ADR-0017: Observe native release cohorts without promoting declarations

Status: **Proposed**. Date: 2026-11-11. Relates to #51, #52, #70, #71, #72.

Flow coordinates independently released providers. Source registries, candidate
packages and installed binaries do not establish the same facts. The existing
extension compatibility decision must retain its meaning.

Introduce `flow.release-cohort/v1` and `flow.release-matrix/v1`. Inventory rows
retain missing target/profile/direction coverage. Their exact subject includes
artifact and contract pins, requirements and effects. A trusted host evidence port
returns independently verified publication, installation, contracts, runtime and
qualification observations bound to that subject. Evidence is not deserialized
from cohort JSON. A passed observation requires an evidence digest. Every fact
must pass for an implemented, pinned row to be green. Local file observation can
establish installation and contract bytes only, without launching anything.

Native adapters will translate provider-owned CLI protocols through existing
bounded process supervision. Providers retain their domain algorithms and native
acceptance decisions. Flow retains exact selection, intent, authority, state and
reobservation; no sibling crate dependency or second process engine is introduced.
Candidate contracts may support source development while published-artifact and
qualification cells remain unobserved. They do not advertise a qualified release.

Consequences: source progress remains usable and inspectable without false release
claims. Trusted host port implementations become part of the evidence boundary;
an arbitrary implementation that copies an untrusted assertion is unsuitable.
Checksums bind bytes, not publisher identity. Platform, dependency and native
proof gaps remain visible. No ADR is ratified by this checkpoint.

The public command delivery SDK exposes read-only matrix/doctor observations,
explicit candidate selection and exact local-input composition. Native candidate
approval acknowledges both unqualified artifacts and trusted-unconfined execution.
It does not create a release qualification fact. Native operation state and CLI
translation remain separate from older v1 Optiflow scope plans and graph state.

## Existing-video import continuation

One source-video-import-v1 route may translate an explicit native MP4 import
request through the existing pinned candidate approval/runner/receipt owner.
The exact native descriptor must advertise the copied owner request schema.
Source/provider/tool identities, native intent/plan/status/completion and the
new FFV1 imported-master role are checked; raw H264 is never relabeled a master.
Flow status describes retained acceptance and current bytes, not a new native
reprobe or imported-history claim. The matrix retains missing artifact and
qualification evidence and unsupported Windows execution. This continuation
adds no media algorithm, backend fallback, install, creative or publication
authority. Proposed status remains unchanged; authored controls are NOT RUN.

## Local summary continuation

A distinct publication-summary-local-v1 native row may compose the exact
Renderflow recipe, native deployment profile/catalog and retained candidate
status. It requires read_originals/write_new_outputs/ai/loopback_network plus
the ordinary trusted candidate acknowledgement. Remote credentials/endpoints,
automatic model installation and hidden retry/substitution are unavailable.
The canonical-build-v1 offline/no-AI row is unchanged.

Nested source/profile/catalog/preparation pins are current before every native
call and retained readback. The selected native profile's bounds remain exact;
no Flow portable context/RSS/disk/hard-cost promise is discarded in translation.
A native candidate or disabled receipt is not a reviewed/publication artifact.
Resume can admit an exact completed native receipt, but never replays an uncertain
generation. The existing runner, domain validators and approval owner remain.
This source-only continuation does not ratify the ADR or qualify a release.

## Two-holon pilot recovery continuation

The existing manual-SRT pilot composes native Aniflow and Renderflow rows.
Its read-only per-stage inspection projects exact provider/contract/configuration/
source/output identities and recovery diagnostics even when another stage is
blocked. It checks the saved plan and exact candidate/released start markers.
Both existing execution paths require matching start markers before reuse.

Inspection deliberately does not deserialize released declarations into trusted
evidence, invoke a provider or approve a replay. Actual standalone and
interrupted-and-resumed released-provider proof remains required. The earlier
Optiflow/Aniflow restore-and-assess proposal is retained; this continuation does
not claim its scans ran. Proposed status remains unchanged.

## Deliberate pilot boundary continuation — December14,2026

The existing fixed pilot can pause after a uniquely selected nonfinal accepted
stage, before later native state/start markers or aggregate handoff exist.
Exact plan/authority/native receipt/start-marker relationships are retained in a
private partial record. Old complete-run SDK signatures remain; additive control
returns a typed pause without introducing a runner or domain implementation.
Ordinary continuation still requires original current authority and accepted
receipts. Missing/foreign/changed evidence or a boundary already crossed refuses.
A read-only pause projection cannot authenticate release declarations, establish
actual standalone/interrupted-resumed proof or grant publishing authority.
The source procedure and authored controls are unrun; this proposal is unratified.

## Finishing continuation — December 15, 2026

The finite finishing route translates the native coordinator's v1–v9 requests,
plans, per-variant statuses and exact resume through the existing native owner.
Its primary input is the currently accepted master; selected tools/assets are
additional exact file pins. The native coordinator root and new delivery root are
disjoint children of the reserved Flow native workspace. No master is recopied
or relabelled as a newly generated clean delivery.

Fresh execution creates only private output directories after existing authority.
Recovery keeps the original coordination digest and start marker; it does not call
fresh-plan against occupied output mappings. Native resume/status reobserve the
source and child owners. Flow checks all required variants, preserves optional
failures and checks actual final-file share bytes against the exclusive cap.
Retained readback rehashes selected/output bytes and preserves its limited scope;
it neither reruns native QC nor infers creative/publication/release qualification.
No new media, process or state engine is introduced. This source continuation
leaves the ADR proposed and all execution/qualification controls NOT RUN.

## Finite publishing composition

An additive publishing-journey format embeds an ordinary frozen source/import
plan and reusable explicit finishing settings. Existing project v1 and upscale
formats keep their meanings. Source-plan export creates no authority. A separate
materialization step waits for retained source acceptance, correlates a selected
manual SRT with native lyric input when captions are requested, binds only the
unique actual original/master and writes a fresh ordinary finishing plan.
Native finishing still reobserves parent/QC/review facts before any transform.
Record readback rechecks exact current selections without executing providers.
No automatic later-stage approval, graph runner or qualification is introduced.
