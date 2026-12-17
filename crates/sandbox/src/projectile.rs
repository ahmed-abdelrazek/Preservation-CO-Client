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
use std::f32::consts::{FRAC_PI_4, PI};

/// Nominal original frame cadence (the project's 33 ms animation fallback).
pub(crate) const FRAME_MS: u32 = 33;
/// Hard bound on the simulated flight (about ten seconds of frames).
const MAXIMUM_FRAMES: u32 = 300;
/// The native target point sits 50 screen pixels above the ground tile.
pub const TARGET_HEIGHT: f32 = 50.;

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

/// Effect rotation for a missile moving by `tile_delta` tiles: the existing
/// directional convention `(-3 - facing) * 45 degrees`, with the facing taken
/// continuously from the tile vector (native directions advance 45 degrees each,
/// starting at +y).
pub fn rotation(tile_delta: [f32; 2]) -> f32 {
    if tile_delta == [0., 0.] {
        return 0.;
    }
    let angle = tile_delta[1].atan2(tile_delta[0]);
    let facing = ((angle - PI / 2.) / FRAC_PI_4).rem_euclid(8.);
    (-3. - facing) * FRAC_PI_4
}

#[cfg(test)]
#[path = "tests/projectile.rs"]
mod tests;
