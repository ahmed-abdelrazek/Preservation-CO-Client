// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use sandbox_net::movement::StepTiming;
use std::f32::consts::PI;

// Conquer.exe 0x4a55d2 / 0x4a5dae / 0x4a81bf: CHero::m_nMaxJumpHeight (+0x1df0) = 200.
pub const MAX_JUMP_HEIGHT: i32 = 200;

#[derive(Clone, Copy, Debug)]
pub struct JumpClip {
    pub frames: u32,
    pub interval_ms: u32,
}

impl JumpClip {
    // Conquer.exe 0x4a3891 scales the frame interval before the frame count.
    pub fn timing(self, start: [f32; 2], target: [f32; 2]) -> StepTiming {
        let interval =
            (projected_distance(start, target) * f64::from(self.interval_ms) * (1.0 / 300.0) + 1.0)
                as u64;
        StepTiming::from_frames(self.frames, interval.max(33))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct JumpArc {
    peak: f32,
    endpoints: [f32; 2],
}

fn jump_layer(map: &crate::map::Map, [x, y]: [i32; 2]) -> Option<(i16, f32)> {
    let top = map.data.cell(x as u32, y as u32)?.elevation;
    let base = map
        .base_elevations
        .get(y as usize * map.data.width as usize + x as usize)?;
    Some((top, f32::from(top) - f32::from(*base)))
}

impl JumpArc {
    pub fn flat(start: [f32; 2], target: [f32; 2]) -> Self {
        Self {
            peak: (projected_distance(start, target) / 3.).trunc() as f32 + 20.,
            endpoints: [0.; 2],
        }
    }

    pub fn on_map(map: &crate::map::Map, start: [f32; 2], target: [f32; 2]) -> Self {
        let flat = Self::flat(start, target);
        if map.base_elevations.is_empty() {
            return flat;
        }
        let from = start.map(|v| v.round() as i32);
        let to = target.map(|v| v.round() as i32);
        if !sandbox_net::movement::in_jump_range(from, to) {
            return flat;
        }
        let (Some((_, a)), Some((_, b))) = (jump_layer(map, from), jump_layer(map, to)) else {
            return flat;
        };
        // 0x482e61 samples one tile per major-axis step, rounding ties
        // away from the origin of the ray. Collision uses a separate, wider check.
        let delta = [to[0] - from[0], to[1] - from[1]];
        let steps = delta[0].abs().max(delta[1].abs());
        let mut highest = None;
        for i in 1..=steps {
            let p = std::array::from_fn(|j| {
                from[j] + (2 * i * delta[j] + delta[j].signum() * steps) / (2 * steps)
            });
            if let Some((top, lift)) = jump_layer(map, p)
                && highest.is_none_or(|(h, _)| top > h)
            {
                highest = Some((top, lift));
            }
        }
        Self {
            peak: flat.peak + highest.map_or(0., |(_, lift)| lift),
            endpoints: [a, b],
        }
    }

    pub fn screen_height(self, map: &crate::map::Map, position: [f32; 2], progress: f32) -> f32 {
        let height = self.height(progress);
        if height == 0. || map.base_elevations.is_empty() {
            return height * std::f32::consts::SQRT_2;
        }
        // 0x4a4d1f uses the current cell, independently of the peak ray.
        // 0x4a42e3 puts only the clearance above that layer into role depth.
        let Some((_, lift)) = jump_layer(map, position.map(|p| p.round() as i32)) else {
            return height;
        };
        let clearance = (height - lift).max(0.);
        height - clearance + clearance * std::f32::consts::SQRT_2
    }

    pub(crate) fn height(self, progress: f32) -> f32 {
        if !(0.0..1.0).contains(&progress) {
            return 0.;
        }
        let base = self.endpoints[usize::from(progress >= 0.5)];
        base + (self.peak - base) * (PI * progress).sin()
    }
}

fn projected_distance(start: [f32; 2], target: [f32; 2]) -> f64 {
    let dx = f64::from(target[0] - start[0]);
    let dy = f64::from(target[1] - start[1]);
    ((dx - dy) * 32.).hypot((dx + dy) * 16.)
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

#[cfg(test)]
#[path = "tests/motion_math.rs"]
mod tests;
