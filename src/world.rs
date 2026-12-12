use rand::rngs::StdRng;
use rand::{seq::SliceRandom, Rng, SeedableRng};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::Instant;

const PARTICLE_KINDS: usize = 8;
const PARTICLE_COUNT_MIN: usize = 1125;
const PARTICLE_COUNT_MAX: usize = 2750;
const MAX_ECOLOGY_POPULATION: usize = 8000;
const REPRODUCTION_ENERGY: f32 = 2.45;
const REPRODUCTION_COST: f32 = 1.05;

const WALL_MARGIN: f32 = 7.0;
const WALL_PUSH: f32 = 0.090;
const WALL_BOUNCE: f32 = 0.86;
const PHI: f32 = std::f32::consts::GOLDEN_RATIO;
const BUCKET_SIZE: f32 = 8.0;
const MAX_NEIGHBOR_INTERACTIONS: usize = 32;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Cell {
    Dead,
    Born,
    Alive,
    Dying,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Genome {
    pub motility: f32,
    pub adhesion: f32,
    pub chemotaxis: f32,
    pub metabolism: f32,
    pub secretion: f32,
}

impl Default for Genome {
    fn default() -> Self {
        Self {
            motility: 1.0,
            adhesion: 1.0,
            chemotaxis: 0.0,
            metabolism: 1.0,
            secretion: 0.5,
        }
    }
}

impl Genome {
    fn random(rng: &mut StdRng) -> Self {
        Self {
            motility: rng.gen_range(0.70..1.30),
            adhesion: rng.gen_range(0.65..1.35),
            chemotaxis: rng.gen_range(-1.0..1.0),
            metabolism: rng.gen_range(0.70..1.30),
            secretion: rng.gen_range(0.25..0.90),
        }
    }

    fn mutate(&mut self, rng: &mut StdRng) {
        match rng.gen_range(0..5) {
            0 => self.motility = (self.motility + rng.gen_range(-0.08..0.08)).clamp(0.55, 1.45),
            1 => self.adhesion = (self.adhesion + rng.gen_range(-0.10..0.10)).clamp(0.50, 1.50),
            2 => self.chemotaxis = (self.chemotaxis + rng.gen_range(-0.16..0.16)).clamp(-1.0, 1.0),
            3 => self.metabolism = (self.metabolism + rng.gen_range(-0.08..0.08)).clamp(0.55, 1.45),
            _ => self.secretion = (self.secretion + rng.gen_range(-0.08..0.08)).clamp(0.15, 1.0),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: usize,
    pub age: u64,
    #[serde(default = "default_initial_energy")]
    pub energy: f32,
    #[serde(default)]
    pub genome: Genome,
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub parent_id: u64,
    #[serde(default)]
    pub lineage_id: u64,
    #[serde(default)]
    pub generation: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub attraction: f32,
    pub radius: f32,
    pub repel_radius: f32,
    #[serde(default)]
    pub orbit: f32,
    #[serde(default)]
    pub density: f32,
    #[serde(default = "default_drag")]
    pub drag: f32,
    #[serde(default)]
    pub resonance: f32,
    #[serde(default)]
    pub harmonic: f32,
    #[serde(default)]
    pub symmetry: f32,
    #[serde(default)]
    pub pulse: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HabitatField {
    pub attract_strength: f32,
    pub repel_strength: f32,
    pub swirl_strength: f32,
    pub pulse_speed: f32,
    pub wave_x: f32,
    pub wave_y: f32,
    pub diagonal_wave: f32,
    pub phase_a: f32,
    pub phase_b: f32,
    pub symmetry: f32,
    pub turbulence: f32,
    pub center_pull: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PerfStats {
    pub step_ms: f32,
    pub particle_ms: f32,
    pub cell_ms: f32,
    pub seed_ms: f32,
    pub ecology_ms: f32,
    pub bucket_count: usize,
    pub max_bucket_load: usize,
    pub avg_bucket_load: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub tick: u64,
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
    pub particles: Vec<Particle>,
    pub rules: Vec<Vec<Rule>>,
    #[serde(default = "default_habitat")]
    pub habitat: HabitatField,
    #[serde(default)]
    pub ecology_enabled: bool,
    #[serde(default)]
    pub nutrient_field: Vec<f32>,
    #[serde(default)]
    pub births: u64,
    #[serde(default)]
    pub deaths: u64,
    #[serde(default)]
    pub mutations: u64,
    #[serde(default = "default_next_particle_id")]
    pub next_particle_id: u64,

    #[serde(skip, default)]
    runtime: RuntimeBuffers,

    #[serde(skip, default)]
    cached_kind_counts: [usize; PARTICLE_KINDS],

    #[serde(skip, default)]
    perf: PerfStats,
}

impl World {
    pub fn new_random(width: usize, height: usize) -> Self {
        let seed = rand::thread_rng().gen::<u64>();
        Self::from_seed(seed, width, height)
    }

    pub fn from_seed(seed: u64, width: usize, height: usize) -> Self {
        let width = width.max(40);
        let height = height.max(12);
        let mut rng = StdRng::seed_from_u64(seed);
        let habitat = HabitatField::random(&mut rng);

        let mut cells = vec![Cell::Dead; width * height];
        for cell in cells.iter_mut() {
            if false && rng.gen::<f32>() < 0.012 {
                *cell = Cell::Alive;
            }
        }

        let total = rng.gen_range(PARTICLE_COUNT_MIN..=PARTICLE_COUNT_MAX);
        let active_count = rng.gen_range(4..=PARTICLE_KINDS);
        let mut active_kinds: Vec<usize> = (0..PARTICLE_KINDS).collect();
        active_kinds.shuffle(&mut rng);
        active_kinds.truncate(active_count);

        let weights: Vec<f32> = active_kinds
            .iter()
            .map(|_| rng.gen_range(0.08..0.38))
            .collect();
        let weight_sum: f32 = weights.iter().sum();

        let mut particles = Vec::with_capacity(total);
        for index in 0..total {
            let mut roll = rng.gen::<f32>() * weight_sum;
            let mut kind = 0;

            for (idx, weight) in weights.iter().enumerate() {
                if roll <= *weight {
                    kind = active_kinds[idx];
                    break;
                }
                roll -= *weight;
            }

            let id = index as u64 + 1;
            particles.push(Particle {
                x: rng.gen_range(
                    WALL_MARGIN.min(width as f32 * 0.25)
                        ..(width as f32 - WALL_MARGIN).max(width as f32 * 0.75),
                ),
                y: rng.gen_range(
                    WALL_MARGIN.min(height as f32 * 0.25)
                        ..(height as f32 - WALL_MARGIN).max(height as f32 * 0.75),
                ),
                vx: rng.gen_range(-0.22..0.22),
                vy: rng.gen_range(-0.22..0.22),
                kind,
                age: 0,
                energy: rng.gen_range(1.0..1.35),
                genome: Genome::random(&mut rng),
                id,
                parent_id: 0,
                lineage_id: id,
                generation: 0,
            });
        }

        let seed_phase = (seed % 10_000) as f32 * 0.001;
        let nutrient_field = (0..width * height)
            .map(|index| {
                let x = (index % width) as f32;
                let y = (index / width) as f32;
                (0.55 + 0.22 * (x * 0.09 + seed_phase).sin() * (y * 0.11 - seed_phase).cos())
                    .clamp(0.08, 0.95)
            })
            .collect();

        let mut rules = vec![
            vec![
                Rule {
                    attraction: 0.0,
                    radius: 0.0,
                    repel_radius: 0.0,
                    orbit: 0.0,
                    density: 0.0,
                    drag: 0.96,
                    resonance: 0.0,
                    harmonic: 0.0,
                    symmetry: 0.0,
                    pulse: 0.0,
                };
                PARTICLE_KINDS
            ];
            PARTICLE_KINDS
        ];

        for (a, row) in rules.iter_mut().enumerate() {
            for (b, rule) in row.iter_mut().enumerate() {
                let self_bias = if a == b {
                    rng.gen_range(-0.25..0.25)
                } else {
                    0.0
                };

                *rule = Rule {
                    attraction: rng.gen_range(-1.35..1.35) + self_bias,
                    radius: rng.gen_range(5.0..34.0),
                    repel_radius: rng.gen_range(2.0..7.5),
                    orbit: rng.gen_range(-1.45..1.45),
                    density: rng.gen_range(-0.95..1.35),
                    drag: rng.gen_range(0.945..0.988),
                    resonance: rng.gen_range(-1.25..1.25),
                    harmonic: rng.gen_range(0.35..2.75),
                    symmetry: rng.gen_range(3.0f32..12.0f32).round(),
                    pulse: rng.gen_range(0.35..1.85),
                };
            }
        }

        // Balance active species chemistry so random seeds do not collapse into all-attraction blobs.
        for &a in active_kinds.iter() {
            let avg_attraction = active_kinds
                .iter()
                .map(|&b| rules[a][b].attraction)
                .sum::<f32>()
                / active_kinds.len() as f32;

            for &b in active_kinds.iter() {
                rules[a][b].attraction =
                    (rules[a][b].attraction - avg_attraction * 0.70).clamp(-1.50, 1.50);
            }

            rules[a][a].attraction = rules[a][a].attraction.clamp(-0.65, 0.35);
        }

        let mut world = Self {
            seed,
            tick: 0,
            width,
            height,
            cells,
            particles,
            rules,
            habitat,
            ecology_enabled: true,
            nutrient_field,
            births: 0,
            deaths: 0,
            mutations: 0,
            next_particle_id: total as u64 + 1,
            runtime: RuntimeBuffers::default(),
            cached_kind_counts: [0; PARTICLE_KINDS],
            perf: PerfStats::default(),
        };

        world.prepare_runtime();
        world.recount_kinds();
        world
    }

    pub fn resize_to(&mut self, new_width: usize, new_height: usize) {
        let new_width = new_width.max(40);
        let new_height = new_height.max(12);

        if self.width == new_width && self.height == new_height {
            return;
        }

        let old_width = self.width;
        let old_height = self.height;
        let old_cells = self.cells.clone();
        let old_nutrient = self.nutrient_field.clone();
        let mut new_cells = vec![Cell::Dead; new_width * new_height];
        let mut new_nutrient = vec![0.55; new_width * new_height];

        for y in 0..old_height.min(new_height) {
            for x in 0..old_width.min(new_width) {
                new_cells[y * new_width + x] = old_cells[y * old_width + x];
                if old_nutrient.len() == old_width * old_height {
                    new_nutrient[y * new_width + x] = old_nutrient[y * old_width + x];
                }
            }
        }

        self.width = new_width;
        self.height = new_height;
        self.cells = new_cells;
        self.nutrient_field = new_nutrient;

        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;

        for p in self.particles.iter_mut() {
            p.x = p.x.clamp(0.0, max_x);
            p.y = p.y.clamp(0.0, max_y);
        }

        self.prepare_runtime();
    }

    pub fn step(&mut self) {
        let step_start = Instant::now();

        self.prepare_runtime();
        self.tick += 1;

        let particle_start = Instant::now();
        self.step_particles();
        self.perf.particle_ms = particle_start.elapsed().as_secs_f32() * 1000.0;

        self.perf.cell_ms = 0.0;
        self.perf.seed_ms = 0.0;
        self.perf.ecology_ms = 0.0;

        if self.tick >= 2000 && self.tick.is_multiple_of(2) {
            let cell_start = Instant::now();
            self.step_cells();
            self.perf.cell_ms = cell_start.elapsed().as_secs_f32() * 1000.0;
        }

        if self.tick >= 2000 && self.tick.is_multiple_of(3) {
            let seed_start = Instant::now();
            self.seed_cells_from_particles();
            self.perf.seed_ms = seed_start.elapsed().as_secs_f32() * 1000.0;
        }

        if false && self.tick.is_multiple_of(240) {
            self.mutate_rules();
        }

        if self.ecology_enabled {
            let ecology_start = Instant::now();
            self.step_ecology();
            self.perf.ecology_ms = ecology_start.elapsed().as_secs_f32() * 1000.0;
        }

        self.recount_kinds();
        self.perf.step_ms = step_start.elapsed().as_secs_f32() * 1000.0;
    }

    pub fn kind_counts(&self) -> [usize; PARTICLE_KINDS] {
        self.cached_kind_counts
    }

    pub fn set_particle_count(&mut self, count: usize) {
        let count = count.min(100_000);
        if count <= self.particles.len() {
            self.particles.truncate(count);
        } else if !self.particles.is_empty() {
            let original_len = self.particles.len();
            for index in original_len..count {
                let mut particle = self.particles[index % original_len].clone();
                particle.id = self.next_particle_id;
                particle.parent_id = 0;
                particle.lineage_id = particle.id;
                particle.generation = 0;
                self.next_particle_id = self.next_particle_id.saturating_add(1);
                let dx = ((index * 37 % 17) as f32 - 8.0) * 0.015;
                let dy = ((index * 53 % 17) as f32 - 8.0) * 0.015;
                particle.x = (particle.x + dx).clamp(0.0, (self.width - 1) as f32);
                particle.y = (particle.y + dy).clamp(0.0, (self.height - 1) as f32);
                particle.age = 0;
                self.particles.push(particle);
            }
        }
        self.recount_kinds();
    }

    pub fn cluster_particles(&mut self, radius: f32) {
        let max_radius = self.width.min(self.height) as f32 * 0.45;
        let radius = radius.max(0.0).min(max_radius);
        let center_x = (self.width - 1) as f32 * 0.5;
        let center_y = (self.height - 1) as f32 * 0.5;
        let mut rng = StdRng::seed_from_u64(self.seed ^ 0xC1A5_7E2B_9D03_4F61);

        for particle in &mut self.particles {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let distance = radius * rng.gen::<f32>().sqrt();
            particle.x = (center_x + angle.cos() * distance).clamp(0.0, (self.width - 1) as f32);
            particle.y = (center_y + angle.sin() * distance).clamp(0.0, (self.height - 1) as f32);
        }
        self.prepare_runtime();
    }

    pub fn cell_counts(&self) -> (usize, usize, usize, usize) {
        let mut dead = 0usize;
        let mut born = 0usize;
        let mut alive = 0usize;
        let mut dying = 0usize;

        for cell in self.cells.iter() {
            match cell {
                Cell::Dead => dead += 1,
                Cell::Born => born += 1,
                Cell::Alive => alive += 1,
                Cell::Dying => dying += 1,
            }
        }

        (dead, born, alive, dying)
    }

    pub fn active_lineage_count(&self) -> usize {
        self.particles
            .iter()
            .map(|particle| particle.lineage_id)
            .collect::<std::collections::HashSet<_>>()
            .len()
    }

    pub fn perf(&self) -> PerfStats {
        self.perf
    }

    pub fn toggle_ecology(&mut self) {
        self.ecology_enabled = !self.ecology_enabled;
    }

    pub fn mean_nutrient(&self) -> f32 {
        if self.nutrient_field.is_empty() {
            0.0
        } else {
            self.nutrient_field.iter().sum::<f32>() / self.nutrient_field.len() as f32
        }
    }

    pub fn cell_at(&self, x: usize, y: usize) -> Cell {
        if x >= self.width || y >= self.height {
            return Cell::Dead;
        }
        self.cells[y * self.width + x]
    }

    fn prepare_runtime(&mut self) {
        let expected_len = self.width * self.height;
        if self.nutrient_field.len() != expected_len {
            self.nutrient_field = vec![0.55; expected_len];
        }
        let mut max_id = 0;
        for (index, particle) in self.particles.iter_mut().enumerate() {
            if particle.id == 0 {
                particle.id = index as u64 + 1;
            }
            if particle.lineage_id == 0 {
                particle.lineage_id = particle.id;
            }
            max_id = max_id.max(particle.id);
        }
        self.next_particle_id = self.next_particle_id.max(max_id.saturating_add(1));
        self.runtime.resize(self.width, self.height);
    }

    fn recount_kinds(&mut self) {
        self.cached_kind_counts = [0; PARTICLE_KINDS];

        for p in self.particles.iter() {
            if p.kind < PARTICLE_KINDS {
                self.cached_kind_counts[p.kind] += 1;
            }
        }
    }

    fn mutate_rules(&mut self) {
        for a in 0..self.rules.len() {
            for b in 0..self.rules[a].len() {
                let wave = mutation_wave(self.seed, self.tick, a, b);
                let counter = mutation_wave(self.seed ^ 0xA53A_9E37, self.tick, b, a);
                let rule = &mut self.rules[a][b];

                rule.attraction = (rule.attraction + wave * 0.014).clamp(-1.95, 2.05);
                rule.orbit = (rule.orbit + counter * 0.016).clamp(-1.85, 1.85);
                rule.resonance = (rule.resonance + wave * counter * 0.014).clamp(-1.75, 1.75);
                rule.pulse = (rule.pulse + wave.abs() * 0.010 - 0.004).clamp(0.20, 2.40);
                rule.harmonic = (rule.harmonic + counter * 0.012).clamp(0.25, 3.25);
                rule.radius = (rule.radius + wave * 0.035).clamp(4.0, 38.0);
                rule.repel_radius = (rule.repel_radius + counter * 0.018).clamp(1.0, 7.5);
                rule.drag = (rule.drag + wave * 0.0008).clamp(0.935, 0.992);
            }
        }
    }

    fn step_particles(&mut self) {
        let snapshot = self.particles.clone();

        fill_pressure_map(
            &mut self.runtime.pressure_map,
            &snapshot,
            self.width,
            self.height,
        );

        self.runtime
            .spatial
            .rebuild(&snapshot, self.width, self.height);

        self.perf.bucket_count = self.runtime.spatial.bucket_count();
        self.perf.max_bucket_load = self.runtime.spatial.max_bucket_load();
        self.perf.avg_bucket_load = self.runtime.spatial.avg_bucket_load();

        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;
        let center_x = max_x * 0.5;
        let center_y = max_y * 0.5;

        let mut next_particles = snapshot.clone();

        next_particles
            .par_iter_mut()
            .enumerate()
            .for_each(|(i, next_particle)| {
                let current = &snapshot[i];
                let mut ax = 0.0;
                let mut ay = 0.0;
                let mut local_density = 0usize;
                let mut drag_accum = 0.0;
                let mut drag_count = 0.0;
                let mut neighbor_interactions = 0usize;

                let search_radius = self.max_radius_for_kind(current.kind);

                self.runtime.spatial.for_nearby_indices(
                    current.x,
                    current.y,
                    search_radius,
                    |other_index| {
                        if neighbor_interactions >= MAX_NEIGHBOR_INTERACTIONS {
                            return;
                        }

                        if other_index == i {
                            return;
                        }

                        let other = &snapshot[other_index];
                        let dx = other.x - current.x;
                        let dy = other.y - current.y;
                        let dist_sq = dx * dx + dy * dy;

                        if dist_sq <= 0.0001 {
                            return;
                        }

                        let rule = &self.rules[current.kind][other.kind];
                        let radius_sq = rule.radius * rule.radius;

                        if dist_sq > radius_sq {
                            return;
                        }

                        let dist = dist_sq.sqrt();

                        neighbor_interactions += 1;
                        local_density += 1;
                        drag_accum += rule.drag;
                        drag_count += 1.0;

                        let nx = dx / dist;
                        let ny = dy / dist;
                        let angle = dy.atan2(dx);

                        let base_force = if dist < rule.repel_radius {
                            let pressure = 1.0 - dist / rule.repel_radius;
                            -3.20 * pressure
                        } else {
                            let denom = (rule.radius - rule.repel_radius).max(0.001);
                            let t = (dist - rule.repel_radius) / denom;
                            let bell = 1.0 - (2.0 * t - 1.0).abs();
                            if rule.attraction > 0.0 {
                                let density_limit = 8.0 + rule.density.abs() * 5.0;
                                let density_factor =
                                    1.0 - (local_density as f32 - density_limit).clamp(0.0, 1.005);
                                rule.attraction * density_factor * bell
                            } else {
                                rule.attraction * bell
                            }
                        };

                        let resonance = resonance_force(dist, angle, self.tick, rule);
                        let adhesion = if self.ecology_enabled {
                            current.genome.adhesion
                        } else {
                            1.0
                        };
                        let radial_force = base_force * adhesion + resonance * 0.0;
                        let density_shape = rule.density.clamp(-0.95, 0.35)
                            * (1.0 - dist / rule.radius).max(0.0)
                            * 0.000;

                        let tangent_x = -ny;
                        let tangent_y = nx;
                        let orbit_force = rule.orbit * (1.0 - dist / rule.radius).max(0.0);
                        let angular_gate = (angle * rule.symmetry).cos();

                        ax += nx * radial_force * 0.015;
                        ax += nx * density_shape;
                        ay += ny * density_shape;
                        ay += ny * radial_force * 0.015;
                        ax += tangent_x * orbit_force * angular_gate * 0.000;
                        ay += tangent_y * orbit_force * angular_gate * 0.000;
                    },
                );

                let density_f = local_density as f32;
                if density_f > 6.0 {
                    let pressure = ((density_f - 6.0) / 24.0).min(1.0);
                    let away_x = current.x - center_x;
                    let away_y = current.y - center_y;
                    let len = (away_x * away_x + away_y * away_y).sqrt().max(0.001);

                    ax += away_x / len * pressure * 0.000;
                    ay += away_y / len * pressure * 0.000;
                }

                let pulse = entropy_pulse(current.x, current.y, self.seed, self.tick, current.kind);
                ax += pulse.0 * 0.0;
                ay += pulse.1 * 0.0;

                let habitat = habitat_force(
                    (current.x, current.y),
                    (self.width, self.height),
                    self.seed,
                    self.tick,
                    current.kind,
                    &self.habitat,
                );
                ax += habitat.0 * 0.0;
                ay += habitat.1 * 0.0;

                apply_wall_pressure(current.x, current.y, max_x, max_y, &mut ax, &mut ay);

                let cx = current.x.round().clamp(0.0, max_x) as usize;
                let cy = current.y.round().clamp(0.0, max_y) as usize;
                let pressure = self.runtime.pressure_map[cy * self.width + cx] as usize;

                if self.ecology_enabled {
                    let left = self.nutrient_field[cy * self.width + cx.saturating_sub(1)];
                    let right = self.nutrient_field[cy * self.width + (cx + 1).min(self.width - 1)];
                    let up = self.nutrient_field[cy.saturating_sub(1) * self.width + cx];
                    let down = self.nutrient_field[(cy + 1).min(self.height - 1) * self.width + cx];
                    ax += (right - left) * current.genome.chemotaxis * 0.18;
                    ay += (down - up) * current.genome.chemotaxis * 0.18;
                }

                match self.cell_at(cx, cy) {
                    Cell::Alive | Cell::Born => {
                        let away =
                            conway_escape_vector(&self.cells, self.width, self.height, cx, cy);
                        ax += away.0 * 0.075;
                        ay += away.1 * 0.075;
                        ax *= 1.00;
                        ay *= 1.00;
                    }
                    Cell::Dying => {
                        ax -= current.vx * 0.035;
                        ay -= current.vy * 0.035;
                    }
                    Cell::Dead => {}
                }

                if pressure >= 8 {
                    ax += rand_push(current.x, current.y, self.seed, self.tick) * 0.000;
                    ay += rand_push(current.y, current.x, self.seed ^ 0xA53A, self.tick) * 0.000;
                }

                // Pressure-orbit well: dense local cores become mild gravity wells with orbital swirl.
                if false && pressure >= 24 {
                    let core = ((pressure as f32 - 13.0) / 32.0).min(1.0);

                    let left = if cx > 0 {
                        self.runtime.pressure_map[cy * self.width + (cx - 1)] as f32
                    } else {
                        pressure as f32
                    };

                    let right = if cx + 1 < self.width {
                        self.runtime.pressure_map[cy * self.width + (cx + 1)] as f32
                    } else {
                        pressure as f32
                    };

                    let up = if cy > 0 {
                        self.runtime.pressure_map[(cy - 1) * self.width + cx] as f32
                    } else {
                        pressure as f32
                    };

                    let down = if cy + 1 < self.height {
                        self.runtime.pressure_map[(cy + 1) * self.width + cx] as f32
                    } else {
                        pressure as f32
                    };

                    let gx = (right - left).clamp(-24.0, 24.0);
                    let gy = (down - up).clamp(-24.0, 24.0);
                    let glen = (gx * gx + gy * gy).sqrt().max(0.001);

                    ax += gx / glen * core * 0.004;
                    ay += gy / glen * core * 0.004;
                    ax += -gy / glen * core * 0.007;
                    ay += gx / glen * core * 0.007;
                }
                let drag = if drag_count > 0.0 {
                    drag_accum / drag_count
                } else {
                    0.965
                };

                let motility = if self.ecology_enabled {
                    current.genome.motility
                } else {
                    1.0
                };
                let mut vx = (current.vx + ax * motility).clamp(-1.08, 1.08) * drag;
                let mut vy = (current.vy + ay * motility).clamp(-1.08, 1.08) * drag;
                let mut x = current.x + vx;
                let mut y = current.y + vy;

                bounce_axis(&mut x, &mut vx, 0.0, max_x);
                bounce_axis(&mut y, &mut vy, 0.0, max_y);

                next_particle.x = x;
                next_particle.y = y;
                next_particle.vx = vx;
                next_particle.vy = vy;
                next_particle.age = current.age.saturating_add(1);
            });

        self.particles = next_particles;
    }

    fn max_radius_for_kind(&self, kind: usize) -> f32 {
        self.rules
            .get(kind)
            .map(|row| row.iter().map(|rule| rule.radius).fold(1.0, f32::max))
            .unwrap_or(1.0)
    }

    fn step_cells(&mut self) {
        self.runtime.old_cells.clear();
        self.runtime.old_cells.extend_from_slice(&self.cells);

        fill_pressure_map(
            &mut self.runtime.pressure_map,
            &self.particles,
            self.width,
            self.height,
        );

        self.runtime.next_cells.clear();
        self.runtime
            .next_cells
            .resize(self.width * self.height, Cell::Dead);

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = y * self.width + x;
                let neighbors =
                    live_neighbors(&self.runtime.old_cells, self.width, self.height, x, y);

                let is_alive = matches!(self.runtime.old_cells[idx], Cell::Alive | Cell::Born);
                self.runtime.next_cells[idx] = match (is_alive, neighbors) {
                    (true, 2) | (true, 3) => Cell::Alive,
                    (true, _) => Cell::Dying,
                    (false, 3) => Cell::Born,
                    (false, _) => Cell::Dead,
                };
            }
        }

        std::mem::swap(&mut self.cells, &mut self.runtime.next_cells);
    }

    fn seed_cells_from_particles(&mut self) {
        fill_pressure_map(
            &mut self.runtime.pressure_map,
            &self.particles,
            self.width,
            self.height,
        );

        for p in self.particles.iter() {
            let x = p.x.round().clamp(0.0, (self.width - 1) as f32) as usize;
            let y = p.y.round().clamp(0.0, (self.height - 1) as f32) as usize;
            let idx = y * self.width + x;
            let pressure = self.runtime.pressure_map[idx] as usize;

            if matches!(self.cells[idx], Cell::Dead) && pressure >= 10 {
                self.cells[idx] = Cell::Born;
            }
        }
    }

    fn step_ecology(&mut self) {
        let width = self.width;
        let height = self.height;
        let len = width * height;
        self.runtime.next_nutrient.resize(len, 0.55);

        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                let current = self.nutrient_field[idx];
                let mut neighbor_sum = 0.0;
                let mut neighbor_count: f32 = 0.0;
                for (nx, ny) in [
                    (x.wrapping_sub(1), y),
                    ((x + 1).min(width - 1), y),
                    (x, y.wrapping_sub(1)),
                    (x, (y + 1).min(height - 1)),
                ] {
                    if nx < width && ny < height {
                        neighbor_sum += self.nutrient_field[ny * width + nx];
                        neighbor_count += 1.0;
                    }
                }
                let neighbor_average = neighbor_sum / neighbor_count.max(1.0);
                let cell_emission = match self.cells[idx] {
                    Cell::Born => 0.00045,
                    Cell::Alive => 0.00025,
                    Cell::Dying => 0.00008,
                    Cell::Dead => 0.0,
                };
                self.runtime.next_nutrient[idx] = (current
                    + 0.035 * (neighbor_average - current)
                    + 0.0002 * (1.0 - current)
                    + cell_emission)
                    .clamp(0.0, 1.0);
            }
        }

        let mut rng =
            StdRng::seed_from_u64(self.seed ^ self.tick.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let old_particles = std::mem::take(&mut self.particles);
        let mut updated = Vec::with_capacity(old_particles.len().min(MAX_ECOLOGY_POPULATION));
        let mut births = 0u64;
        let mut deaths = 0u64;
        let mut mutations = 0u64;
        let mut next_id = self.next_particle_id;

        for mut particle in old_particles {
            let x = particle.x.round().clamp(0.0, (width - 1) as f32) as usize;
            let y = particle.y.round().clamp(0.0, (height - 1) as f32) as usize;
            let idx = y * width + x;
            let uptake = {
                let resource = &mut self.runtime.next_nutrient[idx];
                let uptake = (*resource).min(0.0022 * particle.genome.metabolism);
                *resource =
                    (*resource - uptake + particle.genome.secretion * 0.0004).clamp(0.0, 1.0);
                uptake
            };
            let maintenance =
                0.00068 + particle.genome.motility * 0.00007 + particle.genome.secretion * 0.00015;
            particle.energy += uptake * 0.42 - maintenance;

            if particle.energy <= 0.0 {
                let resource = &mut self.runtime.next_nutrient[idx];
                *resource = (*resource + 0.04).min(1.0);
                deaths += 1;
                continue;
            }

            if particle.energy >= REPRODUCTION_ENERGY && updated.len() + 2 <= MAX_ECOLOGY_POPULATION
            {
                particle.energy -= REPRODUCTION_COST;
                let mut offspring = particle.clone();
                offspring.id = next_id;
                offspring.parent_id = particle.id;
                offspring.generation = particle.generation.saturating_add(1);
                offspring.energy = 0.78;
                offspring.age = 0;
                next_id = next_id.saturating_add(1);

                if rng.gen::<f32>() < 0.32 {
                    offspring.genome.mutate(&mut rng);
                    offspring.lineage_id = offspring.id;
                    mutations += 1;
                }
                updated.push(offspring);
                births += 1;
            }
            updated.push(particle);
        }

        self.particles = updated;
        self.next_particle_id = next_id;
        self.births = self.births.saturating_add(births);
        self.deaths = self.deaths.saturating_add(deaths);
        self.mutations = self.mutations.saturating_add(mutations);
        std::mem::swap(&mut self.nutrient_field, &mut self.runtime.next_nutrient);
    }
}

impl HabitatField {
    fn random(rng: &mut StdRng) -> Self {
        Self {
            attract_strength: rng.gen_range(-0.020..0.035),
            repel_strength: rng.gen_range(-0.018..0.026),
            swirl_strength: rng.gen_range(-0.030..0.030),
            pulse_speed: rng.gen_range(0.012..0.075),
            wave_x: rng.gen_range(0.035..0.160),
            wave_y: rng.gen_range(0.035..0.160),
            diagonal_wave: rng.gen_range(0.020..0.120),
            phase_a: rng.gen_range(0.0..std::f32::consts::TAU),
            phase_b: rng.gen_range(0.0..std::f32::consts::TAU),
            symmetry: rng.gen_range(3.0f32..14.0f32).round(),
            turbulence: rng.gen_range(0.002..0.022),
            center_pull: rng.gen_range(-0.002..0.002),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct RuntimeBuffers {
    pressure_map: Vec<u16>,
    old_cells: Vec<Cell>,
    next_cells: Vec<Cell>,
    next_nutrient: Vec<f32>,
    spatial: SpatialBuckets,
}

impl RuntimeBuffers {
    fn resize(&mut self, width: usize, height: usize) {
        let len = width * height;

        if self.pressure_map.len() != len {
            self.pressure_map.resize(len, 0);
        }

        if self.next_nutrient.len() != len {
            self.next_nutrient.resize(len, 0.55);
        }

        if self.old_cells.capacity() < len {
            self.old_cells.reserve(len - self.old_cells.capacity());
        }

        if self.next_cells.capacity() < len {
            self.next_cells.reserve(len - self.next_cells.capacity());
        }

        self.spatial.resize(width, height);
    }
}

#[derive(Clone, Debug, Default)]
struct SpatialBuckets {
    buckets: Vec<Vec<usize>>,
    cols: usize,
    rows: usize,
}

impl SpatialBuckets {
    fn resize(&mut self, width: usize, height: usize) {
        let cols = ((width as f32) / BUCKET_SIZE).ceil().max(1.0) as usize;
        let rows = ((height as f32) / BUCKET_SIZE).ceil().max(1.0) as usize;
        let needed = cols * rows;

        if self.cols != cols || self.rows != rows || self.buckets.len() != needed {
            self.cols = cols;
            self.rows = rows;
            self.buckets.clear();
            self.buckets.resize_with(needed, Vec::new);
        }
    }

    fn rebuild(&mut self, particles: &[Particle], width: usize, height: usize) {
        self.resize(width, height);

        for bucket in self.buckets.iter_mut() {
            bucket.clear();
        }

        for (idx, p) in particles.iter().enumerate() {
            let bx = ((p.x / BUCKET_SIZE).floor() as usize).min(self.cols - 1);
            let by = ((p.y / BUCKET_SIZE).floor() as usize).min(self.rows - 1);
            self.buckets[by * self.cols + bx].push(idx);
        }
    }

    fn for_nearby_indices<F>(&self, x: f32, y: f32, radius: f32, mut f: F)
    where
        F: FnMut(usize),
    {
        if self.cols == 0 || self.rows == 0 {
            return;
        }

        let bx = ((x / BUCKET_SIZE).floor() as isize).clamp(0, (self.cols - 1) as isize);
        let by = ((y / BUCKET_SIZE).floor() as isize).clamp(0, (self.rows - 1) as isize);
        let range = (radius / BUCKET_SIZE).ceil() as isize + 1;

        for oy in -range..=range {
            for ox in -range..=range {
                let nx = bx + ox;
                let ny = by + oy;

                if nx < 0 || ny < 0 || nx >= self.cols as isize || ny >= self.rows as isize {
                    continue;
                }

                let bucket_idx = ny as usize * self.cols + nx as usize;
                for other_index in self.buckets[bucket_idx].iter().copied() {
                    f(other_index);
                }
            }
        }
    }

    fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    fn max_bucket_load(&self) -> usize {
        self.buckets.iter().map(Vec::len).max().unwrap_or(0)
    }

    fn avg_bucket_load(&self) -> f32 {
        if self.buckets.is_empty() {
            return 0.0;
        }

        let total: usize = self.buckets.iter().map(Vec::len).sum();
        total as f32 / self.buckets.len() as f32
    }
}

fn fill_pressure_map(map: &mut Vec<u16>, particles: &[Particle], width: usize, height: usize) {
    let len = width * height;

    if map.len() != len {
        map.resize(len, 0);
    } else {
        map.fill(0);
    }

    for p in particles.iter() {
        let cx = p.x.round() as isize;
        let cy = p.y.round() as isize;

        for oy in -2..=2 {
            for ox in -2..=2 {
                let x = cx + ox;
                let y = cy + oy;

                if x < 0 || y < 0 || x >= width as isize || y >= height as isize {
                    continue;
                }

                let idx = y as usize * width + x as usize;
                map[idx] = map[idx].saturating_add(1);
            }
        }
    }
}

fn default_drag() -> f32 {
    0.965
}

fn default_initial_energy() -> f32 {
    1.2
}

fn default_next_particle_id() -> u64 {
    1
}

fn default_habitat() -> HabitatField {
    let mut rng = StdRng::seed_from_u64(0xA8A8_4040_1313_7777);
    HabitatField::random(&mut rng)
}

fn mutation_wave(seed: u64, tick: u64, a: usize, b: usize) -> f32 {
    let t = tick as f32 * 0.004;
    let sa = ((seed >> ((a % 8) * 7)) & 0xff) as f32 * 0.017;
    let sb = ((seed >> ((b % 8) * 5)) & 0xff) as f32 * 0.013;
    let x = (a as f32 + 1.0) * 0.73 + sa;
    let y = (b as f32 + 1.0) * 1.11 + sb;

    ((t + x).sin() * 0.65 + (t * PHI + y).cos() * 0.35).clamp(-1.0, 1.0)
}

fn habitat_force(
    position: (f32, f32),
    dimensions: (usize, usize),
    seed: u64,
    tick: u64,
    kind: usize,
    habitat: &HabitatField,
) -> (f32, f32) {
    let (x, y) = position;
    let (width, height) = dimensions;
    let time = tick as f32 * habitat.pulse_speed;
    let k = kind as f32 + 1.0;
    let cx = width as f32 * 0.5;
    let cy = height as f32 * 0.5;
    let nx = (x - cx) / cx.max(1.0);
    let ny = (y - cy) / cy.max(1.0);
    let angle = ny.atan2(nx);
    let radius = (nx * nx + ny * ny).sqrt();

    let wave_a = (x * habitat.wave_x + time + habitat.phase_a + k * 0.31).sin();
    let wave_b = (y * habitat.wave_y - time * PHI + habitat.phase_b + k * 0.17).cos();
    let wave_c = ((x + y) * habitat.diagonal_wave + time * 0.77).sin();
    let symmetry_gate = (angle * habitat.symmetry + time * 0.23).cos();
    let terrain = wave_a + wave_b + wave_c * symmetry_gate;

    let dx =
        (wave_a.cos() * habitat.wave_x) + (wave_c.cos() * habitat.diagonal_wave * symmetry_gate);
    let dy =
        (-wave_b.sin() * habitat.wave_y) + (wave_c.cos() * habitat.diagonal_wave * symmetry_gate);

    let mut ax = dx * habitat.attract_strength * terrain;
    let mut ay = dy * habitat.attract_strength * terrain;

    ax += -dx * habitat.repel_strength * (1.0 - terrain.abs()).max(0.0);
    ay += -dy * habitat.repel_strength * (1.0 - terrain.abs()).max(0.0);

    ax += -ny * habitat.swirl_strength * symmetry_gate;
    ay += nx * habitat.swirl_strength * symmetry_gate;

    ax += -nx * habitat.center_pull * radius;
    ay += -ny * habitat.center_pull * radius;

    ax += rand_push(x, y, seed ^ 0x514D_7A1B, tick + kind as u64) * habitat.turbulence;
    ay += rand_push(y, x, seed ^ 0xBEEF_91C7, tick + kind as u64) * habitat.turbulence;

    (ax, ay)
}

fn resonance_force(dist: f32, angle: f32, tick: u64, rule: &Rule) -> f32 {
    let time = tick as f32 * 0.028 * rule.pulse;
    let decay = (1.0 - dist / rule.radius).max(0.0);
    let golden = (dist * 0.37 * PHI * rule.harmonic + time).sin();

    let prime = (dist * 0.23 * 3.0 + time * 1.17).sin()
        + (dist * 0.17 * 5.0 - time * 0.83).sin() * 0.5
        + (dist * 0.11 * 7.0 + time * 0.41).sin() * 0.25;

    let angular = (angle * rule.symmetry + time * 0.35).cos();
    (golden + prime) * angular * decay * rule.resonance
}

fn apply_wall_pressure(x: f32, y: f32, max_x: f32, max_y: f32, ax: &mut f32, ay: &mut f32) {
    if x < WALL_MARGIN {
        *ax += (WALL_MARGIN - x) * WALL_PUSH;
    }

    if x > max_x - WALL_MARGIN {
        *ax -= (x - (max_x - WALL_MARGIN)) * WALL_PUSH;
    }

    if y < WALL_MARGIN {
        *ay += (WALL_MARGIN - y) * WALL_PUSH;
    }

    if y > max_y - WALL_MARGIN {
        *ay -= (y - (max_y - WALL_MARGIN)) * WALL_PUSH;
    }
}

fn conway_escape_vector(
    cells: &[Cell],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> (f32, f32) {
    let mut ax = 0.0f32;
    let mut ay = 0.0f32;

    for oy in -1isize..=1 {
        for ox in -1isize..=1 {
            if ox == 0 && oy == 0 {
                continue;
            }

            let nx = x as isize + ox;
            let ny = y as isize + oy;

            if nx < 0 || ny < 0 || nx >= width as isize || ny >= height as isize {
                continue;
            }

            let idx = ny as usize * width + nx as usize;
            if matches!(cells[idx], Cell::Alive | Cell::Born) {
                ax -= ox as f32;
                ay -= oy as f32;
            }
        }
    }

    let len = (ax * ax + ay * ay).sqrt();
    if len > 0.001 {
        (ax / len, ay / len)
    } else {
        match (((x as u64).wrapping_mul(31) ^ ((y as u64).wrapping_mul(131)) ^ 0xA8A8_5151) % 8)
            as usize
        {
            0 => (1.0, 0.0),
            1 => (-1.0, 0.0),
            2 => (0.0, 1.0),
            3 => (0.0, -1.0),
            4 => (0.707, 0.707),
            5 => (-0.707, 0.707),
            6 => (0.707, -0.707),
            _ => (-0.707, -0.707),
        }
    }
}
fn live_neighbors(cells: &[Cell], width: usize, height: usize, x: usize, y: usize) -> usize {
    let mut count = 0;

    for oy in [-1isize, 0, 1] {
        for ox in [-1isize, 0, 1] {
            if ox == 0 && oy == 0 {
                continue;
            }

            let nx = x as isize + ox;
            let ny = y as isize + oy;

            if nx < 0 || ny < 0 || nx >= width as isize || ny >= height as isize {
                continue;
            }

            let nx = nx as usize;
            let ny = ny as usize;

            if matches!(cells[ny * width + nx], Cell::Alive | Cell::Born) {
                count += 1;
            }
        }
    }

    count
}

fn bounce_axis(pos: &mut f32, vel: &mut f32, min: f32, max: f32) {
    if *pos <= min {
        *pos = min;
        *vel = vel.abs() * WALL_BOUNCE;
    } else if *pos >= max {
        *pos = max;
        *vel = -vel.abs() * WALL_BOUNCE;
    }

    *pos = pos.clamp(min, max);
}

fn entropy_pulse(x: f32, y: f32, seed: u64, tick: u64, kind: usize) -> (f32, f32) {
    let time = tick as f32 * 0.035;
    let k = kind as f32 + 1.0;
    let seed_phase = (seed % 10_000) as f32 * 0.0007;

    let wave_a = ((x * 0.19 * k) + time + seed_phase).sin();
    let wave_b = ((y * 0.17 * k) - time * 1.13 + seed_phase).cos();
    let wave_c = (((x + y) * 0.071 * k) + time * 0.77).sin();
    let wave_d = (((x - y) * 0.053 * k) - time * 1.41).cos();

    let ax = (wave_a + wave_c - wave_d) * 0.0048;
    let ay = (wave_b - wave_c + wave_d) * 0.0048;

    (ax, ay)
}

fn rand_push(x: f32, y: f32, seed: u64, tick: u64) -> f32 {
    let n = ((x as u64).wrapping_mul(73_856_093))
        ^ ((y as u64).wrapping_mul(19_349_663))
        ^ seed
        ^ tick.wrapping_mul(83_492_791);

    let v = (n % 2000) as f32 / 1000.0 - 1.0;
    v.clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn fixed_seed_replays_identically_within_the_same_build() {
        let mut first = World::from_seed(0x5255_5354, 96, 48);
        let mut second = World::from_seed(0x5255_5354, 96, 48);
        for _ in 0..32 {
            first.step();
            second.step();
        }

        assert_eq!(
            serde_json::to_vec(&first).unwrap(),
            serde_json::to_vec(&second).unwrap()
        );
    }

    #[test]
    fn spatial_buckets_include_every_brute_force_neighbor() {
        let particles = [
            (7.9, 7.9),
            (8.1, 8.1),
            (15.9, 16.0),
            (31.0, 4.0),
            (64.0, 40.0),
            (79.0, 59.0),
        ]
        .into_iter()
        .map(|(x, y)| Particle {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            kind: 0,
            age: 0,
            energy: 1.0,
            genome: Genome::default(),
            id: 1,
            parent_id: 0,
            lineage_id: 1,
            generation: 0,
        })
        .collect::<Vec<_>>();
        let mut buckets = SpatialBuckets::default();
        buckets.rebuild(&particles, 80, 60);

        for particle in &particles {
            let radius = 18.0;
            let mut candidates = HashSet::new();
            buckets.for_nearby_indices(particle.x, particle.y, radius, |index| {
                candidates.insert(index);
            });
            for (index, other) in particles.iter().enumerate() {
                let dx = other.x - particle.x;
                let dy = other.y - particle.y;
                if dx * dx + dy * dy <= radius * radius {
                    assert!(candidates.contains(&index), "neighbor {index} was missed");
                }
            }
        }
    }

    #[test]
    fn population_override_is_exact_and_recounts_species() {
        let mut world = World::from_seed(7, 80, 40);
        world.set_particle_count(24);
        assert_eq!(world.particles.len(), 24);
        assert_eq!(world.kind_counts().iter().sum::<usize>(), 24);

        world.set_particle_count(48);
        assert_eq!(world.particles.len(), 48);
        assert_eq!(world.kind_counts().iter().sum::<usize>(), 48);
        assert!(world
            .particles
            .iter()
            .all(|particle| particle.x.is_finite() && particle.y.is_finite()));
    }

    #[test]
    fn clustered_setup_is_seeded_and_stays_inside_world_bounds() {
        let mut first = World::from_seed(0xC1A5, 80, 40);
        let mut second = World::from_seed(0xC1A5, 80, 40);
        first.set_particle_count(600);
        second.set_particle_count(600);
        first.cluster_particles(4.0);
        second.cluster_particles(4.0);

        assert_eq!(
            first
                .particles
                .iter()
                .map(|particle| (particle.x, particle.y))
                .collect::<Vec<_>>(),
            second
                .particles
                .iter()
                .map(|particle| (particle.x, particle.y))
                .collect::<Vec<_>>()
        );
        assert!(first.particles.iter().all(|particle| {
            let dx = particle.x - (first.width - 1) as f32 * 0.5;
            let dy = particle.y - (first.height - 1) as f32 * 0.5;
            dx * dx + dy * dy <= 16.0
                && particle.x >= 0.0
                && particle.x <= (first.width - 1) as f32
                && particle.y >= 0.0
                && particle.y <= (first.height - 1) as f32
        }));
    }

    #[test]
    fn resize_clamps_particles_and_cell_queries_at_world_edges() {
        let mut world = World::from_seed(41, 80, 40);
        world.particles[0].x = -100.0;
        world.particles[0].y = 500.0;
        world.resize_to(40, 12);

        assert_eq!((world.width, world.height), (40, 12));
        assert_eq!((world.particles[0].x, world.particles[0].y), (0.0, 11.0));
        assert_eq!(world.nutrient_field.len(), 40 * 12);
        assert_eq!(world.cell_at(39, 11), Cell::Dead);
        assert_eq!(world.cell_at(40, 11), Cell::Dead);
        assert_eq!(world.cell_at(39, 12), Cell::Dead);
    }

    #[test]
    fn active_lineage_metric_matches_unique_surviving_lineage_ids() {
        let mut world = World::from_seed(19, 80, 40);
        world.set_particle_count(1);
        world.nutrient_field.fill(1.0);
        world.particles[0].energy = REPRODUCTION_ENERGY + 0.5;
        world.step();

        let expected = world
            .particles
            .iter()
            .map(|particle| particle.lineage_id)
            .collect::<HashSet<_>>()
            .len();
        assert_eq!(world.active_lineage_count(), expected);
        assert_eq!(world.births, 1);
        assert_eq!(world.particles.len(), 2);
    }

    #[test]
    fn mutation_total_matches_mutated_offspring_events() {
        let mut world = World::from_seed(0xD00D, 80, 40);
        world.set_particle_count(1);
        world.nutrient_field.fill(1.0);
        world.particles[0].energy = 100.0;
        let mut observed_mutations = 0u64;

        for _ in 0..40 {
            let prior: std::collections::HashMap<u64, Genome> = world
                .particles
                .iter()
                .map(|particle| (particle.id, particle.genome.clone()))
                .collect();
            world.step();

            for offspring in world
                .particles
                .iter()
                .filter(|particle| particle.parent_id != 0 && !prior.contains_key(&particle.id))
            {
                if prior
                    .get(&offspring.parent_id)
                    .is_some_and(|parent_genome| parent_genome != &offspring.genome)
                {
                    observed_mutations += 1;
                }
            }
        }

        assert!(observed_mutations > 0);
        assert_eq!(world.mutations, observed_mutations);
    }

    #[test]
    fn reproduction_records_parentage_and_death_returns_resource() {
        let mut world = World::from_seed(19, 80, 40);
        world.set_particle_count(1);
        world.nutrient_field.fill(1.0);
        let parent_id = world.particles[0].id;
        world.particles[0].energy = REPRODUCTION_ENERGY + 0.5;

        world.step();

        assert_eq!(world.births, 1);
        assert_eq!(world.particles.len(), 2);
        let child = world
            .particles
            .iter()
            .find(|particle| particle.parent_id == parent_id)
            .unwrap();
        assert_eq!(child.generation, 1);
        assert!(child.energy > 0.0);

        world.set_particle_count(1);
        world.nutrient_field.fill(0.0);
        world.particles[0].energy = -0.001;
        world.step();
        assert_eq!(world.deaths, 1);
        assert!(world.particles.is_empty());
    }

    #[test]
    fn legacy_save_defaults_to_classic_and_initializes_missing_world_state() {
        let mut value = serde_json::to_value(World::from_seed(23, 80, 40)).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("ecology_enabled");
        object.remove("nutrient_field");
        object.remove("births");
        object.remove("deaths");
        object.remove("mutations");
        object.remove("next_particle_id");
        for particle in object.get_mut("particles").unwrap().as_array_mut().unwrap() {
            let particle = particle.as_object_mut().unwrap();
            particle.remove("energy");
            particle.remove("genome");
            particle.remove("id");
            particle.remove("parent_id");
            particle.remove("lineage_id");
            particle.remove("generation");
        }

        let mut legacy: World = serde_json::from_value(value).unwrap();
        assert!(!legacy.ecology_enabled);
        assert_eq!(legacy.mutations, 0);
        assert_eq!(legacy.particles[0].energy, 1.2);
        legacy.step();
        assert_eq!(legacy.nutrient_field.len(), legacy.width * legacy.height);
        assert!(legacy.particles.iter().all(|particle| particle.id != 0));
    }

    #[test]
    fn metabolism_changes_energy_yield_under_the_same_resource_field() {
        let mut world = World::from_seed(31, 80, 40);
        world.set_particle_count(2);
        world.nutrient_field.fill(1.0);
        world.particles[0].x = 10.0;
        world.particles[0].y = 10.0;
        world.particles[1].x = 70.0;
        world.particles[1].y = 30.0;
        world.particles[0].energy = 1.2;
        world.particles[1].energy = 1.2;
        world.particles[0].genome = Genome {
            metabolism: 1.3,
            ..Genome::default()
        };
        world.particles[1].genome = Genome {
            metabolism: 0.7,
            ..Genome::default()
        };

        for _ in 0..500 {
            world.step();
        }

        assert_eq!(world.particles.len(), 2);
        assert!(world.particles[0].energy > world.particles[1].energy);
    }
}
