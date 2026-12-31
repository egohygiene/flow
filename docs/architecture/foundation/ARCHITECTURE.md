---
schema: aether.architecture-document/v1
id: flow-architecture
title: Flow Architecture
kind: architecture-document
version: 0.67.0
status: draft
owners:
  - egohygiene
created: 2026-08-13
updated: 2026-12-31
governed_by:
  - architecture-architecture
depends_on:
  - flow-system
related:
  - flow-methodology
  - flow-decisions
supersedes: []
---

# Flow Architecture

## HEVC supervisor cancellation

For HEVC probe and export only, Flow supplies the trusted local Renderflow
CLI with a private, empty stdin pipe and `RENDERFLOW_HEVC_PARENT_PIPE=1`.
The provider treats closure as cancellation. Flow closes its writer on
cancellation or timeout and allows up to five seconds for the direct child
to exit before forced termination. This protocol works with a blocked
SIGINT/SIGTERM mask inherited from Flow. The provider owns its encoder,
private stage and exclusive publication. Flow retains uncertainty after
a forced stop or a possible commit. Other native and extension callers
keep their existing stdin and signal behavior.

## HEVC readiness

The `ffmpeg-probe` preview binds the request digest, selected preset,
provider and media tool identities separately from export. Only a fresh
probe approval and both trust acknowledgements permit a call to the
Renderflow diagnostic with synthetic frames. Flow verifies the result
against the bound tools. Readiness, export permission and host qualification
are independent. A failed route has no automatic fallback.

## Measured HEVC export evidence

A pipeline step or Studio HEVC configuration may opt into Renderflow
receipt v2 before preview. Flow includes that choice in the approval
and requires a matching measured receipt during both submission and
retained-file inspection. Only the producer owns FFmpeg calls and media
validation. Flow verifies evidence and pinned identities. Version 1
remains the default and cannot satisfy an explicit v2 request.

## Video preset planning

Flow resolves versioned preset references, explicit artifact paths and dependencies
into a read-only plan. The plan describes provider requirements and grants no
execution or publication authority. Discovery requires no installed encoder.

For a complete video, Flow targets Renderflow's existing whole-file transcode
boundary. That provider owns host and media probes, executable arguments,
candidate creation, validation, recovery and accepted media receipts. Aniflow
continues to own temporal processing, assembly and master finishing. A completed
master can serve as a new input. Flow must bind returned receipts to the planned
inputs, settings and provider before coordinating later work.

