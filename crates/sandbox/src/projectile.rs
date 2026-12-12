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
const FRAME_MS: u32 = 33;
/// Hard bound on the simulated flight (about ten seconds of frames).
const MAXIMUM_FRAMES: u32 = 300;
/// The native target point sits 50 screen pixels above the ground tile.
pub const TARGET_HEIGHT: f32 = 50.;

fn step(frame: u32) -> f32 {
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
    let next = covered + step(whole + 1) * position.fract();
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
mod tests {
    use super::*;

    #[test]
    fn steps_follow_the_native_speed_law() {
        // t = 0.033 s: speed trunc(109.9) = 109, step trunc(109 * 0.033) = 3.
        assert_eq!(step(1), 3.);
        // t = 0.330 s: speed 199, step trunc(199 * 0.33) = 65.
        assert_eq!(step(10), 65.);
        // The step grows with time (no constant velocity).
        assert!(step(20) > step(10) && step(10) > step(1));
    }

    #[test]
    fn flight_arrives_later_for_farther_targets_and_is_monotonic() {
        let near = arrival(150.);
        let far = arrival(600.);
        assert!(near > 0. && far > near);
        let mut last = 0.;
        let mut seconds = 0.;
        while let Some(p) = progress(600., seconds) {
            assert!(p >= last && p < 1., "{p} after {last}");
            last = p;
            seconds += 0.004;
        }
        // The flight ends within one frame of the closed-form arrival time.
        assert!((seconds - far).abs() < 0.04, "{seconds} vs {far}");
    }

    #[test]
    fn degenerate_distances_and_times_are_bounded() {
        assert_eq!(progress(0., 0.5), None);
        assert_eq!(progress(300., -1.), Some(0.));
        assert_eq!(progress(300., 0.), Some(0.));
        assert_eq!(progress(300., 1000.), None);
        // An unreachable distance still ends within the frame bound.
        assert!(arrival(f32::MAX) <= 10.);
        assert_eq!(rotation([0., 0.]), 0.);
    }

    #[test]
    fn rotation_matches_the_native_direction_table() {
        // Tile deltas of native directions 0..7 give rotations (-3 - f) * 45 degrees.
        let directions: [[f32; 2]; 8] = [
            [0., 1.],
            [-1., 1.],
            [-1., 0.],
            [-1., -1.],
            [0., -1.],
            [1., -1.],
            [1., 0.],
            [1., 1.],
        ];
        for (facing, delta) in directions.iter().enumerate() {
            let expected = (-3. - facing as f32) * FRAC_PI_4;
            let actual = rotation(*delta);
            let wrapped = (actual - expected).rem_euclid(2. * PI);
            assert!(
                wrapped < 1e-4 || (2. * PI - wrapped) < 1e-4,
                "{facing}: {actual} vs {expected}"
            );
        }
    }
}
