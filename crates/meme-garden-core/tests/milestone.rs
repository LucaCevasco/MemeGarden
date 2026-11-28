//! Milestone harness: the cooperative-vs-aggressive question is answered by
//! `meme-garden sweep`, which compares win-rates across ablations with 95% CIs.
//! Win-rates are outcomes, not contracts, so they live in the sweep output and
//! the README, not here. This file pins what the sweep relies on: re-runs are
//! bit-identical, each ablation removes exactly the causal path it names, and
//! extreme scarcity collapses the population whatever the memes do.

use meme_garden_core::experiment::{run_seed, Ablation, Ensemble};
use meme_garden_core::*;

const SEED: u64 = 42;

fn cfg(level: &str) -> SimConfig {
    let toml = match level {
        "low" => include_str!("../../../configs/presets/cooperation-vs-selfish-low.toml"),
        "mid" => include_str!("../../../configs/presets/cooperation-vs-selfish-mid.toml"),
        "high" => include_str!("../../../configs/presets/cooperation-vs-selfish-high.toml"),
        _ => panic!("unknown level: {level}"),
    };
    SimConfig::from_toml_str(toml).unwrap()
}

#[test]
fn rerun_is_bit_identical() {
    for level in ["low", "mid", "high"] {
        let cfg = cfg(level);
        let mut a = Simulation::new(cfg.clone(), Some(SEED));
        let mut b = Simulation::new(cfg, Some(SEED));
        for _ in 0..400 {
            a.step();
            b.step();
            let ja = serde_json::to_string(&a.events_drain()).unwrap();
            let jb = serde_json::to_string(&b.events_drain()).unwrap();
            assert_eq!(ja, jb, "re-run diverged at scarcity level {level}");
        }
    }
}

#[test]
fn placebo_memes_stay_inert_for_the_whole_run() {
    let mut sim = Ablation::parse("placebo").unwrap().build(&cfg("low"), SEED);
    for _ in 0..300 {
        sim.step();
        sim.events_drain();
    }
    let strengths: Vec<f32> = sim
        .agents
        .iter()
        .filter(|a| a.alive)
        .flat_map(|a| a.inventory.iter().map(|m| m.strength))
        .collect();
    assert!(!strengths.is_empty(), "placebo memes should still spread");
    assert!(
        strengths.iter().all(|s| *s == 0.0),
        "a placebo meme regained strength"
    );
}

#[test]
fn equal_cost_levels_every_seeded_meme() {
    let sim = Ablation::parse("equal-cost")
        .unwrap()
        .build(&cfg("low"), SEED);
    let costs: Vec<f32> = sim
        .agents
        .iter()
        .flat_map(|a| a.inventory.iter().map(|m| m.cognitive_cost))
        .collect();
    assert!(
        costs.windows(2).all(|w| w[0] == w[1]),
        "costs differ: {costs:?}"
    );
    let baseline = Simulation::new(cfg("low"), Some(SEED));
    let baseline_costs: Vec<f32> = baseline
        .agents
        .iter()
        .flat_map(|a| a.inventory.iter().map(|m| m.cognitive_cost))
        .collect();
    assert!(
        baseline_costs.windows(2).any(|w| w[0] != w[1]),
        "preset starters should differ in cost, or this test proves nothing"
    );
}

#[test]
fn vertical_only_emits_no_horizontal_transmission() {
    let count_transmissions = |ablation: &str| {
        let mut sim = Ablation::parse(ablation).unwrap().build(&cfg("low"), SEED);
        let mut n = 0;
        for _ in 0..300 {
            sim.step();
            n += sim
                .events_drain()
                .iter()
                .filter(|e| matches!(e, Event::Transmission { .. }))
                .count();
        }
        n
    };
    assert!(count_transmissions("none") > 0);
    assert_eq!(count_transmissions("vertical-only"), 0);
}

#[test]
fn extreme_scarcity_crashes_the_population_regardless_of_memes() {
    let high = cfg("high");
    let outcomes: Vec<_> = (1..=8)
        .map(|seed| run_seed(&high, seed, high.run.horizon, Ablation::NONE))
        .collect();
    let mean_alive = Ensemble::from_outcomes(&outcomes).mean_alive;
    assert!(
        mean_alive < 0.05 * high.agents.count as f32,
        "high scarcity should leave under 5% of the founders alive, got mean {mean_alive}"
    );
}

#[test]
fn acquisition_channel_tracks_how_each_carrier_got_its_meme() {
    let horizontal_peak = |ablation: &str| {
        let mut sim = Ablation::parse(ablation).unwrap().build(&cfg("low"), SEED);
        let mut peak = 0.0f32;
        let mut imitations = 0;
        for _ in 0..300 {
            let m = sim.step();
            imitations += sim
                .events_drain()
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        Event::Transmission {
                            channel: meme::Channel::Imitation,
                            ..
                        }
                    )
                })
                .count();
            peak = peak.max(
                m.horizontal_fraction_by_kind
                    .as_array()
                    .into_iter()
                    .fold(0.0, f32::max),
            );
        }
        (peak, imitations)
    };
    let (open_peak, open_imitations) = horizontal_peak("none");
    assert!(open_peak > 0.0, "no carrier ever got a meme horizontally");
    assert!(open_imitations > 0, "imitation never moved a meme");
    assert_eq!(horizontal_peak("vertical-only"), (0.0, 0));
}
