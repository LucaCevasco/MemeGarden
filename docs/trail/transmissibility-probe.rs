use meme_garden_core::{SimConfig, Simulation};
fn main() {
    let base = SimConfig::from_path("/Users/lucacevasco/code/MemeGarden-novelty/configs/presets/cooperation-vs-selfish-low.toml").unwrap();
    for cost in [0.0f32, 0.05, 0.2] {
        let (mut sum, mut n, mut muts) = (0.0f32, 0, 0u64);
        let mut alive = 0;
        for seed in 1..=24 {
            let mut cfg = base.clone();
            cfg.cognition.contagion_cost = cost;
            cfg.mutation.transmissibility_jitter_max = 0.1; cfg.transmission.superinfection = 0.5;
            cfg.run.cluster_snapshot_every = 0;
            let mut sim = Simulation::new(cfg, Some(seed));
            for a in sim.agents.iter_mut() { for m in a.inventory.iter_mut() { m.mutation_rate = 0.3; } }
            let mut last = None;
            for _ in 0..4000 { last = Some(sim.step()); muts += sim.events_drain().iter().filter(|e| matches!(e, meme_garden_core::Event::Mutation{..})).count() as u64; }
            alive += last.unwrap().alive;
            for a in &sim.agents { for m in &a.inventory { sum += m.transmissibility; n += 1; } }
        }
        println!("contagion_cost={cost:<5} mean transmissibility of all living memes = {:.3} (n={n}), mutations/run={}, mean alive={}", sum / n.max(1) as f32, muts/24, alive/24);
    }
}
