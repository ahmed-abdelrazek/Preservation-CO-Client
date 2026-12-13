//! Original loginFlash.swf sprite 11: one 27-frame opening at 30 Hz.
use std::time::Duration;
pub const FRAMES: usize = 27;
#[derive(Default)]
pub struct Playback {
    started: Option<Duration>,
    final_presented: bool,
}
impl Playback {
    pub fn frame(&self, now: Duration) -> usize {
        self.started.map_or(1, |start| {
            (now.saturating_sub(start).as_nanos() * 30 / 1_000_000_000).min((FRAMES - 1) as u128)
                as usize
                + 1
        })
    }
    pub fn presented(&mut self, now: Duration) {
        self.started.get_or_insert(now);
        if self.frame(now) == FRAMES {
            self.final_presented = true;
        }
    }
    pub fn finished(&self, now: Duration) -> bool {
        self.final_presented
            && self
                .started
                .is_some_and(|start| now.saturating_sub(start) >= Duration::from_millis(900))
    }
}
#[cfg(test)]
#[path = "tests/login_intro.rs"]
mod tests;
