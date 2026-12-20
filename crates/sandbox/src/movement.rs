// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::action::Action;
use crate::map::Map;
use crate::motion_math::*;
use sandbox_net::pathing::route;
use std::{collections::VecDeque, time::Duration};

struct Segment {
    start: [f32; 2],
    target: [f32; 2],
    elapsed: Duration,
    duration: Duration,
    peak: f32,
    jump: bool,
}
#[derive(Clone, Copy)]
pub struct Pose {
    pub position: [f32; 2],
    pub height: f32,
    pub facing: f32,
    pub action: Action,
    pub progress: Option<f32>,
    instance: u64,
    pub action_elapsed: Option<f32>,
    pub cool_echo: Option<sandbox_net::movement::CoolEcho>,
}
impl Pose {
    pub fn interpolate(previous: Self, current: Self, alpha: f32) -> Self {
        let alpha = alpha.clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * alpha;
        Self {
            position: [0, 1].map(|axis| mix(previous.position[axis], current.position[axis])),
            height: mix(previous.height, current.height),
            progress: if previous.instance == current.instance && previous.action == current.action
            {
                previous
                    .progress
                    .zip(current.progress)
                    .map(|(a, b)| mix(a, b))
            } else {
                current.progress
            },
            ..current
        }
    }
}
pub struct Player {
    pub position: [f32; 2],
    pub facing: f32,
    pub running: bool,
    pub height: f32,
    pub action: Action,
    pub action_instance: u64,
    right_foot: bool,
    step_durations: [Duration; 4],
    route: VecDeque<[i32; 2]>,
    segment: Option<Segment>,
    social: Option<sandbox_net::movement::SocialPose>,
    pending_social: Option<sandbox_net::social::Social>,
}
impl Player {
    pub fn new(
        map: &Map,
        spawn: Option<[i32; 2]>,
        step_durations: [Duration; 4],
    ) -> Result<Self, String> {
        if step_durations.iter().any(Duration::is_zero) {
            return Err("Movement clip has zero duration".into());
        }
        let spawn = spawn
            .or_else(|| {
                let center = [map.data.width as i32 / 2, map.data.height as i32 / 2];
                (0..map.data.width.max(map.data.height) as i32).find_map(|r| {
                    (-r..=r)
                        .flat_map(|i| {
                            [
                                [center[0] + i, center[1] - r],
                                [center[0] + i, center[1] + r],
                                [center[0] - r, center[1] + i],
                                [center[0] + r, center[1] + i],
                            ]
                        })
                        .find(|p| map.walkable(*p))
                })
            })
            .ok_or("Map has no walkable spawn")?;
        if !map.walkable(spawn) {
            return Err("Requested spawn is blocked or outside map".into());
        }
        Ok(Self {
            position: spawn.map(|v| v as f32),
            facing: -std::f32::consts::FRAC_PI_4,
            running: true,
            height: 0.0,
            action: Action::Idle,
            action_instance: 0,
            right_foot: false,
            step_durations,
            route: VecDeque::new(),
            segment: None,
            social: None,
            pending_social: None,
        })
    }
    pub fn cell(&self) -> [i32; 2] {
        self.position.map(|v| v.round() as i32)
    }
    pub fn moving(&self) -> bool {
        self.segment.is_some() || !self.route.is_empty()
    }
    pub fn progress(&self) -> Option<f32> {
        self.segment
            .as_ref()
            .map(|s| (s.elapsed.as_secs_f32() / s.duration.as_secs_f32()).clamp(0.0, 1.0))
    }
    pub fn pose(&self) -> Pose {
        Pose {
            position: self.position,
            height: self.height,
            facing: self.facing,
            action: self.action,
            progress: self.progress(),
            instance: self.action_instance,
            action_elapsed: self.social.map(|s| s.started.elapsed().as_secs_f32()),
            cool_echo: self.social.and_then(|s| s.cool),
        }
    }
    pub fn stop(&mut self) {
        self.route.clear();
    }
    pub fn play_social(&mut self, action: sandbox_net::social::Social) {
        self.route.clear();
        self.pending_social = Some(action);
    }
    pub fn present_network(
        &mut self,
        map: &Map,
        snapshot: sandbox_net::movement::Snapshot,
        now: std::time::Instant,
    ) -> Result<(), String> {
        // A destination position may become visible before its queued map event.
        // Keep the last pose until the matching map is installed.
        if snapshot.location.map != map.id {
            return Ok(());
        }
        if u32::from(snapshot.location.x) >= map.data.width
            || u32::from(snapshot.location.y) >= map.data.height
            || snapshot.location.facing > 7
            || snapshot.step.is_some_and(|step| {
                [step.from, step.to].into_iter().any(|p| {
                    u32::from(p[0]) >= map.data.width || u32::from(p[1]) >= map.data.height
                })
            })
        {
            return Err("Server movement position is outside the loaded map".into());
        }
        let render_time = now.checked_sub(Duration::from_millis(20)).unwrap_or(now);
        self.sample_network(snapshot, render_time);
        Ok(())
    }
    fn sample_network(
        &mut self,
        snapshot: sandbox_net::movement::Snapshot,
        now: std::time::Instant,
    ) {
        use sandbox_net::movement::Kind;
        self.route.clear();
        self.segment = None;
        self.height = 0.0;
        self.action = Action::Idle;
        self.social = None;
        self.position = snapshot.destination().map(f32::from);
        self.facing = -(f32::from(snapshot.location.facing) + 1.0) * std::f32::consts::FRAC_PI_4;
        let step = match snapshot.step {
            Some(step) if now >= step.started => Some(step),
            current => {
                let previous = snapshot
                    .previous_step
                    .filter(|s| now >= s.started && now < s.started + s.duration);
                if previous.is_none()
                    && let Some(next) = current
                {
                    self.position = next.from.map(f32::from);
                }
                previous
            }
        };
        if let Some(step) = step {
            let from = step.from.map(f32::from);
            let to = step.to.map(f32::from);
            self.action_instance = step.sequence;
            if let Kind::Walk { .. } = step.kind
                && let Ok(direction) = sandbox_net::movement::direction(step.from, step.to)
            {
                self.facing = -(f32::from(direction) + 1.0) * std::f32::consts::FRAC_PI_4;
            }
            if step.kind == Kind::Jump {
                self.facing = jump_facing(from, to).unwrap_or(self.facing);
            }
            let elapsed = now
                .saturating_duration_since(step.started)
                .min(step.duration);
            {
                let progress =
                    elapsed.as_secs_f32() / step.duration.as_secs_f32().max(f32::EPSILON);
                let peak = if step.kind == Kind::Jump {
                    jump_motion(from, to, step.duration).peak_screen_pixels
                } else {
                    0.0
                };
                self.action = match step.kind {
                    Kind::Jump => Action::Jump,
                    Kind::Walk {
                        running: false,
                        right_foot: false,
                    } => Action::WalkLeft,
                    Kind::Walk {
                        running: false,
                        right_foot: true,
                    } => Action::WalkRight,
                    Kind::Walk {
                        running: true,
                        right_foot: false,
                    } => Action::RunLeft,
                    Kind::Walk {
                        running: true,
                        right_foot: true,
                    } => Action::RunRight,
                };
                self.position = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * progress);
                self.height = if step.kind == Kind::Jump && progress < 1.0 {
                    jump_screen_height(peak, progress)
                } else {
                    0.0
                };
                self.segment = Some(Segment {
                    start: from,
                    target: to,
                    elapsed,
                    duration: step.duration,
                    peak,
                    jump: step.kind == Kind::Jump,
                });
            }
        } else if let Some(social) = snapshot.social {
            self.action = Action::Social(social.action);
            self.action_instance = social.sequence;
            self.social = Some(social);
        }
    }
    pub fn go(&mut self, map: &Map, target: [i32; 2]) {
        self.social = None;
        self.pending_social = None;
        let start = self
            .segment
            .as_ref()
            .map_or(self.cell(), |s| s.target.map(|v| v as i32));
        if let Some(route) = route(start, target, |p| map.walkable(p)) {
            self.route = route.into();
        }
    }
    pub fn approach_preview(&mut self, map: &Map, target: [i32; 2], reach: i32) {
        self.stop();
        let start = self
            .segment
            .as_ref()
            .map_or(self.cell(), |s| s.target.map(|v| v as i32));
        let near = |p: [i32; 2]| (p[0] - target[0]).abs().max((p[1] - target[1]).abs()) <= reach;
        if near(start) {
            return;
        }
        self.go(map, target);
        if let Some(index) = self.route.iter().position(|&p| near(p)) {
            self.route.truncate(index + 1);
        }
    }
    pub fn jump(
        &mut self,
        map: &Map,
        requested: [i32; 2],
        animation: std::time::Duration,
    ) -> Result<(), &'static str> {
        if self.segment.is_some() || self.cell() == requested {
            return Ok(());
        }
        self.social = None;
        self.pending_social = None;
        let start = self.cell();
        let target = jump_landing(map, start, requested)?;
        let target = target.map(|v| v as f32);
        let motion = jump_motion(self.position, target, animation);
        self.facing = jump_facing(self.position, target).unwrap_or(self.facing);
        self.route.clear();
        self.action = Action::Jump;
        self.action_instance = self.action_instance.wrapping_add(1);
        self.segment = Some(Segment {
            start: self.position,
            target,
            elapsed: Duration::ZERO,
            duration: motion.duration,
            peak: motion.peak_screen_pixels,
            jump: true,
        });
        Ok(())
    }
    pub fn face(&mut self, target: [i32; 2]) {
        if !self.moving() {
            self.facing =
                -f32::from(direction_towards(self.position, target.map(|v| v as f32)) + 1)
                    * std::f32::consts::FRAC_PI_4;
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if self.segment.is_none() {
            if let Some(action) = self.pending_social.take() {
                self.action_instance = self.action_instance.wrapping_add(1);
                self.social = Some(sandbox_net::movement::SocialPose {
                    action,
                    started: std::time::Instant::now(),
                    sequence: self.action_instance,
                    cool: None,
                });
            }
            if let Some(social) = self.social {
                self.action = Action::Social(social.action);
                return;
            }
        }
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let mut remaining = Duration::from_secs_f32(dt.min(1.0));
        loop {
            if self.segment.is_none() {
                if let Some(target) = self.route.pop_front() {
                    let target = target.map(|v| v as f32);
                    self.facing = -f32::from(direction_towards(self.position, target) + 1)
                        * std::f32::consts::FRAC_PI_4;
                    self.action = match (self.running, self.right_foot) {
                        (false, false) => Action::WalkLeft,
                        (false, true) => Action::WalkRight,
                        (true, false) => Action::RunLeft,
                        (true, true) => Action::RunRight,
                    };
                    self.right_foot = !self.right_foot;
                    self.action_instance = self.action_instance.wrapping_add(1);
                    self.segment = Some(Segment {
                        start: self.position,
                        target,
                        elapsed: Duration::ZERO,
                        duration: self.step_durations[self.action.index() - 1],
                        peak: 0.0,
                        jump: false,
                    });
                } else {
                    self.action = Action::Idle;
                    return;
                }
            }
            let Some(segment) = self.segment.as_mut() else {
                return;
            };
            let used = remaining.min(segment.duration - segment.elapsed);
            segment.elapsed += used;
            remaining -= used;
            let progress =
                (segment.elapsed.as_secs_f32() / segment.duration.as_secs_f32()).min(1.0);
            self.position = [
                segment.start[0] + (segment.target[0] - segment.start[0]) * progress,
                segment.start[1] + (segment.target[1] - segment.start[1]) * progress,
            ];
            self.height = if segment.jump {
                jump_screen_height(segment.peak, progress)
            } else {
                0.0
            };
            if segment.elapsed >= segment.duration {
                self.position = segment.target;
                self.height = 0.0;
                self.segment = None;
                self.action = Action::Idle;
            }
            if self.segment.is_some() {
                break;
            }
        }
    }
}
fn line(start: [i32; 2], end: [i32; 2]) -> Vec<[i32; 2]> {
    let steps = (end[0] - start[0])
        .abs()
        .max((end[1] - start[1]).abs())
        .max(1);
    (0..=steps)
        .map(|i| {
            [0, 1].map(|axis| {
                (start[axis] as f32 + (end[axis] - start[axis]) as f32 * i as f32 / steps as f32)
                    .round() as i32
            })
        })
        .collect()
}
pub fn network_route(map: &Map, from: [u16; 2], target: [i32; 2]) -> Option<Vec<[u16; 2]>> {
    sandbox_net::pathing::network_route(from, target, |p| map.walkable(p))
}
// StrRes.ini 100022 and 100023, dispatched by Conquer 0x4a64f3.
const TOO_HIGH: &str = "You can't jump that high!";
const BAD_LANDING: &str = "You can't stop here!";
pub fn network_jump(map: &Map, from: [u16; 2], target: [i32; 2]) -> Result<[u16; 2], &'static str> {
    let to = jump_landing(map, from.map(i32::from), target)?;
    Ok([
        to[0].try_into().map_err(|_| BAD_LANDING)?,
        to[1].try_into().map_err(|_| BAD_LANDING)?,
    ])
}
fn jump_landing(map: &Map, start: [i32; 2], requested: [i32; 2]) -> Result<[i32; 2], &'static str> {
    let origin = start.map(|v| v as f32);
    let clamped = clamp_jump_target(origin, requested.map(|v| v as f32)).map(|v| v.round() as i32);
    let cell = |[x, y]: [i32; 2]| map.data.cell(x as u32, y as u32);
    let from = i32::from(cell(start).ok_or(BAD_LANDING)?.elevation);
    // A wall vetoes the jump. Only an ordinary unsuitable landing can
    // shorten it. Recheck each candidate because rounding changes the ray.
    for to in line(start, clamped).into_iter().skip(1).rev() {
        let landing = cell(to);
        let height = landing.map_or(from, |c| i32::from(c.elevation));
        let lower = from.min(height);
        if height - from > MAX_JUMP_CLIMB
            || sandbox_net::pathing::crosses_tiles(start, to, |p| {
                map.gates.blocks(p)
                    || cell(p).is_some_and(|c| {
                        let elevation = i32::from(c.elevation);
                        elevation > from + MAX_JUMP_RISE
                            || (c.access != 0
                                && elevation > lower
                                && (elevation > MAX_JUMP_RISE
                                    || elevation - lower > MAX_JUMP_CLIMB))
                    })
            })
        {
            return Err(TOO_HIGH);
        }
        if landing.is_some_and(|c| c.access == 0)
            && cell_distance(origin, to.map(|v| v as f32)) <= MAX_JUMP_DISTANCE
        {
            return Ok(to);
        }
    }
    Err(BAD_LANDING)
}
#[cfg(test)]
#[path = "tests/movement.rs"]
mod tests;
