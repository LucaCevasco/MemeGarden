use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

use crate::meme::{Meme, MemeKind};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(
    Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct AgentId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentTrait {
    Generous,
    Cautious,
    Aggressive,
    Conformist,
}

impl AgentTrait {
    pub const ALL: [AgentTrait; 4] = [
        AgentTrait::Generous,
        AgentTrait::Cautious,
        AgentTrait::Aggressive,
        AgentTrait::Conformist,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            AgentTrait::Generous => "generous",
            AgentTrait::Cautious => "cautious",
            AgentTrait::Aggressive => "aggressive",
            AgentTrait::Conformist => "conformist",
        }
    }
}

pub type TrustMap = SmallVec<[(AgentId, f32); 8]>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Experience {
    pub generation: u32,
    pub shares: u32,
    pub attacks: u32,
    pub offspring: u32,
    pub spreads: u32,
    pub last_helper: Option<AgentId>,
    pub last_attacker: Option<AgentId>,
    pub last_teacher: Option<AgentId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: AgentId,
    pub position: Position,
    pub energy: f32,
    pub age: u32,
    pub alive: bool,
    pub social_copying_bias: f32,
    pub traits: SmallVec<[AgentTrait; 4]>,
    pub last_attacked_tick: Option<u64>,
    /// Both parents for agents born in the run; `None` for the founding population.
    pub parents: Option<[AgentId; 2]>,
    /// What the agent did on the most recent tick it was alive.
    pub last_action: crate::action::Action,
    #[serde(default)]
    pub last_decision: Option<crate::policy::Decision>,
    #[serde(default)]
    pub action_succeeded: bool,
    #[serde(default)]
    pub experience: Experience,
    pub trust: TrustMap,
    pub inventory: Vec<Meme>,
}

impl Agent {
    pub fn new(id: AgentId, position: Position, energy: f32) -> Self {
        Self {
            id,
            position,
            energy,
            age: 0,
            alive: true,
            social_copying_bias: 0.5,
            traits: SmallVec::new(),
            last_attacked_tick: None,
            parents: None,
            last_action: crate::action::Action::Idle,
            last_decision: None,
            action_succeeded: false,
            experience: Experience::default(),
            trust: TrustMap::new(),
            inventory: Vec::new(),
        }
    }

    pub fn has_kind(&self, kind: MemeKind) -> bool {
        self.inventory.iter().any(|m| m.kind == kind)
    }

    pub fn has_trait(&self, t: AgentTrait) -> bool {
        self.traits.contains(&t)
    }

    /// Parent, child, or sibling (shares a parent).
    pub fn is_kin(&self, other: &Agent) -> bool {
        let parents_of = |a: &Agent| a.parents.unwrap_or_default();
        match (self.parents, other.parents) {
            (Some(mine), _) if mine.contains(&other.id) => true,
            (_, Some(theirs)) if theirs.contains(&self.id) => true,
            (Some(_), Some(_)) => parents_of(self)
                .iter()
                .any(|p| parents_of(other).contains(p)),
            _ => false,
        }
    }

    pub fn trust_of(&self, other: AgentId) -> f32 {
        self.trust
            .iter()
            .find(|(id, _)| *id == other)
            .map(|(_, v)| *v)
            .unwrap_or(0.0)
    }

    /// Adjust trust toward `other` by `delta`, clamping to [-1.0, 1.0]. Adds an entry
    /// if missing; entries are kept in insertion order (deterministic).
    pub fn adjust_trust(&mut self, other: AgentId, delta: f32) {
        for entry in self.trust.iter_mut() {
            if entry.0 == other {
                entry.1 = (entry.1 + delta).clamp(-1.0, 1.0);
                return;
            }
        }
        // SmallVec inline cap is 8; if we exceed it we still push (heap-spills),
        // but bounded growth is fine in practice — TrustMap grows only on novel
        // neighbors, and decays each tick.
        self.trust.push((other, delta.clamp(-1.0, 1.0)));
    }
}
