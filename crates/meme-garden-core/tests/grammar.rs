use meme_garden_core::policy::{compute_action, Decision, NeighborInfo, Perception};
use meme_garden_core::rng::SimRng;
use meme_garden_core::*;

const ME: Position = Position { x: 10, y: 10 };

fn cfg() -> SimConfig {
    SimConfig::from_toml_str(include_str!(
        "../../../configs/presets/cooperation-vs-selfish-low.toml"
    ))
    .unwrap()
}

fn meme(trigger: Trigger, target: TargetSelector, effect: Effect, strength: f32) -> Meme {
    let mut m = starters::share_with_allies();
    m.trigger = trigger;
    m.target = target;
    m.effect = effect;
    m.strength = strength;
    m.kind = MemeKind::from_effect(effect);
    m
}

fn neighbor(id: u32, dx: i32, energy: f32, ally: bool) -> NeighborInfo {
    NeighborInfo {
        id: AgentId(id),
        position: Position::new(ME.x + dx, ME.y),
        energy,
        ally,
        is_kin: false,
        high_energy: energy > 45.0,
        low_energy: energy < 12.5,
    }
}

fn agent(energy: f32, m: Meme) -> Agent {
    let mut a = Agent::new(AgentId(0), ME, energy);
    a.inventory.push(m);
    a
}

fn decisions(a: &Agent, neighbors: Vec<NeighborInfo>) -> Vec<Decision> {
    let p = Perception {
        agent_id: a.id,
        position: ME,
        neighbors,
        ..Default::default()
    };
    let cfg = cfg();
    (0..500)
        .map(|seed| compute_action(a, &p, &cfg, &mut SimRng::from_seed(seed)))
        .collect()
}

fn shares_to(ds: &[Decision]) -> Vec<AgentId> {
    ds.iter()
        .filter_map(|d| match d.action {
            Action::Share(t) => Some(t),
            _ => None,
        })
        .collect()
}

#[test]
fn decision_explains_the_draw_and_its_base_probability() {
    let mut donor = agent(30.0, starters::share_with_allies());
    donor.traits.push(AgentTrait::Generous);
    let draws = decisions(&donor, vec![neighbor(1, 1, 8.0, true)]);
    let mut sources = (false, false);
    for draw in draws
        .iter()
        .filter(|draw| matches!(draw.action, Action::Share(_)))
    {
        assert!((draw.without_memes - 0.25).abs() < 1e-6);
        assert!((draw.probability - 1.7 / 4.7).abs() < 1e-6);
        match draw.source {
            policy::DecisionSource::Meme(id) => {
                assert_eq!(id, donor.inventory[0].id);
                sources.0 = true;
            }
            policy::DecisionSource::Trait(kind) => {
                assert_eq!(kind, AgentTrait::Generous);
                sources.1 = true;
            }
            policy::DecisionSource::Baseline => panic!("sharing requires a proposal"),
        }
    }
    assert_eq!(sources, (true, true));
}

#[test]
fn target_selector_decides_who_receives() {
    let ally = neighbor(1, 1, 8.0, true);
    let stranger = neighbor(2, -1, 5.0, false);
    for (target, expected) in [
        (TargetSelector::Ally, ally.id),
        (TargetSelector::Stranger, stranger.id),
    ] {
        let a = agent(40.0, meme(Trigger::NearAlly, target, Effect::Share, 1.0));
        let to = shares_to(&decisions(&a, vec![ally, stranger]));
        assert!(!to.is_empty(), "{target:?} share meme never fired");
        assert!(
            to.iter().all(|t| *t == expected),
            "{target:?} meme shared with {to:?}"
        );
    }
}

#[test]
fn meme_with_no_matching_target_stays_silent() {
    let stranger = neighbor(2, 1, 5.0, false);
    let a = agent(
        40.0,
        meme(
            Trigger::NearStranger,
            TargetSelector::Kin,
            Effect::Share,
            1.0,
        ),
    );
    assert!(shares_to(&decisions(&a, vec![stranger])).is_empty());
}

#[test]
fn zero_strength_meme_is_inert() {
    let ally = neighbor(1, 1, 8.0, true);
    let a = agent(
        40.0,
        meme(Trigger::NearAlly, TargetSelector::Ally, Effect::Share, 0.0),
    );
    assert!(shares_to(&decisions(&a, vec![ally])).is_empty());
}

#[test]
fn move_toward_and_move_away_point_opposite_ways() {
    let rich = neighbor(1, 3, 50.0, false);
    let east_minus_west = |effect| {
        let a = agent(
            30.0,
            meme(
                Trigger::SawAgentGainEnergy,
                TargetSelector::HighEnergyAgent,
                effect,
                1.0,
            ),
        );
        decisions(&a, vec![rich])
            .iter()
            .map(|d| match d.action {
                Action::Move(Direction::East) => 1,
                Action::Move(Direction::West) => -1,
                _ => 0,
            })
            .sum::<i32>()
    };
    assert!(east_minus_west(Effect::MoveToward) > 50);
    assert!(east_minus_west(Effect::MoveAway) < -50);
}

#[test]
fn trust_effects_signal_instead_of_sharing_or_attacking() {
    let ally = neighbor(1, 1, 30.0, true);
    for (effect, sign) in [(Effect::IncreaseTrust, 1.0), (Effect::DecreaseTrust, -1.0)] {
        let a = agent(
            30.0,
            meme(Trigger::NearAlly, TargetSelector::Ally, effect, 1.0),
        );
        let ds = decisions(&a, vec![ally]);
        let signals: Vec<f32> = ds
            .iter()
            .filter_map(|d| match d.action {
                Action::Signal(t, delta) if t == ally.id => Some(delta),
                _ => None,
            })
            .collect();
        assert!(!signals.is_empty(), "{effect:?} never signaled");
        assert!(signals.iter().all(|d| d.signum() == sign));
        assert!(ds
            .iter()
            .all(|d| !matches!(d.action, Action::Share(_) | Action::Attack(_))));
    }
}

