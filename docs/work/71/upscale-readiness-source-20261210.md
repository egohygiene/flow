# Checkpoint 7: prerequisite diagnostics and local paths

Stacked after Flow164 →165 →166, with Aniflow307 →308 →309 as owner
dependencies. Related Flow #71/#75/#78 and Aniflow #299/#302.

Adds read-only selected-install/source/FFmpeg diagnostics, explicit pending
native/runtime/storage checks and deterministic path precedence with a
repository-local workspace and separate XDG managed cache. Complete owner
settings, stream/media/native admission remain Aniflow's. Source authoring also
rejects unknown managed role keys and protects inline config/cache/tool paths
when saving resolved projects.

Authored path controls cover precedence, relative/empty environment refusal,
HOME-free explicit settings and overlap. Compiler/fmt/lint/tests/schema,
native/Mac/tool/model/media/CI checks: **NOT RUN**. No readiness command was
executed in this session, and no runtime/publication gate is marked complete.
