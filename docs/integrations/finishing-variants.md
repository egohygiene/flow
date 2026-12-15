# Native finishing variants

Source checkpoint under [Flow #88](https://github.com/egohygiene/flow/issues/88).
Builds, tests, native media, installs and CI are **NOT RUN**. Published/qualified
provider evidence and human creative review remain separate.

The native adapter selects an Aniflow row with profile `finishing-variants-v9`
and the exact `aniflow.release-contract/v1` descriptor. It accepts the finite
native coordinator request versions 1 through 9; each retains its own native
meaning. Native request parsers, owners and actual current status remain the
media/QC authority. There is no sibling source dependency or FFmpeg algorithm here.

## Select inputs

Use a complete materialized native coordinator request (for example the ordinary
request emitted by Aniflow's `video variants from-export-prepare`). Explicit
defaults must match the native wire representation; this bridge does not invent
provider defaults. Existing raw-video import can supply the accepted parent;
upscaling is optional and never inferred.

Set `project.output_directory` to `<Flow run directory>/native/deliveries`.
The coordinator uses `<Flow run directory>/native/coordinator`. Both are fresh,
private siblings inside the reserved Flow workspace. Do not precreate them.

The Flow native request's `inputs` are:

1. The exact current accepted clean-master file selected by the native parent.
2. Every unique selected `file` and `executable` path in the native request,
   sorted by path, excluding that master and the separately pinned Aniflow
   executable.

Fonts, creator PNGs and FFmpeg/ffprobe are therefore ordinary current file pins.
Native parent, lyric delivery and preview directories are protected against output
or saved-plan overlap. Native owners validate their retained acceptance/reviews.
Manual SRT delivery is selected only when caption variants are requested.
No automatic transcription or automatic caption review is added.

## Delivery member names

Flow preflight uses the native portable ASCII relative `.mp4` member contract.
Spaces and safe subdirectories are supported. Traversal, backslashes, terminal
controls, reserved device stems, trailing spaces/dots, case aliases and file/
directory ancestor collisions refuse before a native attempt. Names are never
silently rewritten. This restriction is for relative delivery members; Unicode
source/workspace directories, tools, fonts and other selected input paths keep
their exact supported native representation.

## Existing native delivery commands

Use the existing Flow command family; these commands are documented for a later
approved local test and were **not executed** here:

```sh
flow plan --request finishing-native-request.json --output finishing-plan.json
flow approve --plan finishing-plan.json --approved-by szmyty --acknowledge-trusted-unconfined --acknowledge-unqualified-candidate --output finishing-approval.json
flow run --plan finishing-plan.json --approval finishing-approval.json
flow status --run-directory /absolute/workspace/finish
flow resume --run-directory /absolute/workspace/finish --native-run-directory /absolute/workspace/finish/native/coordinator
```

Check the installed CLI's help before running; candidate execution requires
explicit current approval. Released execution still uses its existing independent
opaque evidence boundary. A source row does not qualify any release matrix cell.

## Completion and recovery

A zero exit alone is insufficient. The returned plan must bind the exact request,
master bytes, original source, parent and ordered child bindings. Run and current
native status must agree on every selected child and mapped output. Required
variants must be accepted. Optional failures remain in `domain-acceptance.json`;
their artifacts are never invented. An accepted share file must be strictly
smaller than the explicitly selected exclusive cap (for a 105 MB share use
`105000000` bytes).

The clean archival master remains a source. Only requested accepted derivative
files enter the receipt and artifact inventory, with their declared native
variant ids and roles. No creative, publication or release approval is inferred.

Retained Flow status rehashes selected and output bytes and checks the captured
native plan/status. It does not invoke Aniflow or refresh native QC. Explicit
resume retains the original start marker and coordination plan, and delegates
current parent/asset/child validation to native resume/status. Existing mapped
files are never adopted by a fresh plan.

## Deferred controls

Authored Rust controls cover final-cap boundaries, required/optional failures,
foreign child/parent mappings, traversal/aliases and authority promotion.
They are NOT RUN. Later verification must compile, exercise ordinary standalone
and Flow finishing, interrupt/resume, alter selected assets and compare native
outputs/status including optional failures. Final audio, creative and release
qualification remain in #88.
