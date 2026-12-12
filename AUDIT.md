# Rusticles / Smarticles comparative audit

## Baseline and provenance

- Rusticles starts at `f53facbf81a6081ddaf7630db44e232ad0e9ac90` (`main`, clean worktree). The dedicated working branch is `work/second-genesis`.
- GitHub fork metadata identifies `ShamelesAbyss/Rusticles` as a fork of `ChevyRay/smarticles`. The local upstream ref is `940bb06fe8bb0fa21a8d5c45649cd6f76943b983`; `git merge-base HEAD upstream/main` returns that same commit. The ancestry is intact, not rewritten.
- Rusticles is MIT-licensed. The upstream Smarticles repository is also MIT-licensed. Rusticles’ `LICENSE` remains unchanged.
- The historical README points to `hunar4321/life_code`; GitHub resolves the inspiration to `hunar4321/particle-life`, described as particle attraction/repulsion. Treat this as conceptual credit, not the direct Git parent.
- Rusticles has tags `v0.1.1`, `v0.2.0`, `v0.4.0`; GitHub lists release `v0.4.0`. No GitHub Actions workflows were listed at audit time.

## What differs and what survived

| Area | Smarticles at shared ancestor (`upstream/main`) | Rusticles at baseline |
|---|---|---|
| Product | `src/main.rs` is an `eframe`/`egui` desktop app with Play/Pause, Randomize, text seed, live parameter sliders and world sizing. README and `img/` assets document those controls. | `Cargo.toml` is package `rusticles` 0.4.1 with Crossterm/Ratatui. `src/main.rs` enters a terminal alternate screen; `src/terminal.rs` draws a particle/cell field and HUD. README still says **Smarticles**, shows historical egui GIFs and tells users to click Randomize/Play; those controls do not exist in the binary. The package/UI/README identity mismatch is real. |
| Seed/share | Smarticles uses a typed seed hashed into `SmallRng`; `@` seeds import/export parameter/world data through Base64. Randomize forms a two-word seed. | `World::from_seed(u64, width, height)` initializes via `StdRng`; there is no name-to-seed interface, share URL/code or CLI seed argument. `World` JSON persistence saves exact current state, but is currently an implicit, fixed-path autosave rather than a named experiment workflow. |
| Motion/performance | Smarticles depends on Rayon; `src/main.rs` uses `par_iter_mut` over species and dots in its interaction work. | `src/world.rs` has reusable pressure buffers and spatial buckets, but clones the particle vector into a snapshot and updates particles serially. Neighbor work is hard-capped at 32 candidates. There is no benchmark or CPU/GPU backend comparison. |
| Simulation additions | Four species with pairwise attraction/radius rules; original particle-life model. | Eight kinds; `Cell::{Dead,Born,Alive,Dying}` implements Conway B3/S23; an initially empty grid is seeded after tick 2000 from dense particle neighborhoods, and living/born cells repel particles. A `HabitatField`, resonance, orbit, density, pulse and mutation code exists, but important force terms are multiplied by zero, mutation is behind `if false`, and the pressure-orbit branch is disabled. These are not active features. No particle births/deaths or inherited per-lineage traits exist. |
| Persistence and lifecycle | Shareable encoded configuration; no exact continuation snapshot contract in the original design. | `src/memory.rs` serializes the world to JSON but uses direct `fs::write` (not atomic). `n` deletes the save before starting another world. There are no migration, malformed-save or continuation tests. Preserve `saves/rusticles_memory.json`; do not test by deleting it. |
| Controls | Sliders and buttons are visible in the egui side panel. | `src/main.rs`: `q` save/quit, `s` save, `n` new and wipe, `r` reroll, Space/`p` pause, `+`/`=` faster, `-` slower. Input is keyboard-only; terminal resize copies the overlapping cell rectangle and clamps particles. Tick and render use separate timers, but there is no bounded catch-up loop or single-step. |

## Baseline verification (Rust 1.100.1, Windows x64 host)

Reproduce from the repository root:

```powershell
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

At the recorded baseline, formatting passed, `cargo test --all-targets` passed with **0 tests**, and `cargo build --release` succeeded. Strict Clippy failed on existing `src/world.rs` lints (approximate golden-ratio constant, two indexed range loops, and manual modulo checks). These are baseline findings, not regressions. The Rusticles binary was not interactively exercised during this initial audit. No target-hardware performance claim is made.

## Ranked opportunities

1. **Make cause and inheritance testable.** Introduce a spatially local, conserved/decaying resource field coupled to cellular habitat and particle energy; let particles deposit/consume locally, and make successful reproduction copy a trait genome with small mutations. Keep a classic non-evolving mode as control. Do not call temporary clustering or global drift heredity.
2. **Build evidence before spectacle.** Add deterministic seeded worlds, unit tests for local rule effects and continuation serialization, plus observable counters for births, deaths, lineage splits/mergers and tracking confidence. Name the first signature experiment and store its seed, parameters, version and reproduction steps.
3. **Add a headless experiment path and profiling harness.** A fixed-seed, fixed-tick command makes soak tests and tick-time/population sweeps reproducible without a terminal. Report simulation time separately from render time. Validate bucket neighbors against brute force before changing the spatial index or adding parallelism.
4. **Make the actual application legible.** Replace the borrowed egui README with controls and limitations that match the terminal experience; add focused overlays and named seed/snapshot workflows after the core is testable. A polished native renderer is a later milestone, not a reason to abandon a usable headless path.
5. **Establish release gates.** Add CI for Windows/Linux, stable save migrations, malformed-input behavior, deterministic replay limits, dense-cluster soak tests, and verified release artifacts before tagging or publishing.

## Design thesis: environment as a heritable instrument

**A colony should leave a local environmental memory that changes which descendants can afford to survive there.** Particle traits affect movement, adhesion and resource use; motion reshapes the resource field and cellular habitat; reproduction copies traits with explicit mutation; scarcity selects among lineages. Compare this feedback mode against classic Smarticles and a no-inheritance control under the same initial seed. The key result is not a pretty cluster: it is a measured lineage whose inherited behavior differs after a spatial split, with uncertainty shown when identity cannot be tracked.

## Source references

- Identity, dependencies: `Cargo.toml`; stale product story: `README.md`.
- Seeded initialization, habitat, spatial buckets, particle and Conway update, disabled forces: `src/world.rs` (`World::from_seed`, `World::step`, `World::step_particles`, `World::step_cells`, `seed_cells_from_particles`, `SpatialBuckets`).
- Runtime loop and current keys: `src/main.rs`.
- Actual terminal renderer and HUD: `src/terminal.rs`.
- JSON load/save/wipe semantics: `src/memory.rs`.
- Upstream controls/share format/Rayon: `upstream/main:src/main.rs`; dependencies: `upstream/main:Cargo.toml`.
