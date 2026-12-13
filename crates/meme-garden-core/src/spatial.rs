use crate::{policy::PERCEPTION_RADIUS, Agent, Position};
use smallvec::SmallVec;

pub(crate) struct SpatialIndex {
    columns: usize,
    rows: usize,
    buckets: Vec<SmallVec<[usize; 4]>>,
}

impl SpatialIndex {
    pub fn new(width: u32, height: u32, agents: &[Agent]) -> Self {
        let columns = width.div_ceil(PERCEPTION_RADIUS as u32) as usize;
        let rows = height.div_ceil(PERCEPTION_RADIUS as u32) as usize;
        let mut index = Self {
            columns,
            rows,
            buckets: vec![SmallVec::new(); columns * rows],
        };
        for (slot, agent) in agents.iter().enumerate().filter(|(_, agent)| agent.alive) {
            let col = (agent.position.x / PERCEPTION_RADIUS) as usize;
            let row = (agent.position.y / PERCEPTION_RADIUS) as usize;
            index.buckets[row * columns + col].push(slot);
        }
        index
    }

    pub fn candidates(&self, position: Position, radius: i32) -> SmallVec<[usize; 16]> {
        let bounds = |coordinate: i32, limit: usize| {
            ((coordinate - radius).max(0) / PERCEPTION_RADIUS) as usize
                ..=(((coordinate + radius) / PERCEPTION_RADIUS) as usize).min(limit - 1)
        };
        let mut result = SmallVec::<[usize; 16]>::new();
        for row in bounds(position.y, self.rows) {
            for col in bounds(position.x, self.columns) {
                result.extend_from_slice(&self.buckets[row * self.columns + col]);
            }
        }
        result.sort_unstable();
        result
    }
}
