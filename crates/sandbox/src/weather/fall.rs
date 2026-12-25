//! Rain (0x495d55, 0x49573f), snow (0x49534e, 0x494f2b) and blowing sand
//! (0x4966c7, 0x4961f2): the families that fall or blow across the view.

use super::{Count, Frame, RIPPLE_FRAMES, Ramp, Shape, WATER_FRAMES, heading};
use crate::fireworks::Rng;

const POOL: usize = 512;
const WHITE: u32 = 0xff_ffff;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum State {
    #[default]
    Free,
    Flying,
    Landed,
}

fn ramped(count: i32) -> Count {
    Count {
        now: 0,
        target: count,
        ramp: Ramp::In,
    }
}

#[derive(Clone, Default)]
struct Drop {
    state: State,
    since: u32,
    life: u32,
    length: i32,
    depth: i32,
    start: [i32; 2],
    sin: i32,
    cos: i32,
    alpha: i32,
    end: [i32; 2],
    water: bool,
    splash: u32,
}

pub(super) struct Rain {
    pub count: Count,
    angle: i32,
    color: u32,
    drops: Vec<Drop>,
}

impl Rain {
    pub fn new(angle: i32, intensity: i32, color: u32) -> Self {
        let target = if intensity < 2 {
            20
        } else {
            intensity.min(512)
        };
        Self {
            count: Count {
                now: 4,
                ..ramped(target)
            },
            angle: angle.clamp(-40, 40),
            color,
            drops: vec![Drop::default(); POOL],
        }
    }
    pub fn update(&mut self, angle: i32, intensity: i32, rng: &mut Rng) {
        self.angle = angle.clamp(-40, 40);
        self.count.retarget(intensity.clamp(2, 512));
        for drop in &mut self.drops {
            let (sin, cos) = heading(self.angle, rng);
            (drop.sin, drop.cos) = (sin, cos.unwrap_or(0));
        }
    }
    fn spawn(&self, frame: &mut Frame) -> Drop {
        let angle = self.angle;
        let width = frame.view.size[0];
        let x = if angle < 0 {
            frame.rng.below(width - angle * 12) + 10
        } else {
            frame.rng.below(width + angle * 12) - angle * 12
        };
        let roll = if frame.rng.below(2) == 1 {
            frame.rng.below(16) + 20
        } else {
            frame.rng.below(35) + 1
        };
        let depth = roll % 36;
        let table = (angle.abs() / 10) as usize;
        let sin = super::SIN[table] * angle.signum();
        let longest = if width == 1024 { 4600 } else { 3600 };
        let intensity = self.count.target;
        Drop {
            state: State::Flying,
            since: frame.now,
            life: (((sin.abs() / 10 + longest) * (36 - depth)) / 36) as u32,
            length: (36 - depth) * 4 / 36 + 6 + intensity / 400,
            depth,
            start: [x, -10],
            sin,
            cos: super::COS[table],
            alpha: match intensity / 170 {
                0 => 0x92,
                1 => 0xa6,
                _ => 0xb0,
            },
            end: [0, 0],
            water: false,
            splash: 0,
        }
    }
    /// The appearance colour, darkened and thinned with depth.
    fn shade(&self, drop: &Drop) -> u32 {
        let depth = drop.depth;
        let channel = |value: u32| (value as i32 - depth).max(0) as u32;
        let rgb = if self.color == WHITE {
            let grey = (0xd6 - depth * 3) as u32;
            grey << 16 | grey << 8 | grey
        } else {
            channel(self.color >> 16 & 0xff) << 16
                | channel(self.color >> 8 & 0xff) << 8
                | channel(self.color & 0xff)
        };
        ((drop.alpha - depth) as u32) << 24 | rgb
    }
    fn fly(&self, drop: &mut Drop, frame: &mut Frame) {
        let mut elapsed = frame.now.wrapping_sub(drop.since);
        if elapsed >= drop.life {
            match drop.state {
                State::Flying => {
                    drop.state = State::Landed;
                    drop.since = frame.now;
                    elapsed = 0;
                    drop.life = ((36 - drop.depth) * 1800 / 36 + (drop.sin + 8) * 10) as u32;
                    drop.water = (frame.blocked)(drop.end) == Some(true);
                }
                _ => drop.state = State::Free,
            }
        }
        match drop.state {
            State::Free => {}
            State::Flying => {
                let f = elapsed as f32 * 0.002_631_579;
                let accel = ((36 - drop.depth) / 9) as f32;
                let travel = accel * f * f * 0.5 + (drop.depth + 1) as f32 * f;
                let along = |unit: i32, origin: i32| {
                    ((unit * drop.length) as f32 * travel * 0.001 + origin as f32) as i32
                };
                let from = [
                    along(drop.sin, drop.start[0]),
                    along(drop.cos, drop.start[1]),
                ];
                let to = [
                    from[0] + drop.length * drop.sin / 1000,
                    from[1] + drop.length * drop.cos / 1000,
                ];
                frame.out.push(Shape::Line {
                    from,
                    to,
                    color: self.shade(drop),
                });
                drop.end = frame.view.world(to);
            }
            State::Landed => {
                let (section, frames) = if drop.water {
                    ("RippleWater", WATER_FRAMES)
                } else {
                    ("Ripple", RIPPLE_FRAMES)
                };
                // Water splashes step before drawing, so they skip frame 0.
                let shown = drop.splash + u32::from(drop.water);
                drop.splash += 1;
                if shown >= frames {
                    drop.state = State::Free;
                    return;
                }
                let tint = (self.color != WHITE).then_some(self.color & WHITE);
                frame.out.push(Shape::Sprite {
                    section,
                    frame: shown,
                    at: drop.end,
                    anchored: true,
                    opacity: if tint.is_some() { 200 } else { 255 },
                    tint,
                });
            }
        }
    }
    pub fn step(&mut self, frame: &mut Frame) -> bool {
        let mut index = 0;
        // The count can change inside the pass, as it does natively.
        while (index as i32) < self.count.now {
            let chance = (200 - self.count.now.min(199)).max(100);
            if !self.count.step(frame.rng, chance, 2, 2) {
                return false;
            }
            self.count.now = self.count.now.min(POOL as i32);
            let mut drop = std::mem::take(&mut self.drops[index]);
            if drop.state == State::Free {
                drop = self.spawn(frame);
            }
            self.fly(&mut drop, frame);
            self.drops[index] = drop;
            index += 1;
        }
        true
    }
}

