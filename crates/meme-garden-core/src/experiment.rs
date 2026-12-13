//! Seed ensembles and ablations.

use crate::config::SimConfig;
use crate::policy::DecisionSource;
use crate::world::Simulation;
use crate::{AgentId, Event, MemeKind};
use serde::Serialize;

/// Causal paths an ablation switches off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ablation {
    /// Memes keep spreading but have no behavioral effect (strength 0, no
    /// strength jitter).
    pub placebo: bool,
    /// Every seeded meme pays the same cognitive cost.
    pub equal_cost: bool,
    /// No horizontal channel: memes move only parent to child.
    pub vertical_only: bool,
}

impl Ablation {
    pub const NONE: Ablation = Ablation {
        placebo: false,
        equal_cost: false,
        vertical_only: false,
    };

    /// Parse `none` or a `+`-joined set such as `placebo+equal-cost`.
    pub fn parse(s: &str) -> Result<Self, String> {
        let mut a = Ablation::NONE;
        if s == "none" {
            return Ok(a);
        }
        for part in s.split('+') {
            match part {
                "placebo" => a.placebo = true,
                "equal-cost" => a.equal_cost = true,
                "vertical-only" => a.vertical_only = true,
                other => return Err(format!("unknown ablation '{other}'")),
            }
        }
        Ok(a)
    }

