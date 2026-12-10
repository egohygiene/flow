# Managed source preparation through Flow

Source implementation only. Build, executable controls, native Mac/GPU/media
testing and distribution publication are **NOT RUN**.

`native::managed::prepare` reads exact source, owner request, cohort and provider
pins without starting a process or writing a directory. The selected Aniflow
descriptor must declare both `managed-source-preparation-v1` and
`music-video-source-v1`. Two implemented same-host FlowRoute rows share the
exact executable/source/descriptor artifact. Preparation declares
`read_originals`, `write_new_outputs`, `write_managed_cache`,
`retain_managed_packages`, `direct_provider` and `trusted_unconfined`;
`download_verified_managed_assets` is additionally required if selected.
Existing media-only route effects are unchanged.

The request selects one absolute source and an explicit Aniflow preparation
request. Cache locations are explicit because the child environment is cleared;
only selected tool search directories form PATH. Preparation and later media
run directories must be new, disjoint and outside selected source/control/tools.

`approve` binds candidate/process and exact selected acquisition effects.
`run` launches the pinned descriptor and fixed preparation argv through the
existing runner, keeps private stdout/stderr/exit evidence, and writes a Flow
receipt only after exact owner packet validation. Status requires that receipt's
actual SHA256 and performs fresh bounded Aniflow status. It does not reacquire,
repair or pick active defaults. Missing owner receipts, changed members, source,
dependencies or retention refuse. Partial attempts stay available for diagnosis;
choose a new preparation output rather than overwriting them.

`bind` rechecks the preparation and creates the ordinary native source plan
from its exact frozen configuration. A separate ordinary native approval is
still required to extract, upscale and encode. This preparation family does not
use the older AI setup marker field. It establishes no media result, human
review, publisher authenticity, install availability or native qualification.
