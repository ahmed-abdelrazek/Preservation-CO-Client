//! One click-to-pick-up intent, cancelled by changes of movement context.
use sandbox_net::movement::Snapshot;
use std::time::{Duration, Instant};
#[derive(Clone, Copy)]
pub struct Intent<T> {
    pub target: T,
    map: u32,
    epoch: u64,
    since: Instant,
}
pub use crate::enums::pickup::State;
pub trait Destination: Copy + Eq {
    fn position(self) -> [u16; 2];
}
impl Destination for sandbox_net::ground::Target {
    fn position(self) -> [u16; 2] {
        self.position
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Booth {
    pub identity: u32,
    pub tile: [u16; 2],
}
impl Destination for Booth {
    fn position(self) -> [u16; 2] {
        self.tile
    }
}
impl<T: Destination> Intent<T> {
    pub fn new(target: T, movement: Snapshot) -> Self {
        Self {
            target,
            map: movement.location.map,
            epoch: movement.epoch,
            since: Instant::now(),
        }
    }
    pub fn poll(&self, movement: Snapshot, item: Option<T>, presented: [f32; 2]) -> State {
        if movement.location.map != self.map
            || movement.epoch != self.epoch
            || item != Some(self.target)
            || self.since.elapsed() > Duration::from_secs(30)
        {
            State::Cancelled
        } else if movement.destination() == self.target.position()
            && movement.step.is_none()
            && presented
                .iter()
                .zip(self.target.position())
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
