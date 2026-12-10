# Homebrew and the retained upscale installation

This is authored source. No Flow/Aniflow release assets, tap, working brew
command or native Mac qualification is established in this sprint. All
executable checks remain **NOT RUN**.

## Maintainer artifact handoff

Flow keeps Cargo as version authority and crates.io unavailable. Prepare the
real owned native packages through the existing release tasks. Select their
actual absolute package directories and manifest SHA256 values in
flow.homebrew-package-selection/v1. Then the future explicit command is:

```sh
PYTHONPATH=scripts python3 -m release.homebrew --request /absolute/package-selection.json --output /absolute/new-homebrew-adapter
```

The source adapter verifies every actual package with the existing owner,
requires matching stable version/source and unique supported native targets,
and derives normalized flow-vVERSION-TARGET-homebrew.tar.gz files. They contain
the exact executable, compiled descriptor, original cohort, license/notices and
original package/SBOM evidence. Original packages remain unchanged. Output
includes flow.rb, exact adapter metadata and SHA256SUMS. There are no downloads,
builds, signatures, Homebrew commands or publication. Review/publish the new
archive subjects through the existing final release gates.

Aniflow's separate adapter, merged in PR310, requires its existing verified
signed bundle. Both formulas install only their exact archives and retained contracts;
neither fetches models, selects a moving FFmpeg dependency or deletes user
caches/runs. Future Homebrew tests read the compiled contract only.

## Product registration and installation

After actual final publication and Homebrew checks, install both fully
qualified approved tap formulas. The final exact tap command is intentionally
pending that owner; there is no fabricated working tap here.

Create a flow.homebrew-registration-request/v1 using the actual returned
Homebrew prefix for each tool, this host's target, exact pinned Flow/Aniflow
adapter files, a fresh registration directory and a separate fresh retained
installation directory. Prefixes may be opt symlinks: registration resolves
them once, reports/pins physical bytes, and never treats the moving opt name
as an immutable release identity.

```text
flow brew-register --request /project/brew-registration.json --format json
flow brew-registration-status --directory /project/registration --receipt-sha256 EXACT_REGISTRATION_SHA256 --format json
flow suite-install --request /project/registration/suite-install-request.json --acknowledge-unqualified-candidate --format json
```

Registration is a local file/declaration operation. It does not execute either
provider or brew, acquire models, install, authenticate a publisher or qualify a
host. It keeps one Flow standalone row plus separate Aniflow source/preparation
rows over the same physical artifact. The subsequent existing suite installer
makes private exact copies and returns its own receipt SHA256. The source-
candidate acknowledgement remains necessary; an adapter JSON flag or a public
URL cannot replace authenticated publisher/native evidence.

Use the returned retained installation's bin/flow for the project journey, and
put its exact installation root/receipt in passionate.json. The copied cohort
and both executables/contracts/licenses stay outside the Homebrew kegs.
Homebrew upgrade/cleanup then cannot delete those copies. Managed XDG caches
and project/preparation/media records remain separate and must be retained.

Upgrade by registering into new directories and explicitly selecting/reviewing
the new installation/project/approvals. Existing suite-status, suite-activate
and suite-rollback keep their own exact receipt/selection rules. Never overwrite
a prior installation or silently move an approved plan to new bytes. An old
registration snapshot may stale after its original keg is removed; the retained
installation's own status does not depend on that original keg.

Aniflow still requires exact FFmpeg/ffprobe8.0.1, current managed/manual model
bytes and actual GPU/media/storage qualification. A successful brew install or
suite copy is not proof of any of those. The source upscale readiness command
keeps those checks explicitly pending.
