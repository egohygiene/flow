# Aniflow schema resources for offline authoring

These two exact resources come from the current Aniflow331 source draft,
revision `6e0bbe3947db9f52ef218b55d3d94f12270f1959`. snapshot.json records each actual Git blob identity.
The original Aniflow $id and relative temporal-selection reference are preserved.

Register both local resources under their original $id in any separately
selected schema tool. Never implicitly fetch policy/schema resources from a
network. The first references the second's selection definition; the latter's
remaining references are internal.

This is portable source-contract data. Aniflow remains the complete domain,
configuration, tool/model/runtime and source/media admission owner. No sibling
Rust imports, copied algorithms or independent validation engine are added.
No schema engine/native/build check was run or publication established.

The settings include optional GPU/tile, source/output pixel limits, exact/
minimum/force upscale_target and now optional expected tool_pins for FFmpeg and
ffprobe. Omission retains native legacy serialization. Flow preserves explicit
pins, protects their locators and can compare current file bytes without
launching a provider. Exact version/banner/filter/media admission remains native.

Aniflow's separate native CPU/finishing drafts are not automatically managed
Flow capabilities or released providers. This snapshot only carries the named
managed settings and temporal schemas; no availability matrix is turned green.
