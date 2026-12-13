//! Config validation: out-of-range fields are rejected; unknown starter names
//! are rejected; legacy POC config adapts cleanly.

use meme_garden_core::*;

fn good_toml() -> String {
    include_str!("../../../configs/presets/cooperation-vs-selfish-low.toml").to_string()
}

#[test]
fn shipped_configs_validate() {
    for config in [
        include_str!("../../../configs/default.toml"),
        include_str!("../../../configs/presets/cooperation-vs-selfish-low.toml"),
        include_str!("../../../configs/presets/cooperation-vs-selfish-mid.toml"),
        include_str!("../../../configs/presets/cooperation-vs-selfish-high.toml"),
        include_str!("../../../configs/presets/parasitic-memes.toml"),
    ] {
        SimConfig::from_toml_str(config)
            .unwrap()
            .validate()
            .unwrap();
    }
}

#[test]
fn ecology_control_only_removes_starters_from_low() {
    let mut low = SimConfig::from_toml_str(&good_toml()).unwrap();
    low.memes.seed.clear();
    let control =
        SimConfig::from_toml_str(include_str!("../../../configs/presets/no-memes.toml")).unwrap();
    control.validate().unwrap();
    assert_eq!(
        control.to_toml_string().unwrap(),
        low.to_toml_string().unwrap()
    );
}

#[test]
fn world_and_population_are_bounded_before_allocation() {
    let mut cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    for (width, height) in [
        (0, 1),
        (1, 0),
        (65_534, 1),
        (1, 65_534),
        (1025, 1024),
        (65_536, 65_536),
        (u32::MAX, u32::MAX),
    ] {
        cfg.world.width = width;
        cfg.world.height = height;
        assert!(cfg.validate().is_err(), "accepted {width}x{height}");
    }
    cfg.world.width = 1024;
    cfg.world.height = 1024;
    cfg.validate().unwrap();
    cfg.world.width = 1;
    cfg.world.height = 1;
    cfg.validate().expect("agents can share a cell");
    cfg.agents.count = 2049;
    assert!(matches!(
        cfg.validate(),
        Err(ConfigError::OutOfRange {
            field: "agents.count",
            ..
        })
    ));
}

#[test]
fn energy_parameters_reject_negative_and_nonfinite_values() {
    let cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    for key in [
        "agents.starting_energy",
        "agents.max_energy",
        "agents.metabolism",
        "food.energy_per_food",
        "cognition.contagion_cost",
        "reproduction.energy_threshold",
        "reproduction.offspring_energy_cost",
        "attack.energy_cost_attacker",
        "attack.energy_steal",
        "sharing.share_threshold",
        "sharing.share_amount",
        "sharing.recipient_multiplier",
    ] {
        for value in ["-1.0", "nan", "inf", "-inf"] {
            let changed = cfg.with_override(&format!("{key}={value}")).unwrap();
            assert!(
                matches!(changed.validate(), Err(ConfigError::OutOfRange { field, .. }) if field == key),
                "{key}={value}"
            );
        }
    }
}

#[test]
fn finite_agent_energies_must_not_overflow_population_metrics() {
    let mut cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    cfg.agents.starting_energy = f32::MAX;
    cfg.agents.max_energy = f32::MAX;
    assert!(cfg.validate().is_err());
}

#[test]
fn zero_costs_and_unreachable_thresholds_can_disable_behaviors() {
    let mut cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    cfg.agents.metabolism = 0.0;
    cfg.food.energy_per_food = 0.0;
    cfg.sharing.share_amount = 0.0;
    cfg.sharing.recipient_multiplier = 0.0;
    cfg.reproduction.offspring_energy_cost = 0.0;
    cfg.reproduction.energy_threshold = 1000.0;
    cfg.reproduction.min_age = cfg.agents.max_age + 1;
    cfg.validate().unwrap();
}

#[test]
fn unknown_fields_are_rejected_at_every_depth() {
    for section in ["", "[world]", "[mutation]", "[[memes.seed]]", "[run]"] {
        let typo = good_toml().replacen(section, &format!("{section}\nmisspelled = 1\n"), 1);
        let err = SimConfig::from_toml_str(&typo).unwrap_err();
        assert!(err.to_string().contains("misspelled"), "{err}");
    }
}

