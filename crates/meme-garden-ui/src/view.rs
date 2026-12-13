use std::collections::BTreeMap;

use meme_garden_core::meme::Channel;
use meme_garden_core::policy::DecisionSource;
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

struct Screen {
    world: Rect,
    footer: Rect,
    cycle: Rect,
    right: Rect,
}

fn screen_layout(area: Rect, app: &App) -> Screen {
    let grid = &app.sim.grid;
    let grid_width = grid.width.min(u16::MAX as u32 - 2) as u16 + 2;
    let grid_height = grid.height.min(u16::MAX as u32 - 2) as u16 + 2;
    let side_by_side = area.width >= 76 && area.height >= 16;
    let left_width = grid_width.max(62).min(area.width.saturating_sub(44));
    let shared_footer = left_width < 62;
    let footer_height = if area.width >= 60 && area.height >= 16 {
        6
    } else {
        area.height.saturating_sub(3).min(2)
    };
    let [body, footer] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(footer_height)]).areas(area);
    if !side_by_side {
        let panel_height = if body.height >= 12 { 6 } else { 0 };
        let [world, right] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(panel_height)]).areas(body);
        return Screen {
            world,
            footer,
            cycle: Rect::default(),
            right,
        };
    }
    let [left, right] = Layout::horizontal([Constraint::Length(left_width), Constraint::Min(0)])
        .areas(if shared_footer { body } else { area });
    let cycle_height = body.height.saturating_sub(grid_height);
    let [world, local_footer, cycle] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(if shared_footer { 0 } else { footer_height }),
        Constraint::Length(if cycle_height >= 5 { cycle_height } else { 0 }),
    ])
    .areas(left);
    Screen {
        world,
        footer: if shared_footer { footer } else { local_footer },
        cycle,
        right,
    }
}

fn viewport(world: Rect, app: &App) -> (Rect, Position) {
    let grid = &app.sim.grid;
    let mut cells = Block::bordered().inner(world);
    cells.width = grid.width.min(u32::from(cells.width)) as u16;
    cells.height = grid.height.min(u32::from(cells.height)) as u16;
    let origin = |cursor: i32, visible: u16, size: u32| {
        (cursor - i32::from(visible) / 2).clamp(0, size as i32 - i32::from(visible))
    };
    (
        cells,
        Position::new(
            origin(app.cursor.x, cells.width, grid.width),
            origin(app.cursor.y, cells.height, grid.height),
        ),
    )
}

/// The grid cell under screen cell `(col, row)`, if the click landed on the world.
pub fn world_cell_at(area: Rect, app: &App, col: u16, row: u16) -> Option<Position> {
    let (cells, origin) = viewport(screen_layout(area, app).world, app);
    cells.contains((col, row).into()).then(|| {
        Position::new(
            origin.x + i32::from(col - cells.x),
            origin.y + i32::from(row - cells.y),
        )
    })
}

pub fn draw(f: &mut Frame, app: &App) {
    let Screen {
        world,
        footer,
        cycle,
        right,
    } = screen_layout(f.area(), app);
    draw_world(f, world, app);
    draw_footer(f, footer, app);
    f.render_widget(
        Paragraph::new(
            "look around → genes and memes propose actions → act → memes spread → \
             couples breed → the old and starving die → food regrows",
        )
        .wrap(Wrap { trim: true })
        .block(Block::default().title(" one tick ").borders(Borders::ALL)),
        cycle,
    );

    let detailed = right.height >= 34;
    let show_summary = right.height >= 12 && app.panel == Panel::Memes;
    let [stats, chart, panel, feed] = Layout::vertical([
        Constraint::Length(if detailed {
            7
        } else if show_summary {
            5
        } else {
            0
        }),
        Constraint::Length(if detailed { 10 } else { 0 }),
        Constraint::Min(0),
        Constraint::Length(if detailed {
            9
        } else if right.height >= 17 {
            4
        } else {
            0
        }),
    ])
    .areas(right);
    if !stats.is_empty() {
        draw_stats(f, stats, app);
    }
    if !chart.is_empty() {
        draw_chart(f, chart, app);
    }
    if !panel.is_empty() {
        match app.panel {
            Panel::Memes => draw_memes(f, panel, app),
            Panel::Agent => draw_agent(f, panel, app),
        }
    }
    if !feed.is_empty() {
        draw_feed(f, feed, app);
    }

    if app.show_help {
        draw_help(f, app);
    }
}

