use super::*;

const FLY: u64 = 0x0800_0000;

// Native 0x4b7140 moves six pixels per update. Use a fixed presentation
// tick so a higher display refresh rate cannot accelerate ascent or descent.
#[derive(Clone, Copy)]
pub(super) struct Lift {
    changed: Instant,
    from: u8,
    rising: bool,
    fallen: bool,
    transition: bool,
}

impl Lift {
    fn height(self, now: Instant) -> u8 {
        let ticks = now.saturating_duration_since(self.changed).as_millis() / 33;
        let delta = (ticks.min(17) * 6) as u8;
        if self.rising {
            (self.from + delta).min(100)
        } else {
            self.from.saturating_sub(delta)
        }
    }

    pub(super) fn update(old: Option<Self>, flags: u64, now: Instant) -> Option<Self> {
        if flags & 0x400 != 0 {
            return None;
        }
        // 0x4d687a checks current height, including during descent. Keep
        // the selected fall through the corpse phase until revival.
        let fallen = flags & 0x20 != 0;
        if fallen && old.is_some_and(|lift| lift.fallen) {
            return old;
        }
        let old = old.filter(|lift| !lift.fallen);
        let rising = !fallen && flags & FLY != 0;
        let from = old.map_or(0, |lift| lift.height(now));
        if !rising && from == 0 {
            return None;
        }
        old.filter(|lift| lift.rising == rising && !fallen)
            .or(Some(Self {
                changed: now,
                from,
                rising,
                fallen,
                transition: false,
            }))
    }

    // 0x4b7305 posts commands 12/13 on a change, not a repeated snapshot.
    pub(super) fn sync(
        old: Option<Self>,
        previous: Option<u64>,
        flags: u64,
        now: Instant,
    ) -> Option<Self> {
        let mut lift = Self::update(old, flags, now)?;
        if previous
            .is_some_and(|before| (before ^ flags) & FLY != 0 && (before | flags) & 0x420 == 0)
        {
            lift.transition = true;
        }
        Some(lift)
    }

    pub(super) fn transition_pose(
        self,
        action: Action,
        model: &Character,
        now: Instant,
    ) -> Option<(Action, f32)> {
        if !self.transition
            || self.fallen
            || !(1..=4).contains(&model.body_id)
            || !matches!(action, Action::Idle | Action::CombatIdle)
        {
            return None;
        }
        let clip = if self.rising {
            Action::Takeoff
        } else {
            Action::Land
        };
        let elapsed = now.saturating_duration_since(self.changed);
        let duration = model.duration(clip);
        (elapsed < duration).then(|| (clip, elapsed.as_secs_f32() / duration.as_secs_f32()))
    }
}

// Role view dispatch 0x4a39f2. Remap only after resolving ground movement,
// swing timing and reactions, without changing the network motion.
pub(super) fn fly_action(
    action: Action,
    flags: u64,
    body: u32,
    lift: Option<Lift>,
    now: Instant,
) -> Action {
    if flags & 0x420 != 0 || !(1..=4).contains(&body) {
        return action;
    }
    // Standby (0x4d5660) uses current height even after the Fly bit
    // clears. Other actions switch back to their ground clips immediately.
    let elevated_idle = matches!(action, Action::Idle | Action::CombatIdle)
        && lift.is_some_and(|l| l.height(now) > 0);
    if flags & FLY == 0 && !elevated_idle {
        return action;
    }
    match action {
        Action::CombatIdle | Action::FlyCombatIdle => Action::FlyCombatIdle,
        Action::Hit | Action::FlyHit => Action::FlyHit,
        a if a.is_attacking() => Action::FlyAttack,
        a if a.is_locomotion() => Action::FlyMove,
        _ => Action::FlyIdle,
    }
}

