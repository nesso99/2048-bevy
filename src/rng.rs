//! Runtime random source for spawns.

use crate::logic::SpawnRandom;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct GameRng(u64);

impl GameRng {
    pub fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.0
    }
}

impl SpawnRandom for GameRng {
    fn roll_unit(&mut self) -> f64 {
        (self.next() as f64) / (u64::MAX as f64)
    }

    fn pick_empty_index(&mut self, empty_count: usize) -> usize {
        (self.next() as usize) % empty_count.max(1)
    }
}
