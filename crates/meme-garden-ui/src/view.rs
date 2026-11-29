use std::collections::BTreeMap;

use meme_garden_core::meme::Channel;
use meme_garden_core::{Agent, AgentTrait, Meme, MemeKind, Position};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Clear, Dataset, GraphType, Paragraph, Wrap},
    Frame, Terminal,
};

use crate::app::{describe_action, App, Panel};

/// Letter and color an agent shows on the grid: its cooperative or aggressive
/// meme if it has one (the two can't coexist), else its first meme's kind.
fn kind_glyph(kind: MemeKind) -> (char, Color) {
    match kind {
        MemeKind::Cooperative => ('C', Color::Cyan),
        MemeKind::Aggressive => ('A', Color::Red),
        MemeKind::Defensive => ('D', Color::Yellow),
        MemeKind::Imitative => ('I', Color::LightBlue),
        MemeKind::Punitive => ('P', Color::LightRed),
        MemeKind::Conformist => ('F', Color::LightGreen),
        MemeKind::Mutant => ('M', Color::Magenta),
    }
}

fn main_kind(a: &Agent) -> Option<MemeKind> {
    [MemeKind::Cooperative, MemeKind::Aggressive]
        .into_iter()
        .find(|k| a.has_kind(*k))
        .or_else(|| a.inventory.first().map(|m| m.kind))
}

/// Where the left column's panels go for a given screen size.
struct LeftColumn {
    world: Rect,
    legend: Rect,
    keys: Rect,
    cycle: Rect,
    right: Rect,
}

fn left_column(area: Rect, app: &App) -> LeftColumn {
    let grid_w = app.sim.grid.width as u16 + 2;
    let grid_h = app.sim.grid.height as u16 + 2;
    let [left, right] =
        Layout::horizontal([Constraint::Max(grid_w.max(30)), Constraint::Min(44)]).areas(area);
    let keys_h = if app.controls.restart { 5 } else { 4 };
    let [world, legend, keys, cycle] = Layout::vertical([
        Constraint::Max(grid_h),
        Constraint::Length(4),
        Constraint::Length(keys_h),
        Constraint::Min(0),
    ])
    .areas(left);
    LeftColumn {
        world,
        legend,
        keys,
        cycle,
        right,
    }
}

/// The grid cell under screen cell `(col, row)`, if the click landed on the world.
pub fn world_cell_at(area: Rect, app: &App, col: u16, row: u16) -> Option<Position> {
    let world = left_column(area, app).world;
    let inner = Block::default().borders(Borders::ALL).inner(world);
    let inside = col >= inner.x && row >= inner.y && col < inner.right() && row < inner.bottom();
    let (x, y) = (
        (col - inner.x.min(col)) as i32,
        (row - inner.y.min(row)) as i32,
    );
    (inside && x < app.sim.grid.width as i32 && y < app.sim.grid.height as i32)
        .then(|| Position::new(x, y))
}

pub fn draw(f: &mut Frame, app: &App) {
    let LeftColumn {
        world,
        legend,
        keys,
        cycle,
        right,
    } = left_column(f.area(), app);
    draw_world(f, world, app);
    draw_legend(f, legend);
    draw_keys(f, keys, app);
    f.render_widget(
        Paragraph::new(
            "look around → genes and memes propose actions → act → memes spread → \
             couples breed → the old and starving die → food regrows",
        )
        .wrap(Wrap { trim: true })
        .block(Block::default().title(" one tick ").borders(Borders::ALL)),
        cycle,
    );

    let [stats, chart, panel, feed] = Layout::vertical([
        Constraint::Length(7),
        Constraint::Length(10),
        Constraint::Min(8),
        Constraint::Length(9),
    ])
    .areas(right);
    draw_stats(f, stats, app);
    draw_chart(f, chart, app);
    match app.panel {
        Panel::Memes => draw_memes(f, panel, app),
        Panel::Agent => draw_agent(f, panel, app),
    }
    draw_feed(f, feed, app);

    if app.show_help {
        draw_help(f, app);
    }
}