impl Scene {
    pub(super) fn player_fall(&self, identity: u32, model: &Character) -> Fall {
        let lift = if identity == self.local_identity {
            self.local_lift
        } else {
            self.remote_lifts.get(&identity).copied()
        };
        if (1..=4).contains(&model.body_id) && lift.is_some_and(|l| l.fallen) {
            return Fall {
                delay: 0.,
                ..Fall::plain(Action::FlyDead, Action::Corpse)
            };
        }
        self.death_actions(identity)
    }

    pub(super) fn bow_lift(&self, actor: u32, start: Instant) -> f32 {
        let lift = if actor == self.local_identity {
            self.local_lift
        } else {
            self.remote_lifts.get(&actor).copied()
        };
        lift.map_or(0., |l| f32::from(l.height(start)))
    }

    pub fn hero_height(&self, model: &Character, now: Instant, ground_motion: f32) -> f32 {
        lift_height(self.local_lift, model, now, ground_motion)
    }
}

#[test]
fn flight_changes_direction_from_current_height_and_ignores_duplicate_updates() {
    let start = Instant::now();
    let at = |ms| start + std::time::Duration::from_millis(ms);
    let up = Lift::update(None, FLY, start).unwrap();
    assert_eq!(up.height(at(32)), 0);
    assert_eq!(up.height(at(33)), 6);
    let repeated = Lift::update(Some(up), FLY, at(329)).unwrap();
    assert_eq!(repeated.height(at(330)), 60);
    assert_eq!(repeated.height(at(561)), 100);
    let down = Lift::update(Some(up), 0, at(330)).unwrap();
    assert_eq!(down.height(at(495)), 30);
    assert_eq!(
        Lift::update(Some(down), FLY, at(495))
            .unwrap()
            .height(at(528)),
        36
    );
    assert!(Lift::update(Some(down), 0, at(660)).is_none());
    let fall = Lift::update(Some(up), FLY | 0x20, at(600)).unwrap();
    assert_eq!(fall.height(at(600)), 100);
    assert_eq!(fall.height(at(633)), 94);
    assert_eq!(fall.height(at(1161)), 0);
    assert!(Lift::update(Some(fall), 0x20, at(1200)).unwrap().fallen);
    assert!(Lift::update(Some(fall), 0x400, at(700)).is_none());
    assert!(Lift::update(Some(fall), 0, at(700)).is_none());
    assert!(Lift::update(Some(down), 0x20, at(495)).unwrap().fallen);
    assert!(Lift::update(Some(down), 0x20, at(660)).is_none());
}

#[test]
fn descending_standby_ends_at_the_last_height_step() {
    let start = Instant::now();
    let up = Lift::update(None, FLY, start);
    let expiry = start + std::time::Duration::from_secs(1);
    let down = Lift::update(up, 0, expiry);
    let sample = |action, ms| {
        fly_action(
            action,
            0,
            3,
            down,
            expiry + std::time::Duration::from_millis(ms),
        )
    };
    for (idle, hover) in [
        (Action::Idle, Action::FlyIdle),
        (Action::CombatIdle, Action::FlyCombatIdle),
    ] {
        assert_eq!(sample(idle, 0), hover);
        assert_eq!(sample(idle, 560), hover);
        assert_eq!(sample(idle, 561), idle);
    }
    for action in [Action::Attack, Action::Hit, Action::Jump, Action::RunLeft] {
        assert_eq!(sample(action, 33), action);
    }
}

#[test]
fn airborne_role_dispatch_respects_life_and_body() {
    let now = Instant::now();
    let fly_action = |action, flags, body| self::fly_action(action, flags, body, None, now);
    for action in [
        Action::Attack,
        Action::AttackSecond,
        Action::Spin,
        Action::AttackFourth,
        Action::RapidFire,
    ] {
        assert_eq!(fly_action(action, FLY, 3), Action::FlyAttack);
        assert_eq!(fly_action(action, FLY | 0x400, 3), action);
        assert_eq!(fly_action(action, FLY, 99), action);
        assert_eq!(fly_action(action, 0, 3), action);
    }
    assert_eq!(fly_action(Action::Hit, FLY, 1), Action::FlyHit);
    assert_eq!(fly_action(Action::Hurt, FLY, 1), Action::FlyIdle);
    assert_eq!(
        fly_action(Action::CombatIdle, FLY, 4),
        Action::FlyCombatIdle
    );
}