For [#192](https://github.com/egohygiene/flow/issues/192), a separate local
`ffmpeg-export` command binds exactly one planned step to an explicit Renderflow
executable and media tool directory. The preview hashes the request, input,
effective settings and programs. Only approval of that preview and explicit
trust of the unconfined candidate enable execution. Flow rechecks the receipt
and final bytes before downstream use. Ambiguous results require local review.
Multi-step execution and host qualification remain open. The HandBrake adapter
retains its own capability and preset checks.

## Deliberate pilot stage boundaries

The existing fixed two-holon pilot may deliberately pause after an accepted
nonfinal stage, before any next-stage start marker or native run is created.
Candidate and released authority remain separate, and the original run API
retains its complete-handoff behavior. A private pause record binds exact plan,
authority, accepted native receipts and start markers; it is a partial result
with no aggregate completion or publishing authority.
Continuation reuses the ordinary current accepted stage evidence and refuses
missing/stale/foreign markers or uncertain work. The read-only pause projection
cannot authenticate a serialized release declaration or prove an actual native
interruption/resume session. No new runner, domain engine or sibling dependency
is introduced.

## Two-holon pilot inspection

The existing fixed manual-SRT pilot is the current Aniflow/Renderflow source
composition for Flow3. An additive read-only inspection projects the exact
saved plan, native contract/row/provider/configuration/input identities, start
markers, accepted outputs and per-stage recovery diagnostics. One blocked
stage does not hide another stage's accepted results. Candidate and released
execution continue through their existing separate authority paths; inspection
cannot authenticate a serialized release admission or authorize replay.

Started markers are checked before retained stage reuse in both paths. An
unknown, stale, orphaned or missing marker requires explicit reconciliation.
The earlier restore-and-assess document remains an independent retained
scenario proposal; no inspection report pretends its Optiflow rescan ran.
Standalone/native/released interrupted-and-resumed proof remains real evidence
required by Flow3/51/52/53, separate from authored source and fixtures.


## Optional local summary consumer

A distinct publication-summary-local-v1 native profile composes Renderflow's
existing exact-text recipe, private deployment profile/catalog and candidate
receipt/status contract through the ordinary pinned runner and plan approval.
The canonical build profile retains its AI/network denial. This separate row
requires explicit AI and loopback-network effects and never inherits ambient
credentials or permits a remote endpoint. Nested configuration and preparation
pins are reobserved before launch and retained readback. Native profile budgets
are selected explicitly; unsupported portable hard resource/cost guarantees
are refused rather than translated. This is not a second inference runtime.

A completed native summary stays review-required supporting text. Current
receipt/CAS relationships, model claims, semantic review, publication and actual
release qualification remain distinct. Interrupted attempts can only read an
exact completed native receipt; they never replay an uncertain model call.


## Existing video import adapter

A fixed source-video-import-v1 native route forwards one explicit MP4 import request to an independently built and byte-pinned Aniflow candidate through the existing approval/runner/receipt owner. Flow checks the exact advertised request-schema snapshot, owner-supplied defaults, source/provider/tool pins, native plan/intent and current accepted imported-master projection. It neither extracts/upscales frames nor invents a clean role from a filename. The new FFV1 master may feed Aniflow's ordinary finishing-from-export path; foreign history, baked source marks and creative/proof/publication authority remain unattested. Read-only Flow status rechecks retained evidence/current bytes without claiming a fresh native reprobe. Matrix rows retain unsupported Unix-only Windows execution and all missing real artifact/qualification facts.


## Complete temporal resource evidence

Flow's preflight now consumes distinct complete temporal source/cache and retained-run reports only when the selected exact Aniflow descriptor advertises the corresponding contracts. The existing fixed runner and current provider/source/probe/preparation/configuration pins remain. Protocol checks bind spatial backend, independent RIFE device, source and derived cardinality/geometry, selected cache roots, no-authority effects and supported filesystem report families. Frozen temporal subconfiguration is checked against the retained native packet for resume. Domain memory/storage/clock and accepted-checkpoint algorithms remain Aniflow-owned. Older providers keep bounded doctor/source evidence and unavailable cost reporting. Logical declarations never become measured memory, reservations, processing approval or qualification.


## Explicit temporal project transport

Project/preset/selection v2 explicitly permits the independently selected native
RIFE configuration; matching v1 families keep their no-interpolation behavior.
Resolution does not upgrade versions, merge owner settings or choose a fallback.
The shared native transport protects every selected RIFE cache/tool/model path
alongside CPU locators. Native model/device/clock/admission algorithms remain in
Aniflow, including distinct accepted CPU-to-RIFE and versioned assembly bindings.

Readiness separately names spatial CPU and temporal device/RAM declarations.
Preflight preserves exact tool/source evidence but does not call unsupported
combined temporal fresh/remaining cost commands or present spatial-only capacity
as complete. All processing/qualification/approval flags remain false. Plain CPU
capacity reporting is a read-only estimate; native resume remains independent.
The exact two-resource owner snapshot is pinned in snapshot.json to Aniflow344.
No schema engine, native process, release or compatibility qualification ran.


## Expected owner tool bindings

The project authoring boundary carries optional exact mandatory-tool pins as
opaque owner configuration. Flow checks the closed transport shape, protects
explicit pin locators and compares selected current file identities during its
existing read-only readiness observation. Aniflow retains version/banner,
library/filter, model, source and native admission. Omitting pins preserves the
legacy declaration; their presence grants no launch, acquisition or approval.

Portable owner schemas are pinned source snapshots, not released providers.
Explicit spatial_backend now carries either existing Vulkan selection or CPU
local-prefix/checkpoint pins or exact managed catalog/package pins. Shared native
transport guards protect every CPU locator in both direct managed preparation
and project authoring. Complete model/native-scale/prefix/host admission,
acquisition, exact native checkpoint recovery and assembly stay Aniflow-owned.
No automatic fallback or sibling crate/algorithm dependency is introduced.

CPU readiness remains pending; it does not invent a GPU or infer host/quality
acceptance. Explicit resource preflight checks the CPU schema/backend/null-GPU/
tile identity. Target bypass additionally requires an observed already/above
target decision and zero selected neural roles. Plain CPU retained-run review
uses the distinct native CPU remaining/resource report families, same fixed CLI
and current preparation/configuration binding. No NCNN credit is relabeled CPU.
Complete RIFE source/cache/remaining capacity is available in source behind
matching pinned provider contracts. Older providers retain unavailable reports.
No real curated CPU runtime bundle or green release-matrix row follows.


## Explicit project owner preflight

The project preflight adapter composes fixed read-only Aniflow observations over
the existing pinned native runner. Installed source/preparation rows select one
physical provider and descriptor; current source/request/report identities are
rechecked. An explicit trusted-unconfined acknowledgement selects these bounded
read effects. Ordinary readiness/preview stay nonlaunching; dependency/media
approvals and acquisition/processing remain separate.

Complete source/frame reports remain private pinned owner envelopes. The public
summary carries bounded notes, declared target geometry and unavailable/blocked/
pending-native states, never processing readiness. Resume observations consume
the existing exact preparation/recipe/native remaining owner. Cache/pool and
accepted-copy placement uncertainty remain visible. No domain geometry, media,
checkpoint, acquisition or trust engine is copied into Flow. See proposed
[ADR-0020](../governance/decisions/ADR-0020-frozen-managed-upscale-journey.md).


## Owner readiness authoring before installation

The pure `project::upscale::owner_request` projection and explicit
`upscale-owner-request` delivery export the same versioned native request used
by preparation. Export reads only the selected project and writes one fresh
private document outside selected inputs/cache/tools and the reserved workspace.
It does not require a cohort or source/tool/model availability, launch a
provider, observe media, acquire dependencies or generate approvals. Exact
current project/output identities are reported separately from native admission.

Aniflow owns complete compatibility, pinned FFmpeg provisioning, explicit tiny
GPU inference and source-derived native resource review. Flow forwards optional
GPU/tile and separate source/output-pixel settings, displays declaration limits,
and retains an exact offline schema snapshot; it copies no domain algorithms.
All compiler/control/native checks remain NOT RUN. CPU integration, full-video
acceptance and actual distribution remain retained work. The proposed
[ADR-0020](../governance/decisions/ADR-0020-frozen-managed-upscale-journey.md)
records this elaboration without ratification.

## Unambiguous upscale source controls

The new upscale, managed preparation and Homebrew registration readers reject
duplicate object keys before normalization into owner configuration Values or
typed records. The shared bounded JSON reader also covers current Aniflow
machine envelope decoding. Existing byte limits and nesting bounds remain in
force; no new execution authority follows from a parsed document.

A separate explicit synthetic control harness consumes already-built candidate
binaries. It creates one fresh private fixture workspace, uses fake nonmedia
source/tool/model bytes, disables all acquisition, captures bounded direct argv
with deadlines and observes stale source/model/configuration, extra packet
members, wrong receipt and mismatched approval refusals. It never invokes
real FFmpeg/inference or treats synthetic status as native qualification.
Its version-only synthetic shims satisfy the explicit prerequisite protocol
while refusing source/filter/decode/encode calls. Compiler,
controls and actual native/platform/media/release checks remain deferred.
Operator navigation is in the [sprint ledger](../../work/71/UPSCALE-HOMEBREW-SPRINT-20261210.md).

## Homebrew artifact and suite-copy handoff

The repository-owned Homebrew generator consumes exact existing Flow package
manifests and unchanged owned package verification. It derives new normalized
native formula archives and an adapter record without editing the original
packages, downloading, building or publishing. Archive/tag/source/checksum
identity remains explicit; package byte verification does not authenticate a
publisher or establish native qualification.

The thin `distribution::homebrew` source owner freezes explicitly selected
Homebrew prefix resolution to physical executable/descriptor/license bytes and
exact adapter pins. It writes a source-candidate cohort and ordinary
suite-install request, with source and managed-preparation rows sharing one
Aniflow artifact. It grants no installation or media authority. The existing
suite installer performs explicit candidate acknowledgement, bounded private
copies and current receipt readback. Running the retained installed Flow binary
keeps both registered tools outside later Homebrew keg cleanup. Changed tools,
contracts or cohort require another installation/project/approval; caches and
private project runs retain their separate owners.

## Resource-policy diagnostics and owner observations

Flow readiness displays selected dimensional scale, per-video and per-frame
limits alongside its own output collection policy. Invalid numeric declarations
are blocked; well-shaped limits remain pending native observations. It never
copies source/storage/GPU algorithms or converts a cap into a measured cost.
Actual version and source/storage inspection remain explicit Aniflow commands,
with byte-bound private requests handed across the independent CLI boundary.
No new provider execution is added to Flow readiness or configuration preview.

## Read-only upscale readiness and explicit path resolution

Readiness observes current selected installation/source/mandatory-tool file
identities and distinguishes blocked prerequisites from pending native owner
checks. It never invokes a provider, probes media, acquires assets or equates
observed bytes with codec/GPU/free-space qualification. Exact FFmpeg8.0.1 and
curated native host objectives remain explicit.

The separate path-resolution command selects explicit values, then FLOW path
environment settings, XDG roots and documented HOME fallbacks. Project work
defaults below the selected repository's `.cache/flow/PROJECT_ID`; managed assets
use a separate XDG cache. It creates no paths and loads no configuration.
Resolved absolute paths are frozen into the project. Native child execution
continues with a cleared environment and explicit selected PATH.

## Explicit upscale command journey

Thin product commands expose project resolution/preview/configuration, selected
managed preparation approval/run/status, then an exact upscale plan/media
approval/run/status/resume. The upscale wrapper hash binds the preparation
receipt and the unchanged ordinary native plan. Current owner preparation
readback occurs before and after native operations. Existing native execution,
locking, temporal/domain acceptance, output hashes and explicit native resume
locator remain authoritative; no second runner or inferred retries are added.
Preparation and media approval families are intentionally incompatible.

## Upscale-only project authoring

The closed `project::upscale` family selects one source, an exact installed suite,
two shared-artifact Aniflow rows and explicit owner settings. It has no lyric,
caption or publication requirements. Its preset resolution replaces a whole
owner configuration explicitly; it does not merge ambient configuration or
invent approvals. Read-only preview records declarations and current file pins.
Configuration preparation writes a fresh private bundle and the separate
managed preparation plan without launching a provider or acquiring assets.
Exact project-record readback rechecks installation, source, owner request and
plan. Aniflow retains complete managed-settings validation. Existing publishing
project v1 and its required manual SRT remain unchanged.

## Frozen managed source preparation

A separate `native::managed` owner pins a source, convenience request, cohort,
executable and descriptor before selected Aniflow dependency preparation.
Preparation and the existing native source route have distinct cohort rows and
effect approval, while sharing exactly one physical Aniflow artifact. Only the
preparation row may declare managed cache writes, retention and selected asset
transport. The bounded direct-child runner and existing Aniflow envelope decoder
remain the transport owners; ambient environment and shell evaluation stay out.

Aniflow owns package acquisition, original receipt/member validation, retention,
frozen recipe construction and current preparation status. Flow owns its
private attempt, exact selected pins, effect approval and handoff. An exact Flow
receipt pin plus fresh Aniflow status binds the ordinary native source plan.
Dependency preparation does not approve media processing, imply a published
channel or qualify the host. The legacy native request and publishing project
families remain closed. See the proposed [ADR-0020](../governance/decisions/ADR-0020-frozen-managed-upscale-journey.md).


## Explicit installed audio-profile observation

A separate closed v3 observer selects four physical tools with six cohort rows:
Flow, released Optiflow, Renderflow and three Aniflow profiles for source video,
final-video QC and selected-policy comparison. The Aniflow rows share exactly
one captured executable/source/descriptor identity; profile declarations do not
imply another binary, implementation or qualification. Existing installation,
native planning, explicit approval and domain readback remain the owners of
effects and acceptance. V1 and v2 observers retain their earlier closed scopes.

The original measured Flow package remains unchanged. Its historical v2 source
projection is retained separately from a complete current-context Git comparison
with finite noncompiled exceptions. That observation binds unchanged tracked
inputs and included bytes without rebuilding, resealing or authenticating the
package. Exact newer provider captures form a distinct unsealed supplement.

The existing native final-video facade preserves the explicitly selected nested
presented-window request. Aniflow owns full decoded PCM, the separate exact
analysis view, loudness observations and current QC. Flow correlates exact
requests, source bytes, intents, supporting artifacts and retained attempts.
Completed status/resume reuses accepted work; it does not refresh current owner
QC. Numeric policy comparison, native meter/platform qualification, human review
and upload authority remain separate. The bounded installed observation is
recorded in the [checkpoint guide](../../work/75/INSTALLED-PRESENTED-QC-20261115.md).

## Explicit four-tool installed candidate observation

The music-publishing observer selects three provider rows in a separately pinned
candidate supplement and the existing installer derives one Flow self row. The
unchanged Flow package remains its own exact executable, descriptor and local
build subject; its historical sealed two-provider cohort is neither edited nor
claimed to cover the new candidates. A separately pinned product-input comparison
records reuse of the actual older Flow build when only documentation/observers
changed. The explicit v2 observer joins supplement, intent, receipt and all four
installed byte identities; historical v1 admission remains closed to its original
three tools. This is local supplied evidence without publisher authentication,
release publication, native-matrix qualification or human review authority.

## Reusable publishing project presets

A typed preset and explicit per-project selection resolve into the existing
publishing project contract. Selected video/manual SRT, metadata and workspace
are mandatory; optional overrides replace whole named settings rather than
performing an arbitrary deep merge. Resolution exposes semantic identities and
inherited/overridden fields without inspecting media or invoking providers.
Existing project preview/preparation, native approval, execution and recovery
remain the owners of current pins and effects; a preset grants no authority.

The additive selection-v2 resource envelope can replace a complete per-project
native limits record while preserving v1 selection and ordinary project bytes.
The existing project/native validators own supported bounds. Effective limits
enter project identity; explicit selection provenance and inherited/overridden
fields remain distinct. No budget grants authority or measures enforcement.
See [publishing presets](../../integrations/publishing-presets.md) and the
proposed ADR-0019 extension.

## Static publication artifact catalog

The static project owner joins fresh retained branch status with the existing
native artifact inventory to expose exact output files, target IDs, declared
locale branches and required/optional selection. Status is reobserved before
returning the catalog; missing branches and stale membership cannot be hidden.
This is private read-only coordination metadata. It performs no conversion,
translation review, content approval, packaging, release admission or publication.

## Requested release coverage

A separate coverage request enumerates the tool/interface/target/profile rows
the operator intends to qualify. The existing release matrix remains the
evidence owner. Coverage exposes omitted and ambiguous rows alongside blocked,
unverified and green rows, rather than letting a small declared cohort imply
universal availability. Requested coverage cannot establish whole-suite
qualification or create publication, installation or runtime evidence.

## Installation membership readback

The distribution owner bounds every directory entry and checks caller
cancellation during immutable installation readback. Unexpected large trees
cannot bypass the entry budget within a flat directory. Membership and current
file bytes remain observations, separate from launch, publisher and native
qualification; refusal preserves unknown material and existing management gates.

## Local planning deadline

Local input inspection, explicit native preparation and final source reobservation
share one caller-selected deadline and cancellation signal. A nested owner cannot
refresh the local planning budget, and a late success cannot become a returned
plan. Native resource limits keep their separate meaning; inspection limits do
not silently become execution limits or an input-freezing guarantee.

## Local AI asset observation

Preparation reads bounded bytes through a non-following, nonblocking held file
and compares descriptor/path identity and metadata throughout observation.
Hard-link aliases and changed subjects cannot become prepared assets. Portable
reports retain fixed reasons without paths or native errors. Byte preparation
still grants no runtime/model/offline qualification or inference authority;
platforms without the required identity observation remain unavailable.

## Federated support diagnostics

The diagnostics contract defines a metadata-only support profile for each
independently built CLI. Product-owned adapters use existing hashes and guarded
file I/O; the shared schema and conformance cases do not introduce a sibling
dependency or a shared observability implementation. Generated health states
describe compiled support and explicitly unknown runtime measurements. No
collector, raw-log reader, global subscriber, upload or domain evidence is
created by diagnostics. Unsupported exporter/host capabilities remain visible.

## Canonical scenario explanations

The local documentation viewer derives explanatory titles, setup descriptions
and expected decisions from each loaded canonical scenario ID and declaration.
Catalog families own reusable explanatory vocabulary; no second scenario/count
inventory is maintained. Catalog-qualified links and explicit evidence states
keep navigation, authored expectations and recorded execution claims separate.
Loading or explaining a recipe executes no provider, report or test.

## Adjusted native delivery selections

Delivery packages can explicitly select an accepted gain WAV or gain-video
derivative with exact retained native processing, matching final-file QC and
selected-policy check records. The original input remains anchored to the pilot;
an actual accepted clean master remains required. The existing package copier
retains the selected bytes and bounded history snapshots without transforming,
refreshing QC or granting released execution, review or upload authority. A
canonical lineage identity enters the payload's review subject, so changed
processing/QC/policy history invalidates prior review even for identical payload
bytes. Portable readback checks retained copy/history bindings independently of
the original host paths; it does not reproduce native or release qualification.

## Selected adjusted-audio video translation

A separate two-input native route binds the exact original video and accepted
gain WAV in order. Aniflow owns current gain-QC/policy admission, picture-copy
and explicitly selected AAC encoding, rational clocks, channel/tail preservation,
metadata and final-video acceptance. Flow verifies the returned input lineage
and confined video artifact through the existing native lifecycle. The result
is a video derivative requiring fresh encoded-file QC and human review; inherited
native variant labels cannot promote it into a clean archival master. No
automatic re-encode, trimming, approval or publication is introduced.

## Fresh final-file audio-QC translation

Separately selected native routes delegate final-lossless and encoded-video
measurement to Aniflow's existing resumable QC owners. Exact current source
bytes, full QC configuration and native intent bind each run. Their accepted
artifacts are supporting reports rather than replacement media. Retained report
content must agree with the captured owner report and exact final-file subject;
neither a WAV measurement nor retained status substitutes for a fresh encoded
video check. Selected-policy comparison, native/reference qualification and
human review remain separate. Existing authority, attempts and resume owners
are reused, with no automatic gain or policy choice.

## Selected audio-processing native translation

The native adapter can delegate explicit fixed gain through Aniflow's versioned
audio-processing plan/handoff facade. Flow binds exact selected inputs, native
configuration, provider/descriptor, source and output namespaces and supplied
authority. Aniflow retains gain/headroom decisions, PCM/tool validation and
native v3 acceptance. The existing native supervisor owns attempts and explicit
resume; no second runner or media engine is introduced. Current owner completion
is observed during execution, while retained status checks snapshots and bytes
without refreshing QC. Gain results remain derivatives requiring fresh exact-file
QC, selected-goal comparison and human review. Source support does not establish
an immutable qualified release or any publication authority.

## Publishing workflow guide projection

The local scenario showcase also loads a bounded source-guide catalog through
explicit local selection. Each guide names a pinned public source revision,
owning issue, input/output intent, stage owners, prerequisites and remaining
gates. Guide counts remain separate from canonical acceptance/lifecycle recipes
and observed reports. Strict local parsing and text-node rendering cannot promote
guide declarations into execution, release or review evidence; public source
links are allowlisted and never fetched automatically. This adds documentation
navigation, with no runtime planner, provider, uploaded data or new authority.

## Local AI setup command delivery

The main command SDK delegates selected-file AI preparation, redacted doctor and
marker-pinned setup readback to the existing `ai_preparation` owner. Existing
profile/asset schemas and the provisional utility remain compatible. Commands
do not invoke a runtime, contact even loopback services, acquire assets or grant
inference authority. Prepared bytes retain a partial/unqualified result; output
bundles stay private and outside selected asset/request scope. Proposed ADR-0015
continues to separate file identity from native/offline/model qualification.

## Locale-scoped static publication projects

Static projects bind explicitly supplied locale/source branches, required target
IDs and Renderflow-owned target/execution options to an installed canonical
publication row. Preview reads pins only; preparation writes a fresh private
bundle and delegates plans to the existing native SDK. Later branch execution,
approval and resume use that SDK unchanged. Status correlates accepted native
target IDs with the declared requirements without treating locale labels as
translation evidence or granting human/release/upload authority. Renderflow owns
conversion, locale content and artifact validation. No new runner or sibling
dependency is introduced; full #10 orchestration remains broader than this preset.

Ordered page branches preserve explicit native media types, geometry and pinned
publication metadata. Preparation uses the existing bounded immutable copier to
stage exact members below each configuration parent, as required by Renderflow's
relative collection contract. Only explicitly selected artwork locators are
rebound to those copies. Original pins remain part of project readback and native
plans bind the copied bytes. Preview performs no staging; neither operation
invents alt text, rights, geometry or human publication approval.

A separate finite staging budget is checked over every planned collection-copy
reference before source content observation or workspace creation. It counts an
original again for each locale copy and remains independent of native output
limits or peak-disk estimates. The omitted/default budget preserves prior project
identity and readback; explicit nondefault policy participates in that identity.

## Installed audio-check preparation

Delivery audio-check setup resolves an explicitly selected installed Aniflow
policy-check row against exact package bytes and supplied current-QC requests.
Read-only preview exposes source/configuration pins, destinations, goals and
reserved paths. Explicit preparation delegates plans to the existing native SDK
and writes an immutable configuration/plan bundle; it invokes no provider and
creates no approval. Later binding consumes separately supplied exact approvals.
Local preparation readback verifies retained scope and byte identity, without
refreshing Aniflow QC or granting execution/release authority. Package, source,
tool, installation and QC evidence namespaces remain outside the writable bundle.
The existing native supervisor and Aniflow domain owners retain execution and
audio acceptance. The [bounded installed journey](../../work/78/AUDIO-READINESS-20261115.md)
now observes this path through those owners. ADR-0019 remains proposed; local
execution does not add release, meter, human or publication authority.

Preparation retains exact request/configuration bytes and native plans, with the
prepared record written last. Reserved approval and native-run directories have
separate later owners. A failed preparation preserves its partial root and never
adopts, overwrites or deletes a retained bundle; repeat preparation needs a fresh
root. Preparation is local configuration writing, not an executable check.

Readback reconstructs setup from current pinned inputs and verifies exact core
membership, configurations and native plan records. It does not adopt unknown
core members or make retained QC current. Binding consumes complete separately
supplied approvals at the reserved paths and produces the existing readiness
request. Released authority still requires fresh opaque evidence at execution;
binding a retained approval cannot grant it or manufacture a review declaration.

The public command SDK exposes preview, explicit preparation, readback and
supplied-approval binding through closed long-form argv and versioned envelopes.
Task aliases delegate to those same commands. Setup commands accept no provider
execution, automatic approval or verification-network acknowledgement. Their
complete outcome describes the local operation, not audio or release readiness.

## Read-only publishing handoff report

Publishing readiness joins exact retained package bytes, supplied review state,
metadata/destination gaps and an optional pinned audio-check summary. Recorded
checks are correlated with their retained owner snapshots and exact payloads;
neither a historical record nor this report reruns current QC or release admission.
The report lists remaining operator actions and keeps numeric goals, recorded
qualification, human review, platform preflight and actual publication distinct.
It never generates approval, transforms media or grants upload authority. Output
is confined outside the package and every selected evidence namespace. The
installed journey exercises local setup and current owner checks; this report
still reads snapshots without refreshing them. Native/reference/platform and
human qualification remain separate.

## Exact-file audio delivery readiness

`delivery::audio_readiness` projects each assigned media payload/destination
through an explicitly selected policy and existing native approval. The concrete
read-only Aniflow adapter uses the existing pinned native transport, framing,
limits and candidate/released authority paths. Aniflow owns loudness math and
current final-file QC; Flow checks subject/configuration/schema/record identity
and correlates results with exact copied delivery bytes and review declarations.
An explicitly unchanged archival master is a separate choice, with no universal
normalization. Native check snapshots are supporting documents and cannot serve
as pilot video/audio outputs. Retained status does not refresh a QC owner; a
fresh explicitly approved check is required for current delivery readiness.
Numeric matching, provider release evidence, meter qualification, human review
and upload authority remain separate. There is no second runner, audio algorithm,
automatic approval or publisher. Proposed ADR-0019 records this extension.

## Private delivery collection and review

`delivery` selects exact accepted native artifact IDs, explicit original audio/SRT
or bounded external assets. Native-owned variants identify the archival master;
filenames never imply that role. Read-only catalog/preview and explicit private
copying reuse existing native domain readback and the bounded streaming copy
boundary. A last manifest pins the complete owned collection, metadata and
supplied review declarations. Byte-changing transformations remain in providers.
Operator reviews bind the exact payload/metadata subject and never become machine
claims of authenticated identity, current platform compliance or upload authority.
Relative owned members support portable package readback independently of original
host paths; retained domain records do not reproduce the full native/signature
chain. Original sources, native workspaces and unknown files remain preserved.

## Released pilot authority

The fixed pilot has a separate released authority contract. Every selected stage
requires current opaque native release admission and delegates run/status/resume
to the existing native SDK. Retained start markers and explicit stage recovery
prevent uncertain replay. Aggregate completion reobserves every domain receipt,
release record and exact provider admission before committing a handoff; provider
qualification remains distinct from Flow/suite qualification and human approval.
A separate exact-plan domain readback accepts retained candidate or released
receipts without granting execution authority, avoiding recursive qualification
while keeping signed owner evidence and live release admission separate.

## Publishing project preparation

`project` resolves a selected installed receipt into exact provider/descriptor
files and unambiguous existing native rows. Read-only preview observes explicit
sources and requested destinations. Explicit prepare creates a fresh private
configuration bundle, snapshots the owner recipe, binds manual SRT and optional
native audio target options, and delegates plan construction to the existing
pilot/native SDK. It never invokes a provider, selects ambient tools, approves
content or grants native readiness. Generated configuration, source and installed
identities remain pinned; status checks them independently of execution state.

## Publisher-authenticated clean installation

A separate opaque publisher verifier authenticates portable owner reports and
actual release metadata before local binaries or runtime witnesses exist. It
reuses the existing fixed signature/client protocol under independently selected
host policy. Its authority is limited to copying exact selected executable,
contract and support bytes. Installation retains a pinned historical admission
inside its existing receipt; status, rollback and removal remain local readback.
Publisher authentication does not imply host/native readiness and cannot be
converted from serialized receipt flags into native execution authority.

## Independent portable publisher declarations

`publisher_report` owns the closed portable archive/member and sidecar declaration
used before a local installation or runtime witness exists. Parsing and row binding
produce no authority. Each repository owns its offline report assembler; Flow's
release owner emits the same protocol without importing siblings. Publisher
signatures and actual release metadata must be independently verified by the host.
Full local/native qualification retains the existing separate evidence contract.

## Authenticated release admission

`release_evidence` consumes explicitly pinned host policy, cohort, installed
files, owner reports and retained positive native evidence. Only an explicit
verification operation may invoke a pinned `gh attestation verify` process and
permit its separate trust-root networking. Ordinary doctor, planning and file
matrix observation remain read-only and never invoke a verifier. Signer workflow,
signer revision and exact source revision/ref are policy, not report authority.
Opaque in-memory evidence is created only after cryptographic verification and
current target, host identity, dependency, clean-install and native/domain
acceptance readback. Source copies, unsigned booleans, synthetic/refusal tests,
missing/failed gates and stale proofs cannot grant release admission.

Released native approval/run/status/resume use a distinct approval contract and
require that opaque evidence again. The existing native execution supervisor and
domain acceptance remain the only media engine. Inner native receipts describe
native completion; an outer release receipt separately binds authenticated
admission. Neither grants creative review, upload or provenance signing authority.
All retained coverage rows, including unavailable targets, remain in the matrix.
The evidence policy/adapter decision is proposed; no ADR is ratified by source.

## Fixed manual-SRT pilot preset

`pilot` composes existing native Aniflow video and Renderflow timed-text/optional
audio plans under one exact cohort and target. A manual SRT remains a pinned
original. Planning is read-only; approval binds each existing native plan and its
authority. Sequential run/continue delegates to the native supervisor, retains a
start marker before each launch, and never replays uncertain stages. Native
status and acceptance validators own actual output acceptance. The local handoff
indexes current accepted payloads and remains pending creative/publishing review;
it grants no upload, provenance signing or release authority.

## Main CLI preparation and diagnostics

The main command delivery delegates explicit local preparation and status to
`ai_preparation::setup::documents`; it does not duplicate observation, install
models or contact a runtime. Doctor can select that private bundle and a pinned
suite installation receipt. Optional native-request preparation pins the existing
`setup.json` marker, rechecks every bound document and selected asset before
execution, and rejects output overlap. Disabled and matched-byte states remain
separate from runtime, offline enforcement, memory and release qualification.
The provisional `flow-ai-setup` source utility remains compatible.

## Independent suite installation

`distribution` owns explicit pinned file acquisition inputs, immutable private
suite installations, offline directory bundles, selected activation/rollback and
bounded removal of unchanged owned copies. Its public SDK validates the selected
cohort/tool/target/contracts and reuses the existing file observation boundary.
Copying never invokes installed providers or downloads dependencies. Installation
receipts bind exact intent, membership and current bytes, separately from publisher
authentication and native qualification. Activation uses a caller-selected pointer
and expected previous digest; rollback reselects a retained installation. Removal
requires an exact receipt pin, complete unchanged membership and an external
create-new removal record; originals and unknown files are never removed.

Local acceptance observers may join a prepared package's exact provider rows to
the installed cohort's derived Flow self row. They reobserve installed bytes and
delegate current membership validation to installation status before using the
installed executable through existing publishing and read-only routes. Explicit
package, source, contract and candidate-observation pins remain distinct from
publisher authentication and release or native qualification. These observers do
not become package, installation, execution or domain-validation owners.

## Flow artifact preparation

`release` exposes the compiled Flow CLI/library/contract inventory without I/O.
The repository-owned packaging adapter prepares only the real `flow` executable,
its exact compiled descriptor, a tracked portable source archive, supplied provider
cohort lock, dependency inventory, notices and checksum manifest. Native builds
require the matching installed toolchain/host and explicit fresh external work
roots. Registry publication remains unavailable. Fixture binaries are not shipped.
Preparation and its printed manual publication handoff establish byte/source
relationships, not supply-chain authentication, native compatibility, installation
or qualification. Release signing/publication stays with the existing release
authority; this source adds no signer, auto-dispatch or sibling dependency.

## Native command and release selection delivery

The public command delivery SDK routes versioned native request/plan documents
through `native` rather than the older released-only Optiflow v1 scope plan.
`local_input::plan_native` composes exact file/ordered-collection inspection with
an explicit cohort/provider/configuration selection and checks identical ordered
bytes; directory widening is refused. Candidate approvals carry two explicit
acknowledgements. Status stays local/read-only, and native resume requires an
explicit retained native-run locator. `release-matrix` and command doctor v2 use
the cohort projection and installed file observer without launching or installing
providers. Source routes, released support and unobserved qualification stay
distinct; old command/local-input wire contracts retain their original meaning.

## Native publication route

`native::renderflow` adds canonical single-file and ordered-collection translation
against `renderflow.release-contract/v2`. Flow checks exact selected scope/order,
offline/local-only configuration and reserved output root before native launch.
The existing Renderflow planner/executor, forest identity, source inventory and
native publication verifier remain the domain owners. Complete Flow acceptance
requires a complete matching native forest, every selected target's accepted
publication and current confined payload hashes. Partial targets retain recovery
state. Explicit graph resume requires the original forest and output root.
Native composition/presentation/briefing/AI/extension lanes retain separate
coverage and are not silently enabled by this canonical file/collection route.

## Native temporal route

`native` translates an operator-pinned Aniflow source-entry music-video candidate
through its independent CLI. Read-only preparation binds the exact cohort row,
descriptor, executable, source, configuration, target and limits without launch.
Explicit plan-bound operator approval acknowledges unqualified candidate and
trusted-unconfined execution. The existing runner's direct-child supervisor is
shared with the native adapters, including the older Optiflow protocol; no second
process engine or sibling dependency is added. Attempts are immutable and locked.
Aniflow owns recipe planning, accepted temporal prefixes, status and completion.
Flow correlates their identities, reobserves current confined accepted payloads,
and retains native evidence separately from graph state and release qualification.
Status performs local readback only. Explicit resume names one existing native run
and requires its original intent; interruption never causes guessed replacement.
See [native adapters](../../integrations/native-adapters.md) and proposed ADR-0017.

## Release cohort projection

`release_cohort` owns the versioned suite inventory and release matrix, separately
from the existing `flow.compatibility/v1` extension decision. Each row binds a
tool/interface/profile, input and output direction, target, effects, requirements,
independently versioned immutable artifact and contract bytes. Retained rows must
remain present even when artifacts or implementations are missing. Declarations
cannot deserialize into host evidence. An explicit trusted evidence port verifies
each of five facts against the complete row subject; the built-in local observer
only establishes installed executable and contract bytes. Publication, native
availability and qualification require their own evidence. No downloads, provider
launch, source checkout discovery or release promotion occurs during projection.
See [ADR-0017](../governance/decisions/ADR-0017-native-release-cohorts.md), proposed.

## Purpose and scope

This document defines the intended structural organization of the Flow
orchestrator repository and its released integration seams. It fixes dependency
direction and contract ownership while leaving exact Flow crate names to
implementation decisions.

## Structural units

### Suite applications

The `flow` CLI source is a thin delivery adapter over the orchestration
library. Its responsibility is argument parsing, human presentation, stable
exit mapping and shell completion. The supported product CLI remains
[#53](https://github.com/egohygiene/flow/issues/53); the existing synthetic
conformance-provider binary is not that delivery surface.

The first product-command source checkpoint exposes the existing pinned
Optiflow read-only adapter behind separate inspect/plan, explicit local-operation
approval, run and receipt/status/recovery surfaces. Planning observes selected
local identities but launches no provider; execution rechecks the plan and pins
before using the existing native adapter. Its attempt receipt remains distinct
from generic durable-graph state. Interrupted native attempts require inspection,
never automatic replay. Missing independently released Aniflow/Renderflow routes
remain unavailable. Machine presentation is one versioned result; telemetry and
private provider diagnostics cannot become authority. Source inclusion does not
establish a qualified CLI/release or waive #53's retained dependencies. See
proposed ADR-0016.

The local-input boundary observes explicitly selected file, bounded-directory or
ordered-collection identities before profile planning. It preserves order and
private native locators, bounds traversal/hash work, refuses links/aliases/mount
escapes, and derives no media-format acceptance from names/extensions. These
observations are neither execution input freezing nor provider-native validation.
The pinned native adapter currently accepts only whole recursive directory
scope; narrower selections remain unavailable rather than being broadened.
Inspection limits do not become unimplemented provider runtime quotas. Scope-only
planning remains explicitly partial; independently released profile/adapter and
clean-install acceptance in #70 remain open.

### Orchestration core

The core owns pipeline loading, capability resolution, deterministic planning,
run coordination, state transitions, progress, cancellation, recovery, and
diagnostics. It depends only on Flow-owned contracts and adapter ports.

### Domain holons

Aniflow, Optiflow, and Renderflow remain independent repositories and releases.
Their internal modules remain private. A holon exposes only stable domain types,
capability descriptors, and operations justified by its contract.

### Shared contracts

Flow-owned, schema-versioned documents define suite artifact identities,
capability descriptors, compatibility decisions, events, results, and
orchestration conformance scenarios. Holons may keep native models; Flow
adapters perform explicit translation rather than forcing a Flow dependency
into a provider repository.

The federated extension boundary separates provider declarations from operator
authority. An extension manifest declares identity, integrity, compatibility,
domain ownership, capabilities, requested permissions, execution modes, hooks,
and checkpoint behavior. A Flow-owned lock records discovery location, the
verified digest, trust mode, granted permissions, capability precedence, and
fallback order. A manifest can never grant itself authority or precedence.

The scenario manifest pins redistribution-safe inputs and providers, ordered
topology, typed expectations, resource budgets, provenance, and bounded
coverage claims. It references other versioned documents by schema and digest.
It does not duplicate provider algorithms or define runtime plans, durable runs,
checkpoints, or transition storage.

Artifact bindings remain separate from path-independent extension envelopes.
A Flow-owned binding set maps immutable input and candidate-output identities to
logical ports, media types, kinds, and portable root-relative locators for one
run. A Flow observer computes file or recursive directory identity beneath one
caller-selected root. Its opaque token privately retains the exact binding
snapshot and absolute canonical root while omitting that sensitive host context
from portable evidence and manual `Debug` output. Only the separate artifact-
acceptance gate can correlate those observations with resolved capability,
invocation, event, and terminal result evidence. Immediately before promotion,
the gate re-observes the retained root and requires the portable evidence to
remain equal.

Process execution subjects are a third, distinct boundary. A Flow-owned lock
pins one package directory and one regular executable file to an exact
extension lock, provider identity, capability, process interface, and declared
entrypoint. Flow observes both beneath a selected root and issues an opaque
match token only when both digests equal the lock. Process request encoding and
transcript validation require that token. Content equality, publisher
declaration, configured operator trust, cryptographic verification, and
transparency-log verification remain separate evidence claims; digest equality
does not imply authenticity.

Process authority and isolation are a fourth distinct boundary. A closed
profile translates broad manifest permissions and operator grants into exact
per-invocation argv, opaque secret handles, resource allowlists, telemetry
propagation, operator trust, and selected isolation. Separate host evidence
states which exact profile a named backend reports enforcing. Flow issues an
opaque authorization token only after the resolution, invocation, matched
execution subjects, profile, and evidence agree. The evidence is caller-
attested: correlation is implemented, while operating-system enforcement and
evidence authentication are not.

### Durable execution state

Flow owns an explicit run workspace and a versioned immutable plan. The durable
coordinator records authorization and execution intent before entering the local
runner, then records a checkpoint only after the existing transcript and artifact
acceptance gates succeed. In-memory seams remain available for conformance and
unit tests; supported persistent execution enters through the durable coordinator.

Snapshots are immutable, ordered, digest-linked documents committed by a
same-directory rename under an exclusive workspace lock. Reopening validates the
whole retained sequence and never infers completion from output files. Interrupted
attempts require an explicit recovery decision. Reuse assessment compares the
plan, inputs, provider and capability identities, configuration, authority,
implementation profile, and freshly observed artifacts. Deserialized evidence
does not reconstruct opaque execution or authorization tokens.

State contains typed decisions, identities, relative artifact bindings, and
allowlisted validation evidence. Secret values, configuration values, raw process
streams, and provider-authored messages remain outside the store. The workspace
is trusted local state, not a cryptographically authenticated or sandboxed store.
ADR-0011 owns the persistence, migration, and recovery rationale. ADR-0012 adds
read-only graph assessment: a complete current context inventory and the exact
saved plan are required before classifying every step in dependency order.
Completed prerequisites must be freshly reusable, not merely historically
succeeded. Stale evidence invalidates that step and every descendant for reuse;
unrelated branches retain their independently assessed eligibility. Pending or
unresolved prerequisites block their descendants. These assessments never rewrite
accepted history or grant execution authority. Dependent execution recomputes
the assessment, and single-step entry points refuse dependent steps. Automatic
scheduling, retry, cross-plan migration, and provider-native checkpoints remain
later orchestration work.

The test-owned lifecycle corpus exercises these same public durable APIs with
synthetic providers, immutable transition projections, fresh-process reopening,
and explicit recovery decisions. Its versioned receipts are conformance evidence,
not executable plans, authorization tokens, or a second runtime state model.
Portable reports contain allowlisted identities and typed outcomes; raw operational
evidence stays local. The lifecycle guide owns recipe coverage and resource limits.

Counter-backed conformance additionally checks that recorded authority and intent
precede provider launch, accepted work is not relaunched, and unresolved attempts
require matching recovery authority. Synthetic provider cleanup may fail or be
cancelled after removing disposable work. Flow preserves the unaccepted candidate,
unfinished work, and failure history; it does not infer complete cleanup or perform
automatic compensation. Explicitly acknowledged retries may repeat an uncertain
effect. These proofs do not establish exactly-once behavior for unconfined providers.

### External adapters

Adapters isolate process invocation, version/capability probing, structured
result parsing, redaction, signal behavior, and output verification. Commands
are constructed as executable plus argv, never as shell strings.

Pinned in-process adapters and bounded process adapters share the same
invocation, event, result, validation, and provenance semantics. Process
adapters must additionally enforce every time, output, cancellation,
filesystem, environment, subprocess, network, AI, GPU, and side-effect
guarantee they claim outside the provider process. A declaration, grant,
transcript check, or adapter policy is not by itself sandbox enforcement.

A sandbox-required process candidate may resolve to the downstream authority
gate, where only a complete `sandboxed` profile and exact caller-attested
enforcement statement can construct the process authorization token. The
unconfined in-process seam remains restricted to operator-`trusted` providers.

The first process boundary is host-neutral: Flow deterministically encodes one
versioned invocation and validates a caller-supplied JSON Lines stdout
transcript, bounded stderr length, and completion observation. That seam reuses
the same Flow-owned event and result validation as in-process execution. It does
not spawn, signal, time out, cancel, reap, or isolate a child process. Before
encoding or accepting process evidence, it does require a fresh opaque match
for the exact locked package and executable subjects. The portable observer
cannot prove that a later launcher opens the same unchanged file object.

The bounded local runner composes those gates for one real
`trusted-unconfined` direct child. It freshly observes the locked subjects,
invokes the exact executable with literal argv and an explicit cwd, clears and
reconstructs the environment from opaque authorized handles, supervises stdin
plus independently bounded stdout/stderr workers, enforces the declared
deadline and caller cancellation, applies the declared Unix termination grace,
and reaps the direct child before returning. It preserves the host-neutral
transcript validator as the sole promotion path to `ValidatedExecution`.

This runner is not a sandbox. It does not authenticate host evidence, constrain
filesystem/network/subprocess authority, contain descendants, or bind the
fresh digest observation to the host's later executable file object.

The first released-provider adapter pins the immutable Optiflow v0.1.1
executable and consumes its native `optiflow.command-result.v1` single JSON
document. It does not translate native stdout into a synthetic Flow JSON Lines
transcript. Its public library API probes the exact release, exposes only
read-only scan, report, and exact-duplicate review-plan capabilities, and
rejects mutation capabilities individually. It clears the child environment,
disables configuration discovery and media probing, constrains traversal, and
checks source root and filesystem identity between steps. Flow independently
verifies each committed provider artifact set, its member bytes and schema
bindings, and the review-only plan safety fields.

The adapter records a separate `flow.optiflow-read-only-receipt/v1` local
attempt before launch and after scan, report, and plan. A reopened intermediate
attempt requires review. Saving and reopening share one pure receipt-contract
gate: closed shapes and explicit nullable fields, pinned environment and
capabilities, ordered command evidence and exact artifact roles, digest forms,
and status consistency. Completion requires a present plan digest correlated
with the retained plan artifact; absent values never count as matching proof.
Reopening additionally confines and re-hashes the recorded artifact files, then
binds source/run/plan/set identities and marker members to those same observed
native bytes. It never authenticates an editable local record.
Independent schema/runtime fixtures cover this native receipt outside the
generic suite contract-set manifest. This receipt is local audit evidence, not an execution grant,
checkpoint in the generic durable graph, provider signature, sandbox claim, or
approval. The existing Flow JSONL runner and durable graph contracts remain
unchanged. ADR-0013 owns this native-protocol exception and the staged handoff
to later composition.

### Extension lifecycle

Flow coordinates extensions through the ordered lifecycle `discover → inspect →
plan → authorize → execute → validate → commit evidence`. Discovery and
inspection do not execute extension code merely because a binary is available.
Planning resolves compatible capabilities and effects without granting
authority. Execution begins only after the effective lock and requested action
produce an explicit authorization record. Evidence is committed only after
declared outputs and validations have been assessed.

Read-only observers may consume redacted lifecycle events. A content-changing
hook is a declared capability invocation: it consumes immutable artifact
references and produces a new immutable artifact. Hooks cannot rewrite plans,
change authorization, bypass validation, or publish implicitly.

## Boundary rules

### Proposed operational observability boundary

The [suite observability profile](../../observability/README.md) is the proposed
contract for #15. It keeps operational logs, aggregate metrics and causal traces
outside deterministic planning, acceptance and checkpoint identity. Typed
progress, diagnostics, native command results and durable evidence keep their
existing owners. A product CLI owns its subscriber and presentation; embedded
library callers own theirs. Telemetry export and child context propagation are
disabled by default and require separate explicit configuration and authority.

This proposal does not change the accepted Flow JSON Lines process protocol or
the native Optiflow single-document adapter. Product machine stdout and provider
transport stdout are separate interfaces. No exporter, common package,
instrumentation or new runtime guarantee is delivered by this document.
[ADR-0014](../governance/decisions/ADR-0014-operational-observability.md) records
the new proposal; #16 owns two product pilots and their runtime evidence.

### Governing structural boundaries

- CLI crates depend inward on their corresponding libraries.
- Flow orchestration depends on Flow-owned adapter ports.
- A library adapter may depend on a released public holon library.
- A process adapter may invoke a versioned holon CLI and consume its structured
  output.
- A holon never depends on Flow orchestration or Flow contracts.
- No sibling holon dependency is allowed.
- No copied sibling source, path dependency, Git submodule, or mutable branch
  dependency is allowed.
- Schema types are separated from local persistence models.
- Human console text is never parsed when a supported structured contract
  exists.
- Pipeline definitions select registered typed capabilities, not arbitrary
  commands.
- Extension manifests are inert declarations; explicit configuration and a
  digest-pinned lock control discovery and authorization.
- Provider precedence and fallback are operator policy, not self-declared
  authority.
- Cancellation, progress, partial results, diagnostics, validation, checkpoint
  compatibility, and failure classification use versioned envelopes.

## Dependency direction

```text
flow-cli -> flow-core -> Flow adapter ports -> Flow-owned contracts
                             |                    ^
                             +-> library adapter -+-> released holon library
                             +-> process adapter ----> versioned holon CLI

holon-cli -> holon library -> holon internals

aniflow -X-> optiflow
aniflow -X-> renderflow
optiflow -X-> renderflow
```

Subprocess adapters may replace a library edge where process isolation,
toolchain incompatibility, or release independence warrants it; the logical
direction is unchanged.

### Source placement under review

[Draft ADR-0022](../governance/proposals/ADR-0022-source-colocation.md)
retains the graph above in a possible common Git root. The first rehearsal
projects complete source trees below `projects/`, with no Cargo workspace
at the suite root and no changes to the accepted provider boundary.
Each package retains its own build root. Renderflow members may reference
their own core. Optiflow fuzzing may reference its parent package. A
filesystem path from Flow into those packages or between tools remains
forbidden, including through renamed dependencies and development targets.

A rehearsal must compare paths, object IDs and modes, preserve local
lockfiles and show every exception. In particular the pinned Identity
gitlink needs a root registration decision. No recursive checkout, source
import into the working repository or change to the active dependency
policy follows from a successful comparison.

### Proposed common operator configuration

Use the existing typed Studio profiles, locked provider contracts and
native configuration loaders. Resolve a component default, suite default,
selected profile, project setting and explicit invocation override in
that order for supported fields. Validate both saved choices and the
effective selection. Reject unknown keys, incompatible units and scope
expansion. Keep tool-specific keys namespaced. An override cannot grant
authority, expand a reviewed target set or discard a source. Direct
component use keeps the component's native behavior.

A plan exposes the selected version and origin of each effective setting,
the native mapping, input identities, provider versions and applicable
budgets. Keep secrets and machine bindings external. Bind receipts to the
same selection. A changed producer or input invalidates affected paths.
Recheck retained bytes and validation evidence before reuse. Preserve
unaffected outputs and report newly reachable or excluded targets.
Separate read-only observations, transformations and external actions.

The full profile selects a finite reviewed catalog. A graph may contain
round trips. A selected executable plan must terminate without dependency
cycles, redundant conversions or hidden loss. Prefer suitable originals
and share only compatible intermediates. Count preserved originals and
retained derivatives in total storage. Include active output and scratch
in peak estimates. Report unknown estimates explicitly.

## Communication patterns

- Request/response for discovery, planning, and bounded operations.
- Typed event streams for stage progress and diagnostics.
- Atomic manifest snapshots for durable run state.
- Immutable artifacts and content digests for stage handoff.
- Versioned schemas with explicit rejection or migration of unsupported versions.

## Significant constraints

The current repositories use Rust 2021/2024 and minimum versions from 1.85 to
1.94. Release and toolchain independence are architectural constraints. Flow
pins supported provider releases and records compatibility evidence; it does
not require a shared workspace toolchain.

## Relationship to system inventory

`SYSTEM.md` owns capability allocation. This document owns the allowed structural
arrangement that realizes it. Holon architecture files refine their private
structure without overriding suite dependency rules.

## Current implementation boundary

Flow issue #23 / merged PR #24 supplies closed extension-v1 models,
deterministic single-capability resolution, one caller-injected in-process
extension port, Flow-owned event/result validation, and a hermetic no-effects
reference implementation. Issue #26 / merged PR #27 adds deterministic process
request framing and host-neutral transcript validation through that same
acceptance gate. Issue #28 adds a closed scenario manifest, synthetic fixtures,
and canonical digest drift checks; it does not run those scenarios. Issue #36 /
merged PR #37 adds explicit artifact bindings, root-confined host observation,
deterministic file/directory identity, and an opaque accepted artifact set.
Issue #38 adds exact locked package/executable observation and an opaque token
required by both process seams. Issue #40 adds exact process authority and
isolation profiles, caller-attested enforcement evidence, and a second opaque
token required by both process seams. Issue #42 adds the bounded local
trusted-unconfined runner, direct transport workers, timeout/cancellation grace
and escalation, and direct-child reaping. Issue #57 binds an opaque artifact
observation to its exact binding snapshot and canonical root and requires an
equal final observation before acceptance, without changing portable artifact
schemas or free-form extension-result v1 provenance. Issue #58 adds a test-owned
fixed `inspect`-then-`transform` sequencer that runs both single-provider and
two-provider compositions through public resolution, subject observation,
authority, local-process execution, artifact observation, and acceptance. The
second stage consumes the exact accepted first-stage artifact in the same
workspace, and two fresh roots must produce equal portable evidence and output
bytes. This is conformance infrastructure, not a scenario-manifest executor or
production graph scheduler. Issue #49 adds the versioned durable coordinator,
immutable prepared plans, atomic snapshots, accepted checkpoints, fresh reuse
assessment, and explicit recovery decisions described above. Issue #64 requires
fresh prerequisite evidence for graph assessment and dependent execution without
adding a scheduler or rewriting accepted history. Issue #65 adds the bounded
[durable lifecycle corpus](../../integrations/lifecycle-scenarios.md), including
fresh-process restart and deterministic recovery receipts. Issue #66 extends it
with authority denials, observable effect counters, and retained cleanup residuals
using the existing public APIs, without changing runtime schemas. Completed
issue #50 supplies the native read-only Optiflow v0.1.1 adapter described
above; #81 / merged PR #84 strengthens its saved receipt contract and native
artifact correlation. It is a released-provider integration through a library
API and a separate native protocol, not a generic graph checkpoint.

Flow does not yet supply the supported public CLI, released Aniflow or
Renderflow adapters, complete installed-suite workflows, signature or
transparency verification, an atomic filesystem snapshot, an
operating-system sandbox or authenticated enforcement evidence,
descriptor-bound execution, process-tree containment, automatic retry/resume,
or provider-native checkpoint restoration. Structural units beyond these library seams
remain constraints for later adapter and orchestration work, not claims about
current source layout.

## Open questions

- Which public APIs are stable enough for in-process composition in the first
  integrated release?
- How will independent holon versioning map onto suite releases?

## Validation

The [scenario showcase](../../integrations/scenario-showcase.md) is a read-only
documentation projection of existing catalogs and optionally selected normalized
reports. It cannot issue runtime authority, validate native receipt acceptance
or promote a report into current qualification. Raw catalog/report and recorded
source digests keep inspected bytes separate from expected outcomes and claims.
Catalogs remain the owners of IDs, counts, traces and coverage gaps; no second
scenario registry, execution engine or sibling dependency is introduced.

Historical default-branch CI run 35558851556 validated Rust 1.85 and stable library builds,
closed contract models, deterministic resolution, the hermetic in-process and
process-transcript seams, scenario-manifest identity, and repository
architecture metadata plus artifact acceptance and exact execution subjects at
`9cbe58eff5174faa9511a64211e8119e5c7bda6d`. Issue #40 extends that matrix with
authority/isolation schema and semantic validation, canonical identity,
request/grant coverage, every explicit authority dimension, trust routing,
exact sandbox enforcement correlation, context replay, contradictory evidence,
and unsupported-claim checks. Issue #38 previously added
execution-subject schema, canonical identity, filesystem, content-mismatch,
context-replay, contradictory-evidence, and unsupported-claim checks. Forbidden
dependency-edge checks, CLI-thinness, signature/transparency verification,
authenticated sandbox conformance, descriptor-bound launch, process-tree
containment, broader provider-native/domain qualification, and general scenario execution remain
later gates for their corresponding runtime surfaces. Issue #42 adds real Unix
direct-child conformance for literal launch state, supervised transport,
overflow, interruption, grace, escalation, and reaping. Issue #58 additionally
validates deterministic fixed-order composition without adding plan/run state,
retry, checkpoint, resume, or real holon algorithms.

Later merged work adds the durable coordinator and bounded native Optiflow
checks described above. [#81's local receipt](../../validation/flow-81-local.json)
records focused Linux/Rust 1.85.0 regression checks and actual pinned v0.1.1
execution. This is separate from the earlier CI observation and from full-suite
qualification. [#34](https://github.com/egohygiene/flow/issues/34) retains the
observed all-target timeout, native unavailable/skip semantics and moving-stable
Clippy baseline. No current all-target green or release qualification follows
from merging these implementations. ADR-0011, ADR-0012 and ADR-0013 remain
proposed in the [decision index](../governance/DECISIONS.md).

## Optional AI integration inventory (#80)

The proposed [preparation boundary](../../ai/preparation.md) adds an inert
Flow-owned SDK inspection of explicitly selected nonsecret profiles and local
file declarations. It separates matched file bytes from runtime-native model
identity, hardware compatibility, offline enforcement and inference readiness.
It creates no runtime, installer, router, provider authority or shared package.
Remote execution is refused by this first local inspection surface; normal
disabled workflows do not inspect files. Domain adapters remain independent,
and adoption requires a separately reviewed immutable released contract.
See [proposed ADR-0015](../governance/decisions/ADR-0015-ai-preparation.md).

The [dated client inventory](../../ai/README.md) proposes reusing Renderflow's
existing native catalog/profile/skill/summary boundary for the first bounded
text consumer. This is documentation mapping, not a Flow runtime implementation,
ratified suite profile or new shared dependency. Existing extension locks,
per-invocation authority, prelaunch fallback and domain acceptance remain the
owners. Preparation declarations, model/hardware proof and immutable provider
release remain separate. No domain holon imports Flow or sibling source.

## Explicit local preparation delivery

The AI preparation owner derives byte-bound private records only from selected
existing local files and reuses the existing observer for set confirmation.
Portable doctor actions refer to logical assets and fixed remediation categories;
private locations and deployment metadata stay in local preparation records.
A thin provisional setup utility uses this library boundary without becoming
the supported Flow orchestration CLI. Preparation never owns installation,
service startup, runtime-native model verification or invocation authority.

## Nonsecret AI configuration precedence

The preparation owner resolves explicitly supplied base/user/project/recognized
environment/invocation profile settings through a single pure typed resolver.
Field origins and semantic layer/effective identities explain selection without
including deployment paths/endpoints or credentials. Thin command delivery
alone reads the allowlisted environment. Existing complete-profile validation,
setup/doctor and exact preparation pin checks remain unchanged; configuration
resolution grants no execution, installation or readiness.
See [configuration](../../ai/configuration.md) and proposed ADR-0015.

## Guided Studio workflow

The Studio guide reads the selected preset and work document. Without an
installation, the guide only projects the dependency graph. With a selected
installation it observes the existing plans, receipts and provider bindings.
A reviewed plan digest permits preparation. A separate complete catalog
digest and fresh directory permit private packaging. Each command performs
one selected operation. Guidance cannot approve a plan, invoke a provider,
resume a run, install a tool, or submit work to an account.

Starter generation uses explicit media roles and fresh private files.
A starter without the required installation and tool identities remains a
preview. Recovery keeps earlier generations and exposes blocked work
separately from completed siblings. Use the native owner's recovery path.
Only a verified receipt or verified package can move a stage to completion.
Synthetic fixtures and native Mac observations remain separate evidence.

## Publishing integrations

The HEVC executor selects one step from the closed FFmpeg plan at a time.
Each approval binds the selected provider and tools, request, input, output
and any preceding acceptance digests. Reopen the complete ancestor chain
before use. No output or process exit can substitute for an accepted receipt.
Never overwrite existing evidence or infer approval from a retained result.

Studio can select independently reviewed HEVC copies of an eligible master
and optional read-only Optiflow inspection. Treat those as separate owners.
Inspection never selects edits. Operator metadata and artwork affect the
handoff, independent of media generation. Only explicitly assigned payloads
feed destination checks. Reopen each package using its own verifier before
projecting the common fields required by audio or handoff checks. A local
report can identify outstanding actions. It confers no publishing authority.

## Studio publishing selection

A studio preset holds reusable local processing policy and named finishing
recipes. One work selection names the exact video, manually timed lyrics and
independent audio branches to include, any requested variants and destinations.
An absent branch creates no work. Only the selected video needs an Aniflow
source route. Each selected finishing member depends on the same accepted
clean master. Captioned members additionally require the reviewed timing path.

The offline projection reads only the two documents. Local preparation may
bind selected files and installed providers to ordinary owner plans. An
unchanged key identifies a possible match. Reuse requires fresh observation
of the plan, inputs, acceptance and artifact bytes. Keep unrelated siblings
independent. Never modify or delete an earlier generation. Execution still
uses explicit native approvals. Packaging and distribution require separate
decisions. This route accepts no caller-defined executable actions.

A selected studio catalog binds the live plan to the verified native members.
Packaging requires a separate reviewed catalog digest, every branch accepted,
aggregate limits and a fresh destination outside generated state. The package
is a private review copy. Keep archival masters separate from candidates.
Verification checks a retained manifest digest, file bytes and exact membership
without installation or original host paths. Neither operation supplies
platform compliance, a technical or creative review, or an upload decision.
Existing pilot delivery, release and publisher contracts remain separate.

## Publishing dependency preview

Before creating a workspace, Flow can project a closed publishing preset and
a per-work selection onto the artifact dependencies of their existing project
owner. Only selected outputs appear. The projection records input-document
and effective-project identities, review requirements and separate downstream
gates. It never launches a provider or promises an artifact exists. The normal
project resolver and the native finishing member validator remain authoritative.
A requested destination grants no permission to transmit an artifact.

## Finite source and finishing project

Project composition may retain an exact existing source/import plan alongside
explicit finishing settings in one versioned selection. Source preparation,
source execution and finishing execution retain their existing owners and
separate approvals. Only a current retained accepted master can supply the
downstream source binding; preview can expose an unresolved source phase without
inventing downstream media identities.

The project owner materializes configuration and an ordinary native finishing
plan after source acceptance. It does not introduce a workflow graph, process
engine, automatic lyric recognition, caption approval or publishing authority.
Reusable settings replace whole values; originals, installations, preparation,
tools and review evidence remain outside new private writable project bundles.

## Native finishing output admission

The finite finishing bridge checks the native portable output-name and
case-insensitive ancestor-collision rules before planning or saving a project.
This is protocol admission, not a second media validator. It preserves exact
names rather than sanitizing them. Unicode source, tool, asset and workspace
paths remain supported where the selected native interface admits them;
relative delivery member names retain Aniflow's portable ASCII contract.
Native plan/status/QC and separate approvals retain their existing authority.

## Reviewed Studio refresh

Studio can inspect one bounded target list alongside the preset and work.
The operator pins the exact refresh document. The existing extension catalog
compares its declarations, lock and observations. Plans expose candidate
reasons, versioned identities and effects. The live Studio snapshot remains
the authority for installed work. A refresh reads local evidence only.

A pinned refresh packet may save a finite profile and optional output
subset. Explicit flags take precedence per field. The existing selector
validates both the saved and effective choices, records their origins and
never drops an inherited subset on a profile mismatch. Only an explicit
target flag counts as a current selection of a newly reachable output.
Provider configuration, private work settings and execution approvals
keep their existing owners.

Renderflow owns route quality, cost, source choice and shared derivatives.
Flow consumes reviewed structured results and projects dependency changes,
storage limits and retained observations. A preview can recommend reuse.
Native approval, media validation, mutation and publishing each remain
separate gates. The sibling CLIs and libraries remain independently usable.