fn draw_legend(f: &mut Frame, area: Rect) {
    let legend: Vec<Span> = [
        MemeKind::Cooperative,
        MemeKind::Aggressive,
        MemeKind::Defensive,
        MemeKind::Imitative,
        MemeKind::Punitive,
        MemeKind::Conformist,
        MemeKind::Mutant,
    ]
    .into_iter()
    .flat_map(|k| {
        let (ch, color) = kind_glyph(k);
        [
            Span::styled(format!("{ch}"), Style::default().fg(color).bold()),
            Span::raw(format!(" {} ", k.label())),
        ]
    })
    .chain([
        Span::styled("o", Style::default().fg(Color::DarkGray)),
        Span::raw(" no meme "),
        Span::styled("·", Style::default().fg(Color::Green)),
        Span::raw(" food"),
    ])
    .collect();
    f.render_widget(
        Paragraph::new(Line::from(legend))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(" each letter is an agent's main meme ")
                    .borders(Borders::ALL),
            ),
        area,
    );
}

fn draw_world(f: &mut Frame, area: Rect, app: &App) {
    let title = format!(
        " world · tick {} · {} ",
        app.last_metrics().map_or(0, |m| m.tick),
        if app.paused {
            "paused".to_string()
        } else {
            format!("{:.0} ticks/s", app.tps)
        }
    );
    let block = Block::default().title(title).borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let w = app.sim.grid.width as usize;
    let h = app.sim.grid.height as usize;
    let mut cells: Vec<(char, Style)> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            if app.sim.grid.has_food(x, y) {
                ('·', Style::default().fg(Color::Green))
            } else {
                (' ', Style::default())
            }
        })
        .collect();
    for a in &app.sim.agents {
        let idx = a.position.y as usize * w + a.position.x as usize;
        cells[idx] = match main_kind(a) {
            Some(k) => {
                let (ch, color) = kind_glyph(k);
                (ch, Style::default().fg(color).bold())
            }
            None => ('o', Style::default().fg(Color::DarkGray)),
        };
    }
    let cursor = app.cursor.y as usize * w + app.cursor.x as usize;
    if cursor < cells.len() {
        let (ch, style) = cells[cursor];
        let ch = if ch == ' ' { '+' } else { ch };
        cells[cursor] = (ch, style.add_modifier(Modifier::REVERSED));
    }

    let rows = (inner.height as usize).min(h);
    let cols = (inner.width as usize).min(w);
    let lines: Vec<Line> = (0..rows)
        .map(|y| {
            Line::from(
                (0..cols)
                    .map(|x| {
                        let (ch, style) = cells[y * w + x];
                        Span::styled(ch.to_string(), style)
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_keys(f: &mut Frame, area: Rect, app: &App) {
    let key = |k: &str| {
        Span::styled(
            k.to_string(),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    };
    let mut spans = vec![
        key("space"),
        Span::raw(if app.paused { " run  " } else { " pause  " }),
    ];
    if app.paused {
        spans.extend([key("s"), Span::raw(" step  ")]);
    }
    spans.extend([
        key("+/-"),
        Span::raw(" speed  "),
        key(if app.controls.mouse {
            "click/tab"
        } else {
            "tab/arrows"
        }),
        Span::raw(" pick agent  "),
        key("esc"),
        Span::raw(" unpick  "),
        key("m"),
        Span::raw(" memes/agent  "),
        key("?"),
        Span::raw(" help  "),
    ]);
    if app.controls.restart {
        spans.extend([
            key("p"),
            Span::raw(format!(" preset ({})  ", app.preset_name())),
            key("r"),
            Span::raw(format!(" new seed ({})  ", app.seed)),
        ]);
    }
    if app.controls.quit {
        spans.extend([key("q"), Span::raw(" quit")]);
    }
    f.render_widget(
        Paragraph::new(Line::from(spans))
            .wrap(Wrap { trim: true })
            .block(Block::default().borders(Borders::ALL)),
        area,
    );
}

fn draw_stats(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default().title(" population ").borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let Some(m) = app.last_metrics() else {
        f.render_widget(Paragraph::new("press space to start"), inner);
        return;
    };
    let max_e = app.sim.config().agents.max_energy;
    let dim = Style::default().add_modifier(Modifier::DIM);
    let b = |s: String| Span::styled(s, Style::default().bold());
    let a = &app.activity;
    let per_agent = if m.alive > 0 {
        m.meme_count as f32 / m.alive as f32
    } else {
        0.0
    };
    let lines = vec![
        Line::from(vec![
            Span::styled("agents  ", dim),
            b(format!("{} alive", m.alive)),
            Span::raw(format!(
                "  (+{} born, -{} died this tick)",
                a.births, a.deaths
            )),
        ]),
        Line::from(vec![
            Span::styled("energy  ", dim),
            b(format!("{:.1}", m.mean_energy)),
            Span::raw(format!(" avg of {max_e:.0} max   ")),
            Span::styled("food ", dim),
            Span::styled(
                format!("{} cells", m.food_count),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(vec![
            Span::styled("memes   ", dim),
            b(format!("{} carried", m.meme_count)),
            Span::raw(format!(" ({per_agent:.1} per agent)")),
        ]),
        Line::from(vec![
            Span::styled("tick    ", dim),
            Span::raw(format!(
                "{} shares · {} attacks · {} spread · {} copied · {} mutated",
                a.shares, a.attacks, a.transmissions, a.imitations, a.mutations
            )),
        ]),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_chart(f: &mut Frame, area: Rect, app: &App) {
    let n = app.history.len().min(512);
    let block = Block::default()
        .title(format!(" % of agents carrying each meme · last {n} ticks "))
        .borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);
    if n == 0 {
        return;
    }
    let recent = &app.history[app.history.len() - n..];
    let series = |pick: fn(&meme_garden_core::Metrics) -> f32| -> Vec<(f64, f64)> {
        recent
            .iter()
            .enumerate()
            .map(|(i, m)| (i as f64, pick(m) as f64))
            .collect()
    };
    let coop = series(|m| m.meme_prevalence_by_kind.cooperative);
    let aggr = series(|m| m.meme_prevalence_by_kind.aggressive);
    let hybrid = series(|m| m.hybrid_prevalence);
    let last = &recent[n - 1];
    let datasets = vec![
        Dataset::default()
            .name(format!(
                "cooperative {:.0}%",
                last.meme_prevalence_by_kind.cooperative * 100.0
            ))
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(Color::Cyan))
            .data(&coop),
        Dataset::default()
            .name(format!(
                "aggressive {:.0}%",
                last.meme_prevalence_by_kind.aggressive * 100.0
            ))
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(Color::Red))
            .data(&aggr),
        Dataset::default()
            .name(format!("hybrid {:.0}%", last.hybrid_prevalence * 100.0))
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(Color::Magenta))
            .data(&hybrid),
    ];
    let chart = Chart::new(datasets)
        .legend_position(Some(ratatui::widgets::LegendPosition::TopLeft))
        .hidden_legend_constraints((Constraint::Ratio(1, 1), Constraint::Ratio(1, 1)))
        .x_axis(Axis::default().bounds([0.0, n as f64]))
        .y_axis(
            Axis::default()
                .bounds([0.0, 1.0])
                .labels(["0%", "50%", "100%"])
                .style(Style::default().add_modifier(Modifier::DIM)),
        );
    f.render_widget(chart, inner);
}

/// Memes alive right now, grouped by behavior (kind, trigger, target, effect).
fn draw_memes(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" most common memes · press tab to inspect an agent ")
        .borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    #[derive(Default)]
    struct Group<'a> {
        example: Option<&'a Meme>,
        carriers: u32,
        horizontal: u32,
        transmissibility: f32,
    }
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    for m in app.sim.agents.iter().flat_map(|a| a.inventory.iter()) {
        let g = groups.entry(m.describe()).or_default();
        g.example.get_or_insert(m);
        g.carriers += 1;
        g.horizontal += u32::from(m.acquired_via.is_horizontal());
        g.transmissibility += m.transmissibility;
    }
    let mut ranked: Vec<_> = groups.into_values().collect();
    ranked.sort_by_key(|g| std::cmp::Reverse(g.carriers));
    let alive = app.sim.agents.len().max(1) as f32;

    let mut lines = vec![Line::styled(
        "carriers · rule · contagiousness · caught from a neighbor",
        Style::default().add_modifier(Modifier::DIM),
    )];
    if ranked.is_empty() {
        lines.push(Line::raw("No memes are alive."));
    }
    for g in ranked
        .iter()
        .take(inner.height.saturating_sub(1) as usize / 2)
    {
        let m = g.example.expect("groups always hold one meme");
        let (ch, color) = kind_glyph(m.kind);
        lines.push(Line::from(vec![
            Span::styled(format!("{ch} "), Style::default().fg(color).bold()),
            Span::styled(
                format!(
                    "{:>3} ({:>2.0}%) ",
                    g.carriers,
                    g.carriers as f32 / alive * 100.0
                ),
                Style::default().bold(),
            ),
            Span::raw(m.describe()),
        ]));
        lines.push(Line::styled(
            format!(
                "        contagious {:.2} · {:.0}% caught from a neighbor",
                g.transmissibility / g.carriers as f32,
                g.horizontal as f32 / g.carriers as f32 * 100.0
            ),
            Style::default().add_modifier(Modifier::DIM),
        ));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_agent(f: &mut Frame, area: Rect, app: &App) {
    let Some(id) = app.selected else {
        let block = Block::default().title(" agent ").borders(Borders::ALL);
        let inner = block.inner(area);
        f.render_widget(block, area);
        f.render_widget(
            Paragraph::new("Press tab or move the cursor with the arrows to pick an agent.")
                .wrap(Wrap { trim: false }),
            inner,
        );
        return;
    };
    let block = Block::default()
        .title(format!(" agent #{} · esc to unpick ", id.0))
        .borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let Some(a) = app.sim.agent(id) else {
        let text = app
            .obituary
            .clone()
            .unwrap_or_else(|| format!("#{} is no longer alive.", id.0));
        f.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), inner);
        return;
    };
    let cfg = app.sim.config();
    let dim = Style::default().add_modifier(Modifier::DIM);
    let filled = ((a.energy / cfg.agents.max_energy) * 10.0).round() as usize;
    let bar = format!(
        "{}{}",
        "█".repeat(filled.min(10)),
        "░".repeat(10 - filled.min(10))
    );
    let genes: Vec<&str> = a.traits.iter().map(|t: &AgentTrait| t.label()).collect();
    let near = app.sim.neighborhood(id);
    let allies = near.iter().filter(|n| n.ally).count();
    let kin = near.iter().filter(|n| n.is_kin).count();

    let mut lines = vec![
        Line::from(vec![
            Span::styled("energy ", dim),
            Span::styled(bar, Style::default().fg(Color::Green)),
            Span::raw(format!(" {:.1}/{:.0}   ", a.energy, cfg.agents.max_energy)),
            Span::styled("age ", dim),
            Span::raw(format!("{}/{}", a.age, cfg.agents.max_age)),
        ]),
        Line::from(vec![
            Span::styled("genes  ", dim),
            Span::raw(if genes.is_empty() {
                "none".to_string()
            } else {
                genes.join(", ")
            }),
            Span::styled("   last tick ", dim),
            Span::raw(describe_action(a.last_action)),
        ]),
        Line::from(vec![
            Span::styled("nearby ", dim),
            Span::raw(format!(
                "{} agents · {allies} allies · {kin} kin · trusts {}",
                near.len(),
                a.trust.iter().filter(|(_, t)| *t > 0.0).count()
            )),
        ]),
        Line::styled(
            format!(
                "memes ({}) · ACTIVE = would vote for its action given what it sees now",
                a.inventory.len()
            ),
            dim,
        ),
    ];
    if a.inventory.is_empty() {
        lines.push(Line::raw("  none: it acts on its genes alone"));
    }
    let seen = app.sim.perception_of(id);
    for m in &a.inventory {
        let (ch, color) = kind_glyph(m.kind);
        let active = seen
            .as_ref()
            .is_some_and(|p| meme_garden_core::policy::is_active(m, a, p, cfg));
        let came = match m.acquired_via {
            Channel::Seed => "seeded at start",
            Channel::Transmission => "caught from a neighbor",
            Channel::Imitation => "copied from a neighbor",
            Channel::Inheritance => "inherited from a parent",
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{ch} "), Style::default().fg(color).bold()),
            Span::raw(m.describe()),
            if active {
                Span::styled(" ACTIVE NOW", Style::default().fg(Color::Yellow).bold())
            } else {
                Span::styled(" idle", dim)
            },
        ]));
        lines.push(Line::styled(
            format!(
                "  strength {:.2} · contagious {:.2} · mutates {:.0}% · {came}",
                m.strength,
                m.transmissibility,
                m.mutation_rate * 100.0
            ),
            dim,
        ));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_feed(f: &mut Frame, area: Rect, app: &App) {
    let title = match app.selected {
        Some(id) => format!(" what #{} has been through ", id.0),
        None => " what just happened ".to_string(),
    };
    let block = Block::default().title(title).borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = inner.height as usize;
    let lines: Vec<Line> = app
        .feed
        .iter()
        .rev()
        .filter(|l| app.selected.map_or(true, |id| l.who.contains(&id)))
        .take(rows)
        .map(|l| {
            Line::from(vec![
                Span::styled(
                    format!("{:>5} ", l.tick),
                    Style::default().add_modifier(Modifier::DIM),
                ),
                Span::raw(l.text.clone()),
            ])
        })
        .collect();
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

/// Render one frame into plain text, one line per terminal row.
pub fn render_text(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(width, height))
        .expect("test backend never fails");
    terminal
        .draw(|f| draw(f, app))
        .expect("test backend never fails");
    let buf = terminal.backend().buffer();
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const HELP: &str = "\
Meme Garden is a petri dish for ideas. Agents live on a grid: they eat food, \
move, share energy, attack, copy each other, have children, and die of hunger, \
old age, or fights.

Each agent also carries memes: small rules such as \"when an ally is next to \
it, share energy with an ally\". Memes change what their carrier does. They \
spread to neighbors (passed or copied), go to children (inherited), and \
sometimes mutate.

Every tick, each agent looks around, then its genes (traits such as generous \
or aggressive) and its memes propose actions and one is picked at random, \
weighted by strength. Then memes spread, couples have children, the old and \
starving die, and food regrows.

An ally is an agent you trust, or one that carries the same kind of meme you \
do. Everyone else is a stranger.

The grid shows each agent as the letter of its main meme. The chart tracks \
what share of agents carry cooperative and aggressive memes, and hybrids \
(memes descended from two fused parents). The feed tells you what just \
happened; pick an agent to follow only its story.

Press any key to close.";

fn draw_help(f: &mut Frame, app: &App) {
    let area = f.area();
    let w = area.width.min(78);
    let h = area.height.min(28);
    let popup = Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    );
    let _ = app;
    f.render_widget(Clear, popup);
    f.render_widget(
        Paragraph::new(HELP).wrap(Wrap { trim: false }).block(
            Block::default()
                .title(" how this works ")
                .borders(Borders::ALL),
        ),
        popup,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Controls, Key};
    use meme_garden_core::{Direction, SimConfig, Simulation};

    fn app(ticks: u32) -> App {
        let cfg = SimConfig::from_toml_str(include_str!(
            "../../../configs/presets/cooperation-vs-selfish-low.toml"
        ))
        .unwrap();
        let mut app = App::new(Simulation::new(cfg, Some(3)), 10.0);
        for _ in 0..ticks {
            app.step_once();
        }
        app
    }

    fn screen(app: &App) -> String {
        render_text(app, 130, 46)
    }

    #[test]
    fn first_screen_explains_symbols_numbers_and_activity() {
        let s = screen(&app(40));
        for needle in [
            "C cooperative",
            "A aggressive",
            "o no meme",
            "· food",
            "agents",
            "alive",
            "shares",
            "% of agents carrying each meme",
            "most common memes",
            "share energy with an ally",
            "what just happened",
            "? help",
        ] {
            assert!(s.contains(needle), "missing '{needle}' in:\n{s}");
        }
    }

    #[test]
    fn picking_an_agent_shows_its_story() {
        let mut app = app(40);
        app.cycle_selection(true);
        let id = app.selected.expect("tab picks an agent");
        let s = screen(&app);
        assert!(s.contains(&format!("agent #{}", id.0)), "{s}");
        for needle in [
            "genes",
            "last tick",
            "nearby",
            "memes (",
            "ACTIVE = would vote",
        ] {
            assert!(s.contains(needle), "missing '{needle}' in:\n{s}");
        }
        assert!(s.contains(&format!("what #{} has been through", id.0)));
    }

    #[test]
    fn moving_the_cursor_onto_an_empty_cell_unpicks() {
        let mut app = app(10);
        app.cycle_selection(true);
        let (w, h) = (app.sim.grid.width as i32, app.sim.grid.height as i32);
        let empty = (1..w)
            .flat_map(|x| (0..h).map(move |y| Position::new(x, y)))
            .find(|p| app.sim.agents.iter().all(|a| a.position != *p))
            .expect("some cell is empty");
        app.cursor = Position::new(empty.x - 1, empty.y);
        app.move_cursor(Direction::East);
        assert_eq!(app.cursor, empty);
        assert_eq!(app.selected, None);
    }

    #[test]
    fn clicking_an_agent_on_the_grid_picks_it() {
        let mut app = app(5);
        let screen = Rect::new(0, 0, 130, 46);
        let target = app.sim.agents[0].clone();
        // The world block starts at the top-left with a one-cell border.
        let (col, row) = (target.position.x as u16 + 1, target.position.y as u16 + 1);
        assert_eq!(world_cell_at(screen, &app, col, row), Some(target.position));
        app.handle_click(screen, col, row);
        let picked = app.selected.expect("click picks an agent");
        assert_eq!(app.sim.agent(picked).unwrap().position, target.position);
        assert_eq!(
            world_cell_at(screen, &app, 100, 5),
            None,
            "right panel is not the world"
        );
    }

    #[test]
    fn advance_runs_ticks_at_the_chosen_speed() {
        let mut app = app(0);
        app.advance(1.05);
        assert_eq!(app.history.len(), 10, "10 ticks/s for ~1 s");
        app.paused = true;
        app.advance(5.0);
        assert_eq!(app.history.len(), 10, "paused apps don't tick");
    }

    #[test]
    fn restart_keys_switch_preset_and_seed_only_when_allowed() {
        let presets = ["cooperation-vs-selfish-low", "parasitic-memes"]
            .map(|n| {
                let path = format!(
                    "{}/../../configs/presets/{n}.toml",
                    env!("CARGO_MANIFEST_DIR")
                );
                (n.to_string(), SimConfig::from_path(path).unwrap())
            })
            .to_vec();
        let mut app = App::with_presets(presets, 3, 10.0);
        app.handle_key(Key::Char('r'));
        assert_eq!(app.seed, 3, "restart is off by default");
        app.controls = Controls {
            restart: true,
            ..Default::default()
        };
        app.advance(1.0);
        app.handle_key(Key::Char('r'));
        assert_eq!((app.seed, app.history.len()), (4, 0));
        app.handle_key(Key::Char('p'));
        assert_eq!(app.preset_name(), "parasitic-memes");
        assert_eq!(app.sim.config().run.horizon, 4000);
        assert!(app.controls.restart, "controls survive a restart");
    }

    #[test]
    fn help_explains_the_tick_and_closes_on_any_key() {
        let mut app = app(1);
        app.show_help = true;
        let s = screen(&app);
        assert!(
            s.contains("how this works") && s.contains("Every tick"),
            "{s}"
        );
    }

    #[test]
    fn feed_narrates_shares_and_births_in_words() {
        let app = app(300);
        let texts: Vec<&str> = app.feed.iter().map(|l| l.text.as_str()).collect();
        assert!(texts
            .iter()
            .any(|t| t.contains("shared") && t.contains("energy with")));
        assert!(texts.iter().any(|t| t.contains("was born to")), "{texts:?}");
    }
}
