# Studio refresh acceptance · December 30, 2026

[Flow #88](https://github.com/egohygiene/flow/issues/88#issuecomment-8230585607)
owns this exercise. [Flow #192](https://github.com/egohygiene/flow/issues/192)
owns reusable FFmpeg presets and encoder qualification. See
[refresh usage and test commands](../../integrations/studio-refresh.md).

## Review sequence

- Flow #217 → #218 → #219 adds catalog discovery, profiles and explanations.
- Renderflow [#550](https://github.com/egohygiene/renderflow/pull/550) →
  [#551](https://github.com/egohygiene/renderflow/pull/551) adds bounded
  original selection and exact prefix sharing. The example is optional.
- Flow #220 → #221 → #222 → #223 → this rehearsal adds estimates, comparison,
  scoped fingerprints, receipt checks and the final acceptance cases.

Both libraries remain independent. Review each stack from its base forward.
Use the tip of each stack for the paired rehearsal. Nothing here approves
provider execution, release, source mutation or external actions.

## What was observed

| Evidence | Revision |
| --- | --- |
| Flow base | `51749e3cb7f35394419cf2bfe72dbb72dfa473b5` |
| Flow parent before the rehearsal | `0f2abdd9ff2a2b26ecfa7614e3c3794530606a38` |
| Renderflow base | `e8dc947e9a346fee5b1f978e267e91bbf88e9f15` |
| Renderflow route example and tests | `4c73be8c3b263910fdb393c68dd06827cacbbe2a` |
| Git blob of `examples/publishing/refresh.json` | `4da1e9999ac02b5c061667d64e34deb28f347d45` |
| Git blob of `tools/rehearse_studio_refresh.mjs` | `d7849b1808aa4ff178de2e388070a37c1dd4f582` |
| Git blob of `tools/studio_refresh_fixture.mjs` | `748d3e2e24dde26e4b32a05f9d3edf9d6c92056a` |

The cloud runner failed before startup. GitHub file readback and an isolated
V8 evaluation of the fixture helpers were available. The runtime exposed no
engine build number, OS, Rust toolchain or Node process. The evaluation used
the committed JSON text, in-memory file and assertion adapters, and the
fixture-only branch of the driver with Node imports removed. No CLI output
was supplied as evidence.

| Synthetic fixture check | Result |
| --- | --- |
| Initial and expanded catalogs | Six reachable, then seven. Only `compact` was added. |
| Named profiles and bounded full | Five matching member lists |
| MP3 and Opus paths | Four independent steps, three unique, one avoided |
| Declared sizes | 248,128 original bytes, 296,628 retained, 344,128 peak |
| Nine modified fixtures | Rejected cycle, missing source, duplicate ID, version drift, integrity drift, publish effect, wrong media, low working limit and changed membership |

Those are independent fixture expectations. The route choice, loss ceiling,
candidate exhaustion, Rust contract tests, live CLI comparisons, interrupted
receipt replay and damaged file checks await local execution. An interrupted
receipt simulates prior state. It does not establish process interruption
or physical disconnect behavior.

## Acceptance still required

1. Run the paired local rehearsal. Keep the command output with both revisions,
   clean-tree status, tool versions, binary and route report digests. Investigate
   any divergence before using personal files. Confirm the real graph avoids
   a WAV round trip, chooses the better original and refuses incomplete search.
2. Exercise each installed tool independently and then together. Verify genuine
   source changes, current provider configuration, mid-run cancellation and
   recovery in disposable workspaces. Inspect the retained hashes and check
   that originals, existing destinations and prior external actions are safe.
3. Use the Mac for separate software x265 and VideoToolbox evidence. Review
   dimensions, stream compatibility, captions, audio, variants and visual QC.
   Record applicable hardware, storage and access limitations.
4. Keep final audit, repairs, retesting, platform qualification, tag, checksums,
   publication consent, clean install and rollback evidence under #88.

## Repository baseline at the time of this exercise

The original rehearsal uses independent repositories and versioned JSON
boundaries. [The newer source placement proposal](colocation/README.md)
can be rehearsed in parallel. Its adoption still requires paired proof.
The Git blob IDs above identify the original driver before the additional
saved-selection cases.
The following observations describe source manifests and lockfiles at the
two base revisions. No installation or timing measurements were available.

| Question | Existing source trees | Modular workspace to evaluate |
| --- | --- | --- |
| Setup | Two checkouts. Flow declares Rust 1.85 and Renderflow 1.94. The optional pair task needs both. | Measure one checkout with both toolchain requirements, cache and build costs. |
| Dependency drift | Flow locks serde 1.0.229 and serde_json 1.0.151. Renderflow locks 1.0.228 and 1.0.149. | Compare resolution under a shared lock, including unrelated package updates. |
| Independent builds | Flow has its own library and bin. Renderflow has internal core and CLI packages. | Require isolated library, CLI and contract builds for each package without sibling imports. |
| Cadence | The GitHub releases query returned no entries for these two repos. There is no observed cadence to compare. | Verify per-package tags, asset ownership and independent publication before proposing a move. |
| Rollback | Each stack has its own base and can be reverted separately. Pin compatible versions before rollout. | Measure whether one package can roll back without moving peers or their lock pins. |

For local comparisons, run these from the appropriate checkout. Record
actual time, disk usage, errors and skipped cases in the follow-up.

```sh
# Flow
cargo build --locked --lib --bin flow

# Renderflow
cargo build --locked --package renderflow --lib
cargo build --locked --package renderflow-cli --bin renderflow
```

No repository move or workspace conversion is proposed.
