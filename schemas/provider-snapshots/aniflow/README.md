# Aniflow schema resources for offline authoring

These two exact schema resources come from Aniflow source draft310 at
`4ef47a1c7a23e9b560db2558810011ad1f4347e4`; snapshot.json records the actual Git blob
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
