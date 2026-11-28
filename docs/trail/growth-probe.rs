use meme_garden_core::{SimConfig, Simulation};
use std::time::Instant;
fn main() {
    let mut cfg = SimConfig::from_path("/Users/lucacevasco/code/MemeGarden-novelty/configs/presets/cooperation-vs-selfish-low.toml").unwrap();
    cfg.run.cluster_snapshot_every = 0;
    let mut sim = Simulation::new(cfg, Some(1));
    let t = Instant::now();
    for tick in 1..=5000 { let m = sim.step(); sim.events_drain();
        if tick % 1000 == 0 { println!("tick {tick}: alive={} agents_vec={} lineage_nodes={} elapsed={:?}", m.alive, sim.agents.len(), sim.lineage.nodes().len(), t.elapsed()); } }
}
