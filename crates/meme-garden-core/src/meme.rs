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
    pub const NEIGHBORS: [TargetSelector; 5] = [
        Self::Kin,
        Self::Ally,
        Self::Stranger,
        Self::HighEnergyAgent,
        Self::LowEnergyAgent,
    ];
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

/// How a meme instance entered its carrier.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    #[default]
    Seed,
    Transmission,
    Imitation,
    Inheritance,
    Innovation,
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
    pub fn same_strain(&self, other: &Meme) -> bool {
        self.kind == other.kind
            && self.trigger == other.trigger
            && self.target == other.target
            && self.effect == other.effect
            && self.strength == other.strength
            && self.transmissibility == other.transmissibility
            && self.mutation_rate == other.mutation_rate
    }
}

impl Trigger {
    pub fn describe(self) -> &'static str {
        match self {
            Trigger::Hungry => "when hungry",
            Trigger::NearFood => "when food is next to it",
            Trigger::NearAlly => "when an ally is next to it",
            Trigger::NearStranger => "when a stranger is next to it",
            Trigger::AttackedRecently => "after being attacked",
            Trigger::SawAgentGainEnergy => "when it sees a well-fed agent",
        }
    }
}

impl TargetSelector {
    pub fn describe(self) -> &'static str {
        match self {
            TargetSelector::Self_ => "itself",
            TargetSelector::Kin => "kin",
            TargetSelector::Ally => "an ally",
            TargetSelector::Stranger => "a stranger",
            TargetSelector::HighEnergyAgent => "a well-fed agent",
            TargetSelector::LowEnergyAgent => "a starving agent",
        }
    }

    fn describe_plural(self) -> &'static str {
        match self {
            TargetSelector::Self_ => "itself",
            TargetSelector::Kin => "kin",
            TargetSelector::Ally => "allies",
            TargetSelector::Stranger => "strangers",
            TargetSelector::HighEnergyAgent => "well-fed agents",
            TargetSelector::LowEnergyAgent => "starving agents",
        }
    }
}

impl Meme {
    /// The meme's rule as a plain sentence, e.g. "When an ally is next to it,
    /// share energy with an ally."
    pub fn describe(&self) -> String {
        let t = self.target.describe();
        let action = match self.effect {
            Effect::MoveToward => format!("move toward {t}"),
            Effect::MoveAway => format!("move away from {t}"),
            Effect::Share => format!("share energy with {t}"),
            Effect::Attack => format!("attack {t}"),
            Effect::Imitate => format!("copy a meme from {t}"),
            Effect::IncreaseTrust => format!("trust {t} more"),
            Effect::DecreaseTrust => format!("trust {t} less"),
            Effect::TransmitMeme => format!("push its memes on {}", self.target.describe_plural()),
            Effect::RefuseInteraction => {
                format!("ignore memes from {}", self.target.describe_plural())
            }
        };
        let trigger = self.trigger.describe();
        let mut first = trigger.chars();
        let head = first.next().map(|c| c.to_ascii_uppercase()).unwrap_or(' ');
        format!("{head}{}, {action}.", first.as_str())
    }
}

#[cfg(test)]
mod describe_tests {
    use crate::starters;

    #[test]
    fn starters_read_as_sentences() {
        assert_eq!(
            starters::share_with_allies().describe(),
            "When an ally is next to it, share energy with an ally."
        );
        assert_eq!(
            starters::attack_low_energy_outsiders().describe(),
            "When a stranger is next to it, attack a stranger."
        );
    }
}
