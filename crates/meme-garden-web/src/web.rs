use std::collections::{BTreeMap, VecDeque};

use meme_garden_core::{Agent, LineageId, MemeId, SimConfig, Simulation};
use serde::Serialize;

use crate::archive::{Archive, Point};

const PRESETS: [&str; 5] = [
    include_str!("../../../configs/presets/cooperation-vs-selfish-low.toml"),
    include_str!("../../../configs/presets/cooperation-vs-selfish-mid.toml"),
    include_str!("../../../configs/presets/cooperation-vs-selfish-high.toml"),
    include_str!("../../../configs/presets/parasitic-memes.toml"),
    include_str!("../../../configs/presets/no-memes.toml"),
];
const LIMIT: u64 = 8000;

#[derive(Clone)]
struct World {
    sim: Simulation,
    archive: Archive,
}

#[derive(Serialize)]
struct View<'world> {
    fertile_west: Option<bool>,
    crossings: u64,
    width: u32,
    height: u32,
    food: Vec<u32>,
    max_energy: f32,
    agents: &'world [Agent],
    variants: &'world BTreeMap<MemeId, LineageId>,
    teachers: &'world BTreeMap<MemeId, u32>,
    last_rules: &'world BTreeMap<u32, LineageId>,
    links: &'world [(u64, u32, u32, &'static str)],
    history: Vec<&'world Point>,
    now: &'world Point,
}

impl World {
    fn new(config: SimConfig) -> Self {
        let sim = Simulation::new(config, None);
        let mut archive = Archive::default();
        archive.observe(&sim, &[]);
        Self { sim, archive }
    }

    fn advance(&mut self) {
        self.sim.step();
        let events = self.sim.events_drain();
        self.archive.observe(&self.sim, &events);
    }

    fn view(&self) -> View<'_> {
        let grid = &self.sim.grid;
        let food = (0..grid.width * grid.height)
            .filter(|idx| grid.has_food((idx % grid.width) as i32, (idx / grid.width) as i32))
            .collect();
        let history = &self.archive.history;
        let mut samples: Vec<_> = history[..history.len() - 1]
            .iter()
            .step_by(history.len().div_ceil(400))
            .collect();
        let now = history.last().unwrap();
        samples.push(now);
        View {
            fertile_west: grid.fertile_bank(),
            crossings: grid.crossings,
            width: grid.width,
            height: grid.height,
            food,
            max_energy: self.sim.config.agents.max_energy,
            agents: &self.sim.agents,
            variants: &self.archive.copies,
            teachers: &self.archive.teachers,
            last_rules: &self.archive.last_rules,
            links: &self.archive.links,
            history: samples,
            now,
        }
    }
}

struct Experiment {
    start: u64,
    kind: String,
    world: World,
}

impl Experiment {
    fn advance(&mut self, base: &SimConfig) {
        let elapsed = self.world.sim.tick - self.start;
        let sim = &mut self.world.sim;
        match self.kind.as_str() {
            "innovation" => sim.innovate_from_experience(),
            "river" => sim.grid.set_river((elapsed / 100) % 2 == 0),
            "drought" => sim.config.food.regrowth_rate = base.food.regrowth_rate * 0.5,
            "vertical" => {
                sim.config.transmission.base_rate = 0.0;
                sim.config.transmission.prestige_boost = 0.0;
            }
            "reward" => {
                sim.config.sharing.recipient_multiplier = base.sharing.recipient_multiplier * 2.0
            }
            "seasons" => {
                let factor = if (elapsed / 100) % 2 == 0 { 0.25 } else { 1.75 };
                sim.config.food.regrowth_rate = base.food.regrowth_rate * factor;
            }
            _ => {}
        }
        self.world.advance();
    }
}

