# Second Genesis progress

## Completed

- Audited direct fork `ChevyRay/smarticles` and inspiration metadata; confirmed the common Git ancestor is `940bb06fe8bb0fa21a8d5c45649cd6f76943b983` and recorded the Rusticles starting commit `f53facbf81a6081ddaf7630db44e232ad0e9ac90` in `AUDIT.md`.
- Created `work/second-genesis` from a clean starting worktree.
- Baseline: `cargo fmt --all -- --check` passes; `cargo test --all-targets` passes with 0 tests; strict Clippy fails on existing lints; `cargo build --release` succeeds on this Windows x64 host. No target-laptop GPU or frame-rate claim.
- First milestone audit and ranked design opportunities are in `AUDIT.md`.

## Resume here

1. Run `git status --short --branch` and `git log -1 --oneline`.
2. Implement the deterministic simulation core and tests before adding front-end complexity. Preserve `saves/rusticles_memory.json`; do not use `n` or `memory::wipe` in tests.
3. Run `cargo fmt --all`, `cargo test --all-targets`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release`, then fixed-seed headless soak/benchmark commands as they are added.
4. Keep commits small on `work/second-genesis`; upstream `upstream/main` is read-only. Do not merge or publish without release gates being met.
