# Preview a reviewed Studio capability set

Read the preset, work and refresh packet as private operator inputs.
Verify the packet against the intended extension lock, manifests and
observations before supplying its digest. The example contains synthetic
identities and grants and requires no installed suite or encoder.

```sh
BASE="$PWD/examples/publishing"
PACKET="$BASE/refresh.json"
PIN="$(shasum -a 256 "$PACKET" | cut -d ' ' -f 1)"
flow studio --preset "$BASE/studio.json" --work "$BASE/work.json" \
  --refresh "$PACKET" --expect-refresh-sha256 "$PIN" --format json
```

The catalog checks declared extension identity, version, permissions,
compatibility and supplied availability for each target. A packet digest
identifies reviewed bytes. It cannot authenticate a publisher or prove a
working installation. Without an installation the native plan stays null.
With one, Flow also observes current Studio state. Neither route invokes
a provider, prepares jobs, writes files or grants publication authority.
Keep this packet separate from generated state and inspected directories.

## Choose a profile

Add `--profile default`, `quality`, `storage`, `compatibility` or `full` to
the refresh command. Each packet target names its profiles. The default
is a single membership in `default`. An empty membership is full-only.
The full profile covers at most 64 declared target IDs at locked versions.
It never enumerates formats from disk or grants new permissions.

Optionally narrow the profile with `--targets timing` or a comma-separated
set. Studio includes required parent targets as dependencies. Roots are
`video`, `audio` and `manual_srt` from the selected work. Every other
source names an exact target. The preview rejects cycles, missing parents,
duplicate selectors and cross-profile requests. Evaluation order includes
inactive targets so their availability remains explainable.

## Save a selection for the suite

An optional top-level `selection_defaults` in the reviewed refresh packet
selects a profile and optionally a finite list of target IDs. For example,
add this member to a private copy of the synthetic packet and review its
new digest. Leave the extension lock and processor configuration intact.

```json
{
  "selection_defaults": {
    "profile": "storage",
    "targets": ["listening", "stream"]
  }
}
```

The same Studio selector includes the shared archive prerequisite.
Without a saved selection the default remains the small `default` profile.
Each command-line field overrides its saved counterpart. If changing the
profile makes a saved subset incompatible, pass a compatible `--targets`
as well. Empty lists, repeated IDs, comma-containing IDs, unknown profiles
and hidden invalid defaults are rejected. Read `result.selection_origin`
for the source of each field. The packet hash and effective settings are
included in the preview. A saved subset alone cannot count as an explicit
current selection when a newly reachable processor appears.

Use a Flow binary containing this change on PATH and the root task with
your reviewed absolute paths. Use `--silent` for a single JSON envelope.

```sh
task --silent suite:preview STUDIO_PRESET="$BASE/studio.json" \
  STUDIO_WORK="$BASE/work.json" STUDIO_REFRESH="$PACKET" \
  STUDIO_REFRESH_SHA256="$PIN"
```

For a project folder containing `studio.json`, `work.json` and `refresh.json`,
supply one directory. The reviewed refresh hash stays explicit. Use an
absolute path to a trusted local binary through `FLOW_BIN` or leave it
unset for the installed `flow` on PATH.

```sh
task suite:preview STUDIO_DIR="$BASE" STUDIO_REFRESH_SHA256="$PIN" \
  STUDIO_PROFILE=storage STUDIO_TARGETS=listening,stream
```

An explicit file path overrides just its corresponding directory default.
Without `STUDIO_DIR`, supply all three paths as above. Omit either optional
selection variable to keep that field's existing packet or built-in default.
The task passes each supplied value as a single argument. Flow's typed
selector still checks the saved subset and the effective profile, records
the origin of each field and refuses an incompatible combination.
`task suite:preview:test` runs a disposable argument-recorder test on a
POSIX host with Node and Task. It does not read a project.

This is one entry point for the existing three typed documents. The
preset owns installation and limits, work owns private inputs, and the
packet owns the reviewed catalog and finite choices. Keep the operating
environment, credentials and personal filenames out of shared examples.
This task does not install or build tools. Use the ordinary standalone
commands for provider diagnostics and run a separate native review before
processing actual files.

## Read each row

The example connects timing evidence, a lossless archive, a listening copy,
manual SRT conversion and a review video. The compact video deliberately has
no matching processor. These are synthetic capabilities. No file is produced.

Read `selection` for the profile decision and `reason` for reachability,
including for excluded targets. A missing root, unknown extension, media
mismatch, denied catalog resolution or blocked parent prevents reaching an
output. Only exact media types and a family wildcard like `video/*` match.
Input extensions provide hints only. Provider preconditions and content
validation remain outstanding. The catalog carries individual denial reasons.
Observation and content transformation rows are distinct. External actions,
including network, AI, source mutation, deletion, signing and publication,
remain blocked even when the catalog resolves them.

## Size the selected work

Declare positive `original_bytes` by work root, optional
`max_working_bytes` and an `estimate` per output with `output_bytes`,
`scratch_bytes` and `expected_ms`. Estimates assume serial execution,
preserve all selected originals and intermediate outputs and charge a shared
parent once. Peak includes scratch while its output is being written.
An unknown estimate never counts as spare capacity. Unsupported branches
are omitted from totals and flagged. Read `resources.state` before using
any totals. A refusal does not remove a capability or grant a retry.

