//! Entrance checks run between committed steps, independently of redraws.
use crate::{Result, movement::Snapshot};
use std::time::Instant;
#[derive(Default)]
pub struct Portals {
    epoch: Option<u64>,
    map: Option<u32>,
    points: Vec<[u16; 2]>,
    latched: bool,
}
impl Portals {
    pub fn configure(&mut self, state: Snapshot, points: Vec<[u16; 2]>) -> Result<()> {
        if points.len() > 4096 {
            return Err("Too many portal entrances".into());
        }
        self.epoch = Some(state.epoch);
        self.map = Some(state.location.map);
        self.points = points;
        self.latched = self.near(state).is_some();
        Ok(())
    }
    fn near(&self, state: Snapshot) -> Option<[u16; 2]> {
        self.points
            .iter()
            .copied()
            .find(|p| p[0].abs_diff(state.location.x) <= 1 && p[1].abs_diff(state.location.y) <= 1)
    }
    pub fn poll(&mut self, state: Snapshot, now: Instant) -> Option<[u16; 2]> {
        if self.map != Some(state.location.map) {
            return None;
        }
        if self.epoch != Some(state.epoch) {
            self.epoch = Some(state.epoch);
            self.latched = self.near(state).is_some();
            return None;
        }
        if state
            .step
            .is_some_and(|s| now.saturating_duration_since(s.started) < s.duration)
        {
            return None;
        }
        let entrance = self.near(state);
        let fire = entrance.is_some() && !self.latched;
        self.latched = entrance.is_some();
        entrance.filter(|_| fire)
    }
}
#[cfg(test)]
#[path = "tests/portals.rs"]
mod tests;
