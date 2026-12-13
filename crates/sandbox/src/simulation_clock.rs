use std::time::Duration;

pub const STEP: Duration = Duration::from_millis(10);
pub const MAX_GAP: Duration = Duration::from_secs(1);

/// Fixed simulation time with a bounded catch-up policy. A suspended window
/// resets its remainder; ordinary stalls up to one second retain elapsed time.
#[derive(Default)]
pub struct SimulationClock {
    remainder: Duration,
    elapsed: Duration,
}
impl SimulationClock {
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        if elapsed > MAX_GAP {
            self.reset();
            return 0;
        }
        self.remainder += elapsed;
        let steps = (self.remainder.as_nanos() / STEP.as_nanos()) as u32;
        self.remainder -= STEP * steps;
        self.elapsed += STEP * steps;
        steps
    }
    pub fn reset(&mut self) {
        self.remainder = Duration::ZERO;
    }
    pub fn alpha(&self) -> f32 {
        self.remainder.as_secs_f32() / STEP.as_secs_f32()
    }
    pub fn presentation_seconds(&self) -> f32 {
        (self.elapsed + self.remainder)
            .saturating_sub(STEP)
            .as_secs_f32()
    }
}

#[cfg(test)]
#[path = "tests/simulation_clock.rs"]
mod tests;
