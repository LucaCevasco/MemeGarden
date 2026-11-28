//! Seed ensembles and ablations. A single seed is drift-dominated at these
//! population sizes, so every claim about which meme wins is a win-rate over
//! many seeds, compared against controls that remove one causal path at a time.

use crate::config::SimConfig;
use crate::world::Simulation;

/// Causal paths an ablation switches off. Flags compose, so
/// `placebo + equal_cost` is the null model: memes that do nothing and cost the
/// same, where the label alone must not predict the winner.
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

    /// Build the world for `seed` with this ablation applied.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winner {
    Cooperative,
    Aggressive,
    Tie,
    Collapse,
}

#[derive(Debug, Clone, Copy)]
pub struct SeedOutcome {
    pub seed: u64,
    pub winner: Winner,
    pub alive: u32,
    pub cooperative: f32,
    pub aggressive: f32,
    /// Fraction of each side's carriers that got the meme horizontally.
    pub cooperative_horizontal: f32,
    pub aggressive_horizontal: f32,
    pub cooperative_transmissibility: f32,
    pub aggressive_transmissibility: f32,
}

/// Run one seed to `horizon` under `ablation` and classify who leads at the end.
pub fn run_seed(cfg: &SimConfig, seed: u64, horizon: u32, ablation: Ablation) -> SeedOutcome {
    let mut cfg = cfg.clone();
    cfg.run.cluster_snapshot_every = 0;
    let mut sim = ablation.build(&cfg, seed);
    let mut last = sim.step();
    sim.events_drain();
    for _ in 1..horizon {
        last = sim.step();
        sim.events_drain();
    }
    let (coop, aggr) = (
        last.meme_prevalence_by_kind.cooperative,
        last.meme_prevalence_by_kind.aggressive,
    );
    let winner = if last.alive == 0 {
        Winner::Collapse
    } else if coop > aggr {
        Winner::Cooperative
    } else if aggr > coop {
        Winner::Aggressive
    } else {
        Winner::Tie
    };
    SeedOutcome {
        seed,
        winner,
        alive: last.alive,
        cooperative: coop,
        aggressive: aggr,
        cooperative_horizontal: last.horizontal_fraction_by_kind.cooperative,
        aggressive_horizontal: last.horizontal_fraction_by_kind.aggressive,
        cooperative_transmissibility: last.mean_transmissibility_by_kind.cooperative,
        aggressive_transmissibility: last.mean_transmissibility_by_kind.aggressive,
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Ensemble {
    pub n: u32,
    pub cooperative: u32,
    pub aggressive: u32,
    pub tie: u32,
    pub collapse: u32,
    pub mean_alive: f32,
    /// Mean of `cooperative - aggressive` prevalence over surviving seeds.
    pub mean_gap: f32,
    /// Mean horizontal fraction among each side's carriers, over seeds where
    /// that side still has carriers.
    pub cooperative_horizontal: f32,
    pub aggressive_horizontal: f32,
    /// Mean transmissibility of each side's memes, same seeds as above.
    pub cooperative_transmissibility: f32,
    pub aggressive_transmissibility: f32,
}

impl Ensemble {
    pub fn from_outcomes(outcomes: &[SeedOutcome]) -> Self {
        let mut e = Ensemble {
            n: outcomes.len() as u32,
            ..Default::default()
        };
        let mut gap_sum = 0.0;
        let mut alive_sum = 0u64;
        let (mut ch, mut ct, mut cn) = (0.0, 0.0, 0u32);
        let (mut ah, mut at, mut an) = (0.0, 0.0, 0u32);
        for o in outcomes {
            if o.alive > 0 && o.cooperative > 0.0 {
                ch += o.cooperative_horizontal;
                ct += o.cooperative_transmissibility;
                cn += 1;
            }
            if o.alive > 0 && o.aggressive > 0.0 {
                ah += o.aggressive_horizontal;
                at += o.aggressive_transmissibility;
                an += 1;
            }
            alive_sum += o.alive as u64;
            match o.winner {
                Winner::Cooperative => e.cooperative += 1,
                Winner::Aggressive => e.aggressive += 1,
                Winner::Tie => e.tie += 1,
                Winner::Collapse => e.collapse += 1,
            }
            if o.winner != Winner::Collapse {
                gap_sum += o.cooperative - o.aggressive;
            }
        }
        let survived = e.n - e.collapse;
        e.mean_alive = if e.n == 0 {
            0.0
        } else {
            alive_sum as f32 / e.n as f32
        };
        e.cooperative_horizontal = ch / cn.max(1) as f32;
        e.aggressive_horizontal = ah / an.max(1) as f32;
        e.cooperative_transmissibility = ct / cn.max(1) as f32;
        e.aggressive_transmissibility = at / an.max(1) as f32;
        e.mean_gap = if survived == 0 {
            0.0
        } else {
            gap_sum / survived as f32
        };
        e
    }

    /// Cooperative win share among seeds where one side led, with a 95% Wilson
    /// interval. Ties and collapses are excluded so they can't masquerade as
    /// wins for either side.
    pub fn cooperative_share(&self) -> (f32, f32, f32) {
        wilson(self.cooperative, self.cooperative + self.aggressive)
    }
}

/// 95% Wilson score interval for `k` successes in `n` trials: `(p, lo, hi)`.
pub fn wilson(k: u32, n: u32) -> (f32, f32, f32) {
    if n == 0 {
        return (0.0, 0.0, 1.0);
    }
    let z = 1.96_f64;
    let n_f = n as f64;
    let p = k as f64 / n_f;
    let denom = 1.0 + z * z / n_f;
    let center = (p + z * z / (2.0 * n_f)) / denom;
    let half = z * ((p * (1.0 - p) / n_f) + z * z / (4.0 * n_f * n_f)).sqrt() / denom;
    (p as f32, (center - half) as f32, (center + half) as f32)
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
    fn wilson_matches_known_values() {
        let (p, lo, hi) = wilson(50, 100);
        assert!((p - 0.5).abs() < 1e-6);
        assert!((lo - 0.4038).abs() < 1e-3, "lo={lo}");
        assert!((hi - 0.5962).abs() < 1e-3, "hi={hi}");
    }
}