#[derive(Clone, Default)]
struct Flake {
    state: State,
    since: u32,
    life: u32,
    speed: i32,
    start: [i32; 2],
    sin: i32,
    cos: i32,
    depth: i32,
    ground: [i32; 2],
    age: i32,
}

pub(super) struct Snow {
    pub count: Count,
    angle: i32,
    flakes: Vec<Flake>,
}

impl Snow {
    pub fn new(angle: i32, intensity: i32) -> Self {
        Self {
            count: Count {
                now: 4,
                ..ramped(intensity.clamp(1, 512))
            },
            angle: angle.clamp(-30, 30),
            flakes: vec![Flake::default(); POOL],
        }
    }
    pub fn update(&mut self, angle: i32, intensity: i32, rng: &mut Rng) {
        self.angle = angle.clamp(-30, 30);
        self.count.retarget(intensity.clamp(2, 512));
        for flake in &mut self.flakes {
            let (sin, cos) = heading(self.angle, rng);
            (flake.sin, flake.cos) = (sin, cos.unwrap_or(0));
        }
    }
    fn spawn(&self, frame: &mut Frame) -> Flake {
        let width = frame.view.size[0];
        let x = match self.angle {
            ..-2 => frame.rng.below(width + 400),
            -2..5 => frame.rng.below(width + 300) - 150,
            _ => frame.rng.below(width + 500) - 500,
        };
        let y = -20 - frame.rng.below(50);
        let depth = (frame.rng.below(16) + 4) % 16;
        let wind = self.angle - frame.rng.below(5);
        let (sin, cos) = heading(wind, frame.rng);
        Flake {
            state: State::Flying,
            since: frame.now,
            life: (sin.abs() * 2500 / 1000 + 600 + (24 - depth) * 6000 / 24) as u32,
            speed: (16 - depth) / 16 + 2,
            start: [x, y],
            sin,
            cos: cos.unwrap_or(0),
            depth,
            ground: [0, 0],
            age: 0,
        }
    }
    fn fall(flake: &mut Flake, frame: &mut Frame) {
        let mut elapsed = frame.now.wrapping_sub(flake.since);
        if elapsed >= flake.life {
            match flake.state {
                State::Flying => {
                    flake.state = State::Landed;
                    flake.since = frame.now;
                    elapsed = 0;
                    flake.life = 2000;
                }
                _ => flake.state = State::Free,
            }
        }
        match flake.state {
            State::Free => {}
            State::Flying => {
                let travel = (flake.speed as u32 * elapsed * 10 / 20) as i32;
                if travel == 0 && elapsed != 0 {
                    flake.state = State::Free;
                    return;
                }
                let mut at = [
                    flake.start[0] + flake.sin * travel / 10 / 1000,
                    flake.start[1] + flake.cos * travel / 10 / 1000,
                ];
                flake.ground = frame.view.world(at);
                if frame.rng.below(6) == 1 {
                    at[0] += 3 - frame.rng.below(6);
                }
                frame.out.push(Shape::Sprite {
                    section: "Snow",
                    frame: 0,
                    at,
                    anchored: false,
                    opacity: ((41 - flake.depth) * 6) as u8,
                    tint: None,
                });
            }
            State::Landed => {
                frame.out.push(Shape::Sprite {
                    section: "Snow",
                    frame: 0,
                    at: flake.ground,
                    anchored: true,
                    opacity: (242 - flake.age * 8) as u8,
                    tint: None,
                });
                flake.age += 1;
                if flake.age > 29 {
                    flake.state = State::Free;
                    flake.age = 0;
                }
            }
        }
    }
    pub fn step(&mut self, frame: &mut Frame) -> bool {
        let mut index = 0;
        while (index as i32) < self.count.now {
            let chance = 200 - self.count.now.min(199);
            if !self.count.step(frame.rng, chance, 2, 15) {
                return false;
            }
            self.count.now = self.count.now.min(POOL as i32);
            if self.flakes[index].state == State::Free {
                self.flakes[index] = self.spawn(frame);
            }
            Self::fall(&mut self.flakes[index], frame);
            index += 1;
        }
        true
    }
}

