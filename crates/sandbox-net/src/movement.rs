//! Real-time movement scheduling, independent of rendering and socket ownership.
use crate::{
    Result,
    packet::{Action, WorldLocation},
};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub use crate::enums::movement::{Kind, Plan};

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub from: [u16; 2],
    pub to: [u16; 2],
    pub kind: Kind,
    pub started: Instant,
    pub duration: Duration,
    pub sequence: u64,
}
#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub identity: u32,
    pub location: WorldLocation,
    pub epoch: u64,
    pub step: Option<Step>,
    pub previous_step: Option<Step>,
    pub sent: u64,
    pub confirmed: Option<[u16; 2]>,
    pub social: Option<SocialPose>,
    pub social_echo: Option<u32>,
}
#[derive(Clone, Copy, Debug)]
pub struct SocialPose {
    pub action: crate::social::Social,
    pub started: Instant,
    pub sequence: u64,
    pub cool: Option<CoolEcho>,
}
#[derive(Clone, Copy, Debug)]
pub struct CoolEcho {
    pub profession: u8,
    pub full_set: bool,
    pub started: Instant,
}
impl Snapshot {
    pub fn destination(self) -> [u16; 2] {
        [self.location.x, self.location.y]
    }
}

impl Plan {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Route {
                from,
                cells,
                durations,
                ..
            } => {
                if cells.len() > 256 || durations.iter().any(|d| !valid_duration(*d)) {
                    return Err("Invalid bounded movement route/timing".into());
                }
                let mut previous = *from;
                for cell in cells {
                    direction(previous, *cell)?;
                    previous = *cell;
                }
            }
            Self::Jump {
                from,
                to,
                duration,
                facing,
                ..
            } => {
                let dx = i64::from(to[0]) - i64::from(from[0]);
                let dy = i64::from(to[1]) - i64::from(from[1]);
                if dx * dx + dy * dy > 256
                    || from == to
                    || *facing > 7
                    || !valid_duration(*duration)
                {
                    return Err("Invalid jump distance/timing".into());
                }
            }
            Self::Stop { .. } => {}
            Self::Social { .. } => {}
            Self::Face { facing, .. } => {
                if *facing > 7 {
                    return Err("Invalid facing".into());
                }
            }
        }
        Ok(())
    }
    pub fn matches(&self, snapshot: Snapshot) -> bool {
        match self {
            Self::Route { epoch, from, .. } | Self::Jump { epoch, from, .. } => {
                *epoch == snapshot.epoch && *from == snapshot.destination()
            }
            Self::Stop { epoch } | Self::Face { epoch, .. } | Self::Social { epoch, .. } => {
                *epoch == snapshot.epoch
            }
        }
    }
}
pub(crate) fn valid_duration(duration: Duration) -> bool {
    (Duration::from_millis(5)..=Duration::from_secs(10)).contains(&duration)
}
pub const DIRECTIONS: [[i32; 2]; 8] = [
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
    [0, -1],
    [1, -1],
    [1, 0],
    [1, 1],
];
pub fn direction(from: [u16; 2], to: [u16; 2]) -> Result<u8> {
    let delta = [
        i32::from(to[0]) - i32::from(from[0]),
        i32::from(to[1]) - i32::from(from[1]),
    ];
    DIRECTIONS
        .iter()
        .position(|d| *d == delta)
        .map(|n| n as u8)
        .ok_or("Walk must advance one adjacent tile".into())
}
pub(crate) mod casting;
mod life;
pub use casting::CastRequirements;
pub(crate) use life::Life;
#[derive(Default)]
pub struct Movement {
    pub(crate) casting: casting::Casting,
    status_flags: u64,
    life: Life,
    booth: Option<u32>,
    pub snapshot: Option<Snapshot>,
    route: VecDeque<[u16; 2]>,
    jump: Option<([u16; 2], Duration, u16)>,
    running: bool,
    durations: [Duration; 4],
    right_foot: bool,
    jumps: VecDeque<[u16; 2]>,
    face: Option<u16>,
    social: Option<crate::social::Social>,
}
impl Movement {
    // 0x4c330e queues Sit once on acknowledgement. A later social action
    // is a deliberate pose change and must not restart Sit each tick.
    pub(crate) fn vending(&mut self, booth: Option<u32>, facing: u16) {
        if self.booth == booth {
            return;
        }
        self.booth = booth;
        self.stun_stop();
        if let Some(s) = &mut self.snapshot {
            s.epoch = s.epoch.wrapping_add(1);
            if booth.is_some() {
                if facing <= 7 {
                    s.location.facing = facing;
                }
                self.social = Some(crate::social::Social::Sit);
            }
        }
    }
    pub fn set_status_flags(&mut self, flags: u64) {
        self.status_flags = flags;
    }
    pub fn transfer(&mut self, location: WorldLocation) {
        if let Some(old) = self.snapshot {
            self.activate(old.identity, location);
            if let Some(s) = &mut self.snapshot {
                s.epoch = old.epoch.wrapping_add(1);
            }
        }
    }
    pub fn activate(&mut self, identity: u32, location: WorldLocation) {
        *self = Self {
            snapshot: Some(Snapshot {
                identity,
                location,
                epoch: 0,
                step: None,
                previous_step: None,
                sent: 0,
                confirmed: Some([location.x, location.y]),
                social: None,
                social_echo: None,
            }),
            ..Self::default()
        };
    }
    pub fn clear_social(&mut self) {
        self.social = None;
        if let Some(snapshot) = &mut self.snapshot {
            snapshot.social = None;
            snapshot.social_echo = None;
        }
    }
    /// Immediately halts all queued future locomotion in place (for native spell-hit
    /// stun `Conquer.exe 0x4921e2` -> `0x4d59d1`), while preserving any already-sent
    /// in-flight `step`/`previous_step` so the hero finishes the committed step
    /// smoothly without teleporting to its destination.
    pub fn stun_stop(&mut self) {
        self.route.clear();
        self.jump = None;
        self.face = None;
        self.social = None;
        if let Some(snapshot) = &mut self.snapshot {
            snapshot.social = None;
            snapshot.social_echo = None;
        }
    }
    pub fn plan(&mut self, mut plan: Plan) -> Result<()> {
        plan.validate()?;
        if !self.life.permits(&mut plan)
            || !self.snapshot.is_some_and(|snapshot| plan.matches(snapshot))
        {
            return Ok(());
        }
        if self.booth.is_some() {
            // A turn never cancels the pending Sit or restarts the current pose.
            match plan {
                Plan::Face { facing, .. } => self.face = Some(facing),
                Plan::Social { action, .. } => self.social = Some(action),
                _ => {}
            }
            return Ok(());
        }
        self.route.clear();
        self.jump = None;
        self.face = None;
        self.social = None;
        match plan {
            Plan::Route {
                cells,
                running,
                durations,
                ..
            } => {
                self.route = cells.into();
                self.running = running;
                self.durations = durations;
            }
            Plan::Jump {
                to,
                duration,
                facing,
                ..
            } => self.jump = Some((to, duration, facing)),
            Plan::Stop { .. } => {}
            Plan::Face { facing, .. } => self.face = Some(facing),
            Plan::Social { action, .. } => self.social = Some(action),
        }
        Ok(())
    }
    pub(crate) fn check_gate(&mut self, entities: &crate::entities::Entities) {
        let Some(s) = self.snapshot.filter(|s| s.location.map == 1038) else {
            return;
        };
        let next = self
            .jump
            .map(|j| j.0)
            .or_else(|| self.route.front().copied());
        if next.is_some_and(|to| entities.gates(s.location.map).crosses(s.destination(), to)) {
            self.route.clear();
            self.jump = None;
        }
    }
    pub fn advance(&mut self, now: Instant, timestamp: u32) -> Result<Option<Vec<u8>>> {
        let Some(snapshot) = &mut self.snapshot else {
            return Ok(None);
        };
        if snapshot
            .step
            .is_some_and(|step| now.saturating_duration_since(step.started) < step.duration)
        {
            return Ok(None);
        }
        let from = snapshot.destination();
        if let Some(action) = self.social.take() {
            snapshot.social_echo = None;
            snapshot.sent = snapshot.sent.wrapping_add(1);
            snapshot.social = Some(SocialPose {
                action,
                started: now,
                sequence: snapshot.sent,
                cool: None,
            });
            snapshot.step = None;
            snapshot.previous_step = None;
            return Ok(Some(
                Action {
                    timestamp,
                    identity: snapshot.identity,
                    data: action.id(),
                    x: from[0],
                    y: from[1],
                    facing: snapshot.location.facing,
                    subtype: 81,
                }
                .encode(),
            ));
        }
        if let Some(facing) = self.face.take() {
            snapshot.location.facing = facing;
            snapshot.step = None;
            snapshot.previous_step = None;
            return Ok(Some(
                Action {
                    timestamp,
                    identity: snapshot.identity,
                    data: 0,
                    x: from[0],
                    y: from[1],
                    facing,
                    subtype: 79,
                }
                .encode(),
            ));
        }
        let started = snapshot
            .step
            .and_then(|step| {
                let end = step.started + step.duration;
                (now.saturating_duration_since(end)
                    <= Duration::from_millis(50).min(step.duration / 2))
                .then_some(end)
            })
            .unwrap_or(now);
        let (to, kind, duration, packet) = if let Some((to, duration, facing)) = self.jump.take() {
            let bytes = Action {
                timestamp,
                identity: snapshot.identity,
                data: u32::from(to[0]) | (u32::from(to[1]) << 16),
                x: from[0],
                y: from[1],
                facing,
                subtype: 133,
            }
            .encode();
            snapshot.location.facing = facing;
            if self.jumps.len() == 64 {
                self.jumps.pop_front();
            }
            self.jumps.push_back(to);
            (
                to,
                Kind::Jump,
                crate::combat::locomotion_duration(duration, self.status_flags),
                bytes,
            )
        } else if let Some(to) = self.route.pop_front() {
            let facing = direction(from, to)?;
            let duration = crate::combat::locomotion_duration(
                self.durations[usize::from(self.running) * 2 + usize::from(self.right_foot)],
                self.status_flags,
            );
            let kind = Kind::Walk {
                running: self.running,
                right_foot: self.right_foot,
            };
            self.right_foot = !self.right_foot;
            let mut bytes = vec![0; 12];
            bytes[..2].copy_from_slice(&12_u16.to_le_bytes());
            bytes[2..4].copy_from_slice(&1005_u16.to_le_bytes());
            bytes[4..8].copy_from_slice(&snapshot.identity.to_le_bytes());
            bytes[8] = facing;
            bytes[9] = u8::from(self.running);
            snapshot.location.facing = u16::from(facing);
            (to, kind, duration, bytes)
        } else {
            if snapshot.step.is_some() {
                snapshot.previous_step = snapshot.step;
            }
            snapshot.step = None;
            return Ok(None);
        };
        snapshot.sent = snapshot.sent.wrapping_add(1);
        snapshot.location.x = to[0];
        snapshot.social = None;
        snapshot.location.y = to[1];
        if snapshot.step.is_some() {
            snapshot.previous_step = snapshot.step;
        }
        snapshot.step = Some(Step {
            from,
            to,
            kind,
            started,
            duration,
            sequence: snapshot.sent,
        });
        Ok(Some(packet))
    }
    pub fn receive(&mut self, action: Action, timestamp: u32) -> Result<Option<Vec<u8>>> {
        let Some(snapshot) = self.snapshot else {
            return Ok(None);
        };
        if action.identity != snapshot.identity && action.subtype != 74 {
            return Ok(None);
        }
        if action.subtype == 79 {
            if action.facing <= 7 {
                self.snapshot
                    .as_mut()
                    .expect("active movement")
                    .location
                    .facing = action.facing;
            }
            return Ok(None);
        }
        if action.subtype == 81 {
            self.snapshot.as_mut().expect("active movement").social_echo = Some(action.data);
            let motion = action.data & 0xffff;
            if motion == 100 {
                self.snapshot.as_mut().expect("active movement").social = None;
            } else if let Some(social) = crate::social::Social::from_id(motion)
                && snapshot.social.is_none_or(|s| s.action != social)
            {
                self.snapshot.as_mut().expect("active movement").social = Some(SocialPose {
                    action: social,
                    started: Instant::now(),
                    sequence: snapshot.sent,
                    cool: None,
                });
            }
            if motion == 230
                && let Some(pose) = &mut self.snapshot.as_mut().expect("active movement").social
                && pose.action == crate::social::Social::Cool
                && pose.cool.is_none()
                && (action.data >> 16) as u8 != 0
            {
                pose.cool = Some(CoolEcho {
                    profession: (action.data >> 16) as u8,
                    full_set: action.data >> 24 != 0,
                    started: Instant::now(),
                });
            }
            return Ok(None);
        }
        let position = match action.subtype {
            108 => [action.x, action.y],
            133 => [action.data as u16, (action.data >> 16) as u16],
            74 | 86 => [action.x, action.y],
            _ => return Ok(None),
        };
        if action.subtype == 133 && snapshot.confirmed == Some(position) {
            return Ok(None);
        }
        if action.subtype == 133
            && let Some(index) = self.jumps.iter().position(|to| *to == position)
        {
            self.jumps.drain(..=index);
            self.snapshot.as_mut().expect("active movement").confirmed = Some(position);
            return Ok(None);
        }
        self.route.clear();
        self.jump = None;
        self.jumps.clear();
        self.face = None;
        self.social = None;
        let current = self.snapshot.as_mut().expect("active movement");
        current.location.x = position[0];
        current.location.y = position[1];
        if [74, 86].contains(&action.subtype) && action.facing <= 7 {
            current.location.facing = action.facing;
        }
        current.confirmed = Some(position);
        current.epoch = current.epoch.wrapping_add(1);
        current.step = None;
        current.previous_step = None;
        current.social = None;
        current.social_echo = None;
        if action.subtype == 108 {
            return Ok(Some(
                Action {
                    timestamp,
                    identity: snapshot.identity,
                    data: u32::from(position[0]) | (u32::from(position[1]) << 16),
                    x: 0,
                    y: 0,
                    facing: snapshot.location.facing,
                    subtype: 138,
                }
                .encode(),
            ));
        }
        Ok(None)
    }
}
#[cfg(test)]
#[path = "tests/movement.rs"]
mod tests;
