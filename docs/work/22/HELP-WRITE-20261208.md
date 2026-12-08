# Root-help wordmark write failure - source checkpoint

## Failure

At baseline `f1c9e71e9b3db9c1ecb94eef913a5d65096bd8b9`,
`src/bin/support/help_branding.rs` discards the selected wordmark's
`write_all` result. The binary then attempts the ordinary help body.
If that later write succeeds, a failed or partial wordmark can be hidden by
a successful exit. Permanent broken pipes often also fail the body write;
the defect is the discarded earlier error and continued output.

This is an immutable-source diagnosis, not an executed reproduction.

## Root cause and proposed correction

The presentation helper returns unit instead of its I/O result. Return
`std::io::Result<()>` through a small injected-writer helper and propagate a
failure to the existing binary output-error exit, 8, before writing the body.

The literal-root/semantic-help/human guards, terminal/no-color/narrow selection,
static asset, semantic prefix and normal body writer remain unchanged.
Machine JSON paths never enter this root-help branch. No new diagnostic,
domain/library behavior, signal handling, terminal artwork or dependency is
introduced. This corrects an existing I/O contract; it adds no architectural
boundary and requires no new ADR.

## Regression protection

Three deterministic writer controls are authored:

- Exact selected wordmark bytes on success.
- Suppressed decoration performs no write, even with a failing writer.
- A partial write followed by BrokenPipe or PermissionDenied is returned
  immediately, even when a later write could succeed.

The existing eligibility/accessibility/machine-suppression controls are retained.
The tests use no PTY, environment mutation, subprocess timing or user content.

## Validation

Compiler, tests, formatter, Clippy, actual pipe/terminal, accessibility and
broader platform checks are **NOT RUN**. The selected execution environment
failed to become available. Remote source/patch/blob readback and review are
limited evidence; they do not prove runtime correction.

On a working checkout, relevant checks include:

```sh
cargo test --locked --bin flow help_branding::tests
cargo test --locked --all-targets
```

## Residual risk

The deterministic writer seam does not exercise the OS stdout/TTY boundary or
prove screen-reader behavior. Prior PTY receipts keep their exact source and
scope; they do not cover these new sources. This checkpoint does not approve
art, complete the wider [Flow #22](https://github.com/egohygiene/flow/issues/22)
accessibility/platform outcome, or change any release/machine contract.
