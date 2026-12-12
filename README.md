# Rusticles

Rusticles is a terminal-native artificial-life simulation. Eight particle kinds move under pairwise attraction and repulsion rules, sharing a grid with Conway-style cellular life. New worlds also run an optional ecology: particles consume and secrete local nutrients, carry inherited traits, reproduce with mutations, and die when energy runs out.

## Run it

Install the stable Rust toolchain, then build and start Rusticles from the repository root:

```powershell
cargo run --release
```

The interactive app uses the current terminal size. Its first run creates a random world. A snapshot is stored at `saves/rusticles_memory.json` when you save or quit. Save writes use a temporary file in the same directory and replace the destination atomically.

To build without opening the interface, use `cargo build --release`. Rusticles is an application, so `Cargo.lock` is committed and builds can use `--locked`.

## Controls

| Key | Action |
|---|---|
| `q` | Save and quit |
| `s` | Save |
| `n` | Create a new world and replace the current save |
| `r` | Reroll a world for the current session |
| `Space` or `p` | Pause or resume |
| `.` | Advance one tick while paused |
| `e` | Toggle ecology on or off |
| `+` or `=` | Increase simulation speed |
| `-` | Decrease simulation speed |

A new world enables ecology. Saves created by older Rusticles versions load in classic mode because they have no ecology setting. Toggling ecology does not erase its saved traits or resource field.

## Run a reproducible experiment

Headless mode runs the same simulation code without terminal rendering. This command fixes the seed, dimensions, starting population, mode, and tick count:

```powershell
cargo run --release -- --headless --seed 424242 --ticks 8000 --width 96 --height 48 --particles 250
```

The JSON result reports births, mutation events, deaths, active lineages, generation, resource and trait means, tick-time percentiles, bucket load, and a same-build state fingerprint. Add `--classic` for the same-seed control. Add `--cluster-radius 4` to begin with a seeded circular cluster. See [EXPERIMENTS.md](EXPERIMENTS.md) for the recorded discovery and performance runs.

The fingerprint is intended for replay checks with the same build and configuration. It is not a promise of bit-for-bit identity across compiler versions, CPU architectures, or future simulation changes.

## What the ecology records

Each particle has a stable ID, parent ID, generation, lineage ID, energy, and genome. Genome values affect motility, adhesion, chemotaxis, metabolism, and secretion. Reproduction copies the parent's genome and sometimes mutates one trait. A mutated offspring starts a new lineage ID; descendants that do not mutate keep it. Rusticles records cumulative births, mutation events, and deaths. The HUD's active-lineage count is the number of distinct lineage IDs among living particles, not the number of lineages ever observed.

Nutrients diffuse locally, recover slowly, and receive small emissions from cellular states and particle secretion. Particle uptake changes energy. Reproduction and starvation change the population. The classic control disables this ecological update and inherited-trait effects while leaving the particle/cellular simulation active.

## Build and test

```powershell
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
```

GitHub Actions runs those checks and headless smoke experiments on Windows and Linux. The Windows workflow job builds the native x64 executable; no release package has been published for this branch.

## Performance and limits

On the Windows development host used for the recorded benchmarks (Intel Core i9-14900HX, 31.8 GiB RAM), particle updates use Rayon. At 120 × 40 cells and 200 ticks, p95 tick time measured 1.38 ms at 250 particles, 3.30 ms at 1,000, and 4.66 ms at 2,000. These are headless CPU simulation timings, not rendered frame rates. No GPU acceleration or GPU benchmark is implemented.

The spatial interaction search caps each particle at 32 neighbor candidates. Extremely dense clusters can therefore omit interactions and produce behavior that differs from all-pairs particle life. The recorded ecology trial produced births and deaths but only generation 2; it does not establish long-lived adaptation or complex selection. See the experiment note for the exact parameters and output.

The program is a Crossterm/Ratatui terminal application, not the old egui desktop interface shown in the inherited image files. Every image in `img/` is a historical Smarticles-ancestor screenshot or animation and is retained for provenance; none is a capture of the current Rusticles terminal UI. No current terminal screenshot is bundled yet.

## Lineage and inspiration

Rusticles preserves its Git ancestry from [ChevyRay/Smarticles](https://github.com/ChevyRay/smarticles), including the shared ancestor recorded in [AUDIT.md](AUDIT.md). Smarticles' MIT license and original author credit remain in the repository. The old README's conceptual reference resolves to [hunar4321/particle-life](https://github.com/hunar4321/particle-life), a separate particle-life project.

Rusticles is distributed under the MIT License. See [`LICENSE`](LICENSE) for the complete terms.
