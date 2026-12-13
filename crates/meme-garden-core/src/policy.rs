//! Per-tick policy resolution. Translates an agent's perception, traits, and
//! meme inventory into a concrete `Action` plus a transmission `Stance`. The
//! decision path is deterministic given `(agent_state, perception, rng)`.

use crate::action::{Action, Direction};
use crate::agent::{Agent, AgentId, AgentTrait, Position};
use crate::config::SimConfig;
use crate::meme::{Effect, Meme, MemeId, TargetSelector, Trigger};
use crate::rng::SimRng;
use serde::{Deserialize, Serialize};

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
    pub food_here: bool,
    pub adjacent_food: smallvec::SmallVec<[(i32, i32); 4]>,
    /// All neighbors within `PERCEPTION_RADIUS`, sorted by `AgentId`.
    pub neighbors: Vec<NeighborInfo>,
    pub hungry: bool,
    pub attacked_recently: bool,
}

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
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Stance {
    pub broadcast: Option<(TargetSelector, f32)>,
    pub refuse: Option<(TargetSelector, f32)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionSource {
    #[default]
    Baseline,
    Trait(AgentTrait),
    Meme(MemeId),
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Decision {
    pub action: Action,
    pub stance: Stance,
    pub source: DecisionSource,
    pub probability: f32,
    pub without_memes: f32,
}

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

#[derive(Debug, Clone, Copy)]
struct Proposal {
    weight: f32,
    category: Category,
    source: Source,
}

/// Who proposed an option: the trait and baseline layer, or one meme with
/// its effect and target selector.
#[derive(Debug, Clone, Copy)]
enum Source {
    Genes,
    Meme(Effect, TargetSelector, MemeId),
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
        Trigger::NearFood => p.food_here || !p.adjacent_food.is_empty(),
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

pub fn is_active(meme: &Meme, agent: &Agent, p: &Perception, cfg: &SimConfig) -> bool {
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
        source: Source::Genes,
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
    if p.food_here || !p.adjacent_food.is_empty() {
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
    let base_count = options.len();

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
                source: Source::Meme(meme.effect, meme.target, meme.id),
            }),
            None => {
                let slot = match meme.effect {
                    Effect::TransmitMeme => &mut stance.broadcast,
                    Effect::RefuseInteraction => &mut stance.refuse,
                    Effect::MoveToward
                    | Effect::MoveAway
                    | Effect::Share
                    | Effect::Attack
                    | Effect::Imitate
                    | Effect::IncreaseTrust
                    | Effect::DecreaseTrust => unreachable!(),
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
    let chosen = chosen.unwrap_or(options[base_count - 1]);

    let candidates: Vec<&NeighborInfo> = p
        .neighbors
        .iter()
        .filter(|n| eligible(chosen.category, agent, p, cfg, n))
        .filter(|n| match chosen.source {
            Source::Genes => true,
            Source::Meme(_, selector, _) => selects(selector, n),
        })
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
        Category::Move => match (chosen.source, nearest()) {
            (Source::Meme(Effect::MoveToward, _, _), Some(n)) => {
                Action::Move(step_toward(p.position, n.position))
            }
            (Source::Meme(Effect::MoveAway, _, _), Some(n)) => {
                Action::Move(step_away(p.position, n.position))
            }
            _ => sample_move(p, rng),
        },
        Category::Eat => Action::Eat,
        Category::Share => lowest_energy().map_or(Action::Idle, Action::Share),
        Category::Attack => lowest_energy().map_or(Action::Idle, Action::Attack),
        Category::Imitate => candidates
            .iter()
            .max_by(|a, b| a.energy.total_cmp(&b.energy))
            .map_or(Action::Idle, |n| Action::Imitate(n.id)),
        Category::Signal => match (chosen.source, nearest()) {
            (Source::Meme(Effect::IncreaseTrust, _, _), Some(n)) => {
                Action::Signal(n.id, TRUST_SIGNAL)
            }
            (Source::Meme(Effect::DecreaseTrust, _, _), Some(n)) => {
                Action::Signal(n.id, -TRUST_SIGNAL)
            }
            _ => Action::Idle,
        },
        Category::Idle => Action::Idle,
    };
    let source = match chosen.source {
        Source::Meme(_, _, id) => DecisionSource::Meme(id),
        Source::Genes => match chosen.category {
            Category::Share => DecisionSource::Trait(AgentTrait::Generous),
            Category::Attack => DecisionSource::Trait(AgentTrait::Aggressive),
            Category::Move
            | Category::Imitate
            | Category::Signal
            | Category::Eat
            | Category::Idle => DecisionSource::Baseline,
        },
    };
    let weight = |proposals: &[Proposal]| {
        proposals
            .iter()
            .filter(|proposal| proposal.category == chosen.category)
            .map(|proposal| proposal.weight)
            .sum::<f32>()
    };
    let baseline = &options[..base_count];
    Decision {
        action,
        stance,
        source,
        probability: weight(&options) / total,
        without_memes: weight(baseline)
            / baseline.iter().map(|proposal| proposal.weight).sum::<f32>(),
    }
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

pub fn in_range(a: Position, b: Position) -> bool {
    chebyshev(a, b) <= PERCEPTION_RADIUS
}
