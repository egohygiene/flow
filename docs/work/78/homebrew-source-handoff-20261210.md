# Checkpoint 9: Homebrew artifact and retained suite handoff

Stacked after Flow164 →165 →166 →167 and dependent on Aniflow307 →308 →309
→310. Related Flow #71/#75/#78/#88 and Aniflow #299/#302.

Adds a pure maintainer adapter over the existing owned Flow package verifier
and a product registration owner that freezes exact Homebrew bytes into the
existing suite-copy request. The installer, candidate acknowledgement, receipt
and private-copy/readback behavior stay in distribution; no new runner or
publisher trust root is introduced. Both tools and contracts/licenses are
retained outside kegs, while cache/run ownership stays separate.

Three Python synthetic methods and two Rust metadata controls are authored.
Compiler/fmt/lint, Python/Ruby/schema/tests/Homebrew/install/release/native/Mac/
media/model/CI execution: **NOT RUN**. Exact Git source blob/tree/mode checks
only. No archive/formula was generated from missing releases, no Homebrew
registration/installation occurred and no tap/tag/asset was published.
