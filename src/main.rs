mod memory;
mod terminal;
mod world;

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal as cterm,
};
use std::{
    env,
    time::{Duration, Instant},
};
use terminal::Terminal;
use world::World;

const SAVE_PATH: &str = "saves/rusticles_memory.json";

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--help") {
        print_usage();
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("--headless") {
        return run_headless(&args[2..]);
    }

    let (world_w, world_h) = viewport_size();

    let mut terminal = Terminal::enter()?;
    let mut world = memory::load(SAVE_PATH)?.unwrap_or_else(|| World::new_random(world_w, world_h));
    world.resize_to(world_w, world_h);

    let mut paused = false;
    let mut tick_delay = Duration::from_millis(50);
    let render_delay = Duration::from_millis(33);

    let mut last_tick = Instant::now();
    let mut last_render = Instant::now() - render_delay;

    loop {
        let (new_w, new_h) = viewport_size();
        if world.width != new_w || world.height != new_h {
            world.resize_to(new_w, new_h);
        }

        while event::poll(Duration::from_millis(1))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') => {
                        memory::save(SAVE_PATH, &world)?;
                        return Ok(());
                    }
                    KeyCode::Char('s') => {
                        memory::save(SAVE_PATH, &world)?;
                    }
                    KeyCode::Char('n') => {
                        memory::wipe(SAVE_PATH)?;
                        let (w, h) = viewport_size();
                        world = World::new_random(w, h);
                        memory::save(SAVE_PATH, &world)?;
                    }
                    KeyCode::Char('r') => {
                        let (w, h) = viewport_size();
                        world = World::new_random(w, h);
                    }
                    KeyCode::Char(' ') | KeyCode::Char('p') => {
                        paused = !paused;
                        last_render = Instant::now() - render_delay;
                    }
                    KeyCode::Char('e') => {
                        world.toggle_ecology();
                    }
                    KeyCode::Char('.') if paused => {
                        world.step();
                        last_tick = Instant::now();
                        last_render = Instant::now() - render_delay;
                    }
                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        tick_delay = tick_delay.saturating_sub(Duration::from_millis(2));
                        if tick_delay < Duration::from_millis(4) {
                            tick_delay = Duration::from_millis(4);
                        }
                    }
                    KeyCode::Char('-') => {
                        tick_delay += Duration::from_millis(2);
                        if tick_delay > Duration::from_millis(250) {
                            tick_delay = Duration::from_millis(250);
                        }
                    }
                    _ => {}
                }
            }
        }

        if !paused && last_tick.elapsed() >= tick_delay {
            world.step();
            last_tick = Instant::now();
        }

        if last_render.elapsed() >= render_delay {
            terminal.draw(&world, paused, tick_delay)?;
            last_render = Instant::now();
        }

        std::thread::sleep(Duration::from_millis(1));
    }
}

