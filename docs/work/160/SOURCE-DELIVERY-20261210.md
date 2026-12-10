# Archived toolkit source delivery reconciliation

Owner [160](https://github.com/egohygiene/flow/issues/160). December10,2026.
The original archive/provenance checkpoint is already recorded as complete in
the issue's November20 receipt. No archive move/download or script execution
was repeated in this sprint.

| Selected requirement | Native source observed | Owner retaining acceptance |
| --- | --- | --- |
| SVG raster/social cards | Renderflow `image/svg/{model,raster,build}.rs`; explicit pixel/fit/background/DPI/metadata and native no-clobber publication; draft541/542 finite linear paint | [531](https://github.com/egohygiene/renderflow/issues/531) |
| Source-preserving SVG optimization | Optiflow `svg_candidate`, pinned SVGO4 policy/driver, XML/semantic/independent raster comparison; draft261 corrects resvg stdin context | [231](https://github.com/egohygiene/optiflow/issues/231) |
| Explicit SVG viewport derivative | Renderflow `image/svg/viewport.rs`, root span rewriting, unchanged artwork coordinates and shared CLI/SDK/build | [532](https://github.com/egohygiene/renderflow/issues/532) |

Observed mains were Renderflow`122d58c63d2c85b5b45110120d7f6cf269f98bf3`
and Optiflow`e7cdb3288a0e01cba995b9e4551e9e86b6995893`.
Implementation is independent MIT source. Upstream AGPL scripts remain reference
material; no script translation, code/mask copying or license relabeling was
performed. Source notices and artwork/trademark rights remain separate.

Once selected draft fixes are reviewed/merged, reconcile this planning/archive
tracker against delivered source. Actual compiler/native/provider/pixel/visual/
host and release gates remain with its three owner issues and final Flow88.
No extra general script command, new holon or direct Aniflow import is needed.
The other site/catalog/CDN/import/formatter references remain archived as already
scoped; this is not an invented no-go for an unfinished accepted product feature.

No current test/native/model/release qualification, private archive disclosure
or source rewrite is implied. This record adds no automatic issue closure.
