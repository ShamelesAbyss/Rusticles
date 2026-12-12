# Second Genesis progress

## Completed

- Audited direct fork `ChevyRay/smarticles` and inspiration metadata. The common Git ancestor is `940bb06fe8bb0fa21a8d5c45649cd6f76943b983`; Rusticles starts at `f53facbf81a6081ddaf7630db44e232ad0e9ac90`. Details are in `AUDIT.md`.
- Created the dedicated `work/second-genesis` branch. Implementation is in `24746f3`; docs and CI are in `f91a4f0`.
- Added fixed-seed headless runs, exact population overrides, a classic control, timing percentiles, state fingerprints, same-build replay tests, and spatial-bucket completeness tests.
- Added inherited genomes, local nutrient diffusion/emissions, resource uptake, energy, reproduction, mutation, starvation deaths, IDs, parentage, generations, and lineages. Cumulative mutation totals persist and are reconciled against offspring genomes by a test. Old saves default to classic mode. Save replacement is atomic; malformed input is preserved; continuation equivalence uses temporary files.
- The signature trial (seed `424242`, 96 × 48, 250 particles, 8,000 ticks, v0.4.1) ended at 320 particles with 96 births, 27 mutations, 26 deaths, 251 active lineages, generation 2, and mean metabolism 1.0848 versus initial 1.0037. The classic control recorded no births, mutations, or deaths. Same-build fingerprints reproduced: `36af3a6d2bd2ea60` (ecology), `38b4e2709104eccc` (classic).
- Rayon lowered local Windows p95 CPU tick times at 250 / 1,000 / 2,000 particles from 4.10 / 16.32 / 30.59 ms to 1.38 / 3.30 / 4.66 ms. The 1,000-particle circular-cluster, 8,000-tick run ended at 417 particles (18 births, 7 mutations, 601 deaths, 406 active lineages, maximum generation 1); fingerprint `37b6ed5a38e546a5` reproduced.
- Final local validation passed: formatting, 13 tests, strict Clippy, locked Windows x64 release build, same-build replay, continuation, signature and dense-cluster soaks, and invalid cluster-radius rejection.
- Pull request [#1](https://github.com/ShamelesAbyss/Rusticles/pull/1) is open against the fork's `main`. The submitted implementation passed the initial Windows and Ubuntu CI runs. No merge or release has occurred.

## Remaining release gates

GPU performance, rendered frame rate, a current terminal screenshot, a portable Windows ZIP, checksums, and verified release downloads are not available. Do not merge without explicit authorization. Do not publish a stable release until all stated release criteria pass.
