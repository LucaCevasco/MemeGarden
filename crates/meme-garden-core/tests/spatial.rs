use meme_garden_core::{policy, Action, AgentTrait, Event, Position, SimConfig, Simulation};

fn config() -> SimConfig {
    SimConfig::from_toml_str(include_str!(
        "../../../configs/presets/cooperation-vs-selfish-low.toml"
    ))
    .unwrap()
}

#[test]
fn eats_food_on_its_own_cell() {
    let mut config = config();
    config.world.width = 1;
    config.world.height = 1;
    config.agents.count = 1;
    config.food.initial_density = 1.0;
    config.food.regrowth_rate = 0.0;
    config.memes.seed.clear();
    let mut sim = Simulation::new(config, Some(3));
    for _ in 0..50 {
        if sim.step().food_count == 0 {
            assert_eq!(sim.agents[0].last_action, Action::Eat);
            assert!(sim.agents[0].action_succeeded);
            return;
        }
    }
    panic!("food was never consumed");
}

#[test]
fn river_blocks_neighbors_and_food_except_on_the_bridge() {
    let mut config = config();
    config.agents.count = 2;
    config.food.initial_density = 0.0;
    let mut sim = Simulation::new(config, Some(3));
    sim.grid.set_river(true);
    let viewer = sim.agents[0].id;
    for (row, visible) in [(1, false), (15, true)] {
        sim.agents[0].position = Position::new(29, row);
        sim.agents[1].position = Position::new(30, row);
        sim.grid.set_food(30, row, true);
        let perception = sim.perception_of(viewer).unwrap();
        assert_eq!(!perception.neighbors.is_empty(), visible);
        assert_eq!(!perception.adjacent_food.is_empty(), visible);
    }
}

#[test]
fn spatial_queries_preserve_distance_and_agent_order() {
    let mut sim = Simulation::new(config(), Some(3));
    for _ in 0..8 {
        for viewer in &sim.agents {
            let neighbors: Vec<_> = sim
                .neighborhood(viewer.id)
                .iter()
                .map(|neighbor| neighbor.id)
                .collect();
            let expected: Vec<_> = sim
                .agents
                .iter()
                .filter(|other| {
                    viewer.id != other.id && policy::in_range(viewer.position, other.position)
                })
                .map(|other| other.id)
                .collect();
            assert_eq!(neighbors, expected);
        }
        sim.step();
    }
}

#[test]
fn parents_are_adjacent_after_movement_and_traits_are_binary() {
    let mut sim = Simulation::new(config(), Some(3));
    let mut births = 0;
    for _ in 0..500 {
        let metrics = sim.step();
        for event in sim.events_drain() {
            if let Event::Birth {
                parent,
                other_parent,
                ..
            } = event
            {
                let first = sim.agent(parent).unwrap();
                let second = sim.agent(other_parent).unwrap();
                assert!(policy::adjacent(first.position, second.position));
                births += 1;
            }
        }
        for (kind, count) in AgentTrait::ALL
            .into_iter()
            .zip(metrics.population_by_trait.as_array())
        {
            assert_eq!(
                count as usize,
                sim.agents
                    .iter()
                    .filter(|agent| agent.has_trait(kind))
                    .count()
            );
        }
    }
    assert!(births > 0);
}
