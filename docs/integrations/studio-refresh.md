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
