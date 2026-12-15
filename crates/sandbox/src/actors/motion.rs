use super::*;
/// Deterministic stand-in for the native `rand(100)` in the severity roll.
pub(super) fn death_roll(victim: u32, sequence: u64) -> u32 {
    ((u64::from(victim).wrapping_mul(0x9E37_79B1) ^ sequence.wrapping_mul(0x85EB_CA6B)) % 100)
        as u32
}
/// Native 0x4be685's death severity: 1 plain fall, 2..4 knockback of 4, 6 or 8 cells.
/// `last_damage * 100 / max_life` is thresholded at 30/70/100/200/400 percent; the
/// middle bands add a 30% / 50% chance of 2. A value word of 2 forces 2; only
/// creatures (ids 400001..499999) and not flagged ones can be thrown.
pub fn death_type(
    victim: u32,
    last_damage: u32,
    max_life: u32,
    plain: bool,
    value_word: u16,
    roll: u32,
) -> u8 {
    let percent = u64::from(last_damage) * 100 / u64::from(max_life.max(1));
    let mut kind = if percent < 30 {
        1
    } else if percent < 70 {
        if roll % 100 < 30 { 2 } else { 1 }
    } else if percent < 100 {
        if roll % 100 < 50 { 2 } else { 1 }
    } else if percent < 200 {
        2
    } else if percent < 400 {
        3
    } else {
        4
    };
    if value_word == 2 {
        kind = 2;
    }
    if !(400_001..500_000).contains(&victim) || plain {
        kind = 1;
    }
    kind
}
/// Native 0x4d6b4e: the corpse is thrown 4, 6 or 8 cells (kinds 2, 3, 4) along a
/// direction derived from the victim's facing and the fall direction, stopping before
/// the first blocked cell. `open` is the native passability test (0x4b48a6).
pub(super) fn plan_flight(
    kind: u8,
    direction: u8,
    facing: u8,
    position: [u16; 2],
    open: &dyn Fn([i32; 2]) -> bool,
) -> Option<FlightPlan> {
    let limit: i32 = match kind {
        2 => 4,
        3 => 6,
        4 => 8,
        _ => return None,
    };
    let (flight, heading) = match direction {
        1 => (Flight::Back, (facing + 4) % 8),
        2 => (Flight::Forward, facing % 8),
        3 => (Flight::Left, (facing + 2) % 8),
        4 => (Flight::Right, (facing + 6) % 8),
        _ => return None,
    };
    let step = sandbox_net::movement::DIRECTIONS[usize::from(heading)];
    let start = [i32::from(position[0]), i32::from(position[1])];
    let mut counter = 1;
    while counter <= limit {
        if !open([start[0] + step[0] * counter, start[1] + step[1] * counter]) {
            break;
        }
        counter += 1;
    }
    let travelled = counter - 1;
    let end = [
        start[0] + step[0] * travelled,
        start[1] + step[1] * travelled,
    ];
    // A back-thrown body stopped within half its range uses the short clip (370).
    let flight = if flight == Flight::Back && counter <= limit / 2 {
        Flight::Short
    } else {
        flight
    };
    Some(FlightPlan {
        air: Action::FlightAir(flight),
        landed: Action::FlightLanded(flight),
        from: position,
        to: [u16::try_from(end[0]).ok()?, u16::try_from(end[1]).ok()?],
    })
}
/// Native 0x4b53fc: the victim-relative fall direction. `towards` is the direction
/// from attacker to victim and `facing` the victim's own facing (both 0..7).
/// 2 = attacker behind the victim (it faces away), 3/4 = from either side, 1 = in front.
pub fn death_direction(towards: u8, facing: u8) -> u8 {
    let raw = (i32::from(towards) - i32::from(facing) + 8).rem_euclid(8);
    let near_side = raw < 5;
    let folded = if near_side { raw } else { 8 - raw };
    match folded {
        0 | 1 => 2,
        2 => 4 - u8::from(near_side),
        3 | 4 => 1,
        _ => 0,
    }
}
pub fn pose(actor: &Actor, model: &Character, now: Instant, fall: Fall) -> Pose {
    let elapsed = now.saturating_duration_since(actor.changed).as_secs_f32();
    // Native command 27 defaults to a 200ms impact delay, then action
    // 330's finite fall and action 331's grounded corpse phase.
    if actor.motion == Motion::Dead && !actor.is_ghost() {
        let elapsed = (elapsed - fall.delay).max(0.);
        let duration = model.duration(fall.air).as_secs_f32().max(0.001);
        let (action, progress) = if elapsed < duration {
            (fall.air, elapsed / duration)
        } else {
            let corpse_duration = model.duration(fall.landed).as_secs_f32().max(0.001);
            (
                fall.landed,
                ((elapsed - duration) / corpse_duration).clamp(0., 1.),
            )
        };
        // A thrown body slides over the whole flight clip (the native role moves from
        // its cell to the destination while 340/342/344/346/370 plays), then stays.
        let position = fall
            .travel
            .map_or(actor.position.map(f32::from), |(from, to)| {
                let f = (elapsed / duration).clamp(0., 1.);
                [
                    from[0] + (to[0] - from[0]) * f,
                    from[1] + (to[1] - from[1]) * f,
                ]
            });
        return Pose {
            position,
            height: 0.,
            facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
            action,
            progress: Some(progress),
        };
    }
    if actor.motion == Motion::Revive {
        let duration = model.duration(Action::Revive).as_secs_f32().max(0.001);
        if elapsed < duration {
            return Pose {
                position: actor.position.map(f32::from),
                height: 0.,
                facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
                action: Action::Revive,
                progress: Some(elapsed / duration),
            };
        }
    }
    let (action, moving) = match actor.motion {
        Motion::Walk(false) => (
            if actor.sequence.is_multiple_of(2) {
                Action::WalkLeft
            } else {
                Action::WalkRight
            },
            true,
        ),
        Motion::Walk(true) => (
            if actor.sequence.is_multiple_of(2) {
                Action::RunLeft
            } else {
                Action::RunRight
            },
            true,
        ),
        Motion::Jump => (Action::Jump, true),
        Motion::Attack(_) => (Action::Attack, false),
        Motion::Pickup => (Action::Pickup, false),
        Motion::Dead => (Action::Dead, false),
        Motion::Social(id) => (
            sandbox_net::social::Social::from_id(id & 0xffff).map_or(Action::Idle, Action::Social),
            false,
        ),
        _ => (Action::Idle, false),
    };
    let jump = crate::motion_math::jump_motion(
        actor.from.map(f32::from),
        actor.position.map(f32::from),
        model.duration(action),
    );
    let base = if actor.motion == Motion::Jump {
        jump.duration
    } else {
        model.duration(action)
    };
    let duration = match actor.motion {
        Motion::Walk(_) | Motion::Jump => {
            sandbox_net::combat::locomotion_duration(base, actor.spawn.flags)
        }
        Motion::Attack(_) => sandbox_net::combat::attack_duration(base, actor.spawn.flags),
        _ => base,
    }
    .as_secs_f32()
    .max(0.001);
    let progress = (elapsed / duration).clamp(0., 1.);
    let position = [0, 1].map(|i| {
        if moving {
            f32::from(actor.from[i])
                + (f32::from(actor.position[i]) - f32::from(actor.from[i])) * progress
        } else {
            f32::from(actor.position[i])
        }
    });
    Pose {
        position,
        height: if actor.motion == Motion::Jump {
            crate::motion_math::jump_screen_height(jump.peak_screen_pixels, progress)
        } else {
            0.
        },
        facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
        action: if (moving || matches!(actor.motion, Motion::Attack(_) | Motion::Pickup))
            && progress >= 1.
        {
            Action::Idle
        } else {
            action
        },
        progress: if actor.motion == Motion::Dead {
            Some(progress)
        } else if matches!(actor.motion, Motion::Attack(_) | Motion::Pickup) {
            Some(progress.min(1.))
        } else if moving {
            (progress < 1.).then_some(progress)
        } else {
            action.presentation(elapsed, duration).1
        },
    }
}
