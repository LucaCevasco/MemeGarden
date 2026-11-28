//! Per-tick policy resolution. Translates an agent's perception, traits, and
//! meme inventory into a concrete `Action` plus a transmission `Stance`. The
//! decision path is deterministic given `(agent_state, perception, rng)`.
//!
//! Traits are the genetic layer and memes the cultural one. Both feed the same
//! sampler as weighted options, so a meme-less agent with no Generous or
//! Aggressive trait never shares or attacks, and every behavior can be traced
//! to a gene or a meme.

use crate::action::{Action, Direction};
use crate::agent::{Agent, AgentId, AgentTrait, Position};
use crate::config::SimConfig;
use crate::meme::{Effect, Meme, TargetSelector, Trigger};
use crate::rng::SimRng;

/// Neighbors within this Chebyshev radius are perceived.
pub const PERCEPTION_RADIUS: i32 = 4;
/// Trust change applied by an `IncreaseTrust` / `DecreaseTrust` action.
pub const TRUST_SIGNAL: f32 = 0.2;

/// Snapshot of an agent's neighborhood, computed once per tick in the perception
/// phase and consumed by the policy phase. Read-only.
#[derive(Debug, Clone, Default)]
pub struct Perception {
    pub agent_id: AgentId,
    pub position: Position,
    pub adjacent_food: smallvec::SmallVec<[(i32, i32); 4]>,
    /// All neighbors within `PERCEPTION_RADIUS`, sorted by `AgentId`.
    pub neighbors: Vec<NeighborInfo>,
    pub hungry: bool,
    pub attacked_recently: bool,
}

/// How the viewing agent sees one neighbor.
#[derive(Debug, Clone, Copy)]
pub struct NeighborInfo {
    pub id: AgentId,
    pub position: Position,
    pub energy: f32,
    /// In-group: the viewer trusts them, or (absent distrust) they carry a meme
    /// of a kind the viewer also carries. Everyone else is a stranger.
    pub ally: bool,
    pub is_kin: bool,
    pub high_energy: bool,
    pub low_energy: bool,
}

/// Transmission-phase modifiers chosen this tick. `broadcast` raises the odds
/// of pushing memes to selected neighbors; `refuse` lowers the odds of adopting
/// memes from them. Each holds the strongest active meme's selector and strength.
#[derive(Debug, Clone, Copy, Default)]
pub struct Stance {
    pub broadcast: Option<(TargetSelector, f32)>,
    pub refuse: Option<(TargetSelector, f32)>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Decision {
    pub action: Action,
    pub stance: Stance,
}

/// Sampled action categories. Stance effects (`TransmitMeme`,
/// `RefuseInteraction`) have no category: they act during transmission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    Move,
    Eat,
    Share,
    Attack,
    Imitate,
    Signal,
    Idle,
}

/// One weighted entry in the sampler. `driver` is the meme that proposed it,
/// or `None` for the trait and baseline layer.
#[derive(Debug, Clone, Copy)]
struct Proposal {
    weight: f32,
    category: Category,
    driver: Option<Effect>,
    selector: Option<TargetSelector>,
}

fn category_of(effect: Effect) -> Option<Category> {
    match effect {
        Effect::MoveToward | Effect::MoveAway => Some(Category::Move),
        Effect::Share => Some(Category::Share),
        Effect::Attack => Some(Category::Attack),
        Effect::Imitate => Some(Category::Imitate),
        Effect::IncreaseTrust | Effect::DecreaseTrust => Some(Category::Signal),
        Effect::TransmitMeme | Effect::RefuseInteraction => None,
    }
}

/// Whether `selector` picks neighbor `n`. `Self_` never picks a neighbor, so a
/// meme that mutates to target itself goes inert for targeted effects.
pub fn selects(selector: TargetSelector, n: &NeighborInfo) -> bool {
    match selector {
        TargetSelector::Self_ => false,
        TargetSelector::Kin => n.is_kin,
        TargetSelector::Ally => n.ally,
        TargetSelector::Stranger => !n.ally,
        TargetSelector::HighEnergyAgent => n.high_energy,
        TargetSelector::LowEnergyAgent => n.low_energy,
    }
}

