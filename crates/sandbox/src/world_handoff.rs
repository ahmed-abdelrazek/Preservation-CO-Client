//! The world is not interactive until warmed GPU work and a full loading frame complete.
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
pub struct Handoff {
    pub requires_loading_frame: bool,
    pub animations_warmed: bool,
    pub passes: usize,
    pub fence: Option<Arc<AtomicBool>>,
    pub bar_presented: bool,
    pub transfer_presented: bool,
    pub revision: Option<u64>,
    pub last_draw: Option<Instant>,
    pub started: Instant,
}
impl Default for Handoff {
    fn default() -> Self {
        Self {
            requires_loading_frame: true,
            animations_warmed: false,
            passes: 0,
            fence: None,
            bar_presented: false,
            transfer_presented: false,
            revision: None,
            last_draw: None,
            started: Instant::now(),
        }
    }
}
impl Handoff {
    pub fn gpu_ready(&self) -> bool {
        self.fence
            .as_ref()
            .is_some_and(|f| f.load(Ordering::Acquire))
    }
    pub fn ready(&self) -> bool {
        self.passes >= self.required_passes()
            && self.gpu_ready()
            && if self.requires_loading_frame {
                self.bar_presented
            } else {
                self.transfer_presented
            }
    }
    pub fn required_passes(&self) -> usize {
        if self.animations_warmed {
            1
        } else {
            crate::action::Action::ALL.len()
        }
    }
    pub fn invalidate(&mut self) {
        self.passes = 0;
        self.fence = None;
        self.bar_presented = false;
    }
}
#[cfg(test)]
#[path = "tests/world_handoff.rs"]
mod tests;
