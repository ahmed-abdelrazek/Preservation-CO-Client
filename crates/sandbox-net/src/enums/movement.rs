use std::time::Duration;

/// Preserve the authored frame interval until the worker commits a step.
/// Conquer 0x4a3891 applies Cyclone before the frame count is multiplied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepTiming {
    normal: Duration,
    cyclone: Duration,
}
impl StepTiming {
    pub fn from_frames(frames: u32, interval_ms: u64) -> Self {
        let frames = u64::from(frames);
        Self {
            normal: Duration::from_millis(interval_ms.saturating_mul(frames)),
            cyclone: Duration::from_millis((interval_ms / 2).max(1).saturating_mul(frames)),
        }
    }
    pub fn duration(self, flags: u64) -> Duration {
        if flags & 0x800000 != 0 {
            self.cyclone
        } else {
            self.normal
        }
    }
}
// Fixed-duration transport probes do not load an animation clip.
impl From<Duration> for StepTiming {
    fn from(normal: Duration) -> Self {
        Self {
            normal,
            cyclone: normal / 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Walk { running: bool, right_foot: bool },
    Jump,
}

pub enum Plan {
    Route {
        epoch: u64,
        from: [u16; 2],
        cells: Vec<[u16; 2]>,
        running: bool,
        durations: [StepTiming; 4],
    },
    Jump {
        epoch: u64,
        from: [u16; 2],
        to: [u16; 2],
        duration: StepTiming,
        facing: u16,
    },
    Stop {
        epoch: u64,
    },
    /// Explicit player stop. Internal path stops must not interrupt combat.
    Disengage {
        epoch: u64,
    },
    Face {
        epoch: u64,
        facing: u16,
    },
    Social {
        epoch: u64,
        action: crate::social::Social,
    },
}