fn legend(width: u16) -> Vec<Line<'static>> {
    let per_row = if width < 60 { 2 } else { 4 };
    let mut lines = vec![Line::default(); 8 / per_row];
    for (index, kind) in MemeKind::ALL.into_iter().enumerate() {
        let (ch, color) = kind_glyph(kind);
        lines[index / per_row].spans.extend([
            Span::styled(ch.to_string(), Style::default().fg(color).bold()),
            Span::raw(format!(" {}  ", kind.label())),
        ]);
    }
    lines.last_mut().unwrap().spans.extend([
        Span::styled("o", Style::default().fg(Color::DarkGray)),
        Span::raw(" no meme  "),
        Span::styled("·", Style::default().fg(Color::Green)),
        Span::raw(" food"),
    ]);
    lines
}

fn draw_world(f: &mut Frame, area: Rect, app: &App) {
    let (cells, origin) = viewport(area, app);
    let width = usize::from(cells.width);
    let mut visible = vec![None; width * usize::from(cells.height)];
    let mut occupants = 0;
    for agent in &app.sim.agents {
        let col = agent.position.x - origin.x;
        let row = agent.position.y - origin.y;
        if !(0..i32::from(cells.width)).contains(&col)
            || !(0..i32::from(cells.height)).contains(&row)
        {
            continue;
        }
        let slot = &mut visible[row as usize * width + col as usize];
        if slot.is_none() || app.selected == Some(agent.id) {
            *slot = Some(agent);
        }
        if agent.position == app.cursor {
            occupants += 1;
        }
    }
    let title = format!(
        " world · tick {} · {} ",
        app.last_metrics().map_or(0, |m| m.tick),
        if app.paused {
            "paused".to_string()
        } else {
            format!("{:.0} ticks/s", app.tps)
        }
    );
    let mut status = format!(" {},{} ", app.cursor.x, app.cursor.y);
    if let Some(id) = app.selected {
        status.push_str(&format!("· #{} ", id.0));
    }
    if occupants > 1 {
        status.push_str(&format!("· {occupants} agents "));
    } else if area.width >= 28 {
        status.push_str(&format!("· {} alive ", app.sim.agents.len()));
    }
    let block = Block::bordered().title(title).title_bottom(status);
    f.render_widget(block, area);
    for row in 0..cells.height {
        for col in 0..cells.width {
            let position = Position::new(origin.x + i32::from(col), origin.y + i32::from(row));
            let agent = visible[usize::from(row) * width + usize::from(col)];
            let (mut glyph, mut style) = match agent {
                Some(agent) => {
                    main_kind(agent).map_or(('o', Style::default().fg(Color::DarkGray)), |kind| {
                        let (glyph, color) = kind_glyph(kind);
                        (glyph, Style::default().fg(color).bold())
                    })
                }
                None if app.sim.grid.has_food(position.x, position.y) => {
                    ('·', Style::default().fg(Color::Green))
                }
                None => (' ', Style::default()),
            };
            if position == app.cursor {
                if glyph == ' ' {
                    glyph = '+';
                }
                style = style.add_modifier(Modifier::REVERSED);
            }
            f.buffer_mut()[(cells.x + col, cells.y + row)]
                .set_char(glyph)
                .set_style(style);
        }
    }
}

fn controls(app: &App) -> [Line<'static>; 2] {
    let key = |k: &str| {
        Span::styled(
            k.to_string(),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    };
    let mut keys = vec![key("?"), Span::raw(" help  ")];
    if app.controls.quit {
        keys.extend([key("q"), Span::raw(" quit  ")]);
    }
    keys.extend([
        key("space"),
        Span::raw(if app.paused { " run  " } else { " pause  " }),
    ]);
    if app.paused {
        keys.extend([key("s"), Span::raw(" step  ")]);
    }
    keys.extend([key("+/-"), Span::raw(" speed  ")]);
    if app.controls.restart {
        keys.extend([
            key("p"),
            Span::raw(" preset  "),
            key("r"),
            Span::raw(" reseed"),
        ]);
    }
    let mut inspect = vec![
        key("tab/arrows"),
        Span::raw(" pick  "),
        key("esc"),
        Span::raw(" unpick  "),
        key("m"),
        Span::raw(" memes/agent  "),
    ];
    if app.controls.mouse {
        inspect.extend([key("click"), Span::raw(" cycle")]);
    }
    [Line::from(keys), Line::from(inspect)]
}

fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let mut run = format!(" seed {} ", app.seed);
    if !app.preset_name().is_empty() {
        run.push_str(&format!("· {} ", app.preset_name()));
    }
    let [keys, inspect] = controls(app);
    if area.height < 6 {
        if area.width >= 36 && app.preset_name().is_empty() {
            run.push_str("· 80x24 for full controls");
        }
        f.render_widget(Paragraph::new(vec![keys, Line::raw(run)]), area);
        return;
    }
    let mut lines = legend(area.width);
    lines.extend([keys, inspect]);
    let block = Block::bordered()
        .title(" main meme · controls ")
        .title_bottom(run);
    f.render_widget(Paragraph::new(lines).block(block), area);
}

