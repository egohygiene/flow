# Aniflow schema resources for offline authoring

These two exact schema resources come from Aniflow source draft322 at
`d83da9f6bdaa17dc6df115d82153e6a09ce0a80f`; snapshot.json records the actual Git blob
identities. Their original Aniflow $id and relative temporal-selection reference
are preserved. The upstream schema owner remains Aniflow.

When using a JSON Schema tool, register both local resources by their original
$id before validating Flow's upscale project/preset/selection. Do not fetch
policy or schemas from the network implicitly. The first references the second's
selection definition; the latter's remaining references are internal.

This is a portable contract snapshot, not copied Rust/domain algorithms or an
independent runtime validator. Aniflow still validates complete settings and
actual native source/tool/model/runtime admission. No schema engine or native
check was run in this sprint; no publication is claimed.

This revision includes optional selected GPU0..255, tile32..4096 and the distinct
maximum_source_pixels policy. Original $id/relative references remain unchanged.
Default omission/serialization and complete range/admission remain Aniflow-owned.
