use meme_garden_core::experiment::{paired_difference, run_seed, Ablation, Ensemble, Winner};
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
    let mean_alive = Ensemble::from_outcomes(&outcomes).mean_alive.mean;
    assert!(
        mean_alive < 0.05 * high.agents.count as f32,
        "high scarcity should leave under 5% of the founders alive, got mean {mean_alive}"
    );
}

#[test]
fn survival_requires_a_carrier_and_threshold_not_a_lead() {
    let mut config = cfg("low");
    config.run.survival_threshold = 1.0;
    let run = run_seed(&config, SEED, 1, Ablation::NONE);
    assert!(matches!(
        run.winner,
        Winner::Cooperative | Winner::Aggressive
    ));
    for side in [run.cooperative, run.aggressive] {
        assert!(side.carriers > 0 && !side.survived && !side.fixed);
    }

    config.memes.seed.clear();
    config.run.survival_threshold = 0.0;
    let empty = run_seed(&config, SEED, 1, Ablation::NONE);
    assert_eq!(empty.winner, Winner::Tie);
    assert!(!empty.cooperative.survived);
    let summary = Ensemble::from_outcomes(&[empty]);
    assert_eq!(summary.cooperative_share(), None);
    assert_eq!(summary.cooperative.censored_seeds, 0);
    assert_eq!(summary.cooperative.lifespan.n, 0);
    assert_eq!(summary.cooperative.horizontal_fraction.n, 0);
    assert_eq!(summary.mutation_rate.n, 0);
}

#[test]
fn extinction_and_lifespans_use_completed_steps_and_handle_censoring() {
    let mut config = cfg("low");
    config.memes.seed.truncate(1);
    config.memes.seed[0].carrier_fraction = 1.0;
    config.agents.max_age = 2;
    config.run.survival_threshold = 1.0;
    let live = run_seed(&config, SEED, 1, Ablation::NONE);
    assert!(live.cooperative.fixed && live.cooperative.survived);
    assert_eq!(live.cooperative.first_extinction, None);
    let summary = Ensemble::from_outcomes(&[live]);
    assert_eq!(summary.cooperative.censored_seeds, 1);
    assert_eq!(summary.cooperative.censored_founders, u64::from(live.alive));
    assert_eq!(summary.cooperative.lifespan.mean, 1.0);

    let collapsed = run_seed(&config, SEED, 10, Ablation::NONE);
    assert_eq!(collapsed.winner, Winner::Collapse);
    assert_eq!(collapsed.cooperative.first_extinction, Some(2));
    assert!(!collapsed.cooperative.fixed && !collapsed.cooperative.survived);
    let summary = Ensemble::from_outcomes(&[collapsed]);
    assert_eq!(summary.cooperative.censored_seeds, 0);
    assert_eq!(summary.cooperative.censored_founders, 0);
    assert_eq!(summary.cooperative.lifespan.mean, 2.0);
    assert_eq!(summary.mean_gap.n, 0);
}

#[test]
fn behavior_counts_events_and_fitness_counts_both_parents() {
    let mut config = cfg("low");
    let mut sim = Ablation::NONE.build(&config, SEED);
    let (mut agent_ticks, mut shares, mut attacks) = (0, 0, 0);
    for _ in 0..100 {
        agent_ticks += sim.agents.len() as u64;
        sim.step();
        let events = sim.events_drain();
        shares += events
            .iter()
            .filter(|event| matches!(event, Event::Share { .. }))
            .count() as u64;
        attacks += events
            .iter()
            .filter(|event| matches!(event, Event::Attack { .. }))
            .count() as u64;
    }
    let run = run_seed(&config, SEED, 100, Ablation::NONE);
    assert!(shares > 0 && attacks > 0);
    assert_eq!(
        (run.agent_ticks, run.shares, run.attacks),
        (agent_ticks, shares, attacks)
    );
    assert!(run.cooperative.founder_horizontal_spreads > 0);
    assert!((1..=shares).contains(&run.meme_shares));
    assert!((1..=attacks).contains(&run.meme_attacks));
    let placebo = run_seed(&config, SEED, 100, Ablation::parse("placebo").unwrap());
    assert_eq!((placebo.meme_shares, placebo.meme_attacks), (0, 0));

    config.memes.seed.truncate(1);
    config.memes.seed[0].carrier_fraction = 1.0;
    config.reproduction.min_age = 1;
    config.reproduction.energy_threshold = 20.0;
    let run = run_seed(&config, SEED, 1, Ablation::parse("vertical-only").unwrap());
    let births = run.alive - config.agents.count;
    assert!(births > 0);
    assert_eq!(run.cooperative.founder_offspring, 2 * u64::from(births));
    assert_eq!(run.cooperative.founder_horizontal_spreads, 0);
}

#[test]
fn paired_difference_matches_seeds_and_drops_either_undecided_arm() {
    let template = run_seed(&cfg("low"), SEED, 1, Ablation::NONE);
    let outcome = |seed, winner| experiment::SeedOutcome {
        seed,
        winner,
        ..template
    };
    let left = [
        outcome(1, Winner::Cooperative),
        outcome(2, Winner::Aggressive),
        outcome(3, Winner::Tie),
        outcome(4, Winner::Cooperative),
    ];
    let right = [
        outcome(4, Winner::Collapse),
        outcome(3, Winner::Cooperative),
        outcome(2, Winner::Aggressive),
        outcome(1, Winner::Aggressive),
    ];
    let difference = paired_difference(&left, &right);
    assert_eq!(difference.n, 2);
    assert_eq!(difference.mean, 0.5);
    assert!((difference.half_width - 0.98).abs() < 1e-6);
    assert_eq!(paired_difference(&left, &right[..2]).to_string(), "n/a");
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