#[test]
fn out_of_range_probability_is_rejected() {
    let mut cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    cfg.transmission.base_rate = 1.5;
    let err = cfg.validate().unwrap_err();
    match err {
        ConfigError::OutOfRange { field, .. } => assert_eq!(field, "transmission.base_rate"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn traits_dist_must_sum_to_one() {
    let mut cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    cfg.agents.initial_traits_dist = [0.5, 0.5, 0.5, 0.5];
    let err = cfg.validate().unwrap_err();
    match err {
        ConfigError::OutOfRange { field, .. } => {
            assert_eq!(field, "agents.initial_traits_dist")
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn unknown_starter_name_is_rejected() {
    let mut cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    cfg.memes.seed[0].name = "not_a_real_meme".into();
    let err = cfg.validate().unwrap_err();
    match err {
        ConfigError::UnknownStarterMeme(name) => assert_eq!(name, "not_a_real_meme"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn invalid_scarcity_level_is_rejected() {
    let mut cfg = SimConfig::from_toml_str(&good_toml()).unwrap();
    cfg.scarcity.level = "ridiculous".into();
    let err = cfg.validate().unwrap_err();
    match err {
        ConfigError::InvalidScarcityLevel(s) => assert_eq!(s, "ridiculous"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn legacy_config_adapts() {
    // The pre-MVP POC config shape.
    let legacy = r#"
        [world]
        width = 20
        height = 20

        [agents]
        count = 30
        starting_energy = 20.0
        metabolism = 0.5
        max_energy = 50.0

        [food]
        initial_density = 0.15
        regrowth_rate = 0.005
        energy_per_food = 8.0

        [meme]
        initial_carrier_fraction = 0.2
        transmissibility = 0.5
        share_threshold = 15.0
        share_amount = 4.0

        [run]
        seed = 1
    "#;
    let cfg = SimConfig::from_toml_str(legacy).expect("legacy config should adapt");
    assert_eq!(cfg.world.width, 20);
    assert_eq!(cfg.run.seed, 1);
    assert_eq!(cfg.memes.seed.len(), 1);
    assert_eq!(cfg.memes.seed[0].name, "share_with_allies");
    cfg.validate().expect("adapted config should validate");
    assert!(SimConfig::from_toml_str(&format!("{legacy}\nsead = 7")).is_err());
    assert!(SimConfig::from_toml_str(&format!("{legacy}\n[unused]\nflag = true")).is_err());
}

#[test]
fn with_override_sets_existing_keys_and_rejects_typos() {
    let cfg = SimConfig::from_toml_str(include_str!(
        "../../../configs/presets/cooperation-vs-selfish-low.toml"
    ))
    .unwrap();
    let changed = cfg
        .with_override("cognition.contagion_cost=0.2")
        .unwrap()
        .with_override("run.horizon = 50")
        .unwrap();
    assert_eq!(changed.cognition.contagion_cost, 0.2);
    assert_eq!(changed.run.horizon, 50);
    assert!(cfg.with_override("cognition.contagoin_cost=0.2").is_err());
    assert!(cfg.with_override("cognition.contagion_cost").is_err());
    assert!(cfg.with_override("run.horizon=\"soon\"").is_err());
    assert!(cfg.with_override("run.horizon=42\nignored=1").is_err());
}

#[test]
fn new_knobs_are_range_checked() {
    let cfg = SimConfig::from_toml_str(include_str!(
        "../../../configs/presets/parasitic-memes.toml"
    ))
    .unwrap();
    assert!(cfg.validate().is_ok());
    for bad in [
        "cognition.contagion_cost=-0.1",
        "transmission.superinfection=1.5",
        "mutation.rate_scale=-1.0",
        "mutation.transmissibility_jitter_max=-0.1",
    ] {
        assert!(
            cfg.with_override(bad).unwrap().validate().is_err(),
            "{bad} passed validation"
        );
    }
}
