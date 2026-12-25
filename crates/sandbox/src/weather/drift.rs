//! Falling leaves (0x494909, 0x4944c9): they start anchored to the map, drift
//! down, then lie for a while where the ground is open.

use super::{Count, Frame, Ramp, Shape, heading};
use crate::fireworks::Rng;

const POOL: usize = 200;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum State {
    #[default]
    Free,
    Falling,
    Lying,
}

#[derive(Clone, Default)]
struct Leaf {
    state: State,
    since: u32,
    life: u32,
    origin: [i32; 2],
    ground: [i32; 2],
    linger: bool,
    base: u32,
    shown: u32,
    speed: i32,
    pull: i32,
    push: i32,
    sin: i32,
    cos: i32,
    frames: u32,
    age: i32,
}

pub(super) struct Leaves {
    pub count: Count,
    /// `None` for the two kinds the client loads no art for.
    section: Option<&'static str>,
    angle: i32,
    leaves: Vec<Leaf>,
}

impl Leaves {
    /// `kind` is the effect number less two.
    pub fn new(kind: u32, angle: i32, intensity: i32) -> Self {
        let section = match kind {
            1 => Some("Leaf1"),
            2 => Some("Leaf2"),
            3 => Some("Leaf3"),
            4 => Some("Leaf4"),
            5 => Some("Leaf5"),
            6 | 7 => Some("Leaf6"),
            8 => Some("flying1"),
            _ => None,
        };
        Self {
            count: Count {
                now: i32::from(section.is_some()),
                target: intensity.clamp(5, 200),
                ramp: Ramp::In,
            },
            section,
            angle: angle.clamp(-45, 45),
            leaves: vec![Leaf::default(); POOL],
        }
    }
    pub fn update(&mut self, angle: i32, intensity: i32, rng: &mut Rng) {
        self.angle = angle.clamp(-45, 45);
        self.count.retarget(intensity.min(199));
        for leaf in &mut self.leaves {
            let (sin, cos) = heading(self.angle, rng);
            (leaf.sin, leaf.cos) = (sin, cos.unwrap_or(0));
        }
    }
    fn spawn(&self, frame: &mut Frame) -> Leaf {
        let angle = self.angle;
        let width = frame.view.size[0];
        let x = if angle < 0 {
            frame.rng.below(width - angle * 10) + 20
        } else {
            frame.rng.below(width + angle * 10) - angle * 10
        };
        let y = frame.rng.below(250) - 120;
        let roll = frame.rng.below(32) + 4;
        let wind = frame.rng.below(8) + angle;
        let depth = roll % 36;
        let (sin, cos) = heading(wind, frame.rng);
        let base = (roll / 9 * 6) as u32;
        Leaf {
            state: State::Falling,
            since: frame.now,
            life: (sin.abs() * 9000 / 1000 + 500 + (36 - depth) * 10_000 / 36) as u32,
            origin: frame.view.world([x, y]),
            ground: [0, 0],
            linger: true,
            base,
            shown: base,
            speed: (36 - depth) * 4 / 36 + 4,
            pull: (36 - depth) * 2 / 36 + 2,
            push: depth * 16 / 36 + 2,
            sin,
            cos: cos.unwrap_or(0),
            frames: 0,
            age: 0,
        }
    }
    fn fall(section: &'static str, leaf: &mut Leaf, frame: &mut Frame) {
        let elapsed = frame.now.wrapping_sub(leaf.since);
        if elapsed >= leaf.life && leaf.state == State::Falling {
            leaf.state = State::Lying;
            leaf.since = frame.now;
            match (frame.blocked)(leaf.ground) {
                Some(blocked) => leaf.linger = !blocked,
                None => leaf.state = State::Free,
            }
        }
        let sprite = |at: [i32; 2], shown: u32, opacity: i32| Shape::Sprite {
            section,
            frame: shown,
            at,
            anchored: true,
            opacity: opacity.clamp(0, 255) as u8,
            tint: None,
        };
        match leaf.state {
            State::Free => {}
            State::Falling => {
                let t = f64::from(frame.now.wrapping_sub(leaf.since));
                let travel =
                    ((f64::from(leaf.pull) * t / 3600.0 + f64::from(leaf.push)) * t / 180.0) as i32;
                if travel <= 0 && t != 0.0 {
                    leaf.state = State::Free;
                    return;
                }
                let start = frame.view.screen(leaf.origin);
                let at = [
                    leaf.speed * leaf.sin * travel / 1000 / 10 + start[0],
                    leaf.cos * leaf.speed * travel / 1000 / 10 + start[1],
                ];
                if leaf.frames % 3 == 1 {
                    leaf.shown += 1;
                }
                if leaf.shown >= leaf.base + 6 {
                    leaf.shown = leaf.base;
                }
                frame
                    .out
                    .push(sprite(frame.view.world(at), leaf.shown, 255));
                leaf.ground = frame.view.world([
                    at[0] + leaf.speed * leaf.sin / 1000,
                    at[1] + leaf.cos * leaf.speed / 1000,
                ]);
                leaf.frames += 1;
            }
            State::Lying => {
                leaf.age += 1;
                let [x, y] = frame.view.screen(leaf.ground);
                let [width, height] = frame.view.size;
                if x < -5 || x > width || y < -5 || y > height {
                    leaf.state = State::Free;
                } else if !leaf.linger {
                    // Blocked ground, water among it, swallows leaves quickly.
                    if leaf.age > 20 {
                        leaf.state = State::Free;
                    }
                    frame
                        .out
                        .push(sprite(leaf.ground, leaf.shown, (21 - leaf.age) * 10));
                } else if leaf.age <= 480 {
                    frame
                        .out
                        .push(sprite(leaf.ground, leaf.shown, 250 - leaf.age / 2));
                } else {
                    leaf.state = State::Free;
                }
            }
        }
    }
    pub fn step(&mut self, frame: &mut Frame) -> bool {
        let Some(section) = self.section else {
            return false;
        };
        let mut index = 0;
        while (index as i32) < self.count.now {
            let chance = 100 - (self.count.now * 2).min(99);
            if !self.count.step(frame.rng, chance, 3, 1) {
                return false;
            }
            self.count.now = self.count.now.min(POOL as i32);
            if self.leaves[index].state == State::Free {
                self.leaves[index] = self.spawn(frame);
            }
            Self::fall(section, &mut self.leaves[index], frame);
            index += 1;
        }
        true
    }
}