fn draw_stats(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default().title(" population ").borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let Some(m) = app.last_metrics() else {
        f.render_widget(
            Paragraph::new(format!(
                "{} alive · waiting for first tick",
                app.sim.agents.len()
            )),
            inner,
        );
        return;
    };
    let max_e = app.sim.config().agents.max_energy;
    let dim = Style::default().add_modifier(Modifier::DIM);
    let b = |s: String| Span::styled(s, Style::default().bold());
    let a = &app.activity;
    if inner.height < 5 || inner.width < 58 {
        let prevalence = &m.meme_prevalence_by_kind;
        let lines = vec![
            Line::raw(format!(
                "{} alive · {:.1} energy avg · {} food",
                m.alive, m.mean_energy, m.food_count
            )),
            Line::raw(format!(
                "{} shares · {} attacks · {} spread",
                a.shares, a.attacks, a.transmissions
            )),
            Line::raw(format!(
                "{} memes · C {:.0}% · A {:.0}% · hybrid {:.0}%",
                m.meme_count,
                prevalence.cooperative * 100.0,
                prevalence.aggressive * 100.0,
                m.hybrid_prevalence * 100.0
            )),
        ];
        f.render_widget(Paragraph::new(lines), inner);
        return;
    }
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
        .title(if area.width < 52 {
            format!(" % of agents · last {n} ticks ")
        } else {
            format!(" % of agents carrying each meme · last {n} ticks ")
        })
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
    let compact = area.width < 60 || area.height < 10;
    let block = Block::default()
        .title(if compact {
            " most common memes · tab to inspect "
        } else {
            " most common memes · press tab to inspect an agent "
        })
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

    let mut lines = Vec::new();
    if !compact {
        lines.push(Line::styled(
            "carriers · rule · contagiousness · caught from a neighbor",
            Style::default().add_modifier(Modifier::DIM),
        ));
    }
    if ranked.is_empty() {
        lines.push(Line::raw("No memes are alive."));
    }
    for g in ranked.iter().take(inner.height as usize) {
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
        if compact {
            continue;
        }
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

    let mut lines = Vec::new();
    if let Some(decision) = a.last_decision {
        let source = match decision.source {
            DecisionSource::Baseline => "baseline".to_string(),
            DecisionSource::Trait(gene) => format!("{} trait", gene.label()),
            DecisionSource::Meme(id) => format!("meme #{}", id.0),
        };
        lines.extend([
            Line::from(vec![
                Span::styled("last tick  ", dim),
                Span::raw(describe_action(decision.action)),
            ]),
            Line::from(vec![Span::styled("proposal   ", dim), Span::raw(source)]),
            Line::raw(format!(
                "action type: {:.0}% · {:.0}% without memes",
                decision.probability * 100.0,
                decision.without_memes * 100.0
            )),
        ]);
    } else {
        lines.push(Line::raw("last tick  no decision yet"));
    }
    lines.extend([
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
        ]),
        Line::from(vec![
            Span::styled("nearby ", dim),
            Span::raw(format!(
                "{} · {allies} allies · {kin} kin · trusts {}",
                near.len(),
                a.trust.iter().filter(|(_, t)| *t > 0.0).count()
            )),
        ]),
        Line::styled(
            format!("memes ({}) · ACTIVE = would vote now", a.inventory.len()),
            dim,
        ),
    ]);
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
            Channel::Innovation => "invented from experience",
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("{ch} #{} ", m.id.0),
                Style::default().fg(color).bold(),
            ),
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
Every tick, genes and memes propose actions. A weighted draw picks one. \
Agents act, spread memes and breed. Hunger, age or fights can kill them. Food regrows.

A meme is a rule like 'share with a nearby ally'. An ally is trusted or \
shares a meme kind without being distrusted. Memes can be passed, copied, \
inherited, mutated or fused into hybrids.

Each letter shows one agent's main meme. Percentages track the share of \
agents carrying each kind. Select an agent to follow its story.

The proposal won last tick. The odds compare that action type with and \
without meme votes, not the exact target. ACTIVE means a meme would vote now.";