#[derive(Serialize)]
struct Frame<'world> {
    base: View<'world>,
    alternate: Option<View<'world>>,
    fork: Option<u64>,
    limit: u64,
    landmarks: &'world [(u64, String)],
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub struct Microscope {
    world: World,
    checkpoints: VecDeque<World>,
    experiment: Option<Experiment>,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
impl Microscope {
    #[cfg_attr(
        target_arch = "wasm32",
        wasm_bindgen::prelude::wasm_bindgen(constructor)
    )]
    pub fn new(preset: usize, seed: u32) -> Self {
        let mut config =
            SimConfig::from_toml_str(PRESETS.get(preset).unwrap_or(&PRESETS[0])).unwrap();
        config.run.seed = seed.into();
        Self {
            world: World::new(config),
            checkpoints: VecDeque::new(),
            experiment: None,
        }
    }

    pub fn step(&mut self, count: u32) {
        let goal = (self.world.sim.tick + u64::from(count)).min(LIMIT);
        while self.world.sim.tick < goal {
            if let Some(experiment) = &mut self.experiment {
                experiment.advance(self.world.sim.config());
            }
            self.world.advance();
            if self.world.sim.tick % 250 == 0 {
                if self.checkpoints.len() == 4 {
                    self.checkpoints.pop_front();
                }
                self.checkpoints.push_back(self.world.clone());
            }
        }
    }

    pub fn seek(&mut self, tick: u32) {
        let goal = u64::from(tick).min(LIMIT);
        if goal < self.world.sim.tick {
            let experiment = self.experiment.take().filter(|arm| goal >= arm.start);
            let restore = experiment.as_ref().map_or(goal, |arm| arm.start);
            self.checkpoints.retain(|world| world.sim.tick <= restore);
            self.world = self
                .checkpoints
                .back()
                .cloned()
                .unwrap_or_else(|| World::new(self.world.sim.config().clone()));
            if let Some(arm) = experiment {
                self.step((arm.start - self.world.sim.tick) as u32);
                self.fork(&arm.kind);
            }
        }
        self.step((goal - self.world.sim.tick) as u32);
    }

    pub fn fork(&mut self, kind: &str) {
        self.experiment = (!kind.is_empty()).then(|| Experiment {
            start: self.world.sim.tick,
            kind: kind.into(),
            world: self.world.clone(),
        });
        if let Some(arm) = self.experiment.as_mut().filter(|arm| arm.kind == "river") {
            arm.world.sim.grid.set_river(true);
        }
    }

    pub fn frame(&self) -> String {
        serde_json::to_string(&Frame {
            base: self.world.view(),
            alternate: self.experiment.as_ref().map(|arm| arm.world.view()),
            fork: self.experiment.as_ref().map(|arm| arm.start),
            limit: LIMIT,
            landmarks: &self.world.archive.landmarks,
        })
        .unwrap()
    }

    pub fn tree(&self, alternate: bool) -> String {
        serde_json::to_string(&self.archive(alternate).branches).unwrap()
    }

    pub fn story(&self, alternate: bool, id: u32) -> String {
        serde_json::to_string(&self.archive(alternate).stories.get(&id)).unwrap()
    }
}

impl Microscope {
    fn archive(&self, alternate: bool) -> &Archive {
        &self
            .experiment
            .as_ref()
            .filter(|_| alternate)
            .map_or(&self.world, |arm| &arm.world)
            .archive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewind_restores_maps_decisions_and_complete_family_graph() {
        let mut scope = Microscope::new(3, 3);
        scope.step(320);
        let story = scope.story(false, 3);
        let events: Vec<(u64, String)> = serde_json::from_str(&story).unwrap();
        assert!(!events.is_empty() && events.len() <= 6);
        assert!(events.windows(2).all(|pair| pair[0].0 >= pair[1].0));
        let expected = (scope.frame(), scope.tree(false));
        let branches = &scope.world.archive.branches;
        assert!(branches.values().any(|branch| branch.parents.len() == 2));
        assert!(branches.values().any(|branch| branch.extinct.is_some()));
        for branch in branches.values() {
            assert!(branch
                .parents
                .iter()
                .all(|id| branches[id].born <= branch.born));
            assert!(branch.carriers <= branch.peak);
            assert_eq!(branch.carriers == 0, branch.extinct.is_some());
        }
        for tick in [260, 0] {
            scope.seek(tick);
            scope.seek(320);
            assert_eq!(scope.story(false, 3), story);
            assert_eq!((scope.frame(), scope.tree(false)), expected);
        }
        assert_eq!(Microscope::new(4, 3).tree(false), "{}");
    }

    #[test]
    fn river_changes_banks_and_replays_migrations() {
        let mut scope = Microscope::new(0, 42);
        scope.fork("river");
        scope.step(100);
        assert_eq!(
            scope
                .experiment
                .as_ref()
                .unwrap()
                .world
                .sim
                .grid
                .fertile_bank(),
            Some(true)
        );
        scope.step(80);
        let grid = &scope.experiment.as_ref().unwrap().world.sim.grid;
        assert_eq!(grid.fertile_bank(), Some(false));
        assert!(grid.crossings > 0);
        let before = scope.frame();
        scope.seek(0);
        scope.step(180);
        assert_eq!(scope.frame(), before);
    }

    #[test]
    fn branching_does_not_change_the_control_or_its_rng() {
        let mut scope = Microscope::new(0, 42);
        scope.step(20);
        scope.fork("vertical");
        scope.step(32);
        let expected = scope.frame();
        let arm = &scope.experiment.as_ref().unwrap().world;
        assert!(arm.archive.history[21..]
            .iter()
            .all(|point| point.spreads == 0));
        assert!(scope.world.archive.history[21..]
            .iter()
            .any(|point| point.spreads != 0));
        scope.seek(40);
        scope.step(12);
        assert_eq!(scope.frame(), expected);
        scope.seek(19);
        assert!(scope.experiment.is_none());
        let mut control = Microscope::new(0, 42);
        control.step(52);
        scope.step(33);
        assert_eq!(scope.frame(), control.frame());
    }
}
