use std::collections::BTreeSet;

use meme_garden_core::*;

fn cfg() -> SimConfig {
    SimConfig::from_toml_str(include_str!(
        "../../../configs/presets/parasitic-memes.toml"
    ))
    .unwrap()
}

#[test]
fn per_tick_counters_match_the_event_stream() {
    let mut sim = Simulation::new(cfg(), Some(5));
    let (mut mutations_seen, mut recombinations_seen) = (0, 0);
    for _ in 0..400 {
        let m = sim.step();
        let events = sim.events_drain();
        let count = |pred: fn(&Event) -> bool| events.iter().filter(|e| pred(e)).count() as u32;
        let mutations = count(|e| matches!(e, Event::Mutation { .. }));
        let transmissions = count(|e| matches!(e, Event::Transmission { .. }));
        let births = count(|e| matches!(e, Event::Birth { .. }));
        assert_eq!(m.mutations_this_tick, mutations, "tick {}", m.tick);
        assert_eq!(m.transmissions_this_tick, transmissions, "tick {}", m.tick);
        assert_eq!(m.births_this_tick, births, "tick {}", m.tick);
        mutations_seen += mutations;
        recombinations_seen += count(|e| matches!(e, Event::Recombination { .. }));
    }
    assert!(mutations_seen > 0 && recombinations_seen > 0);
}

#[test]
fn birth_lists_exactly_the_memes_the_child_holds() {
    let mut sim = Simulation::new(cfg(), Some(6));
    let mut births_with_memes = 0;
    for _ in 0..400 {
        sim.step();
        for e in sim.events_drain() {
            if let Event::Birth {
                child, inherited, ..
            } = e
            {
                let kid = sim.agents.iter().find(|a| a.id == child).unwrap();
                let held: BTreeSet<MemeId> = kid.inventory.iter().map(|m| m.id).collect();
                let listed: BTreeSet<MemeId> = inherited.into_iter().collect();
                assert_eq!(listed, held, "birth of {child:?}");
                births_with_memes += usize::from(!held.is_empty());
            }
        }
    }
    assert!(births_with_memes > 0);
}