With `--profile storage --targets listening,stream`, the example estimates
248,128 original bytes, 296,628 retained bytes and 344,128 peak bytes.
Lowering the working ceiling by one byte below that peak must refuse the plan.

To attach the optional Renderflow example, set the packet's `renderflow`
object to a `targets` mapping (`{"mp3":"listening","opus":"stream"}`)
and a `report` containing the JSON from Renderflow's `studio_routes`
example. Review and pin the new packet. Select both branches. The audio
projection checks exact edge reuse, topology, media, shared counts and
cumulative graph loss. It should report four independent steps, three
unique steps and one avoided conversion. These scores measure modeled
loss from each original. The report is supplied evidence. Authenticating
the producer, validating provider options and probing media still belong
to the native execution and review process.

## Compare with a previous preview

Keep the entire successful `--format json` envelope in a private file outside
the workspace and any inspected tree. Supply its path and reviewed file hash
together with the next refresh packet.

```sh
flow studio --preset "$BASE/studio.json" --work "$BASE/work.json" \
  --refresh "$NEXT" --expect-refresh-sha256 "$NEXT_PIN" \
  --previous-refresh "$PREVIOUS" --expect-previous-sha256 "$PREVIOUS_PIN" \
  --format json
```

The same comparison is available from the root task. Set both previous
fields together. Here the next packet explicitly overrides the folder's
refresh file.

```sh
task suite:preview STUDIO_DIR="$BASE" STUDIO_REFRESH="$NEXT" \
  STUDIO_REFRESH_SHA256="$NEXT_PIN" STUDIO_PREVIOUS="$PREVIOUS" \
  STUDIO_PREVIOUS_SHA256="$PREVIOUS_PIN"
```

Both files need independent byte pins. The prior result must match its
internal digest, the work ID and the read-only contract. Compare
`changes.newly_reachable`, `newly_blocked` and `removed` separately from
profile inclusion. A newly discovered output outside the active profile
stays excluded. Narrowing or widening this preview cannot execute an output.
Select and review an actual native plan separately. No previous approval
or prior provider action is imported.

## Identify affected branches

The default only resolves declarations. `branch_sha256` stays null for
unread originals. To compare local media, review the paths in the work file
and set `observe_inputs` to true in the new pinned packet. Studio hashes
each selected video, audio and manual SRT file under native limits, uses
its measured size instead of any estimate, then checks each pin again.
Keep the report private because it includes input paths.

A branch depends on its original or parent key, applicable language,
input/output types, selected producer and permissions, route edge, and
effective configuration. Optional `profile_configuration` maps a profile
name to a complete replacement configuration object. Profile membership
alone does not make unchanged media stale. Declare metadata that affects
a custom transform in its configuration. A change propagates through
descendants without invalidating siblings. `changes.branches` includes
excluded candidates for comparison. Always check inclusion and budgets.
A stable digest identifies a candidate, never a completed or reusable file.

## Reconcile retained outputs without replaying effects

With observed inputs and a pinned previous envelope, add a `receipts`
object keyed by target ID to the new packet. Each entry carries the old
`preview_sha256`, that row's old `branch_sha256` and an `outcome` object.
Use `{"status":"interrupted"}` or `{"status":"failed"}` for unfinished
work. For `completed`, include the canonical absolute output `path` inside
the work's private workspace, positive `byte_count`, output `sha256` and
`input_sha256` of the direct input file. Never supply a path to an original.

Read each row's `recovery`. An interrupted or failed branch needs owner
inspection. A changed branch needs a fresh output. Healthy independent
branches can remain candidates. A descendant must wait for its verified
parent. Studio re-reads matching files before returning. Missing, changed,
unselected and non-cacheable outputs are never hits. The evidence comes
from the operator and does not prove semantic correctness or provenance.

Replay the same preview to recheck. No refresh invocation auto-resumes,
writes a replacement, repeats external actions or authorizes cache use.
Use native Studio's separate recovery and fresh approval procedure when
repairing real provider work. Preserve incomplete work for inspection.

## Run the local acceptance checks

Use Node 18 or newer. From a Flow checkout, the first command exercises
the synthetic fixture alone. The second builds Flow, runs the Studio
library tests and checks the CLI against disposable, non-media bytes.

```sh
task studio:refresh:fixture
task studio:refresh:check
```

To include Renderflow's real path and DAG code, use a second checkout
with the `studio_routes` example and its required Rust toolchain. This
also runs the two Flow checks. Change the path to the checkout as needed.

```sh
task studio:refresh:pair RENDERFLOW_ROOT="$(cd ../renderflow && pwd -P)"
```

For a direct Flow run without Task, use the following from the repository
root. A second positional argument to the Node driver can name a report
generated with the Renderflow example.

```sh
cargo test --locked --lib project::studio
cargo build --locked --bin flow
node tools/rehearse_studio_refresh.mjs "$PWD/target/debug/flow"
```

Keep the final JSON together with the source revisions. The driver checks
file identity and simulates interrupted receipts, damaged evidence, explicit
reselection and replay. It exercises no encoders or authorizations. The
[acceptance record](../work/88/studio-refresh.md) keeps those gates visible.
