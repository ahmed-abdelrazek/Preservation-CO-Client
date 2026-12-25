//! The weather behind a `1016` packet, after Conquer.exe 5065 0x498c0c and the
//! seven effect families it drives. See docs/actors-combat.md.

use crate::fireworks::Rng;
use sandbox_data::{ini::SectionCatalog, weather_sound};
use sandbox_net::packet;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

mod drift;
mod fall;
mod roam;

/// Conquer 0x468d1d runs a client frame at most every 25 ms.
pub const STEP: Duration = Duration::from_millis(25);
/// A longer stall is skipped rather than replayed.
const CATCH_UP: u32 = 8;
/// The `Ripple` and `RippleWater` sections of `ani/weather.ani`.
pub const RIPPLE_FRAMES: u32 = 7;
pub const WATER_FRAMES: u32 = 12;
/// Every `ani/weather.ani` section a family draws.
pub const SECTIONS: [&str; 12] = [
    "Ripple",
    "RippleWater",
    "Snow",
    "dandelion",
    "flying1",
    "firebug",
    "Leaf1",
    "Leaf2",
    "Leaf3",
    "Leaf4",
    "Leaf5",
    "Leaf6",
];

/// Frame paths by section; a section the install lacks is left out.
pub type Art = HashMap<&'static str, Vec<String>>;

pub fn art(catalog: &[u8]) -> Art {
    let catalog = SectionCatalog::parse(catalog);
    SECTIONS
        .iter()
        .filter_map(|name| Some((*name, crate::map::frames(&catalog, name).ok()?)))
        .collect()
}

/// The direction tables at 0x55fc58 and 0x55fc74: sine and cosine, ×1000, in
/// steps of ten degrees.
const SIN: [i32; 7] = [0, 173, 342, 500, 642, 766, 766];
const COS: [i32; 7] = [1000, 984, 939, 866, 766, 642, 642];

/// One thing a native frame drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A frame of an `ani/weather.ani` section, placed by its top-left corner.
    /// Anchored positions are map pixels; the others are view pixels.
    Sprite {
        section: &'static str,
        frame: u32,
        at: [i32; 2],
        anchored: bool,
        opacity: u8,
        tint: Option<u32>,
    },
    /// A one-pixel line in view pixels; `color` is ARGB.
    Line {
        from: [i32; 2],
        to: [i32; 2],
        color: u32,
    },
    /// A two-pixel square in view pixels.
    Dot { at: [i32; 2], color: u32 },
}

/// The camera's top-left corner in map pixels and the view size.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub origin: [i32; 2],
    pub size: [i32; 2],
}
impl View {
    fn world(self, screen: [i32; 2]) -> [i32; 2] {
        [screen[0] + self.origin[0], screen[1] + self.origin[1]]
    }
    fn screen(self, world: [i32; 2]) -> [i32; 2] {
        [world[0] - self.origin[0], world[1] - self.origin[1]]
    }
}

/// What one step of a family may read and write.
struct Frame<'a> {
    view: View,
    /// Simulation time in milliseconds.
    now: u32,
    rng: &'a mut Rng,
    out: &'a mut Vec<Shape>,
    /// Whether the map blocks a point; `None` is off the map.
    blocked: &'a dyn Fn([i32; 2]) -> Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ramp {
    Hold,
    In,
    Out,
    Adjust,
}

/// How many particles are live, and where that number is heading.
#[derive(Clone, Copy)]
struct Count {
    now: i32,
    target: i32,
    ramp: Ramp,
}
impl Count {
    fn retarget(&mut self, target: i32) {
        if self.now != target {
            self.ramp = Ramp::Adjust;
            self.target = target;
        }
    }
    fn stop(&mut self) {
        self.ramp = Ramp::Out;
    }
    /// Moves one particle up or down with probability `1 / chance`. Falling
    /// stops at `hold`. Returns false once a stopping effect is below `least`.
    fn step(&mut self, rng: &mut Rng, chance: i32, least: i32, hold: i32) -> bool {
        let change = match self.ramp {
            Ramp::In => i32::from(self.now < self.target),
            Ramp::Out if self.now < least => return false,
            Ramp::Out => -1,
            Ramp::Adjust if self.now < self.target => 1,
            Ramp::Adjust if self.now > self.target && self.now > hold => -1,
            Ramp::Adjust | Ramp::Hold => 0,
        };
        if change != 0 && rng.below(chance) == 0 {
            self.now += change;
        }
        true
    }
}

