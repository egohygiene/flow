# Finishing member admission — source reconciliation checkpoint

Owner: Flow88; retained Flow70/75/78 and Aniflow302 criteria for an inspectable,
current source-to-variant publishing path and typed refusal before execution.

## Exact gap and owner

Flow baseline c278c943d946cebaee49dd4f9488ae91c5a72471 accepted Unicode/control/device/trailing-dot
delivery members and file/directory ancestor collisions in its finite selection
parser. Aniflow baseline 6a49029acdb443e3746c143c50e4db9ecd860db8, in
`src/music_video_recipe/finishing/variants.rs::output_key` and
`VariantProjectRequest::validate`, already refuses these names. The mismatch
could leave a Flow-approved plan that fails only when native planning begins.

The bridge now rejects the same unsupported output members before native
execution. Its existing input/path projections apply that admission to publishing
project validation as well. It preserves names exactly, accepts safe spaces/
subdirectories and preserves Unicode native source/workspace/tool/font paths.
Native Aniflow retains media, request, review, actual file and QC ownership.

## Scope and evidence

This repairs a source protocol-admission gap. It does not expand native Unicode
member support, sanitize names, change native contracts, grant approvals or
create a release. The old synthetic fixtures now use supported output basenames.

Three additional authored controls cover portable refusals, case-insensitive
ancestor aliases in both orders, and Unicode input roots. They are **NOT RUN**.
Only source inspection and exact Git/file readback are in scope. Compiler,
build, tests, formatting, lint, schema engines, native/media/model/host,
dependency acquisition, installation, CI and releases remain deferred in #88.
The original broader publishing and final acceptance criteria remain open.
