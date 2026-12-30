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
