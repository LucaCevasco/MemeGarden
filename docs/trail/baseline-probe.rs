// 2x2 ablation: meme behavior (strength) on/off x cognitive cost asymmetric/equal. Mutation off in all cells.
use meme_garden_core::{SimConfig, Simulation};
fn neuter(sim: &mut Simulation, behavior: bool, equal_cost: bool) {
    for a in sim.agents.iter_mut() { for m in a.inventory.iter_mut() {
        if !behavior { m.strength = 0.0; }
        if equal_cost { m.cognitive_cost = 0.025; }
    } }
}
fn run(preset: &str, seed: u64, behavior: bool, equal_cost: bool) -> (f32, f32, u32) {
    let mut cfg = SimConfig::from_path(format!("/Users/lucacevasco/code/MemeGarden/configs/presets/{preset}.toml")).unwrap();
    cfg.run.cluster_snapshot_every = 0;
    cfg.mutation.strength_jitter_max = 0.0; cfg.mutation.enum_swap_probability = 0.0;
    let mut sim = Simulation::new(cfg, Some(seed));
    let mut last = None;
    for _ in 0..1000 { neuter(&mut sim, behavior, equal_cost); last = Some(sim.step()); sim.events_drain(); }
    let m = last.unwrap();
    (m.meme_prevalence_by_kind.cooperative, m.meme_prevalence_by_kind.aggressive, m.alive)
}
fn main() {
    let n = 100;
    for preset in ["cooperation-vs-selfish-low", "cooperation-vs-selfish-mid"] {
        for (behavior, equal_cost) in [(true,false),(true,true),(false,false),(false,true)] {
            let (mut cw, mut aw, mut tie, mut col) = (0, 0, 0, 0);
            for seed in 1..=n { let (c, a, alive) = run(preset, seed, behavior, equal_cost);
                if alive == 0 { col += 1 } else if c > a { cw += 1 } else if a > c { aw += 1 } else { tie += 1 } }
            let p = cw as f64 / n as f64; let ci = 1.96 * (p*(1.0-p)/n as f64).sqrt();
            println!("{preset:28} behavior={behavior:5} equal_cost={equal_cost:5} coop={cw:3} agg={aw:3} tie={tie:2} collapse={col:2}  coop_rate={:.2}±{:.2}", p, ci);
        }
    }
}