/// `sin` and `cos` for a direction, with the native per-particle jitter. `None`
/// for the cosine means the native read runs off its table.
fn heading(angle: i32, rng: &mut Rng) -> (i32, Option<i32>) {
    let mut index = || ((angle.abs() + rng.below(10)) / 10) as usize;
    let at = index();
    let sine = SIN
        .get(at)
        .or_else(|| COS.get(at - SIN.len()))
        .map_or(0, |v| *v);
    let cosine = COS.get(index()).copied();
    (if angle < 0 { -sine } else { sine }, cosine)
}

enum Family {
    Rain(fall::Rain),
    Snow(fall::Snow),
    Sand(fall::Sand),
    Leaves(drift::Leaves),
    Flyers(roam::Flyers),
    Fireflies(roam::Fireflies),
}

impl Family {
    /// 0x498c0c. Effects with no family, or whose art 5065 does not ship (the
    /// clouds of effect 20), draw nothing.
    fn start(
        effect: u32,
        angle: i32,
        intensity: i32,
        color: u32,
        frame: &mut Frame,
    ) -> Option<Self> {
        Some(match effect {
            1 => Self::Rain(fall::Rain::new(angle, intensity, color)),
            2 => Self::Snow(fall::Snow::new(angle, intensity)),
            3..=10 => Self::Leaves(drift::Leaves::new(effect - 2, angle, intensity)),
            13 => Self::Sand(fall::Sand::new(angle, intensity)),
            14 => Self::Flyers(roam::Flyers::new("flying1", frame)),
            18 => Self::Flyers(roam::Flyers::new("dandelion", frame)),
            19 => Self::Fireflies(roam::Fireflies::new(intensity, frame)),
            _ => return None,
        })
    }
    /// 0x498e4b.
    fn update(&mut self, angle: i32, intensity: i32, rng: &mut Rng) {
        match self {
            Self::Rain(f) => f.update(angle, intensity, rng),
            Self::Snow(f) => f.update(angle, intensity, rng),
            Self::Sand(f) => f.update(angle, intensity, rng),
            Self::Leaves(f) => f.update(angle, intensity, rng),
            Self::Flyers(f) => f.update(intensity),
            Self::Fireflies(f) => f.update(intensity),
        }
    }
    /// 0x498fc4: thin out until nothing is left.
    fn stop(&mut self) {
        match self {
            Self::Rain(f) => f.count.stop(),
            Self::Snow(f) => f.count.stop(),
            Self::Sand(f) => f.count.stop(),
            Self::Leaves(f) => f.count.stop(),
            Self::Flyers(f) => f.count.stop(),
            Self::Fireflies(f) => f.count.stop(),
        }
    }
    fn count(&self) -> i32 {
        match self {
            Self::Rain(f) => f.count.now,
            Self::Snow(f) => f.count.now,
            Self::Sand(f) => f.count.now,
            Self::Leaves(f) => f.count.now,
            Self::Flyers(f) => f.count.now,
            Self::Fireflies(f) => f.count.now,
        }
    }
    /// Returns false once a stopped effect has emptied.
    fn step(&mut self, frame: &mut Frame) -> bool {
        match self {
            Self::Rain(f) => f.step(frame),
            Self::Snow(f) => f.step(frame),
            Self::Sand(f) => f.step(frame),
            Self::Leaves(f) => f.step(frame),
            Self::Flyers(f) => f.step(frame),
            Self::Fireflies(f) => f.step(frame),
        }
    }
}