    pub fn label(&self) -> String {
        let parts: Vec<&str> = [
            (self.placebo, "placebo"),
            (self.equal_cost, "equal-cost"),
            (self.vertical_only, "vertical-only"),
        ]
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, n)| *n)
        .collect();
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join("+")
        }
    }

    pub fn build(&self, cfg: &SimConfig, seed: u64) -> Simulation {
        let mut cfg = cfg.clone();
        if self.placebo {
            cfg.mutation.strength_jitter_max = 0.0;
        }
        if self.vertical_only {
            cfg.transmission.base_rate = 0.0;
            cfg.transmission.prestige_boost = 0.0;
        }
        let mut sim = Simulation::new(cfg, Some(seed));
        let seeded: Vec<f32> = sim
            .agents
            .iter()
            .flat_map(|a| a.inventory.iter().map(|m| m.cognitive_cost))
            .collect();
        let mean_cost = seeded.iter().sum::<f32>() / seeded.len().max(1) as f32;
        for m in sim.agents.iter_mut().flat_map(|a| a.inventory.iter_mut()) {
            if self.placebo {
                m.strength = 0.0;
            }
            if self.equal_cost {
                m.cognitive_cost = mean_cost;
            }
        }
        sim
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Winner {
    Cooperative,
    Aggressive,
    Tie,
    Collapse,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct KindOutcome {
    pub carriers: u32,
    pub prevalence: Option<f32>,
    pub survived: bool,
    pub fixed: bool,
    pub horizontal_fraction: Option<f32>,
    pub mean_transmissibility: Option<f32>,
    /// Completed steps until first absence. None if unseeded or right-censored.
    pub first_extinction: Option<u32>,
    pub founders: u32,
    pub founder_deaths: u32,
    /// Sum of min(lifetime, horizon) for the initial carriers of this kind.
    pub founder_ticks: u64,
    pub founder_offspring: u64,
    pub founder_horizontal_spreads: u64,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct SeedOutcome {
    pub seed: u64,
    pub winner: Winner,
    pub alive: u32,
    pub cooperative: KindOutcome,
    pub aggressive: KindOutcome,
    pub agent_ticks: u64,
    pub shares: u64,
    pub attacks: u64,
    pub meme_shares: u64,
    pub meme_attacks: u64,
    pub mean_mutation_rate: Option<f32>,
    pub meme_count: u32,
}

pub fn run_seed(cfg: &SimConfig, seed: u64, horizon: u32, ablation: Ablation) -> SeedOutcome {
    assert!(horizon > 0, "sweep horizon must be positive");
    let mut cfg = cfg.clone();
    cfg.run.cluster_snapshot_every = 0;
    let mut sim = ablation.build(&cfg, seed);
    let kinds = [MemeKind::Cooperative, MemeKind::Aggressive];
    let mut sides = [KindOutcome::default(); 2];
    let mut cohorts = Vec::with_capacity(sim.agents.len());
    for agent in &sim.agents {
        let cohort = kinds.iter().position(|&kind| agent.has_kind(kind));
        if let Some(index) = cohort {
            sides[index].founders += 1;
        }
        debug_assert_eq!(agent.id.0 as usize, cohorts.len());
        cohorts.push(cohort);
    }
    let cohort = |id: AgentId| cohorts.get(id.0 as usize).copied().flatten();
    let (mut agent_ticks, mut shares, mut attacks) = (0, 0, 0);
    let (mut meme_shares, mut meme_attacks) = (0, 0);
    let last = loop {
        agent_ticks += sim.agents.len() as u64;
        let metrics = sim.step();
        for event in sim.events_drain() {
            match event {
                Event::Share { decision, .. } => {
                    shares += 1;
                    meme_shares += u64::from(matches!(decision.source, DecisionSource::Meme(_)));
                }
                Event::Attack { decision, .. } => {
                    attacks += 1;
                    meme_attacks += u64::from(matches!(decision.source, DecisionSource::Meme(_)));
                }
                Event::Death { agent, .. } => {
                    if let Some(index) = cohort(agent) {
                        sides[index].founder_deaths += 1;
                        sides[index].founder_ticks += sim.tick;
                    }
                }
                Event::Birth {
                    parent,
                    other_parent,
                    ..
                } => {
                    for index in [parent, other_parent].into_iter().filter_map(cohort) {
                        sides[index].founder_offspring += 1;
                    }
                }
                Event::Transmission { from, .. } => {
                    if let Some(index) = cohort(from) {
                        sides[index].founder_horizontal_spreads += 1;
                    }
                }
                Event::Header { .. }
                | Event::Tick(_)
                | Event::Innovation { .. }
                | Event::Mutation { .. }
                | Event::Recombination { .. }
                | Event::MemeForgotten { .. }
                | Event::MemeReplaced { .. }
                | Event::Extinction { .. }
                | Event::ClusterSnapshot { .. } => {}
            }
        }
        let prevalence = metrics.meme_prevalence_by_kind.as_array();
        for (side, kind) in sides.iter_mut().zip(kinds) {
            if side.founders > 0 && prevalence[kind.idx()] == 0.0 {
                side.first_extinction.get_or_insert(sim.tick as u32);
            }
        }
        if metrics.alive == 0 || sim.tick == u64::from(horizon) {
            break metrics;
        }
    };
    for (side, kind) in sides.iter_mut().zip(kinds) {
        side.founder_ticks += u64::from(side.founders - side.founder_deaths) * sim.tick;
        side.carriers = sim
            .agents
            .iter()
            .filter(|agent| agent.has_kind(kind))
            .count() as u32;
        let prevalence = last.meme_prevalence_by_kind.as_array()[kind.idx()];
        side.prevalence = (last.alive > 0).then_some(prevalence);
        if side.carriers > 0 {
            side.survived = prevalence >= cfg.run.survival_threshold;
            side.fixed = side.carriers == last.alive;
            side.horizontal_fraction =
                Some(last.horizontal_fraction_by_kind.as_array()[kind.idx()]);
            side.mean_transmissibility =
                Some(last.mean_transmissibility_by_kind.as_array()[kind.idx()]);
        }
    }
    let [cooperative, aggressive] = sides;
    let winner = if last.alive == 0 {
        Winner::Collapse
    } else if cooperative.carriers > aggressive.carriers {
        Winner::Cooperative
    } else if aggressive.carriers > cooperative.carriers {
        Winner::Aggressive
    } else {
        Winner::Tie
    };
    SeedOutcome {
        seed,
        winner,
        alive: last.alive,
        cooperative,
        aggressive,
        agent_ticks,
        shares,
        attacks,
        meme_shares,
        meme_attacks,
        mean_mutation_rate: (last.meme_count > 0).then_some(last.mean_mutation_rate),
        meme_count: last.meme_count,
    }
}

/// A sample mean with the half-width of its 95% normal interval.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MeanCi {
    pub mean: f32,
    pub half_width: f32,
    pub n: u32,
}

impl MeanCi {
    pub fn of(values: &[f32]) -> Self {
        values.iter().copied().collect()
    }
}

impl FromIterator<f32> for MeanCi {
    fn from_iter<T: IntoIterator<Item = f32>>(values: T) -> Self {
        let (mut count, mut mean, mut squares) = (0u32, 0.0, 0.0);
        for value in values {
            count += 1;
            let delta = f64::from(value) - mean;
            mean += delta / f64::from(count);
            squares += delta * (f64::from(value) - mean);
        }
        let half_width = if count > 1 {
            1.96 * (squares / f64::from(count - 1) / f64::from(count)).sqrt()
        } else {
            0.0
        };
        Self {
            mean: mean as f32,
            half_width: half_width as f32,
            n: count,
        }
    }
}

impl std::fmt::Display for MeanCi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.n == 0 {
            write!(f, "n/a")
        } else if self.n == 1 {
            write!(f, "{:.3} (n=1, CI n/a)", self.mean)
        } else {
            write!(f, "{:.3}±{:.3} (n={})", self.mean, self.half_width, self.n)
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct KindSummary {
    pub present: u32,
    pub survived: u32,
    pub fixed: u32,
    pub first_extinction: MeanCi,
    pub censored_seeds: u32,
    pub horizontal_fraction: MeanCi,
    pub transmissibility: MeanCi,
    pub founders: u64,
    pub censored_founders: u64,
    pub lifespan: MeanCi,
    pub offspring: MeanCi,
    pub spreads: MeanCi,
}

impl KindSummary {
    fn summarize(outcomes: &[SeedOutcome], side: fn(&SeedOutcome) -> &KindOutcome) -> Self {
        let all = outcomes.iter().map(side);
        let seeded = all.clone().filter(|kind| kind.founders > 0);
        let per_founder = |total: fn(&KindOutcome) -> u64| {
            seeded
                .clone()
                .map(|kind| total(kind) as f32 / kind.founders as f32)
                .collect()
        };
        Self {
            present: all.clone().filter(|kind| kind.carriers > 0).count() as u32,
            survived: all.clone().filter(|kind| kind.survived).count() as u32,
            fixed: all.clone().filter(|kind| kind.fixed).count() as u32,
            first_extinction: seeded
                .clone()
                .filter_map(|kind| kind.first_extinction.map(|tick| tick as f32))
                .collect(),
            censored_seeds: seeded
                .clone()
                .filter(|kind| kind.first_extinction.is_none())
                .count() as u32,
            horizontal_fraction: all
                .clone()
                .filter_map(|kind| kind.horizontal_fraction)
                .collect(),
            transmissibility: all
                .clone()
                .filter_map(|kind| kind.mean_transmissibility)
                .collect(),
            founders: all.clone().map(|kind| u64::from(kind.founders)).sum(),
            censored_founders: all
                .map(|kind| u64::from(kind.founders - kind.founder_deaths))
                .sum(),
            lifespan: per_founder(|kind| kind.founder_ticks),
            offspring: per_founder(|kind| kind.founder_offspring),
            spreads: per_founder(|kind| kind.founder_horizontal_spreads),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Ensemble {
    pub n: u32,
    pub cooperative_leads: u32,
    pub aggressive_leads: u32,
    pub tie: u32,
    pub collapse: u32,
    pub mean_alive: MeanCi,
    pub mean_gap: MeanCi,
    pub cooperative: KindSummary,
    pub aggressive: KindSummary,
    pub shares_per_1k: MeanCi,
    pub attacks_per_1k: MeanCi,
    pub meme_shares_per_1k: MeanCi,
    pub meme_attacks_per_1k: MeanCi,
    pub mutation_rate: MeanCi,
}

impl Ensemble {
    pub fn from_outcomes(outcomes: &[SeedOutcome]) -> Self {
        let count = |winner| outcomes.iter().filter(|run| run.winner == winner).count() as u32;
        let per_1k = |total: fn(&SeedOutcome) -> u64| {
            outcomes
                .iter()
                .filter(|run| run.agent_ticks > 0)
                .map(|run| 1000.0 * total(run) as f32 / run.agent_ticks as f32)
                .collect()
        };
        Self {
            n: outcomes.len() as u32,
            cooperative_leads: count(Winner::Cooperative),
            aggressive_leads: count(Winner::Aggressive),
            tie: count(Winner::Tie),
            collapse: count(Winner::Collapse),
            mean_alive: outcomes.iter().map(|run| run.alive as f32).collect(),
            mean_gap: outcomes
                .iter()
                .filter_map(|run| Some(run.cooperative.prevalence? - run.aggressive.prevalence?))
                .collect(),
            cooperative: KindSummary::summarize(outcomes, |run| &run.cooperative),
            aggressive: KindSummary::summarize(outcomes, |run| &run.aggressive),
            shares_per_1k: per_1k(|run| run.shares),
            attacks_per_1k: per_1k(|run| run.attacks),
            meme_shares_per_1k: per_1k(|run| run.meme_shares),
            meme_attacks_per_1k: per_1k(|run| run.meme_attacks),
            mutation_rate: outcomes
                .iter()
                .filter_map(|run| run.mean_mutation_rate)
                .collect(),
        }
    }

    /// Cooperative win share among seeds where one side led, with a 95% Wilson
    /// interval.
    pub fn cooperative_share(&self) -> Option<(f32, f32, f32)> {
        wilson(
            self.cooperative_leads,
            self.cooperative_leads + self.aggressive_leads,
        )
    }
}

/// Difference in cooperative lead indicators, left minus right, on common decided seeds.
pub fn paired_difference(left: &[SeedOutcome], right: &[SeedOutcome]) -> MeanCi {
    let score = |run: &SeedOutcome| match run.winner {
        Winner::Cooperative => Some(1.0),
        Winner::Aggressive => Some(0.0),
        Winner::Tie | Winner::Collapse => None,
    };
    let baseline: std::collections::BTreeMap<_, _> = right
        .iter()
        .filter_map(|run| Some((run.seed, score(run)?)))
        .collect();
    left.iter()
        .filter_map(|run| Some(score(run)? - baseline.get(&run.seed)?))
        .collect()
}

/// 95% Wilson score interval for `k` successes in `n` trials: `(p, lo, hi)`.
pub fn wilson(k: u32, n: u32) -> Option<(f32, f32, f32)> {
    if n == 0 || k > n {
        return None;
    }
    let z = 1.96_f64;
    let n_f = n as f64;
    let p = k as f64 / n_f;
    let denom = 1.0 + z * z / n_f;
    let center = (p + z * z / (2.0 * n_f)) / denom;
    let half = z * ((p * (1.0 - p) / n_f) + z * z / (4.0 * n_f * n_f)).sqrt() / denom;
    Some((
        p as f32,
        (center - half).max(0.0) as f32,
        (center + half).min(1.0) as f32,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ablation_labels_round_trip() {
        for s in ["none", "placebo", "placebo+equal-cost", "vertical-only"] {
            assert_eq!(Ablation::parse(s).unwrap().label(), s);
        }
        assert!(Ablation::parse("bogus").is_err());
    }

    #[test]
    fn mean_ci_matches_hand_computed_values() {
        let ci = MeanCi::of(&[1.0, 2.0, 3.0, 4.0]);
        assert!((ci.mean - 2.5).abs() < 1e-6);
        // sd = sqrt(5/3), half = 1.96 * sd / 2
        assert!((ci.half_width - 1.96 * (5.0f32 / 3.0).sqrt() / 2.0).abs() < 1e-5);
        assert_eq!(MeanCi::of(&[]).to_string(), "n/a");
    }

    #[test]
    fn wilson_matches_known_values() {
        assert_eq!(wilson(0, 0), None);
        let (p, lo, hi) = wilson(50, 100).unwrap();
        assert!((p - 0.5).abs() < 1e-6);
        assert!((lo - 0.4038).abs() < 1e-3, "lo={lo}");
        assert!((hi - 0.5962).abs() < 1e-3, "hi={hi}");
    }
}
