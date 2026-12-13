use meme_garden_core::{meme::Channel, *};

fn unseeded() -> Simulation {
    let config =
        SimConfig::from_toml_str(include_str!("../../../configs/presets/no-memes.toml")).unwrap();
    Simulation::new(config, Some(42))
}

#[test]
fn intervention_is_opt_in_deterministic_and_bounded() {
    let mut control = unseeded();
    let mut branch = control.clone();
    let mut replay = control.clone();
    let mut innovations = 0;
    for tick in 0..100 {
        control.step();
        assert!(control
            .agents
            .iter()
            .all(|agent| agent.inventory.is_empty()));
        control.events_drain();

        branch.innovate_from_experience();
        branch.step();
        let events = branch.events_drain();
        replay.innovate_from_experience();
        replay.innovate_from_experience();
        replay.step();
        assert_eq!(
            serde_json::to_vec(&events).unwrap(),
            serde_json::to_vec(&replay.events_drain()).unwrap()
        );
        let mut count = 0;
        for event in events {
            if let Event::Innovation { variant, .. } = event {
                count += 1;
                assert!(tick > 0);
                assert_eq!(variant.acquired_via, Channel::Innovation);
                assert_eq!(variant.kind, MemeKind::from_effect(variant.effect));
                let node = branch.lineage.get(variant.lineage_id).unwrap();
                assert_eq!(node.origin, LineageOrigin::Innovation);
                assert_eq!(node.variant, node.id);
                assert_eq!(node.birth_tick, tick);
                assert!(node.parents.is_empty());
            }
        }
        assert!(count <= 1);
        innovations += count;
    }
    assert!(innovations > 0);
}

#[test]
fn surviving_an_attack_invents_defense_through_fifo_acquisition() {
    let mut sim = unseeded();
    sim.config.cognition.inventory_cap = 1;
    sim.tick = 1;
    let agent = &mut sim.agents[0];
    agent.last_attacked_tick = Some(0);
    agent.inventory.push(starters::share_with_allies());
    sim.innovate_from_experience();
    let events = sim.events_drain();
    let [Event::Innovation { agent, variant, .. }, Event::MemeForgotten { .. }] = events.as_slice()
    else {
        panic!("expected invention followed by eviction: {events:?}");
    };
    assert_eq!(*agent, AgentId(0));
    assert_eq!(variant.trigger, Trigger::AttackedRecently);
    assert_eq!(variant.effect, Effect::MoveAway);
    assert_eq!(variant.target, TargetSelector::Stranger);
    assert_eq!(sim.agents[0].inventory, std::slice::from_ref(variant));
}

#[test]
fn first_attack_respects_same_kind_replacement_policy() {
    let mut sim = unseeded();
    sim.tick = 1;
    let agent = &mut sim.agents[0];
    agent.last_action = Action::Attack(AgentId(1));
    agent.action_succeeded = true;
    agent.experience.attacks = 1;
    agent
        .inventory
        .push(starters::attack_low_energy_outsiders());
    let mut blocked = sim.clone();
    blocked.innovate_from_experience();
    assert!(blocked.events_drain().is_empty());
    assert_eq!(blocked.agents[0].inventory, sim.agents[0].inventory);

    sim.config.transmission.superinfection = 1.0;
    sim.innovate_from_experience();
    let events = sim.events_drain();
    let [Event::Innovation { variant, .. }, Event::MemeReplaced { new, .. }] = events.as_slice()
    else {
        panic!("expected invention followed by replacement: {events:?}");
    };
    assert_eq!(*new, variant.id);
    assert_eq!(variant.target, TargetSelector::LowEnergyAgent);
    assert_eq!(variant.effect, Effect::Attack);
}

#[test]
fn only_a_successful_first_share_innovates_and_precedes_its_fusion() {
    let mut sim = unseeded();
    sim.config.conflict.recombine_share = 1.0;
    sim.tick = 1;
    let agent = &mut sim.agents[0];
    agent.last_action = Action::Share(AgentId(1));
    agent.experience.shares = 1;
    agent
        .inventory
        .push(starters::attack_low_energy_outsiders());
    let mut failed = sim.clone();
    failed.innovate_from_experience();
    assert!(failed.events_drain().is_empty());

    sim.agents[0].action_succeeded = true;
    let mut repeated = sim.clone();
    repeated.agents[0].experience.shares = 2;
    repeated.innovate_from_experience();
    assert!(repeated.events_drain().is_empty());

    sim.innovate_from_experience();
    let events = sim.events_drain();
    let [Event::Innovation { variant, .. }, Event::Recombination { parents, .. }] =
        events.as_slice()
    else {
        panic!("expected invention followed by fusion: {events:?}");
    };
    assert_eq!(variant.effect, Effect::Share);
    assert_eq!(parents.1, variant.id);
    let child = &sim.agents[0].inventory[0];
    assert_eq!(sim.agents[0].inventory.len(), 1);
    let node = sim.lineage.get(child.lineage_id).unwrap();
    assert_eq!(node.parents[1], variant.lineage_id);
}
