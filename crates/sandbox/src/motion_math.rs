// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use std::f32::consts::{FRAC_PI_4, PI};
use std::time::Duration;

pub const MAX_JUMP_DISTANCE: f32 = 16.0;
pub const MAX_JUMP_CLIMB: i32 = 120;
pub const MAX_JUMP_RISE: i32 = 210;

const WORLD_PIXELS_PER_UNIT: f32 = 32.0;
const JUMP_ARC_SCALE: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JumpMotion {
    pub duration: Duration,
    pub peak_screen_pixels: f32,
}

#[must_use]
pub fn jump_motion(start: [f32; 2], target: [f32; 2], animation_duration: Duration) -> JumpMotion {
    let distance = world_distance(start, target);
    let maximum_world_distance = world_distance([0.0, 0.0], [MAX_JUMP_DISTANCE, 0.0]);
    let distance_fraction = (distance / maximum_world_distance).max(0.4);
    let duration = (animation_duration.as_secs_f32() * 2.0 * distance_fraction).max(0.5);
    let peak_world_units = (distance * JUMP_ARC_SCALE).max(0.5);

    JumpMotion {
        duration: Duration::from_secs_f32(duration),
        peak_screen_pixels: peak_world_units * FRAC_PI_4.sin() * WORLD_PIXELS_PER_UNIT,
    }
}

#[must_use]
pub fn jump_screen_height(peak_screen_pixels: f32, progress: f32) -> f32 {
    peak_screen_pixels * (PI * progress.clamp(0.0, 1.0)).sin()
}

#[must_use]
pub fn cell_distance(start: [f32; 2], target: [f32; 2]) -> f32 {
    (target[0] - start[0]).hypot(target[1] - start[1])
}

#[must_use]
pub fn clamp_jump_target(start: [f32; 2], target: [f32; 2]) -> [f32; 2] {
    let distance = cell_distance(start, target);
    if distance <= MAX_JUMP_DISTANCE || distance <= f32::EPSILON {
        return target;
    }
    let scale = MAX_JUMP_DISTANCE / distance;
    [
        (target[0] - start[0]).mul_add(scale, start[0]),
        (target[1] - start[1]).mul_add(scale, start[1]),
    ]
}

/// Aim at the peer's tile, independent of where their sprite was clicked.
pub fn turn_to_player(from: [u16; 2], to: [u16; 2], current: u16) -> Option<u16> {
    if from == to {
        return None;
    }
    let facing = u16::from(direction_towards(from.map(f32::from), to.map(f32::from)));
    (facing != current).then_some(facing)
}

#[must_use]
pub fn direction_towards(start: [f32; 2], target: [f32; 2]) -> u8 {
    let delta_x = target[0] - start[0];
    let delta_y = target[1] - start[1];

    if delta_x.abs() <= f32::EPSILON && delta_y.abs() <= f32::EPSILON {
        return 3;
    }

    if delta_x.abs() <= f32::EPSILON {
        return if delta_y > 0.0 { 0 } else { 4 };
    }
    if delta_y.abs() <= f32::EPSILON {
        return if delta_x > 0.0 { 6 } else { 2 };
    }

    let signed_y = delta_y * 100.0 * delta_x.signum();
    let abs_x = delta_x.abs();
    let bands = [-241.0 * abs_x, -41.0 * abs_x, 41.0 * abs_x, 241.0 * abs_x];
    let sector = if signed_y >= bands[0] && signed_y < bands[1] {
        0
    } else if signed_y >= bands[1] && signed_y < bands[2] {
        1
    } else if signed_y >= bands[2] && signed_y < bands[3] {
        2
    } else {
        3
    };
    match sector {
        0 => {
            if delta_x > 0.0 {
                5
            } else {
                1
            }
        }
        1 => {
            if delta_x > 0.0 {
                6
            } else {
                2
            }
        }
        2 => {
            if delta_x > 0.0 {
                7
            } else {
                3
            }
        }
        _ => {
            if delta_y > 0.0 {
                0
            } else {
                4
            }
        }
    }
}

#[must_use]
pub fn jump_facing(start: [f32; 2], target: [f32; 2]) -> Option<f32> {
    let delta_x = target[0] - start[0];
    let delta_y = target[1] - start[1];
    if delta_x.abs() <= f32::EPSILON && delta_y.abs() <= f32::EPSILON {
        return None;
    }

    let world_x = delta_x - delta_y;
    let world_depth = (delta_x + delta_y) * 0.5;
    Some(world_x.atan2(world_depth))
}

fn world_distance(start: [f32; 2], target: [f32; 2]) -> f32 {
    let start = cell_to_world(start);
    let target = cell_to_world(target);
    (target[0] - start[0]).hypot(target[1] - start[1])
}

fn cell_to_world(cell: [f32; 2]) -> [f32; 2] {
    [cell[0] - cell[1], (cell[0] + cell[1]) * 0.5]
}

#[cfg(test)]
#[path = "tests/motion_math.rs"]
mod tests;
