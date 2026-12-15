# Qualified native Optiflow transactions

Source draft for [Flow #88](https://github.com/egohygiene/flow/issues/88).
No compiler/build/test/schema engine/native/mutation/model/install/CI/release
execution occurred. Current Optiflow source remains Cargo0.1.1 and unqualified;
this adapter cannot admit that source as a mutating v0.2 release.

## Owners and admission

The existing released v0.1.1 read-only adapter is unchanged.
`flow::optiflow_transaction` is a separate native bridge, with no sibling crate
dependency or copied filesystem/state/transaction engine. It reuses Flow's bounded
process supervision and private lock/document primitives. Optiflow owns current
full content equality, source properties, reserves, no-replace moves/copies,
native journal and recovery/refusal semantics.

A selection names exact cohort/provider/descriptor/native-plan FilePins, one
implemented `exact-dedup-transaction-v0.2` row, fresh Flow evidence workspace
and finite timeout. The native producer version must be0.2.0, with its exact
execution v1/mutation v2/recovery v3/finalization v4 documents in the compiled
descriptor. [Optiflow #266](https://github.com/egohygiene/optiflow/pull/266) adds
those inventory pins; it grants no qualification or version bump.

The row declares read_originals, quarantine_originals, restore_originals,
write_native_journal, direct_provider and trusted_unconfined. Optional
finalize_retained_quarantine never authorizes itself. Other effects, including
delete_originals, refuse. Source/state/quarantine/provider/evidence namespaces
must be disjoint from the new Flow workspace, and mutation scope cannot overlap
immutable inputs or authenticated verification evidence.

## Preserve the exact native plan

Use the independently installed native owner's ordinary `--no-config`
`plan execution` and `plan approve` workflow to create and review the exact
selection. The keeper, candidate list, roots, subtrees, directory/file/volume
identities, same/cross topology, one in-flight file, action/byte/reserve/journal
bounds and native BLAKE3 fingerprint are retained. Flow's separate document SHA256
is not a substitute for that native fingerprint.

`transaction-plan --request /private/transaction-request.json --output
/private/flow-plan.json` reads/hashes selected files only. It launches no provider,
takes no native journal writer and grants no authority. See
[selection schema](../../schemas/optiflow-transaction-request-v1.schema.json) and
[plan schema](../../schemas/optiflow-transaction-plan-v1.schema.json).

## Genuine qualification and separate approval

Every provider call requires a current in-memory opaque `VerifiedEvidence`
obtained through the existing pinned signer/verifier/host policy. Serialized
verification/admission JSON cannot construct it. No unqualified-candidate override
exists. Verification uses its existing explicit network acknowledgement; plan
and default doctor do not start it.

The exact authenticated owner report must pin an additional requirement id
`optiflow-mutation-qualification-v1`, with
[closed native qualification data](../../schemas/optiflow-mutation-qualification-v1.schema.json).
It binds the row/artifact/target/current host/fresh native completion, exact selected
volume ids and capabilities, topology and actual quarantine/status/interrupted
resume/restore/refusal/property checks. Failed, missing, simulated or foreign
records do not satisfy genuine native acceptance. Physical disconnect/remount and
simulated fault evidence remain distinct in final qualification; no source flag
asserts physical durability. There is no synthetic positive release fixture.

`transaction-approve` additionally requires the exact native approval FilePin,
matching operator, `--acknowledge-trusted-unconfined` and explicit
`--allow-restorable-quarantine true`. This approval grants only the exact native
restorable action family. Native approval is a local audit declaration, not a
cryptographic signature or backup promise.

The common verification options for qualified commands are
`--evidence-request`, `--verification-directory`, `--verification-policy`,
`--policy-sha256`, `--verifier-executable`, `--verifier-sha256`, and
`--acknowledge-verification-network`. Select fresh verification output separate
from the reserved transaction workspace and every protected source/evidence tree.
These commands are future source instructions, **not executed receipts**.

## Quarantine and recovery

- `transaction-run --plan ... --approval ...` creates fresh private evidence,
  snapshots native documents, verifies the running descriptor and performs a
  separate exact native dry-run before live apply. It records the live start
  marker before invocation. A dry-run can never stand for source mutation.
- `transaction-status --plan ... --approval ... --native-run EXACT_ID` explicitly
  invokes native journal status, records its exact output and binds one native
  run to the Flow operation. It does not migrate the native journal, repair
  state or freshly verify source bytes.
- `transaction-resume` requires the original exact start/plan/approval/native-run
  relationship. It never retries apply against an uncertain namespace.
- `transaction-restore` adds `--action EXACT_ID`; it selects only an eligible
  native quarantined/restored action and delegates current validation/restore.

All four also require the common current verification options above.
Raw outcome/argv/stdout/stderr captures and native journal are retained.
A partial/refused/timeout/interruption result is not completion; use the native
journal and exact captured run id for explicit recovery. Missing or ambiguous
transitions require inspection. Changed/unsupported topology, remount, stale
source/properties, low reserves or collisions remain native refusals.
Fresh Flow evidence roots cannot be silently overwritten/adopted.

## Separate irreversible finalization

Use `transaction-finalize-preview` with the exact native run and a JSON
`--actions` list. Only current native restored-retained cross-volume actions are
eligible. Preview writes a native exact selected manifest and grants no removal.

Create the separate ordinary native `execution authorize-finalization` document
after reviewing the actual preview/fingerprint/manifest/irreversible notice.
Then `transaction-finalize-authorize` requires that exact native authorization
plus the exact preview and explicit `--allow-irreversible-finalization true`.
Its operator, run, plan, selected actions and manifest must all match.
`transaction-finalize` takes this separate Flow `--authorization`.
The ordinary restorable approval cannot substitute.

Current native source finalization is Linux-only. Opaque evidence must separately
qualify finalization and the row must declare that effect. Pending irreversible
or ambiguous status refuses replay; native idempotency and current surviving-copy
checks retain ownership. The original source is never a finalization target.
Encoded/logical reduction, allocated observations, measured free-space delta and
unknown physical reclamation retain different meanings.

## Deferred verification

Authored controls cover v0.1.1 substitution with recomputed hashes, scope/evidence
overlap, invalid effects/in-flight bounds, dry-run/foreign-authority journal
substitution, partial/foreign envelopes, volume/topology/missing qualification
and irreversible authority separation. **NOT RUN**.
Real qualified releases, native/Flow parity, same/cross-volume recovery,
disconnect/remount/property coverage, finalization and intended-Mac proof remain
in #88. No current compatibility cell or release has been marked green.
