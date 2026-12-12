# Second Genesis progress

## Completed

- Audited direct fork `ChevyRay/smarticles` and inspiration metadata. The common Git ancestor is `940bb06fe8bb0fa21a8d5c45649cd6f76943b983`; Rusticles starts at `f53facbf81a6081ddaf7630db44e232ad0e9ac90`. Details are in `AUDIT.md`.
- Created the dedicated `work/second-genesis` branch from a clean starting worktree.
- Added fixed-seed headless runs, exact population overrides, a classic control, timing percentiles, state fingerprints, same-build replay tests, and spatial-bucket completeness tests.
- Added inherited genomes, local nutrient diffusion and emissions, resource uptake, energy, reproduction, mutation, starvation deaths, IDs, parentage, generation, and lineage tracking. Cumulative mutation totals are persisted and reconciled against offspring genomes by a test. Old saves default to classic mode. Save replacement is atomic; malformed JSON is preserved; continuation equivalence is tested using temporary files.
- Recorded the signature trial in `EXPERIMENTS.md`: seed `424242`, 96 × 48, 250 initial particles, 8,000 ticks, version 0.4.1. Ecology ended at 320 particles with 96 births, 27 mutation events, 26 deaths, 251 active lineages, generation 2, and mean metabolism 1.0848 versus initial 1.0037. Classic retained 250 particles with no births, mutations, or deaths. Fingerprints `36af3a6d2bd2ea60` (ecology) and `38b4e2709104eccc` (classic) were recorded.
- Parallelized independent particle integration with Rayon. On this Windows host (Intel Core i9-14900HX, 31.8 GiB RAM), the 120 × 40, 200-tick p95 measurements were 1.38 ms / 3.30 ms / 4.66 ms at 250 / 1,000 / 2,000 particles. Serial measurements were 4.10 ms / 16.32 ms / 30.59 ms.
- Added a seeded circular `--cluster-radius` setup, a shared active-lineage metric, cluster and edge tests, Windows/Linux locked CI, a current README, and the experiment note. A 1,000-particle circular-cluster, 8,000-tick run ended at 417 particles (18 births, 7 mutations, 601 deaths, 406 active lineages, max generation 1); tick p95 was 2.70 ms and fingerprint `37b6ed5a38e546a5` reproduced.
- Final Windows validation: `cargo fmt --all -- --check`, `cargo test --locked --all-targets` (13 passed), `cargo clippy --locked --all-targets -- -D warnings`, and `cargo build --locked --release` all pass. Signature and dense-cluster state fingerprints reproduced. Invalid `--cluster-radius NaN` is rejected.

## Remaining work

1. Verify the final diff, lockfile, and ignored live-save status.
2. Commit source and docs in small changes on `work/second-genesis`, push, and open a PR against the fork. Keep `upstream/main` read-only.
3. Verify remote CI and Linux build; interactive terminal behavior, portable Windows ZIP, SHA-256 checksums, and actual rendered frame rate remain unverified. Do not merge or release until the explicit gates pass.
