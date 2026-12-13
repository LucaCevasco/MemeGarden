use std::collections::{BTreeMap, VecDeque};

use meme_garden_core::{
    policy::DecisionSource, Event, LineageId, Meme, MemeId, MemeKind, Simulation,
};
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Branch {
    pub id: LineageId,
    pub parents: Vec<LineageId>,
    pub born: u64,
    pub origin: String,
    pub rule: String,
    pub meme: Meme,
    pub carriers: u32,
    pub peak: u32,
    pub extinct: Option<u64>,
    pub shares: u32,
    pub attacks: u32,
}

#[derive(Clone, Serialize, Default)]
pub struct Point {
    pub tick: u64,
    pub population: usize,
    pub cooperative: usize,
    pub aggressive: usize,
    pub shares: u32,
    pub attacks: u32,
    pub spreads: u32,
    pub mutations: u32,
    pub diversity: usize,
    pub transmissibility: Option<f32>,
}

#[derive(Clone, Default)]
pub struct Archive {
    pub branches: BTreeMap<LineageId, Branch>,
    pub history: Vec<Point>,
    pub landmarks: Vec<(u64, String)>,
    pub links: Vec<(u64, u32, u32, &'static str)>,
    pub copies: BTreeMap<MemeId, LineageId>,
    pub teachers: BTreeMap<MemeId, u32>,
    pub last_rules: BTreeMap<u32, LineageId>,
    pub stories: BTreeMap<u32, VecDeque<(u64, String)>>,
    active: Vec<LineageId>,
}

impl Archive {
    fn remember(&mut self, agent: u32, tick: u64, event: String) {
        let recent = self.stories.entry(agent).or_default();
        recent.push_front((tick, event));
        recent.truncate(6);
    }

    fn register(&mut self, sim: &Simulation, meme: &Meme, origin: String) {
        let node = sim.lineage.get(meme.lineage_id).unwrap();
        let parents: Vec<_> = node
            .parents
            .iter()
            .map(|id| sim.lineage.get(*id).unwrap().variant)
            .collect();
        self.branches.entry(node.variant).or_insert_with(|| Branch {
            id: node.variant,
            parents,
            born: sim.tick,
            origin,
            rule: meme.describe(),
            meme: meme.clone(),
            carriers: 0,
            peak: 0,
            extinct: Some(sim.tick),
            shares: 0,
            attacks: 0,
        });
    }

