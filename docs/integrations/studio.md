# Plan one work with a studio preset

From the Flow root, run this offline example. The example uses synthetic
paths and no installation. It opens only the two JSON documents.

~~~sh
cargo run --locked --bin flow -- project-cascade \
  --preset "$PWD/examples/publishing/studio.json" \
  --selection "$PWD/examples/publishing/work.json" --format json
~~~

[Studio settings](../../examples/publishing/studio.json) contain shared
policy. The [short work file](../../examples/publishing/work.json) selects
the exact inputs and named outputs. Keep any real documents private.

| Change to the work file | Effect |
| --- | --- |
| Keep the example | Plan a clean master, timed lyrics, an audio bundle and a logo version |
| Omit `audio` | Leave the separate audio conversion out. Keep the video's selected audio policy |
| Omit `manual_srt` | Leave lyrics out. A selected captioned variant now fails until the SRT is supplied |
| Set `variants` to `[]` | Keep the selected inputs and skip additional finishing |
| Omit `video` and clear `variants` | Allow audio, lyrics or both without rendering video |
| Supply `destinations` | Replace the preset list for local handoff review |

Select one required native variant per finishing recipe in `finishes`. Each
uses the existing [finishing settings](publishing-journeys.md). Duplicate IDs,
colliding portable members, missing dependencies and unknown effects fail
before provider selection. Absolute input paths must sit outside the private
workspace. The example cannot run tools or grant approvals.

The `flow.studio-cascade/v1` result describes expected outputs only. The
[manual pilot](publishing-presets.md) and [journey](publishing-journeys.md)
continue to support their existing documents and commands.
