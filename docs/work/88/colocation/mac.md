# First run on a Mac

Start in the reviewed Flow checkout containing this guide. Keep that
terminal in the same directory. Use Git 2.39+, Node 20+ and Go Task v3.
Use a normal private macOS temporary directory outside the checkout.
If Task is missing, Homebrew provides it as `brew install go-task`.

## 1. Start offline

```sh
git rev-parse HEAD
task --version
task suite:smoke
```

Stop here for a quick first session. Expect **Offline suite fixtures
passed**. The command runs the layout assertions, a disposable Git import
and restore, the Studio fixture and a CLI stub. It needs no media, Rust,
providers, tokens or remote jobs. It does not prove the real histories
can be restored. If a step fails, keep the first failing task name and
error. Redact private paths before sharing output.

## 2. Rehearse the real public sources when ready

Choose durable private storage **outside** repositories and sync folders.
Set `PRIVATE_BACKUP_PARENT` to an existing directory there. Check available
space for the [mirrors, bundles and working copies](README.md#rehearse-in-one-command).
This step uses the network. It downloads the four public histories and the
Identity backup. Use fresh child paths and leave any partial run untouched.

```sh
base="$(mktemp -d "${PRIVATE_BACKUP_PARENT:?set a private parent first}/flow.XXXXXXXX")" &&
  backup="$base/backup" &&
  run="$base/run-1" &&
  task suite:rehearse BACKUP_ROOT="$backup" RUN_ROOT="$run"
```

Retain the directory and the value of `base` privately. To locate it
again in this terminal, run `printf '%s\n' "$base"`. Inspect `$run/summary.json`
and `$run/restore.json` before proceeding.

- Expect `pinned_restores_verified`, `identity_backup_verified` and
  `independent_clone_verified` to be true. A new capture should also
  report `captured_bundle_bytes_verified: true`.
- Expect 4,947 entries at tree `b7e7a9f06b36b9bc38f79dc9a27a15af5119381f`
  under `candidate.tree` and `candidate.parity.verified_entries`. The
  four-parent candidate intentionally pins Flow through #244.
- A `snapshot_drift` entry for Flow is expected because of subsequent
  merges and review branches. Review actual changes. Check for empty
  [missing history lists](history.md#what-to-inspect-after-replay) in all
  four restore rows. Preserve every backup if a tip is missing.
- No summary means the run is incomplete. If the capture finished and
  `$backup/capture.json` exists, retry offline in a **new** run directory
  with `task suite:replay BACKUP_ROOT="$backup" RUN_ROOT="$base/run-2"`.
  Use that new directory for `run` on success. Never replace a failed
  backup or promote a rehearsal checkout.

## 3. Optional inspection

Stay in the control checkout. These tasks inspect the separate clone.
The second uses Python 3 for the local budget reader.

```sh
export SUITE_PARENT="$run/sources" CANDIDATE_ROOT="$run/clone"
task suite:layout:identity
task suite:layout:workflows
```

Leave the submodule uninitialized. A later [build and Studio pass](README.md#exercise-studio-in-the-import)
requires reviewed sources, installed toolchains and cached dependencies.
Flow pins Rust 1.85.0. Renderflow needs at least 1.94 and can inherit
the older root pin, so select an appropriate installed toolchain with
`FLOW_RENDERFLOW_TOOLCHAIN`. Keep the [release files](README.md#preserve-release-files-separately)
and [HEVC trials](../../192/README.md) separate from the Git rehearsal.
