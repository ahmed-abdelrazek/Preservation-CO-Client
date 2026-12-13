//! One click-to-pick-up intent, cancelled by changes of movement context.
use sandbox_net::movement::Snapshot;
use std::time::{Duration, Instant};
#[derive(Clone, Copy)]
pub struct Intent {
    pub identity: u32,
    position: [u16; 2],
    map: u32,
    epoch: u64,
    since: Instant,
}
pub use crate::enums::pickup::State;
impl Intent {
    pub fn new(identity: u32, position: [u16; 2], movement: Snapshot) -> Self {
        Self {
            identity,
            position,
            map: movement.location.map,
            epoch: movement.epoch,
            since: Instant::now(),
        }
    }
    pub fn poll(&self, movement: Snapshot, item: Option<[u16; 2]>, presented: [f32; 2]) -> State {
        if movement.location.map != self.map
            || movement.epoch != self.epoch
            || item != Some(self.position)
            || self.since.elapsed() > Duration::from_secs(30)
        {
            State::Cancelled
        } else if movement.destination() == self.position
            && movement.step.is_none()
            && presented
                .iter()
                .zip(self.position)
                .all(|(a, b)| (*a - f32::from(b)).abs() < 0.0001)
        {
            State::Ready
        } else {
            State::Waiting
        }
    }
}
#[cfg(test)]
#[path = "tests/pickup.rs"]
mod tests;