#[test]
fn stance_effects_set_transmission_stance() {
    let stranger = neighbor(2, 1, 30.0, false);
    let broadcast = agent(
        30.0,
        meme(
            Trigger::NearStranger,
            TargetSelector::Stranger,
            Effect::TransmitMeme,
            0.8,
        ),
    );
    let d = decisions(&broadcast, vec![stranger])[0];
    assert_eq!(d.stance.broadcast, Some((TargetSelector::Stranger, 0.8)));
    assert_eq!(d.stance.refuse, None);

    let refuse = agent(
        30.0,
        meme(
            Trigger::NearStranger,
            TargetSelector::Stranger,
            Effect::RefuseInteraction,
            0.8,
        ),
    );
    let d = decisions(&refuse, vec![stranger])[0];
    assert_eq!(d.stance.refuse, Some((TargetSelector::Stranger, 0.8)));
}

#[test]
fn kin_is_parent_child_or_sibling() {
    let mut mom = Agent::new(AgentId(1), ME, 30.0);
    let dad = Agent::new(AgentId(2), ME, 30.0);
    let mut kid = Agent::new(AgentId(3), ME, 30.0);
    kid.parents = Some([mom.id, dad.id]);
    let mut sib = Agent::new(AgentId(4), ME, 30.0);
    sib.parents = Some([mom.id, AgentId(9)]);
    let stranger = Agent::new(AgentId(5), ME, 30.0);
    assert!(kid.is_kin(&mom) && mom.is_kin(&kid));
    assert!(kid.is_kin(&sib));
    assert!(!kid.is_kin(&stranger) && !mom.is_kin(&dad));
    mom.parents = Some([AgentId(7), AgentId(8)]);
    assert!(
        mom.is_kin(&sib),
        "a parent stays kin once it has parents of its own"
    );
}

fn adoptions_with_listener_meme(listener_meme: Meme) -> usize {
    let mut cfg = cfg();
    cfg.world.width = 2;
    cfg.world.height = 1;
    cfg.agents.count = 2;
    cfg.agents.starting_energy = 50.0;
    cfg.agents.max_energy = 60.0;
    cfg.agents.metabolism = 0.0;
    cfg.agents.initial_traits_dist = [0.0, 1.0, 0.0, 0.0];
    cfg.food.initial_density = 0.0;
    cfg.food.regrowth_rate = 0.0;
    cfg.reproduction.energy_threshold = 1000.0;
    cfg.memes.seed.clear();
    cfg.transmission.base_rate = 1.0;
    let mut sim = Simulation::new(cfg, Some(7));
    sim.agents[0].position = Position::new(0, 0);
    sim.agents[1].position = Position::new(1, 0);
    let mut speaker_meme = starters::share_with_allies();
    speaker_meme.cognitive_cost = 0.0;
    sim.agents[0].inventory = vec![speaker_meme];
    sim.agents[1].inventory = vec![listener_meme];
    let mut adoptions = 0;
    for _ in 0..200 {
        sim.step();
        adoptions += sim
            .events_drain()
            .iter()
            .filter(|e| matches!(e, Event::Transmission { to, .. } if *to == AgentId(1)))
            .count();
        sim.agents[1]
            .inventory
            .retain(|m| m.kind != MemeKind::Cooperative);
    }
    adoptions
}

#[test]
fn refuse_stance_blocks_adoption_from_strangers() {
    let refuse = |strength| {
        let mut m = meme(
            Trigger::SawAgentGainEnergy,
            TargetSelector::Stranger,
            Effect::RefuseInteraction,
            strength,
        );
        m.cognitive_cost = 0.0;
        m.transmissibility = 0.0;
        m
    };
    assert!(adoptions_with_listener_meme(refuse(0.0)) > 10);
    assert_eq!(adoptions_with_listener_meme(refuse(1.0)), 0);
}

fn listener_catches_speaker_strain(superinfection: f32) -> bool {
    let mut cfg = cfg();
    cfg.world.width = 2;
    cfg.world.height = 1;
    cfg.agents.count = 2;
    cfg.agents.metabolism = 0.0;
    cfg.agents.starting_energy = 50.0;
    cfg.food.initial_density = 0.0;
    cfg.food.regrowth_rate = 0.0;
    cfg.reproduction.energy_threshold = 1000.0;
    cfg.memes.seed.clear();
    cfg.transmission.base_rate = 1.0;
    cfg.transmission.superinfection = superinfection;
    cfg.mutation.rate_scale = 0.0;
    cfg.cognition.contagion_cost = 0.0;
    cfg.agents.initial_traits_dist = [0.0, 1.0, 0.0, 0.0];
    let mut sim = Simulation::new(cfg, Some(11));
    sim.agents[0].position = Position::new(0, 0);
    sim.agents[1].position = Position::new(1, 0);
    let mut speaker = starters::share_with_allies();
    speaker.transmissibility = 0.9;
    speaker.cognitive_cost = 0.0;
    let mut listener = speaker.clone();
    listener.transmissibility = 0.0;
    sim.agents[0].inventory = vec![speaker];
    sim.agents[1].inventory = vec![listener];
    (0..200).any(|_| {
        sim.step();
        sim.events_drain();
        sim.agents[1]
            .inventory
            .iter()
            .any(|m| m.transmissibility == 0.9)
    })
}

#[test]
fn superinfection_lets_a_new_strain_displace_the_resident() {
    assert!(!listener_catches_speaker_strain(0.0));
    assert!(listener_catches_speaker_strain(1.0));
}
