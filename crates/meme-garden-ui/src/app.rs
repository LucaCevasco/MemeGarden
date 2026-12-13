use std::collections::VecDeque;

use meme_garden_core::meme::Channel;
use meme_garden_core::metrics::DeathCause;
use meme_garden_core::{
    Action, AgentId, Direction, Event, ExtinctionScope, Meme, MemeId, Metrics, MutatedField,
    Position, SimConfig, Simulation,
};
use ratatui::layout::Rect;

/// Soft cap on retained metrics for the chart. History is trimmed back to this
/// length once it grows past 2× (amortizes the `drain` shifts).
const HISTORY_RING_CAP: usize = 2048;
const FEED_CAP: usize = 400;

/// One event rewritten as a sentence for the activity feed.
#[derive(Debug, Clone)]
pub struct FeedLine {
    pub tick: u64,
    pub text: String,
    pub who: Vec<AgentId>,
}

/// What happened during the most recent tick, counted from its events.
#[derive(Debug, Clone, Copy, Default)]
pub struct Activity {
    pub shares: u32,
    pub attacks: u32,
    pub transmissions: u32,
    pub imitations: u32,
    pub mutations: u32,
    pub births: u32,
    pub deaths: u32,
}

/// Keys the UI understands, independent of the terminal or browser that sent them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Tab,
    BackTab,
    Esc,
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Controls {
    pub quit: bool,
    pub restart: bool,
    pub mouse: bool,
}

/// Stop a slow frame from queueing hundreds of ticks.
const MAX_TICKS_PER_ADVANCE: u32 = 50;

fn ignore_step(_: &Metrics, _: &[Event]) -> Result<(), std::convert::Infallible> {
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Memes,
    Agent,
}

pub struct App {
    pub sim: Simulation,
    pub history: Vec<Metrics>,
    pub feed: VecDeque<FeedLine>,
    pub activity: Activity,
    pub paused: bool,
    pub tps: f32,
    pub should_quit: bool,
    pub show_help: bool,
    pub panel: Panel,
    pub selected: Option<AgentId>,
    pub cursor: Position,
    /// How the selected agent died, kept so the inspector can say so.
    pub obituary: Option<String>,
    pub controls: Controls,
    /// Named configs `p` cycles through; empty when the host can't restart.
    pub presets: Vec<(String, SimConfig)>,
    pub preset: usize,
    pub seed: u64,
    owed_seconds: f32,
}

impl App {
    pub fn new(sim: Simulation, tps: f32) -> Self {
        let cursor = Position::new(sim.grid.width as i32 / 2, sim.grid.height as i32 / 2);
        let seed = sim.config().run.seed;
        Self {
            sim,
            history: Vec::new(),
            feed: VecDeque::new(),
            activity: Activity::default(),
            paused: false,
            tps: tps.max(0.1),
            should_quit: false,
            show_help: false,
            panel: Panel::Memes,
            selected: None,
            cursor,
            obituary: None,
            controls: Controls::default(),
            presets: Vec::new(),
            preset: 0,
            seed,
            owed_seconds: 0.0,
        }
    }

    /// An app that can switch between `presets` and reseed, starting on the first.
    pub fn with_presets(presets: Vec<(String, SimConfig)>, seed: u64, tps: f32) -> Self {
        let first = presets.first().expect("at least one preset").1.clone();
        let mut app = Self::new(Simulation::new(first, Some(seed)), tps);
        app.presets = presets;
        app.seed = seed;
        app
    }

    pub fn preset_name(&self) -> &str {
        self.presets
            .get(self.preset)
            .map_or("", |(n, _)| n.as_str())
    }

    /// Start over on preset `preset` with `seed`, keeping speed and controls.
    pub fn restart(&mut self, preset: usize, seed: u64) {
        let Some((_, cfg)) = self.presets.get(preset) else {
            return;
        };
        let fresh = Self::new(Simulation::new(cfg.clone(), Some(seed)), self.tps);
        let (presets, controls, paused) = (
            std::mem::take(&mut self.presets),
            self.controls,
            self.paused,
        );
        *self = fresh;
        self.presets = presets;
        self.controls = controls;
        self.paused = paused;
        self.preset = preset;
        self.seed = seed;
    }

    /// Account for `seconds` of wall time and run the ticks they pay for at the
    /// current speed. The host owns the clock.
    pub fn advance(&mut self, seconds: f32) {
        let Ok(()) = self.advance_with(seconds, ignore_step);
    }