pub(super) fn lift_height(
    lift: Option<Lift>,
    model: &Character,
    now: Instant,
    ground_motion: f32,
) -> f32 {
    if let Some(lift) = lift
        && (1..=4).contains(&model.body_id)
    {
        let height = f32::from(lift.height(now));
        // 0x4a42e3 suppresses the jump arc only while Fly is set.
        if lift.rising || lift.fallen {
            return height;
        }
        return ground_motion + height;
    }
    ground_motion
}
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
// Ground standby (0x4d5660) checks the attack start (0x4d5cf4), not
// the end of the swing or the most recent hit on its target.
pub(super) fn combat_idle(
    model: &Character,
    attack: Action,
    start: Instant,
    now: Instant,
    flags: u64,
) -> Option<f32> {
    let elapsed = now.checked_duration_since(start)?;
    if !(1..=4).contains(&model.body_id) || elapsed >= sandbox_net::combat::Swing::WINDOW {
        return None;
    }
    let swing = sandbox_net::combat::attack_duration(model.duration(attack), flags);
    let cycle = model.duration(Action::CombatIdle).as_secs_f32().max(0.001);
    Some((elapsed.saturating_sub(swing).as_secs_f32() / cycle).fract())
}

pub fn pose(actor: &Actor, model: &Character, now: Instant, fall: Fall) -> Pose {
    let elapsed = now.saturating_duration_since(actor.changed).as_secs_f32();
    // Native command 27 defaults to a 200ms impact delay, then action
    // 330's finite fall and action 331's grounded corpse phase.
    if actor.motion == Motion::Dead && !actor.is_ghost() {
        let elapsed = (elapsed - fall.delay).max(0.);
        let (action, progress) = life::fall_sample(fall, elapsed, |a| {
            model.duration(a).as_secs_f32().max(0.001)
        });
        // ActionCtrl changes travel independently of the animation frame clock.
        let position = fall
            .travel
            .map_or(actor.position.map(f32::from), |(from, to)| {
                model.flight_position(fall.air, elapsed, from, to)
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
        Motion::Attack(_) => (Action::swing(actor.swing), false),
        Motion::Pickup => (Action::Pickup, false),
        Motion::Dead => (Action::Dead, false),
        Motion::Social(id) => (
            sandbox_net::social::Social::from_id(id & 0xffff).map_or(Action::Idle, Action::Social),
            false,
        ),
        _ => (Action::Idle, false),
    };
    let from = actor.from.map(f32::from);
    let to = actor.position.map(f32::from);
    let duration = match actor.motion {
        Motion::Jump => model
            .jump_clip()
            .timing(from, to)
            .duration(actor.spawn.flags),
        Motion::Walk(_) => model.step_timing(action).duration(actor.spawn.flags),
        Motion::Attack(_) => {
            sandbox_net::combat::attack_duration(model.duration(action), actor.spawn.flags)
        }
        _ => model.duration(action),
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
    let finished =
        (moving || matches!(actor.motion, Motion::Attack(_) | Motion::Pickup)) && progress >= 1.;
    let stance = if (finished || action == Action::Idle) && actor.spawn.human() && !actor.is_ghost()
    {
        actor.last_swing.and_then(|start| {
            combat_idle(
                model,
                Action::swing(actor.swing),
                start,
                now,
                actor.spawn.flags,
            )
        })
    } else {
        None
    };
    Pose {
        position,
        height: 0.,
        facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
        action: if stance.is_some() {
            Action::CombatIdle
        } else if finished {
            Action::Idle
        } else {
            action
        },
        progress: if stance.is_some() || finished {
            stance
        } else if actor.motion == Motion::Dead {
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