pub struct Sky {
    /// The server value and packet count last seen.
    seen: Option<(packet::Weather, u32)>,
    /// The last accepted packet, which names the running effect.
    source: Option<packet::Weather>,
    effect: u32,
    family: Option<Family>,
    shapes: Vec<Shape>,
    rng: Rng,
    ticks: u32,
    last: Option<Instant>,
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            seen: None,
            source: None,
            effect: 0,
            family: None,
            shapes: Vec::new(),
            rng: Rng(0x5065),
            ticks: 0,
            last: None,
        }
    }
}

impl Sky {
    /// Map change or sign-out: the client releases every effect at once.
    pub fn clear(&mut self) {
        self.seen = None;
        self.source = None;
        self.effect = 0;
        self.family = None;
        self.shapes.clear();
        self.last = None;
    }
    /// Takes the server's current weather and runs every frame due by `now`.
    pub fn advance(
        &mut self,
        now: Instant,
        server: Option<(packet::Weather, u32)>,
        view: View,
        blocked: &dyn Fn([i32; 2]) -> Option<bool>,
    ) {
        let due = match self.last {
            None => {
                self.last = Some(now);
                1
            }
            Some(last) => {
                let due = (now.saturating_duration_since(last).as_millis() / STEP.as_millis())
                    .min(u128::from(u32::MAX)) as u32;
                self.last = Some(if due > CATCH_UP {
                    now
                } else {
                    last + STEP * due
                });
                due.min(CATCH_UP)
            }
        };
        if server != self.seen {
            self.seen = server;
            let mut frame = Frame {
                view,
                now: self.ticks.wrapping_mul(STEP.as_millis() as u32),
                rng: &mut self.rng,
                out: &mut self.shapes,
                blocked,
            };
            match server {
                None => self.family.iter_mut().for_each(Family::stop),
                Some((w, _)) => {
                    // 0x4e7814 rejects these outright.
                    let valid = matches!(w.weather_type, 1..=5 | 7..=11)
                        && (0..0x3ff).contains(&w.intensity)
                        && (0..360).contains(&w.direction);
                    if valid {
                        let effect =
                            weather_sound::effect(w.weather_type, w.appearance).unwrap_or(0);
                        let angle = if w.direction > 180 {
                            w.direction - 360
                        } else {
                            w.direction
                        };
                        match &mut self.family {
                            family if effect == 0 => family.iter_mut().for_each(Family::stop),
                            Some(family) if effect == self.effect => {
                                if w.intensity == 0 {
                                    family.stop();
                                } else {
                                    self.source = Some(w);
                                    family.update(angle, w.intensity, frame.rng);
                                }
                            }
                            family => {
                                self.effect = effect;
                                self.source = Some(w);
                                *family = Family::start(
                                    effect,
                                    angle,
                                    w.intensity,
                                    w.appearance,
                                    &mut frame,
                                );
                            }
                        }
                    }
                }
            }
        }
        for _ in 0..due {
            self.ticks = self.ticks.wrapping_add(1);
            self.shapes.clear();
            let Some(family) = &mut self.family else {
                continue;
            };
            let mut frame = Frame {
                view,
                now: self.ticks.wrapping_mul(STEP.as_millis() as u32),
                rng: &mut self.rng,
                out: &mut self.shapes,
                blocked,
            };
            if !family.step(&mut frame) {
                self.family = None;
                self.effect = 0;
                self.shapes.clear();
            }
        }
    }
    /// The latest frame.
    pub fn shapes(&self) -> &[Shape] {
        &self.shapes
    }
    /// The running effect with, in place of intensity, what its native loop
    /// volume follows: the live particle count, or the fliers' own level.
    pub fn audible(&self) -> Option<packet::Weather> {
        let level = match self.family.as_ref()? {
            Family::Flyers(f) => f.level,
            family => family.count().max(1),
        };
        self.source.map(|source| packet::Weather {
            intensity: level,
            ..source
        })
    }
}

#[cfg(test)]
#[path = "tests/weather.rs"]
mod tests;
