use crate::{rng::SimRng, Position};

#[derive(Debug, Clone)]
pub struct Grid {
    pub width: u32,
    pub height: u32,
    food: Vec<bool>,
    fertile_west: Option<bool>,
    pub crossings: u64,
}

impl Grid {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            food: vec![false; (width * height) as usize],
            fertile_west: None,
            crossings: 0,
        }
    }

    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y as u32 * self.width + x as u32) as usize
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.width && (y as u32) < self.height
    }

    pub fn has_food(&self, x: i32, y: i32) -> bool {
        self.in_bounds(x, y) && self.food[self.idx(x, y)]
    }

    pub fn set_food(&mut self, x: i32, y: i32, v: bool) {
        let i = self.idx(x, y);
        self.food[i] = v;
    }

    pub fn food_count(&self) -> u32 {
        self.food.iter().filter(|f| **f).count() as u32
    }

    pub fn set_river(&mut self, fertile_west: bool) {
        self.fertile_west = Some(fertile_west);
    }

    pub fn fertile_bank(&self) -> Option<bool> {
        self.fertile_west
    }

    fn west(&self, position: Position) -> bool {
        position.x < (self.width / 2) as i32
    }

    pub fn connected(&self, from: Position, to: Position) -> bool {
        let bridge = |row: i32| (row - (self.height / 2) as i32).abs() <= 1;
        self.fertile_west.is_none()
            || self.west(from) == self.west(to)
            || (bridge(from.y) && bridge(to.y))
    }

    pub(crate) fn try_move(&mut self, from: &mut Position, to: Position) -> bool {
        if !self.in_bounds(to.x, to.y) || !self.connected(*from, to) {
            return false;
        }
        if self.fertile_west.is_some() && self.west(*from) != self.west(to) {
            self.crossings += 1;
        }
        *from = to;
        true
    }

    pub(crate) fn regrow(&mut self, rate: f32, rng: &mut SimRng) {
        if rate <= 0.0 {
            return;
        }
        for (index, food) in self.food.iter_mut().enumerate() {
            if *food {
                continue;
            }
            let chance = if let Some(west) = self.fertile_west {
                let column = index as u32 % self.width;
                let row = index as u32 / self.width;
                let center = if west {
                    self.width / 4
                } else {
                    self.width * 3 / 4
                };
                if column.abs_diff(center) <= self.width / 8
                    && row.abs_diff(self.height / 2) <= self.height / 4
                {
                    rate * 6.0
                } else {
                    rate * 0.25
                }
            } else {
                rate
            };
            *food = rng.gen_bool(chance);
        }
    }
}