/// Neighbors a category can act on, before any meme's selector narrows them.
fn eligible(
    category: Category,
    agent: &Agent,
    p: &Perception,
    cfg: &SimConfig,
    n: &NeighborInfo,
) -> bool {
    match category {
        Category::Share => {
            agent.energy > cfg.sharing.share_threshold
                && adjacent(p.position, n.position)
                && n.energy < cfg.sharing.share_threshold
        }
        Category::Attack => adjacent(p.position, n.position) && n.energy < agent.energy,
        Category::Imitate | Category::Move | Category::Signal => true,
        Category::Eat | Category::Idle => false,
    }
}

pub fn trigger_matches(trigger: Trigger, p: &Perception) -> bool {
    match trigger {
        Trigger::Hungry => p.hungry,
        Trigger::NearFood => !p.adjacent_food.is_empty(),
        Trigger::NearAlly => p
            .neighbors
            .iter()
            .any(|n| n.ally && adjacent(p.position, n.position)),
        Trigger::NearStranger => p
            .neighbors
            .iter()
            .any(|n| !n.ally && adjacent(p.position, n.position)),
        Trigger::AttackedRecently => p.attacked_recently,
        Trigger::SawAgentGainEnergy => p.neighbors.iter().any(|n| n.high_energy),
    }
}

/// A meme acts this tick when it has strength, its trigger fires, and (for a
/// targeted effect) its selector finds at least one eligible neighbor.
fn is_active(meme: &Meme, agent: &Agent, p: &Perception, cfg: &SimConfig) -> bool {
    if meme.strength <= 0.0 || !trigger_matches(meme.trigger, p) {
        return false;
    }
    match category_of(meme.effect) {
        Some(cat) => p
            .neighbors
            .iter()
            .any(|n| selects(meme.target, n) && eligible(cat, agent, p, cfg, n)),
        None => true,
    }
}

