use serde::{Deserialize, Serialize};

use crate::lineage::LineageId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MemeId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemeKind {
    Cooperative,
    Defensive,
    Imitative,
    Aggressive,
    Punitive,
    Conformist,
    Mutant,
}

impl MemeKind {
    pub const ALL: [MemeKind; 7] = [
        MemeKind::Cooperative,
        MemeKind::Defensive,
        MemeKind::Imitative,
        MemeKind::Aggressive,
        MemeKind::Punitive,
        MemeKind::Conformist,
        MemeKind::Mutant,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            MemeKind::Cooperative => "cooperative",
            MemeKind::Defensive => "defensive",
            MemeKind::Imitative => "imitative",
            MemeKind::Aggressive => "aggressive",
            MemeKind::Punitive => "punitive",
            MemeKind::Conformist => "conformist",
            MemeKind::Mutant => "mutant",
        }
    }

    /// Classify a meme by what it actually *does*. This is how recombinants and
    /// effect-mutated memes get their kind: behavior, not founding lineage. The
    /// mapping mirrors the starter→kind correspondence in `starters.rs`.
    ///
    /// Effects with no clear behavioral valence (`MoveToward`, `RefuseInteraction`,
    /// `TransmitMeme`, `DecreaseTrust`) fall back to `Mutant` — the genuine "can't
    /// attribute a strategy to this" bucket.
    pub fn from_effect(effect: Effect) -> MemeKind {
        match effect {
            Effect::Share => MemeKind::Cooperative,
            Effect::Attack => MemeKind::Aggressive,
            Effect::MoveAway => MemeKind::Defensive,
            Effect::Imitate => MemeKind::Imitative,
            Effect::IncreaseTrust => MemeKind::Conformist,
            Effect::MoveToward
            | Effect::RefuseInteraction
            | Effect::TransmitMeme
            | Effect::DecreaseTrust => MemeKind::Mutant,
        }
    }
}

/// Two meme kinds conflict when an agent can't sensibly carry both at once.
/// Conflict drives the reject / replace / recombine outcome in `world::Simulation::try_acquire`.
///
/// MVP starts with one pair — Cooperative ↔ Aggressive — because that's the
/// milestone question. Future kinds (Defensive ↔ Imitative, ...) extend the
/// table below; the relation is symmetric so we cover both orderings.
pub fn conflicts(a: MemeKind, b: MemeKind) -> bool {
    use MemeKind::*;
    matches!(
        (a, b),
        (Cooperative, Aggressive) | (Aggressive, Cooperative)
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    Hungry,
    NearFood,
    NearAlly,
    NearStranger,
    AttackedRecently,
    SawAgentGainEnergy,
}

impl Trigger {
    pub const ALL: [Trigger; 6] = [
        Trigger::Hungry,
        Trigger::NearFood,
        Trigger::NearAlly,
        Trigger::NearStranger,
        Trigger::AttackedRecently,
        Trigger::SawAgentGainEnergy,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetSelector {
    Self_,
    Kin,
    Ally,
    Stranger,
    HighEnergyAgent,
    LowEnergyAgent,
}

impl TargetSelector {
    pub const ALL: [TargetSelector; 6] = [
        TargetSelector::Self_,
        TargetSelector::Kin,
        TargetSelector::Ally,
        TargetSelector::Stranger,
        TargetSelector::HighEnergyAgent,
        TargetSelector::LowEnergyAgent,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    MoveToward,
    MoveAway,
    Share,
    Attack,
    Imitate,
    RefuseInteraction,
    TransmitMeme,
    IncreaseTrust,
    DecreaseTrust,
}

impl Effect {
    pub const ALL: [Effect; 9] = [
        Effect::MoveToward,
        Effect::MoveAway,
        Effect::Share,
        Effect::Attack,
        Effect::Imitate,
        Effect::RefuseInteraction,
        Effect::TransmitMeme,
        Effect::IncreaseTrust,
        Effect::DecreaseTrust,
    ];
}

/// How a meme instance entered its carrier. Horizontal channels (transmission,
/// imitation) are culture; inheritance is the gene-like vertical path. A meme
/// that wins mostly through inheritance is hitchhiking on successful hosts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    #[default]
    Seed,
    Transmission,
    Imitation,
    Inheritance,
}

impl Channel {
    pub fn is_horizontal(self) -> bool {
        matches!(self, Channel::Transmission | Channel::Imitation)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Meme {
    pub id: MemeId,
    pub lineage_id: LineageId,
    pub kind: MemeKind,
    pub trigger: Trigger,
    pub target: TargetSelector,
    pub effect: Effect,
    pub strength: f32,
    pub transmissibility: f32,
    pub mutation_rate: f32,
    pub cognitive_cost: f32,
    #[serde(default)]
    pub acquired_via: Channel,
}

impl Meme {
    /// Same heritable behavior, ignoring identity, lineage, and channel.
    pub fn same_strain(&self, other: &Meme) -> bool {
        self.kind == other.kind
            && self.trigger == other.trigger
            && self.target == other.target
            && self.effect == other.effect
            && self.strength == other.strength
            && self.transmissibility == other.transmissibility
    }
}
