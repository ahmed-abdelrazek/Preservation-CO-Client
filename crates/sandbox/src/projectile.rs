//! Native playback-2 spell flight (Conquer.exe 0x492b93, helpers 0x491a08/0x491a82).
//!
//! The original moves one missile effect from the caster toward the primary
//! target once per frame: with `t` the seconds since the cast it advances
//! `trunc(trunc(t * 300 + 100) * t)` screen pixels toward the target (constants read
//! from the executable at 0x5351f8 = 0.001, 0x5351f4 = 300, 0x52bf10 = 100) and
//! arrives once that step covers the remaining distance. The step depends on the
//! total elapsed time, so the original travel time depends on its frame cadence; the
//! rewrite evaluates the same rule at a fixed nominal 33 ms cadence (an assumption)
//! and interpolates between frames, independent of redraw rate.

/// Nominal original frame cadence (the project's 33 ms animation fallback).
pub(crate) const FRAME_MS: u32 = 33;
/// Hard bound on the simulated flight (about ten seconds of frames).
const MAXIMUM_FRAMES: u32 = 300;
/// Native flight adds 50 to destination Y and subtracts it at draw time.
pub const TARGET_HEIGHT: f32 = 50.;

pub fn screen_delta(source: [f32; 2], target: [f32; 2]) -> [f32; 2] {
    let dx = target[0] - source[0];
    let dy = target[1] - source[1];
    [(dx - dy) * 32., (dx + dy) * 16. + TARGET_HEIGHT]
}

pub(crate) fn step(frame: u32) -> f32 {
    let t = (frame * FRAME_MS) as f32 * 0.001;
    let speed = (t * 300. + 100.).trunc();
    (speed * t).trunc()
}

/// Seconds until the missile reaches a target `distance` pixels away.
pub fn arrival(distance: f32) -> f32 {
    let mut remaining = distance.max(0.);
    for frame in 1..=MAXIMUM_FRAMES {
        remaining -= step(frame);
        if remaining <= 0. {
            return (frame * FRAME_MS) as f32 * 0.001;
        }
    }
    (MAXIMUM_FRAMES * FRAME_MS) as f32 * 0.001
}

/// Fraction of the path covered after `elapsed` seconds; `None` once it has arrived
/// (the native object is destroyed on arrival).
pub fn progress(distance: f32, elapsed: f32) -> Option<f32> {
    if distance <= 0. || elapsed < 0. {
        return (elapsed < 0.).then_some(0.);
    }
    let position = elapsed * 1000. / FRAME_MS as f32;
    let whole = position.floor() as u32;
    let mut covered = 0.;
    for frame in 1..=whole.min(MAXIMUM_FRAMES) {
        covered += step(frame);
        if covered >= distance {
            return None;
        }
    }
    if whole >= MAXIMUM_FRAMES {
        return None;
    }
    // Interpolate between tick endpoints. An oversized last step must not
    // despawn the missile before the impact tick used by numbers and sounds.
    let next = covered + step(whole + 1).min(distance - covered) * position.fract();
    (next < distance).then_some(next / distance)
}

/// Conquer 0x491a82 takes the remaining screen vector. Preserve the
/// denominator fallback and the distinct constants used there and at 0x492b93.
#[allow(clippy::approx_constant)]
pub fn rotation([x, y]: [f32; 2]) -> f32 {
    if x == 0. && y == 0. {
        return 0.;
    }
    let divisor = if x == 0. { 1. } else { x };
    let slope = (f64::from(y) / f64::from(divisor)).abs().atan();
    let angle = match (x < 0., y < 0.) {
        (true, true) => -1.570795 - slope,
        (true, false) => slope - 1.570795,
        (false, true) if x > 0. => 1.570795 + slope,
        _ => 1.570795 - slope,
    };
    angle as f32 + 1.57
}

#[cfg(test)]
#[path = "tests/projectile.rs"]
mod tests;
