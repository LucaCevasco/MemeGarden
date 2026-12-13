use meme_garden_core::{SimConfig, Simulation};

#[no_mangle]
pub extern "C" fn fingerprint() -> i64 {
    let mut hash = 0xcbf29ce484222325u64;
    for (seed, preset, innovate) in [
        (
            3,
            include_str!("../configs/presets/cooperation-vs-selfish-low.toml"),
            false,
        ),
        (
            42,
            include_str!("../configs/presets/parasitic-memes.toml"),
            false,
        ),
        (42, include_str!("../configs/presets/no-memes.toml"), true),
    ] {
        let mut simulation = Simulation::new(SimConfig::from_toml_str(preset).unwrap(), Some(seed));
        for _ in 0..300 {
            if innovate {
                simulation.innovate_from_experience();
            }
            simulation.step();
            for byte in format!("{:?}", simulation.events_drain()).bytes() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
    }
    hash as i64
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("{}", fingerprint());
}