    pub fn observe(&mut self, sim: &Simulation, events: &[Event]) {
        let tick = sim.tick;
        let mut point = Point {
            tick,
            population: sim.agents.len(),
            ..Point::default()
        };
        self.links.retain(|link| tick - link.0 < 5);
        for event in events {
            match event {
                Event::Innovation { agent, variant, .. } => {
                    self.register(sim, variant, "Innovation".into());
                    self.copies.insert(variant.id, variant.lineage_id);
                    self.remember(
                        agent.0,
                        tick,
                        format!("Invented variant #{}", variant.lineage_id.0),
                    );
                }
                Event::Mutation { variant, field, .. } => {
                    self.register(sim, variant, format!("Mutation · {field:?}"));
                    point.mutations += 1;
                }
                Event::Recombination { variant, .. } => {
                    self.register(sim, variant, "Fusion".into());
                    self.copies.insert(variant.id, variant.lineage_id);
                }
                Event::Share {
                    from,
                    to,
                    decision,
                    given,
                    received,
                    ..
                } => {
                    self.remember(from.0, tick, format!("Gave {given:.1} energy to #{}", to.0));
                    self.remember(
                        to.0,
                        tick,
                        format!("Received {received:.1} energy from #{}", from.0),
                    );
                    if let DecisionSource::Meme(id) = decision.source {
                        if let Some(branch) = self
                            .copies
                            .get(&id)
                            .and_then(|key| self.branches.get_mut(key))
                        {
                            branch.shares += 1;
                        }
                    }
                    point.shares += 1;
                    self.links.push((tick, from.0, to.0, "share"));
                }
                Event::Attack {
                    attacker,
                    victim,
                    decision,
                    stolen,
                    ..
                } => {
                    self.remember(
                        attacker.0,
                        tick,
                        format!("Took {stolen:.1} energy from #{}", victim.0),
                    );
                    self.remember(victim.0, tick, format!("Attacked by #{}", attacker.0));
                    if let DecisionSource::Meme(id) = decision.source {
                        if let Some(branch) = self
                            .copies
                            .get(&id)
                            .and_then(|key| self.branches.get_mut(key))
                        {
                            branch.attacks += 1;
                        }
                    }
                    point.attacks += 1;
                    self.links.push((tick, attacker.0, victim.0, "attack"));
                }
                Event::Transmission { from, to, meme, .. } => {
                    self.remember(from.0, tick, format!("Passed a rule to #{}", to.0));
                    self.remember(to.0, tick, format!("Learned from #{}", from.0));
                    self.teachers.insert(*meme, from.0);
                    point.spreads += 1;
                    self.links.push((tick, from.0, to.0, "spread"));
                }
                Event::Birth {
                    child,
                    parent,
                    other_parent,
                    ..
                } => {
                    self.remember(
                        child.0,
                        tick,
                        format!("Born to #{} and #{}", parent.0, other_parent.0),
                    );
                    for adult in [parent, other_parent] {
                        self.remember(adult.0, tick, format!("Had child #{}", child.0));
                    }
                }
                Event::Death { agent, cause, .. } => {
                    self.remember(agent.0, tick, format!("Died · {cause:?}"))
                }
                Event::MemeReplaced { .. }
                | Event::MemeForgotten { .. }
                | Event::Extinction { .. }
                | Event::Header { .. }
                | Event::Tick(_)
                | Event::ClusterSnapshot { .. } => {}
            }
        }
        for id in self.active.drain(..) {
            let branch = self.branches.get_mut(&id).unwrap();
            branch.carriers = 0;
            branch.extinct = Some(tick);
        }
        let mut total = 0.0;
        let previous = std::mem::take(&mut self.copies);
        self.last_rules.clear();
        for agent in &sim.agents {
            if let Some(DecisionSource::Meme(id)) =
                agent.last_decision.map(|decision| decision.source)
            {
                if let Some(variant) = previous.get(&id) {
                    self.last_rules.insert(agent.id.0, *variant);
                }
            }
            point.cooperative += usize::from(agent.has_kind(MemeKind::Cooperative));
            point.aggressive += usize::from(agent.has_kind(MemeKind::Aggressive));
            for meme in &agent.inventory {
                if tick == 0 {
                    self.register(sim, meme, "Founder".into());
                }
                let id = sim.lineage.get(meme.lineage_id).unwrap().variant;
                self.copies.insert(meme.id, id);
                total += meme.transmissibility;
                let branch = self
                    .branches
                    .get_mut(&id)
                    .expect("an acquired variant has a birth record");
                if branch.carriers == 0 {
                    self.active.push(id);
                }
                branch.carriers += 1;
                branch.peak = branch.peak.max(branch.carriers);
                branch.extinct = None;
            }
        }
        self.teachers.retain(|id, _| self.copies.contains_key(id));
        point.diversity = self.active.len();
        if !self.copies.is_empty() {
            point.transmissibility = Some(total / self.copies.len() as f32);
        }
        if let Some(last) = self.history.last() {
            let mut mark = |message: &str| self.landmarks.push((tick, message.to_string()));
            if point.population == 0 && last.population > 0 {
                mark("Population collapsed");
            }
            let threshold = sim.config.agents.count as usize * 3 / 5;
            if point.population <= threshold && last.population > threshold {
                mark("Population fell 40% below founding size");
            }
            if point.cooperative > 0 && last.cooperative == 0 {
                mark("Cooperation reappeared");
            }
            if point.aggressive > 0 && last.aggressive == 0 {
                mark("Aggression reappeared");
            }
            if point.cooperative == 0 && last.cooperative > 0 {
                mark("Last cooperative carrier lost");
            }
            if point.aggressive == 0 && last.aggressive > 0 {
                mark("Last aggressive carrier lost");
            }
            if point.mutations > 0 && !self.history.iter().any(|prev| prev.mutations > 0) {
                mark("First mutation");
            }
            if point.population > 0 {
                if point.cooperative * 4 >= point.population * 3
                    && last.cooperative * 4 < last.population * 3
                {
                    mark("Cooperation reached 75%");
                }
                if point.aggressive * 4 >= point.population * 3
                    && last.aggressive * 4 < last.population * 3
                {
                    mark("Aggression reached 75%");
                }
            }
        } else {
            self.landmarks.push((tick, "Founding population".into()));
        }
        self.history.push(point);
    }
}