fn draw_help(f: &mut Frame, app: &App) {
    let area = f.area();
    let w = area.width.min(80);
    let h = area.height.min(28);
    let popup = Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    );
    let mut lines = Vec::from(controls(app));
    lines.push(Line::raw("s step (paused) · shift+tab back"));
    if app.controls.mouse && h >= 16 {
        lines.push(Line::raw("Click again to cycle agents on the same cell."));
    }
    lines.extend(legend(w));
    lines.push(Line::default());
    lines.extend(HELP.lines().map(Line::raw));
    f.render_widget(Clear, popup);
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: true }).block(
            Block::default()
                .title(" how this works ")
                .title_bottom(" any key to close ")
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
    fn compact_screen_keeps_legend_controls_and_run_identity() {
        let mut app = app(2);
        app.paused = true;
        app.controls.quit = true;
        let text = render_text(&app, 80, 24);
        for needle in [
            "world",
            "alive",
            "shares",
            "most common memes",
            "what just happened",
            "o no meme",
            "· food",
            "? help",
            "q quit",
            "space run",
            "s step",
            "+/- speed",
            "tab/arrows",
            "esc unpick",
            "m memes/agent",
            "seed 3",
        ] {
            assert!(text.contains(needle), "missing '{needle}' in:\n{text}");
        }
        for kind in MemeKind::ALL {
            assert!(
                text.contains(&format!("{} {}", kind_glyph(kind).0, kind.label())),
                "{text}"
            );
        }
        app.presets.push((
            "cooperation-vs-selfish-high".into(),
            app.sim.config().clone(),
        ));
        app.controls = Controls {
            quit: false,
            restart: true,
            mouse: true,
        };
        let text = render_text(&app, 80, 24);
        for needle in [
            "cooperation-vs-selfish-high",
            "seed 3",
            "p preset",
            "r reseed",
            "click cycle",
        ] {
            assert!(text.contains(needle), "missing '{needle}' in:\n{text}");
        }
        assert!(!text.contains("q quit"));
        app.show_help = true;
        let text = render_text(&app, 80, 24);
        for needle in [
            "Every tick",
            "shift+tab",
            "ACTIVE means",
            "any key to close",
        ] {
            assert!(text.contains(needle), "missing '{needle}' in:\n{text}");
        }
        let small = render_text(&app, 40, 12);
        for needle in [
            "shift+tab",
            "I imitative",
            "o no meme",
            "· food",
            "any key to close",
        ] {
            assert!(small.contains(needle), "missing '{needle}' in:\n{small}");
        }
    }

    #[test]
    fn viewport_follows_selection_and_maps_clicks_at_the_far_corner() {
        let mut app = app(1);
        let corner = Position::new(59, 29);
        app.sim.agents[0].position = corner;
        app.sim.agents[0].inventory.clear();
        app.cycle_selection(true);
        for (width, height) in [(80, 24), (60, 18), (40, 12)] {
            let area = Rect::new(0, 0, width, height);
            let world = screen_layout(area, &app).world;
            let col = world.right() - 2;
            let row = world.bottom() - 2;
            let text = render_text(&app, width, height);
            assert!(text.contains("? help"), "{text}");
            assert_eq!(
                text.lines()
                    .nth(row as usize)
                    .unwrap()
                    .chars()
                    .nth(col as usize),
                Some('o'),
                "{text}"
            );
            assert_eq!(world_cell_at(area, &app, col, row), Some(corner));
            assert_eq!(world_cell_at(area, &app, col + 1, row), None);
            app.clear_selection();
            app.handle_click(area, col, row);
            assert_eq!(app.selected, Some(app.sim.agents[0].id));
        }
        for (width, height) in [(1, 1), (10, 4), (32, 8)] {
            render_text(&app, width, height);
        }
    }

    #[test]
    fn stacked_agents_show_the_first_then_cycle_with_the_glyph() {
        let mut app = app(0);
        let meme = app
            .sim
            .agents
            .iter()
            .flat_map(|agent| &agent.inventory)
            .next()
            .unwrap()
            .clone();
        let glyph = kind_glyph(meme.kind).0;
        app.sim.agents.truncate(2);
        for agent in &mut app.sim.agents {
            agent.position = Position::new(0, 0);
            agent.inventory.clear();
        }
        app.sim.agents[1].inventory.push(meme);
        let area = Rect::new(0, 0, 130, 46);
        let top_left = |app: &App| screen(app).lines().nth(1).unwrap().chars().nth(1).unwrap();
        assert_eq!(top_left(&app), 'o');
        for (index, expected) in [(0, 'o'), (1, glyph), (0, 'o')] {
            app.handle_click(area, 1, 1);
            assert_eq!(app.selected, Some(app.sim.agents[index].id));
            assert_eq!(top_left(&app), expected);
            assert!(screen(&app).contains("2 agents"));
        }
    }

    #[test]
    fn inspector_names_the_winning_proposal_even_if_the_meme_is_gone() {
        let mut app = app(1);
        app.cycle_selection(true);
        app.sim.agents[0].inventory.clear();
        for (source, label) in [
            (DecisionSource::Baseline, "baseline"),
            (
                DecisionSource::Trait(AgentTrait::Generous),
                "generous trait",
            ),
            (
                DecisionSource::Meme(meme_garden_core::MemeId(123)),
                "meme #123",
            ),
        ] {
            app.sim.agents[0].last_decision.as_mut().unwrap().source = source;
            let text = render_text(&app, 80, 24);
            assert!(text.contains(&format!("proposal   {label}")), "{text}");
            assert!(text.contains("without memes"), "{text}");
        }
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