fn run_headless(args: &[String]) -> Result<()> {
    let (mut seed, mut ticks, mut width, mut height) = (1u64, 120u64, 120usize, 40usize);
    let mut particle_count = None;
    let mut cluster_radius = None;
    let mut ecology_enabled = true;
    let mut index = 0;

    while index < args.len() {
        let option = args[index].as_str();
        if option == "--classic" {
            ecology_enabled = false;
            index += 1;
            continue;
        }
        let value = args
            .get(index + 1)
            .ok_or_else(|| anyhow::anyhow!("missing value for {option}"))?;
        match option {
            "--seed" => seed = value.parse()?,
            "--ticks" => ticks = value.parse()?,
            "--width" => width = value.parse()?,
            "--height" => height = value.parse()?,
            "--particles" => particle_count = Some(value.parse::<usize>()?),
            "--cluster-radius" => cluster_radius = Some(value.parse::<f32>()?),
            _ => anyhow::bail!("unknown headless option: {option}"),
        }
        index += 2;
    }

    anyhow::ensure!(ticks <= 10_000_000, "--ticks must be at most 10,000,000");
    let mut world = World::from_seed(seed, width, height);
    world.ecology_enabled = ecology_enabled;
    if let Some(count) = particle_count {
        world.set_particle_count(count);
    }
    if let Some(radius) = cluster_radius {
        anyhow::ensure!(
            radius.is_finite() && radius > 0.0,
            "--cluster-radius must be finite and positive"
        );
        world.cluster_particles(radius);
    }

    let start = Instant::now();
    let mut tick_ms = Vec::with_capacity(ticks.min(1_000_000) as usize);
    for _ in 0..ticks {
        let tick_start = Instant::now();
        world.step();
        tick_ms.push(tick_start.elapsed().as_secs_f64() * 1000.0);
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    tick_ms.sort_by(f64::total_cmp);
    let percentile = |p: usize| {
        tick_ms
            .get((tick_ms.len().saturating_sub(1) * p) / 100)
            .copied()
            .unwrap_or(0.0)
    };

    let encoded = serde_json::to_vec(&world)?;
    let fingerprint = encoded.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    let (dead, born, alive, dying) = world.cell_counts();
    let lineage_count = world.active_lineage_count();
    let perf = world.perf();
    let mean_energy = if world.particles.is_empty() {
        0.0
    } else {
        world
            .particles
            .iter()
            .map(|particle| particle.energy)
            .sum::<f32>()
            / world.particles.len() as f32
    };
    let mean_metabolism = if world.particles.is_empty() {
        0.0
    } else {
        world
            .particles
            .iter()
            .map(|particle| particle.genome.metabolism)
            .sum::<f32>()
            / world.particles.len() as f32
    };
    let mean_chemotaxis = if world.particles.is_empty() {
        0.0
    } else {
        world
            .particles
            .iter()
            .map(|particle| particle.genome.chemotaxis)
            .sum::<f32>()
            / world.particles.len() as f32
    };
    let max_generation = world
        .particles
        .iter()
        .map(|particle| particle.generation)
        .max()
        .unwrap_or(0);
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "version": env!("CARGO_PKG_VERSION"),
            "seed": seed,
            "ticks": ticks,
            "width": world.width,
            "height": world.height,
            "mode": if ecology_enabled { "ecology" } else { "classic" },
            "particles": world.particles.len(),
            "births_total": world.births,
            "deaths_total": world.deaths,
            "mutations_total": world.mutations,
            "active_lineages": lineage_count,
            "max_generation": max_generation,
            "mean_energy": mean_energy,
            "mean_metabolism": mean_metabolism,
            "mean_chemotaxis": mean_chemotaxis,
            "mean_nutrient": world.mean_nutrient(),
            "cells": { "dead": dead, "born": born, "alive": alive, "dying": dying },
            "spatial_buckets": { "count": perf.bucket_count, "max_load": perf.max_bucket_load, "average_load": perf.avg_bucket_load },
            "elapsed_ms": elapsed_ms,
            "tick_ms": { "p50": percentile(50), "p95": percentile(95), "max": tick_ms.last().copied().unwrap_or(0.0) },
            "state_fingerprint_fnv1a64": format!("{fingerprint:016x}"),
            "fingerprint_scope": "same build/configuration; not a cross-version determinism guarantee"
        }))?
    );
    Ok(())
}

fn print_usage() {
    println!(
        "Rusticles {}\n\nUsage:\n  rusticles                         Run the interactive terminal simulation\n  rusticles --headless [OPTIONS]    Run a fixed-seed experiment without rendering\n\nHeadless options:\n  --seed N             Seed (default 1)\n  --ticks N            Number of simulation ticks (default 120)\n  --width N            World width (default 120)\n  --height N           World height (default 40)\n  --particles N        Population for repeatable scaling runs\n  --cluster-radius R   Start particles within radius R of the center\n  --classic             Disable ecology for a same-seed control run\n\nInteractive keys: q save and quit, s save, n new, r reroll, Space/p pause, e toggle ecology, . single-step while paused, +/- speed.",
        env!("CARGO_PKG_VERSION")
    );
}

fn viewport_size() -> (usize, usize) {
    let (tw, th) = cterm::size().unwrap_or((120, 42));
    let width = tw.saturating_sub(2).max(40) as usize;
    let height = th.saturating_sub(7).max(12) as usize;

    (width, height)
}