#[derive(Clone, Default)]
struct Grain {
    live: bool,
    since: u32,
    life: u32,
    length: i32,
    depth: i32,
    start: [i32; 2],
    heading: i32,
    sin: i32,
    cos: Option<i32>,
    heavy: i32,
}

pub(super) struct Sand {
    pub count: Count,
    angle: i32,
    grains: Vec<Grain>,
}

impl Sand {
    pub fn new(angle: i32, intensity: i32) -> Self {
        Self {
            count: Count {
                now: 10,
                ..ramped(intensity.clamp(100, 512))
            },
            angle: angle.clamp(-60, 60),
            grains: vec![Grain::default(); POOL],
        }
    }
    pub fn update(&mut self, angle: i32, intensity: i32, rng: &mut Rng) {
        self.angle = angle.clamp(-60, 60);
        self.count.retarget(intensity.clamp(100, 512));
        for grain in &mut self.grains {
            (grain.sin, grain.cos) = heading(self.angle, rng);
        }
    }
    fn spawn(&self, frame: &mut Frame) -> Grain {
        let angle = self.angle;
        let [width, height] = frame.view.size;
        let (x, y, side) = if angle < 0 {
            let y = frame.rng.below(height - angle * 8) + 10;
            (frame.rng.below(30) + width, y, -1)
        } else {
            let y = frame.rng.below(height + angle * 8) - angle * 8;
            (-frame.rng.below(50) - 10, y, 1)
        };
        let depth = (frame.rng.below(32) + 4) % 36;
        let sign = if frame.rng.below(2) == 1 { -1 } else { 1 };
        let wind = frame.rng.below(30) * sign + angle;
        let (sin, cos) = heading(wind, frame.rng);
        Grain {
            live: true,
            since: frame.now,
            life: (frame.rng.below(8) + 2000 + sin.abs() * 10 / 1000) as u32,
            length: (36 - depth) * 2 / 36 + 4,
            depth,
            start: [x, y],
            heading: side,
            sin,
            cos,
            heavy: self.count.target,
        }
    }
    fn blow(grain: &mut Grain, frame: &mut Frame) {
        let elapsed = frame.now.wrapping_sub(grain.since);
        if elapsed >= grain.life {
            grain.live = false;
        }
        if !grain.live {
            return;
        }
        // The native unsigned arithmetic wraps here.
        let pull = elapsed.wrapping_mul(1000) / 60;
        let pull = pull.wrapping_mul(elapsed).wrapping_mul(1000) / 60;
        let pull = (pull.wrapping_mul(10) / 1_000_000) >> 1;
        let drift = (grain.depth + 4) as u32 * elapsed * 10_000 / 60_000;
        let travel = pull.wrapping_add(drift) as i32;
        if travel == 0 && elapsed != 0 {
            grain.live = false;
            return;
        }
        let Some(cos) = grain.cos else {
            return;
        };
        let rise = grain.sin * grain.length;
        let along = i64::from(cos) * i64::from(travel) * i64::from(grain.length) / 2;
        let x = frame.rng.below(50)
            + (along * i64::from(grain.heading) / 10_000) as i32
            + grain.start[0];
        let y = (i64::from(rise) * i64::from(travel) / 200_000) as i32 - frame.rng.below(50)
            + grain.start[1];
        let to = [
            cos * grain.length / 2000 * grain.heading + x,
            y - rise / 2000,
        ];
        let shade = |base: i32, rgb: u32| (((grain.depth + base) * 2) as u32 & 0xff) << 24 | rgb;
        match grain.heavy / 170 {
            0 => {}
            1 => {
                frame.out.push(Shape::Dot {
                    at: [x, y],
                    color: shade(60, 0xff_ad00),
                });
                let far = frame.rng.below(10) * grain.heading;
                frame.out.push(Shape::Dot {
                    at: [x + far, y + far],
                    color: shade(75, 0xff_ad00),
                });
            }
            // The native client draws nothing for the heaviest storms.
            _ => return,
        }
        let shifted = |dx: i32, dy: i32, to_dy: i32, color: u32| Shape::Line {
            from: [x + grain.heading * dx, y + dy],
            to: [to[0] + grain.heading * dx, to[1] + to_dy],
            color,
        };
        frame.out.push(shifted(0, 0, 0, 0xffff_ff00));
        frame.out.push(shifted(15, 12, 12, shade(75, 0xe1_e100)));
        frame.out.push(shifted(10, 5, 5, shade(60, 0xcd_cd00)));
        frame.out.push(Shape::Line {
            from: [x + grain.heading * 60, y + 10],
            to: [x + grain.heading * 60, to[1] + 11],
            color: shade(50, 0xcd_cd00),
        });
    }
    pub fn step(&mut self, frame: &mut Frame) -> bool {
        let mut index = 0;
        while (index as i32) < self.count.now {
            let chance = 200 - self.count.now.min(199);
            if !self.count.step(frame.rng, chance, 6, 10) {
                return false;
            }
            self.count.now = self.count.now.clamp(0, POOL as i32);
            if !self.grains[index].live {
                self.grains[index] = self.spawn(frame);
            }
            Self::blow(&mut self.grains[index], frame);
            index += 1;
        }
        true
    }
}
