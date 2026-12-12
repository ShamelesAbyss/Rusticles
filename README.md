<div align="center">

<img src="docs/branding/second-genesis.svg" alt="Rusticles — Second Genesis | Artificial life laboratory" width="100%">

<img src="docs/branding/rusticles-emblem.svg" width="112" alt="Rusticles spiral lineage emblem">

<h1>R U S T I C L E S</h1>

<sub><b>O B S E R V E &nbsp; · &nbsp; I N H E R I T &nbsp; · &nbsp; E V O L V E</b></sub>

[![Rust](https://img.shields.io/badge/Rust-2021-b87333?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![CI](https://img.shields.io/github/actions/workflow/status/ShamelesAbyss/Rusticles/ci.yml?branch=main&style=for-the-badge&label=Windows%20%2B%20Linux)](https://github.com/ShamelesAbyss/Rusticles/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ShamelesAbyss/Rusticles?style=for-the-badge&color=8b5cf6)](https://github.com/ShamelesAbyss/Rusticles/releases/latest)
[![License](https://img.shields.io/badge/License-MIT-28c9a7?style=for-the-badge)](LICENSE)

**A terminal-native artificial-life laboratory where particles become populations, traits become inheritance, and scarcity changes who survives.**

[Releases](https://github.com/ShamelesAbyss/Rusticles/releases) · [Quick start](#-quick-start) · [Ecology](#-the-living-engine) · [Experiments](#-the-second-genesis-experiment) · [Performance](#-performance-core) · [Controls](#-laboratory-controls)

[![Windows x64](https://img.shields.io/badge/Download-Windows%20x64-6f44c4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/ShamelesAbyss/Rusticles/releases/latest)
[![Linux x86--64](https://img.shields.io/badge/Download-Linux%20x86--64-127f76?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/ShamelesAbyss/Rusticles/releases/latest)

</div>

---

## 🧬 What is Rusticles?

Rusticles combines seed-generated particle attraction and repulsion, Conway-style cellular automata and a local-resource ecology in a native Rust terminal application. Second Genesis turns the particle field into an experiment in artificial heredity: individual particles carry genomes, acquire energy, reproduce with mutations and may starve.

This is a computational model, not a claim to have created biological organisms or demonstrated open-ended evolution. The goal is to observe emergent behavior and measure it, not merely to render attractive patterns.

| Layer | What is implemented |
| :--- | :--- |
| Particle field | Eight colored particle kinds, seeded pairwise attraction/repulsion, spatial buckets and bounded neighbor search |
| Cellular substrate | Conway B3/S23 states, particle-density seeding, and avoidance of living cells |
| Ecology | Local nutrient diffusion, recovery, cellular emissions, particle uptake and secretion |
| Heredity | Five mutable genome traits, stable IDs, parentage, generation and lineage IDs |
| Observatory | Ratatui live field, species counts, births, mutations, deaths, energy, nutrients and performance HUD |
| Experiment runner | Fixed seeds, headless JSON output, classic controls, cluster stress setup and same-build fingerprints |
| Persistence | JSON snapshots, temporary-file replacement, legacy migration and continuation tests |

## ⚡ Quick start

Get the [latest published release](https://github.com/ShamelesAbyss/Rusticles/releases/latest) and check its assets and release notes for available binaries. If an executable is not attached for your platform, build from source using the stable [Rust toolchain](https://rustup.rs/).

```sh
git clone https://github.com/ShamelesAbyss/Rusticles.git
cd Rusticles
cargo run --locked --release
```

Build only:

```sh
cargo build --locked --release
```

Run the built executable from the repository root:

| Windows PowerShell | Linux shell |
| --- | --- |
| `.\target\release\rusticles.exe` | `./target/release/rusticles` |

A new interactive world starts in ecology mode and adapts to your terminal dimensions. An existing snapshot is loaded from `saves/rusticles_memory.json` relative to your working directory.

## 🔬 The living engine

```mermaid
flowchart LR
    A[Seeded particle field] --> B[Motion and interactions]
    B --> C[Cellular substrate]
    C --> D[Local nutrients]
    B --> D
    D --> E[Particle energy]
    E --> F[Reproduction or starvation]
    F --> G[Inheritance and mutation]
    G --> B
    F --> H[Lineage and ecology telemetry]
```

### Five heritable traits

| Trait | Role in the model |
| :--- | :--- |
| Motility | Influences movement and energy maintenance |
| Adhesion | Modulates interaction forces |
| Chemotaxis | Biases movement in response to nutrient gradients |
| Metabolism | Influences resource-to-energy yield |
| Secretion | Contributes to the local resource field and maintenance cost |

Offspring copy their parent's genome. A mutation establishes a new lineage ID; unmutated offspring retain their parent's lineage. The active-lineage metric counts distinct IDs among living particles, not all lineages ever observed.

The classic mode disables the ecological update and inherited-trait effects while leaving particle motion and cellular updates active. New worlds enable ecology; legacy snapshots without that setting load in classic mode. Switching modes preserves stored genomes and resources.

### Terminal observatory

The current renderer uses native terminal glyphs to represent particle density:

| Glyph | Particles in a terminal cell |
| :---: | ---: |
| `•` | 1 |
| `●` | 2–3 |
| `O` | 4–7 |
| `@` | 8–15 |
| `#` | 16+ |

Species colors: amber, magenta, cyan, red, green, violet, orange and white. Cellular states have separate glyphs and colors. Mixed-species stacks receive distinct colors. The live HUD reports seed, ticks, population, cell states, mode, lineage and energy/resource statistics, and per-subsystem timings.

> The spiral lineage emblem and hero banner are original conceptual branding, not screenshots. The inherited `img/` GIFs and images depict the historical Smarticles desktop GUI, not today's Rusticles terminal application. A current runtime capture is still needed.

## 🧪 The Second Genesis experiment

**Recorded baseline:** Rusticles 0.4.1 · seed 424242 · 96 × 48 · 250 starting particles · 8,000 ticks.

```sh
cargo run --locked --release -- --headless --seed 424242 --ticks 8000 --width 96 --height 48 --particles 250
cargo run --locked --release -- --headless --seed 424242 --ticks 8000 --width 96 --height 48 --particles 250 --classic
```

| Metric | Ecology | Classic |
| :--- | ---: | ---: |
| Initial population | 250 | 250 |
| Final population | **320** | 250 |
| Births | **96** | 0 |
| Mutation events | **27** | 0 |
| Deaths | **26** | 0 |
| Active lineages (ecology) | 251 | — |
| Maximum generation (ecology) | 2 | — |
| Mean nutrient | 0.5180 | 0.5506 |
| State fingerprint | `36af3a6d2bd2ea60` | `38b4e2709104eccc` |

The ecology trial ended with a 28% larger population than its starting state. Mean survivor metabolism was 1.0848 versus 1.0037 initially. These observations establish that the implemented mechanics alter population and inherited-trait statistics under this setup, not that sustained adaptation or general behavior across seeds has been demonstrated.

### Dense-cluster survival trial

```sh
cargo run --locked --release -- --headless --seed 424242 --ticks 8000 --width 120 --height 40 --particles 1000 --cluster-radius 4
```

From 1,000 densely packed starting particles, 417 survived to the end of the run (18 births, 7 mutations, 601 deaths). Its repeatable same-build fingerprint was `37b6ed5a38e546a5`. This is evidence of resource scarcity under the recorded configuration, not a universal result.

Read the full [experiment record](EXPERIMENTS.md) for hardware, controls, parameters and caveats.

## 🚀 Performance core

<div align="center">
<img src="docs/branding/cpu-scaling.svg" alt="CPU p95 tick times at 250, 1000 and 2000 particles before and after Rayon" width="92%">
</div>

| Starting particles | Serial p95 | Rayon p95 | Reduction | Ratio |
| ---: | ---: | ---: | ---: | ---: |
| 250 | 4.10 ms | 1.38 ms | 66% | 2.97× |
| 1,000 | 16.32 ms | 3.30 ms | 80% | 4.95× |
| 2,000 | 30.59 ms | 4.66 ms | 85% | 6.56× |

Recorded development-host measurements: Windows x64, Intel Core i9-14900HX, 31.8 GiB RAM, Rust 1.100.1, 120 × 40 world and 200 headless ticks. P95 means 95th-percentile simulation tick duration; it excludes terminal rendering. This is CPU acceleration, not GPU acceleration or measured display FPS.

Spatial hashing and a 32-neighbor candidate cap bound interaction work. In very dense clusters that cap can omit interactions, so the simulation does not guarantee equivalence with an all-pairs model.

## 🎛️ Laboratory controls

| Key | Action |
| :---: | :--- |
| `Space` / `p` | Pause or resume |
| `.` | Advance exactly one tick while paused |
| `e` | Toggle ecology / classic |
| `+` / `=` | Increase simulation speed |
| `-` | Decrease simulation speed |
| `s` | Save the current world |
| `r` | Reroll the current session |
| `n` | Replace the saved world with a new random world |
| `q` | Save and quit |

**Save warning:** `n` explicitly removes the previous snapshot before saving a new world. Back up the JSON file first if you want to preserve a world. Reroll does not immediately write the snapshot, but saving or quitting afterward will replace it. Malformed saves are reported rather than silently rewritten.

### Headless interface

```sh
cargo run --locked --release -- --help
```

| Option | Purpose |
| :--- | :--- |
| `--headless` | Run without terminal rendering |
| `--seed N` | Numeric seed (default 1) |
| `--ticks N` | Simulation ticks (default 120) |
| `--width N` | World width (default 120) |
| `--height N` | World height (default 40) |
| `--particles N` | Exact starting population |
| `--cluster-radius R` | Begin in a seeded circular cluster |
| `--classic` | Disable ecology for comparison |

The JSON report includes births, mutation events, deaths, active lineages, generations, trait and nutrient means, timing percentiles, bucket occupancy and an FNV-1a 64-bit state fingerprint. Replay guarantees are limited to the same build and configuration; compiler, architecture and version changes may affect results.

## 🛠️ Inside the laboratory

| Path | Responsibility |
| :--- | :--- |
| [src/world.rs](src/world.rs) | Particle dynamics, cellular rules, genetics, resource fields and spatial index |
| [src/main.rs](src/main.rs) | Interactive loop, controls, headless experiments and JSON reports |
| [src/terminal.rs](src/terminal.rs) | Ratatui/Crossterm rendering and telemetry |
| [src/memory.rs](src/memory.rs) | Snapshot loading, saving and persistence tests |
| [AUDIT.md](AUDIT.md) | Original fork comparison and engineering opportunities |
| [EXPERIMENTS.md](EXPERIMENTS.md) | Reproducible scientific and performance records |
| [PROGRESS.md](PROGRESS.md) | Historical Second Genesis development record |
| [.github/workflows/ci.yml](.github/workflows/ci.yml) | Windows/Linux verification |

### Build confidence

```sh
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
```

The Second Genesis implementation recorded 13 passing tests. Coverage includes seed replay, spatial-bucket completeness, population overrides, clustering, resize bounds, lineage counting, mutation accounting, parentage, starvation/resource return, metabolism, migration, malformed input, snapshot replacement and continuation. Windows and Linux CI additionally run ecology, dense-cluster and classic smoke experiments.

[View live CI](https://github.com/ShamelesAbyss/Rusticles/actions) · [Second Genesis implementation PR](https://github.com/ShamelesAbyss/Rusticles/pull/1)

## 🌌 Beyond Second Genesis

The following are **proposed future directions**, not shipped features:

- Multi-seed experiments and longer evolutionary runs, including a no-inheritance control.
- Reliable colony identity tracking, lineage trees and exportable time-series telemetry.
- More scalable neighbor selection and comparison against brute-force physics in dense worlds.
- Current terminal captures, richer observation controls and named experiment snapshots.
- Profile a possible GPU backend and renderer only after establishing validated CPU baselines.

Some historical habitat, orbit, resonance, entropy and global rule-mutation code is present but disabled or zero-weighted in the current implementation. These are not advertised as active ecological features.

## 🌱 Lineage and credits

Rusticles is a fork of [ChevyRay/Smarticles](https://github.com/ChevyRay/smarticles), preserving its Git ancestry and MIT license. Conceptual particle-life inspiration comes from [hunar4321/particle-life](https://github.com/hunar4321/particle-life). The terminal simulation and Second Genesis development build on that foundation; see [AUDIT.md](AUDIT.md) for the shared ancestor and the precise differences.

Distributed under the [MIT License](LICENSE).

[Visual identity and reusable logo assets](docs/branding/README.md)

---

<div align="center">

### 🕊️ In loving memory of Ashlan Haley Rapponotti

*June 21, 2003 – November 13, 2026*

*For the life that touched mine, and the beauty that continues to grow from it.*

<img src="docs/branding/rusticles-emblem.svg" width="80" alt="Rusticles lineage emblem">

**RUSTICLES / SECOND GENESIS**

*Observe. Inherit. Evolve.*

</div>
