# Reproducible experiments

## Second Genesis: local resource ecology

This run compares ecology and classic mode from the same seed and starting parameters. Both commands run the release build without rendering.

```powershell
cargo run --release -- --headless --seed 424242 --ticks 8000 --width 96 --height 48 --particles 250
cargo run --release -- --headless --seed 424242 --ticks 8000 --width 96 --height 48 --particles 250 --classic
```

Recorded with Rusticles `0.4.1`, Rust/Cargo `1.100.1`, Windows x64 (`x86_64-pc-windows-msvc`), on an Intel Core i9-14900HX system with 31.8 GiB RAM. The ecology run ended with 320 particles, 96 births, 27 mutation events, 26 deaths, 251 active lineage IDs, and a maximum generation of 2. Mean metabolism among survivors was 1.0848, compared with the initial population mean of 1.0037. Mean nutrient ended at 0.5180.

The classic control retained 250 particles and recorded no births, mutations, or deaths. Its mean nutrient was 0.5506. Both modes continued updating the cellular grid. The ecology fingerprint `36af3a6d2bd2ea60` reproduced on two runs of the same build/configuration; the classic fingerprint was `38b4e2709104eccc`.

The 96 births yielded 27 mutation events, 26 deaths, and one additional active lineage ID over the 250 starting lineages. This run shows the ecology can alter population and inherited-trait statistics; it does not demonstrate complex adaptation, sustained evolutionary depth, or broad behavior across seeds. Early high nutrient-renewal settings produced no deaths, so the resource and maintenance coefficients were adjusted before the recorded trial.

## CPU population sweep

The sweep used release builds, seed `424242`, ecology mode, a 120 × 40 world, and 200 ticks per population. Runs were headless on the same Windows development host. The serial figures are the pre-Rayon measurements; the parallel figures were measured after converting independent particle updates to Rayon. Tick p95 is the 95th percentile of per-tick simulation duration.

| Particles | Serial p95 | Rayon p95 | Change |
|---:|---:|---:|---:|
| 250 | 4.10 ms | 1.38 ms | 66% lower |
| 1,000 | 16.32 ms | 3.30 ms | 80% lower |
| 2,000 | 30.59 ms | 4.66 ms | 85% lower |

At 2,000 particles, the recorded p95 fell below a 16.7 ms simulation-tick budget. This measures CPU simulation only. It does not include terminal rendering, establish a sustained display frame rate, or test a GPU. Results depend on the host, operating conditions, compiler, and run-to-run load.

## Dense-cluster stress run

The headless runner accepts `--cluster-radius R` to place particles deterministically and uniformly within a circle around the world center before the first tick. Reproduce the recorded 1,000-particle run with:

```powershell
cargo run --release -- --headless --seed 424242 --ticks 8000 --width 120 --height 40 --particles 1000 --cluster-radius 4
```

After 8,000 ticks, the ecology run had 417 particles, 18 births, 7 mutation events, 601 deaths, 406 active lineage IDs, and maximum generation 1. Mean nutrient was 0.2979. Tick p95 was 2.70 ms; the final spatial buckets averaged 5.56 particles, with a maximum load of 24. The final state fingerprint `37b6ed5a38e546a5` reproduced on a second run. This run shows resource scarcity can reduce a packed starting population under these parameters. It does not establish behavior across seeds or cluster sizes.

A separate 200-tick, 2,000-particle circular-cluster sample measured a 4.38 ms p95 and a maximum bucket load of 175. The interaction search has a hard limit of 32 candidate neighbors per particle, so dense-cluster physics can omit interactions and differ from all-pairs particle life. Treat the cluster option as a reproducible stress setup, not a claim that the cap models all interactions.