    pub fn advance_with<Error>(
        &mut self,
        seconds: f32,
        mut on_step: impl FnMut(&Metrics, &[Event]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        if self.paused {
            self.owed_seconds = 0.0;
            return Ok(());
        }
        self.owed_seconds += seconds.max(0.0);
        let interval = 1.0 / self.tps;
        let mut ran = 0;
        while self.owed_seconds >= interval && ran < MAX_TICKS_PER_ADVANCE {
            self.step_once_with(&mut on_step)?;
            self.owed_seconds -= interval;
            ran += 1;
        }
        if ran == MAX_TICKS_PER_ADVANCE {
            self.owed_seconds = 0.0;
        }
        Ok(())
    }

    pub fn handle_key(&mut self, key: Key) {
        let Ok(()) = self.handle_key_with(key, ignore_step);
    }

    pub fn handle_key_with<Error>(
        &mut self,
        key: Key,
        on_step: impl FnOnce(&Metrics, &[Event]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        if self.show_help {
            self.show_help = false;
            return Ok(());
        }
        match key {
            Key::Char('q') if self.controls.quit => self.should_quit = true,
            Key::Char('p') if self.controls.restart && !self.presets.is_empty() => {
                self.restart((self.preset + 1) % self.presets.len(), self.seed)
            }
            Key::Char('r') if self.controls.restart => {
                self.restart(self.preset, self.seed.wrapping_add(1))
            }
            Key::Esc => self.clear_selection(),
            Key::Char(' ') => self.paused = !self.paused,
            Key::Char('+') | Key::Char('=') => self.speed_up(),
            Key::Char('-') | Key::Char('_') => self.slow_down(),
            Key::Char('s') if self.paused => self.step_once_with(on_step)?,
            Key::Char('?') | Key::Char('h') => self.show_help = true,
            Key::Char('m') => {
                self.panel = match self.panel {
                    Panel::Memes => Panel::Agent,
                    Panel::Agent => Panel::Memes,
                }
            }
            Key::Tab => self.cycle_selection(true),
            Key::BackTab => self.cycle_selection(false),
            Key::Up => self.move_cursor(Direction::North),
            Key::Down => self.move_cursor(Direction::South),
            Key::Left => self.move_cursor(Direction::West),
            Key::Right => self.move_cursor(Direction::East),
            Key::Char(_) => {}
        }
        Ok(())
    }

    /// A click on screen cell `(col, row)` of a frame sized `screen`. Clicking an
    /// agent picks it; clicking empty ground moves the cursor and unpicks.
    pub fn handle_click(&mut self, screen: Rect, col: u16, row: u16) {
        if self.show_help {
            self.show_help = false;
            return;
        }
        if let Some(cell) = crate::view::world_cell_at(screen, self, col, row) {
            self.pick_cell(cell);
        }
    }

    pub fn force_step(&mut self) {
        self.step_once();
    }

    pub fn step_once(&mut self) {
        let Ok(()) = self.step_once_with(ignore_step);
    }

    fn step_once_with<Error>(
        &mut self,
        on_step: impl FnOnce(&Metrics, &[Event]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let m = self.sim.step();
        let events = self.sim.events_drain();
        on_step(&m, &events)?;
        self.activity = Activity::default();
        for e in &events {
            self.count(e);
            if let Some(line) = self.narrate(e) {
                self.feed.push_back(line);
            }
        }
        while self.feed.len() > FEED_CAP {
            self.feed.pop_front();
        }
        self.history.push(m);
        if self.history.len() > HISTORY_RING_CAP * 2 {
            self.history.drain(0..self.history.len() - HISTORY_RING_CAP);
        }
        if let Some(a) = self.selected.and_then(|id| self.sim.agent(id)) {
            self.cursor = a.position;
        }
        Ok(())
    }

    pub fn last_metrics(&self) -> Option<&Metrics> {
        self.history.last()
    }

    pub fn speed_up(&mut self) {
        self.tps = (self.tps * 1.5).min(240.0);
    }

    pub fn slow_down(&mut self) {
        self.tps = (self.tps / 1.5).max(0.5);
    }

    /// Select the next (or previous) living agent by id, wrapping around.
    pub fn cycle_selection(&mut self, forward: bool) {
        let ids: Vec<AgentId> = self.sim.agents.iter().map(|a| a.id).collect();
        if ids.is_empty() {
            return;
        }
        let next = match self.selected {
            None if forward => ids[0],
            None => ids[ids.len() - 1],
            Some(cur) => {
                let pos = ids.partition_point(|id| *id < cur);
                if forward {
                    let i = if ids.get(pos) == Some(&cur) {
                        pos + 1
                    } else {
                        pos
                    };
                    ids[i % ids.len()]
                } else {
                    ids[(pos + ids.len() - 1) % ids.len()]
                }
            }
        };
        self.select(next);
    }

    /// Move the cursor one cell and select whoever stands there.
    pub fn move_cursor(&mut self, dir: Direction) {
        let (dx, dy) = dir.delta();
        let w = self.sim.grid.width as i32;
        let h = self.sim.grid.height as i32;
        self.pick_cell(Position::new(
            (self.cursor.x + dx).clamp(0, w - 1),
            (self.cursor.y + dy).clamp(0, h - 1),
        ));
    }

    /// Put the cursor on `cell` and pick whoever stands there, or unpick.
    pub fn pick_cell(&mut self, cell: Position) {
        self.cursor = cell;
        let mut occupants = self
            .sim
            .agents
            .iter()
            .filter(|agent| agent.position == cell)
            .map(|agent| agent.id);
        let first = occupants.clone().next();
        let next = self.selected.and_then(|selected| {
            occupants.position(|id| id == selected)?;
            occupants.next()
        });
        match next.or(first) {
            Some(id) => self.select(id),
            None => {
                self.selected = None;
                self.obituary = None;
            }
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected = None;
        self.obituary = None;
        self.panel = Panel::Memes;
    }

    pub fn select_id(&mut self, id: AgentId) {
        self.select(id);
    }

    fn select(&mut self, id: AgentId) {
        self.selected = Some(id);
        self.obituary = None;
        self.panel = Panel::Agent;
        if let Some(a) = self.sim.agent(id) {
            self.cursor = a.position;
        }
    }

    fn count(&mut self, e: &Event) {
        let a = &mut self.activity;
        match e {
            Event::Share { .. } => a.shares += 1,
            Event::Attack { .. } => a.attacks += 1,
            Event::Transmission {
                channel: Channel::Imitation,
                ..
            } => a.imitations += 1,
            Event::Transmission { .. } => a.transmissions += 1,
            Event::Mutation { .. } => a.mutations += 1,
            Event::Birth { .. } => a.births += 1,
            Event::Death { .. } => a.deaths += 1,
            _ => {}
        }
    }

    fn find_meme(&self, id: MemeId) -> Option<&Meme> {
        self.sim
            .agents
            .iter()
            .flat_map(|a| a.inventory.iter())
            .find(|m| m.id == id)
    }

    /// "a cooperative meme", "an aggressive meme", or "a meme" if it is gone.
    fn a_meme(&self, id: MemeId) -> String {
        match self.find_meme(id).map(|m| m.kind.label()) {
            Some(k) if k.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {k} meme"),
            Some(k) => format!("a {k} meme"),
            None => "a meme".to_string(),
        }
    }

    fn carrier_of(&self, id: MemeId) -> Vec<AgentId> {
        self.sim
            .agents
            .iter()
            .filter(|a| a.inventory.iter().any(|m| m.id == id))
            .map(|a| a.id)
            .collect()
    }

    fn narrate(&mut self, e: &Event) -> Option<FeedLine> {
        let line = |tick: u64, text: String, who: Vec<AgentId>| Some(FeedLine { tick, text, who });
        match *e {
            Event::Share {
                tick,
                from,
                to,
                given,
                received,
                ..
            } => line(
                tick,
                format!(
                    "#{} shared {given:.1} energy with #{} (who got {received:.1})",
                    from.0, to.0
                ),
                vec![from, to],
            ),
            Event::Attack {
                tick,
                attacker,
                victim,
                stolen,
                retaliated,
                ..
            } => line(
                tick,
                format!(
                    "#{} attacked #{} and stole {stolen:.1} energy{}",
                    attacker.0,
                    victim.0,
                    if retaliated { ", but got hit back" } else { "" }
                ),
                vec![attacker, victim],
            ),
            Event::Transmission {
                tick,
                from,
                to,
                meme,
                channel,
            } => {
                let what = self.a_meme(meme);
                let text = match channel {
                    Channel::Imitation => format!("#{} copied {what} from #{}", to.0, from.0),
                    _ => format!("#{} passed {what} to #{}", from.0, to.0),
                };
                line(tick, text, vec![from, to])
            }
            Event::Innovation {
                tick,
                agent,
                ref variant,
            } => line(
                tick,
                format!("#{} invented a rule: {}", agent.0, variant.describe()),
                vec![agent],
            ),
            Event::Mutation {
                tick,
                child_meme,
                field,
                ..
            } => {
                let what = match field {
                    MutatedField::Trigger => "when it fires",
                    MutatedField::Target => "who it targets",
                    MutatedField::Effect => "what it does",
                    MutatedField::Strength => "how strongly it acts",
                    MutatedField::Transmissibility => "how contagious it is",
                    MutatedField::MutationRate => "how often it mutates",
                };
                let rule = self
                    .find_meme(child_meme)
                    .map_or(String::new(), |m| format!(" Now: {}", m.describe()));
                let who = self.carrier_of(child_meme);
                let whose = who
                    .first()
                    .map_or("A meme".to_string(), |a| format!("A meme of #{}", a.0));
                line(tick, format!("{whose} mutated {what}.{rule}"), who)
            }
            Event::Recombination {
                tick, child_meme, ..
            } => {
                let rule = self
                    .find_meme(child_meme)
                    .map_or(String::new(), |m| format!(" New rule: {}", m.describe()));
                let who = self.carrier_of(child_meme);
                let whose = who
                    .first()
                    .map_or(String::new(), |a| format!(" in #{}", a.0));
                line(tick, format!("Two clashing memes fused{whose}.{rule}"), who)
            }
            Event::Birth {
                tick,
                child,
                ref inherited,
                ..
            } => {
                let parents = self
                    .sim
                    .agent(child)
                    .and_then(|a| a.parents)
                    .map_or(String::new(), |[a, b]| format!(" to #{} and #{}", a.0, b.0));
                let mut who = vec![child];
                who.extend(
                    self.sim
                        .agent(child)
                        .and_then(|a| a.parents)
                        .into_iter()
                        .flatten(),
                );
                line(
                    tick,
                    format!(
                        "#{} was born{parents}, inheriting {} meme(s)",
                        child.0,
                        inherited.len()
                    ),
                    who,
                )
            }
            Event::Death { tick, agent, cause } => {
                let how = match cause {
                    DeathCause::Starvation => "starved",
                    DeathCause::Aging => "died of old age",
                    DeathCause::Combat => "was killed in a fight",
                };
                if self.selected == Some(agent) {
                    self.obituary = Some(format!("#{} {how} at tick {tick}.", agent.0));
                }
                line(tick, format!("#{} {how}", agent.0), vec![agent])
            }
            Event::MemeReplaced {
                tick, agent, new, ..
            } => line(
                tick,
                format!(
                    "#{} replaced one of its memes with {}",
                    agent.0,
                    self.a_meme(new)
                ),
                vec![agent],
            ),
            Event::MemeForgotten { tick, agent, .. } => line(
                tick,
                format!("#{} forgot its oldest meme (memory full)", agent.0),
                vec![agent],
            ),
            Event::Extinction { tick, ref scope } => {
                let text = match scope {
                    ExtinctionScope::Population => "Everyone has died.".to_string(),
                    ExtinctionScope::AllMemes => "No memes are left anywhere.".to_string(),
                    ExtinctionScope::SingleMeme { .. } => "A meme went extinct.".to_string(),
                };
                line(tick, text, vec![])
            }
            Event::Header { .. } | Event::Tick(_) | Event::ClusterSnapshot { .. } => None,
        }
    }
}

/// What an action looks like in a sentence, e.g. "shared energy with #12".
pub fn describe_action(action: Action) -> String {
    match action {
        Action::Move(d) => format!("moved {}", format!("{d:?}").to_lowercase()),
        Action::Eat => "ate".to_string(),
        Action::Share(t) => format!("shared energy with #{}", t.0),
        Action::Attack(t) => format!("attacked #{}", t.0),
        Action::Imitate(t) => format!("tried to copy a meme from #{}", t.0),
        Action::Signal(t, d) if d >= 0.0 => format!("decided to trust #{} more", t.0),
        Action::Signal(t, _) => format!("decided to trust #{} less", t.0),
        Action::Idle => "rested".to_string(),
    }
}
