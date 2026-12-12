use crate::world::{Cell, World};
use anyhow::Result;
use crossterm::{
    cursor, execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal as RatTerminal,
};
use std::io::{stdout, Stdout};
use std::time::Duration;

pub struct Terminal {
    inner: RatTerminal<CrosstermBackend<Stdout>>,
}

#[derive(Clone, Copy, Debug)]
struct CellStack {
    total: usize,
    kinds: [usize; 8],
}

impl Terminal {
    pub fn enter() -> Result<Self> {
        terminal::enable_raw_mode()?;
        let mut out = stdout();
        execute!(out, EnterAlternateScreen, cursor::Hide)?;

        let backend = CrosstermBackend::new(out);
        let mut inner = RatTerminal::new(backend)?;
        inner.clear()?;

        Ok(Self { inner })
    }

    pub fn draw(&mut self, world: &World, paused: bool, tick_delay: Duration) -> Result<()> {
        self.inner.draw(|frame| {
            let area = frame.size();

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(8), Constraint::Length(7)])
                .split(area);

            let field_area = chunks[0];
            let hud_area = chunks[1];

            let draw_w = field_area.width.saturating_sub(2) as usize;
            let draw_h = field_area.height.saturating_sub(2) as usize;
            let draw_w = draw_w.min(world.width);
            let draw_h = draw_h.min(world.height);

            let mut stacks = vec![
                CellStack {
                    total: 0,
                    kinds: [0; 8],
                };
                draw_w.saturating_mul(draw_h)
            ];

            for p in world.particles.iter() {
                let x = p.x.round() as isize;
                let y = p.y.round() as isize;

                if x < 0 || y < 0 {
                    continue;
                }

                let x = x as usize;
                let y = y as usize;

                if x >= draw_w || y >= draw_h {
                    continue;
                }

                let idx = y * draw_w + x;
                let kind = p.kind.min(7);

                stacks[idx].total += 1;
                stacks[idx].kinds[kind] += 1;
            }

            let mut lines = Vec::with_capacity(draw_h);

            let conway_phase = (world.tick / 8) % 3;
            for y in 0..draw_h {
                let mut spans = Vec::with_capacity(draw_w);

                for x in 0..draw_w {
                    let idx = y * draw_w + x;
                    let stack = stacks[idx];

                    if stack.total > 0 {
                        let active_kinds = stack.kinds.iter().filter(|count| **count > 0).count();
                        let dominant = dominant_kind(stack.kinds);

                        let glyph = match stack.total {
                            1 => "•",
                            2..=3 => "●",
                            4..=7 => "O",
                            8..=15 => "@",
                            _ => "#",
                        };

                        let color = if active_kinds >= 3 {
                            Color::Rgb(255, 210, 90)
                        } else if active_kinds == 2 {
                            Color::Rgb(180, 255, 255)
                        } else {
                            species_color(dominant)
                        };

                        spans.push(Span::styled(glyph, Style::default().fg(color)));
                    } else {
                        match world.cell_at(x, y) {
                            Cell::Born => spans.push(Span::styled(
                                "o",
                                Style::default().fg(Color::Rgb(80, 255, 255)),
                            )),
                            Cell::Alive => {
                                let color = match conway_phase {
                                    0 => Color::Rgb(40, 255, 150),
                                    1 => Color::Rgb(80, 220, 255),
                                    _ => Color::Rgb(180, 120, 255),
                                };
                                spans.push(Span::styled("O", Style::default().fg(color)));
                            }
                            Cell::Dying => spans.push(Span::styled(
                                ".",
                                Style::default().fg(Color::Rgb(100, 80, 140)),
                            )),
                            Cell::Dead => spans.push(Span::raw(" ")),
                        }
                    }
                }

                lines.push(Line::from(spans));
            }

            let field = Paragraph::new(lines).block(
                Block::default()
                    .title(" RUSTICLES PARTICLE FIELD ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title_style(Style::default().fg(Color::Cyan)),
            );

            frame.render_widget(field, field_area);

            let status_color = if paused {
                Color::Rgb(255, 220, 40)
            } else {
                Color::Green
            };

            let counts = world.kind_counts();
            let active_species = counts.iter().filter(|count| **count > 0).count();
            let (_dead_cells, born_cells, alive_cells, dying_cells) = world.cell_counts();
            let perf = world.perf();
            let lineages = world.active_lineage_count();
            let mean_energy = if world.particles.is_empty() {
                0.0
            } else {
                world.particles.iter().map(|particle| particle.energy).sum::<f32>()
                    / world.particles.len() as f32
            };

            let hud_lines = vec![
                Line::from(vec![
                    Span::styled(" RUSTICLES ", Style::default().fg(Color::Cyan)),
                    Span::raw(" seed "),
                    Span::styled(world.seed.to_string(), Style::default().fg(Color::Green)),
                    Span::raw(" | tick "),
                    Span::styled(world.tick.to_string(), Style::default().fg(Color::Green)),
                    Span::raw(" | particles "),
                    Span::styled(
                        world.particles.len().to_string(),
                        Style::default().fg(Color::Rgb(255, 220, 40)),
                    ),
                    Span::raw(" | species "),
                    Span::styled(active_species.to_string(), Style::default().fg(Color::Cyan)),
                    Span::raw(" | cells b/a/d "),
                    Span::styled(
                        format!("{}/{}/{}", born_cells, alive_cells, dying_cells),
                        Style::default().fg(Color::Green),
                    ),
                    Span::raw(" | "),
                    Span::styled(
                        if world.ecology_enabled { "ECOLOGY" } else { "CLASSIC" },
                        Style::default().fg(Color::Rgb(255, 180, 80)),
                    ),
                    Span::raw(" | "),
                    Span::styled(
                        if paused { "PAUSED" } else { "ALIVE" },
                        Style::default().fg(status_color),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(" LIFE ", Style::default().fg(Color::Cyan)),
                    Span::raw(format!(
                        "births {} | mutations {} | deaths {} | lineages {} | energy {:.2} | nutrient {:.3}",
                        world.births,
                        world.mutations,
                        world.deaths,
                        lineages,
                        mean_energy,
                        world.mean_nutrient()
                    )),
                ]),
                Line::from(vec![
                    Span::styled(" amber ", Style::default().fg(species_color(0))),
                    Span::raw(counts[0].to_string()),
                    Span::styled(" | magenta ", Style::default().fg(species_color(1))),
                    Span::raw(counts[1].to_string()),
                    Span::styled(" | cyan ", Style::default().fg(species_color(2))),
                    Span::raw(counts[2].to_string()),
                    Span::styled(" | red ", Style::default().fg(species_color(3))),
                    Span::raw(counts[3].to_string()),
                    Span::styled(" | green ", Style::default().fg(species_color(4))),
                    Span::raw(counts[4].to_string()),
                    Span::styled(" | violet ", Style::default().fg(species_color(5))),
                    Span::raw(counts[5].to_string()),
                    Span::styled(" | orange ", Style::default().fg(species_color(6))),
                    Span::raw(counts[6].to_string()),
                    Span::styled(" | white ", Style::default().fg(species_color(7))),
                    Span::raw(counts[7].to_string()),
                ]),
                Line::from(vec![
                    Span::styled(" perf ", Style::default().fg(Color::Cyan)),
                    Span::raw(format!(
                        "step {:.2}ms | particle {:.2}ms | cell {:.2}ms | seed {:.2}ms | ecology {:.2}ms | buckets {} max {} avg {:.1} | tick {}ms",
                        perf.step_ms,
                        perf.particle_ms,
                        perf.cell_ms,
                        perf.seed_ms,
                        perf.ecology_ms,
                        perf.bucket_count,
                        perf.max_bucket_load,
                        perf.avg_bucket_load,
                        tick_delay.as_millis()
                    )),
                ]),
                Line::from(vec![Span::raw(
                    " density: • ● O @ # | q save+quit | s save | n new | r reroll | space/p pause | e ecology | . step paused | +/- speed ",
                )]),
            ];

            let hud = Paragraph::new(hud_lines).block(
                Block::default()
                    .title(" CORE ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title_style(Style::default().fg(Color::Cyan)),
            );

            frame.render_widget(hud, hud_area);
        })?;

        Ok(())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(self.inner.backend_mut(), cursor::Show, LeaveAlternateScreen);
        let _ = self.inner.show_cursor();
    }
}

fn dominant_kind(kinds: [usize; 8]) -> usize {
    let mut best_kind = 0;
    let mut best_count = 0;

    for (kind, count) in kinds.iter().enumerate() {
        if *count > best_count {
            best_kind = kind;
            best_count = *count;
        }
    }

    best_kind
}

fn species_color(kind: usize) -> Color {
    match kind {
        0 => Color::Rgb(255, 220, 40),
        1 => Color::Rgb(255, 80, 255),
        2 => Color::Rgb(40, 180, 255),
        3 => Color::Rgb(255, 55, 55),
        4 => Color::Rgb(80, 255, 90),
        5 => Color::Rgb(170, 80, 255),
        6 => Color::Rgb(255, 140, 30),
        _ => Color::Rgb(230, 255, 255),
    }
}