pub fn compute_action(
    agent: &Agent,
    p: &Perception,
    cfg: &SimConfig,
    rng: &mut SimRng,
) -> Decision {
    let mut options: Vec<Proposal> = Vec::with_capacity(8 + agent.inventory.len());
    let base = |weight: f32, category: Category| Proposal {
        weight,
        category,
        driver: None,
        selector: None,
    };

    let mut move_w = 1.0;
    let mut eat_w = 0.0;
    let mut share_w = 0.0;
    let mut attack_w = 0.0;
    let mut imitate_w = 1.0;
    if agent.has_trait(AgentTrait::Generous) {
        share_w += 1.0;
    }
    if agent.has_trait(AgentTrait::Aggressive) {
        attack_w += 1.0;
    }
    if agent.has_trait(AgentTrait::Cautious) {
        attack_w *= 0.6;
        move_w *= 1.2;
    }
    if agent.has_trait(AgentTrait::Conformist) {
        imitate_w *= 1.3;
    }
    if !p.adjacent_food.is_empty() {
        eat_w = if p.hungry { 3.0 } else { 1.5 };
    } else if p.hungry {
        move_w *= 1.5;
    }
    let any_eligible = |cat: Category| p.neighbors.iter().any(|n| eligible(cat, agent, p, cfg, n));
    options.push(base(move_w, Category::Move));
    options.push(base(eat_w, Category::Eat));
    if any_eligible(Category::Share) {
        options.push(base(share_w, Category::Share));
    }
    if any_eligible(Category::Attack) {
        options.push(base(attack_w, Category::Attack));
    }
    if !p.neighbors.is_empty() {
        options.push(base(imitate_w, Category::Imitate));
    }
    options.push(base(1.0, Category::Idle));

    let mut stance = Stance::default();
    for meme in &agent.inventory {
        if !is_active(meme, agent, p, cfg) {
            continue;
        }
        let strength = meme.strength.clamp(0.0, 1.0);
        match category_of(meme.effect) {
            Some(category) => options.push(Proposal {
                weight: strength,
                category,
                driver: Some(meme.effect),
                selector: Some(meme.target),
            }),
            None => {
                let slot = match meme.effect {
                    Effect::TransmitMeme => &mut stance.broadcast,
                    _ => &mut stance.refuse,
                };
                if slot.map_or(true, |(_, s)| strength > s) {
                    *slot = Some((meme.target, strength));
                }
            }
        }
    }

    let total: f32 = options.iter().map(|o| o.weight).sum();
    let mut r = (rng.gen_u32() as f32 / u32::MAX as f32) * total;
    let mut chosen = None;
    for o in &options {
        if o.weight > 0.0 && r < o.weight {
            chosen = Some(*o);
            break;
        }
        r -= o.weight;
    }
    let Some(chosen) = chosen else {
        return Decision {
            action: Action::Idle,
            stance,
        };
    };

    let candidates: Vec<&NeighborInfo> = p
        .neighbors
        .iter()
        .filter(|n| eligible(chosen.category, agent, p, cfg, n))
        .filter(|n| chosen.selector.map_or(true, |s| selects(s, n)))
        .collect();
    let lowest_energy = || {
        candidates
            .iter()
            .min_by(|a, b| a.energy.total_cmp(&b.energy))
            .map(|n| n.id)
    };
    let nearest = || {
        candidates
            .iter()
            .min_by_key(|n| chebyshev(p.position, n.position))
            .copied()
    };

    let action = match chosen.category {
        Category::Move => match (chosen.driver, nearest()) {
            (Some(Effect::MoveToward), Some(n)) => {
                Action::Move(step_toward(p.position, n.position))
            }
            (Some(Effect::MoveAway), Some(n)) => Action::Move(step_away(p.position, n.position)),
            _ => sample_move(p, rng),
        },
        Category::Eat => Action::Eat,
        Category::Share => lowest_energy().map_or(Action::Idle, Action::Share),
        Category::Attack => lowest_energy().map_or(Action::Idle, Action::Attack),
        Category::Imitate => candidates
            .iter()
            .max_by(|a, b| a.energy.total_cmp(&b.energy))
            .map_or(Action::Idle, |n| Action::Imitate(n.id)),
        Category::Signal => match (chosen.driver, nearest()) {
            (Some(Effect::IncreaseTrust), Some(n)) => Action::Signal(n.id, TRUST_SIGNAL),
            (Some(Effect::DecreaseTrust), Some(n)) => Action::Signal(n.id, -TRUST_SIGNAL),
            _ => Action::Idle,
        },
        Category::Idle => Action::Idle,
    };
    Decision { action, stance }
}

fn sample_move(p: &Perception, rng: &mut SimRng) -> Action {
    if !p.adjacent_food.is_empty() {
        let idx = rng.gen_range_usize(0, p.adjacent_food.len());
        let (fx, fy) = p.adjacent_food[idx];
        return Action::Move(step_toward(p.position, Position::new(fx, fy)));
    }
    let idx = rng.gen_range_usize(0, Direction::ALL.len());
    Action::Move(Direction::ALL[idx])
}

/// One grid step that reduces the larger axis gap to `to`.
fn step_toward(from: Position, to: Position) -> Direction {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if dx.abs() >= dy.abs() && dx != 0 {
        if dx > 0 {
            Direction::East
        } else {
            Direction::West
        }
    } else if dy > 0 {
        Direction::South
    } else {
        Direction::North
    }
}

fn step_away(from: Position, threat: Position) -> Direction {
    match step_toward(from, threat) {
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::East => Direction::West,
        Direction::West => Direction::East,
    }
}

fn chebyshev(a: Position, b: Position) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

/// Manhattan-adjacent (4-neighborhood).
pub fn adjacent(a: Position, b: Position) -> bool {
    let dx = (a.x - b.x).abs();
    let dy = (a.y - b.y).abs();
    dx + dy == 1
}

/// Within perception range (Chebyshev radius), excluding the same cell's owner.
pub fn in_range(a: Position, b: Position) -> bool {
    chebyshev(a, b) <= PERCEPTION_RADIUS
}
