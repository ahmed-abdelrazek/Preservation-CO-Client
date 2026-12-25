//! Dandelion seeds and fliers (0x49a773, 0x49a4a6) and fireflies (0x49bcd7,
//! 0x49ba32): a few sprites that wander over the map. Their count only moves
//! when the server sends a second packet for the same effect.

use super::{Count, Frame, Ramp, Shape};

fn holding(count: i32) -> Count {
    Count {
        now: count,
        target: count,
        ramp: Ramp::Hold,
    }
}

/// The path polynomials of 0x499ece, highest power first.
const PATHS: [[f64; 7]; 10] = [
    [4e-15, -7e-12, 5e-9, -3e-6, 0.0014, -0.3874, 121.46],
    [4e-14, -1e-10, 1e-7, -7e-5, 0.016, -1.5028, 112.04],
    [-3e-15, 9e-12, -9e-9, 5e-6, -0.0008, -0.1221, 124.15],
    [-9e-15, 1e-11, 1e-9, -8e-6, 0.0035, -0.52, 103.45],
    [-2e-14, 4e-11, -4e-8, 2e-5, -0.0022, -0.1433, 118.39],
    [-1e-15, 4e-12, -3e-9, 1e-6, 0.0001, -0.0116, 8.669],
    [7e-15, -2e-11, 2e-8, -1e-5, 0.0031, -0.479, 122.14],
    [-5e-14, 1e-10, -1e-7, 4e-5, -0.003, -0.6211, 131.81],
    [-9e-16, 3e-12, -4e-9, 2e-6, -0.0001, -0.0838, 11.637],
    [3e-15, -8e-12, 6e-9, -2e-6, 0.0005, -0.2155, 125.61],
];

/// How far up or down path `group` is after `along` pixels.
fn curve(group: i32, along: i32) -> i32 {
    let Some(path) = PATHS.get((group / 5) as usize) else {
        return 0;
    };
    let along = f64::from(match group / 5 {
        1 => along / 3,
        7 => along / 2,
        _ => along,
    });
    let value = path.iter().fold(0.0, |value, c| value * along + c);
    (-value) as i32
}

#[derive(Clone, Default)]
struct Flyer {
    wait: i32,
    origin: [i32; 2],
    offset: [i32; 2],
    speed: i32,
    group: i32,
    colour: u32,
    shown: u32,
}

pub(super) struct Flyers {
    pub count: Count,
    /// Their loop's native volume: 50 at the start, then twice the count,
    /// 30 to 120, each time the count moves (0x49a773).
    pub level: i32,
    section: &'static str,
    flyers: Vec<Flyer>,
}

impl Flyers {
    pub fn new(section: &'static str, frame: &mut Frame) -> Self {
        let flyers = (0..100)
            .map(|_| {
                let at = [
                    frame.rng.below(frame.view.size[0]),
                    frame.rng.below(frame.view.size[1]) - 20,
                ];
                Flyer {
                    wait: -frame.rng.below(10),
                    origin: frame.view.world(at),
                    offset: [0, 0],
                    speed: frame.rng.below(3) + 4,
                    group: frame.rng.below(2),
                    colour: frame.rng.below(2) as u32,
                    shown: 0,
                }
            })
            .collect();
        Self {
            count: holding(2),
            level: 50,
            section,
            flyers,
        }
    }
    pub fn update(&mut self, intensity: i32) {
        if intensity > 0 {
            self.count.target = intensity.min(99);
            self.count.ramp = Ramp::Adjust;
        }
    }
    fn roam(section: &'static str, flyer: &mut Flyer, frame: &mut Frame) {
        let waiting = flyer.wait < 0;
        flyer.wait = flyer.wait.saturating_add(1);
        // Colour 0 is never moved or drawn by the native client.
        if waiting || flyer.colour == 0 {
            return;
        }
        let factor = if flyer.colour == 1 { 1.5 } else { 1.0 };
        flyer.offset[0] += (flyer.speed as f32 * factor) as i32;
        flyer.offset[1] = (curve(flyer.group, flyer.offset[0]) as f32 * factor) as i32;
        let world = [
            flyer.origin[0] + flyer.offset[0],
            flyer.origin[1] + flyer.offset[1],
        ];
        let [x, y] = frame.view.screen(world);
        let [width, height] = frame.view.size;
        if x < -50 || x > width + 100 || y < -50 || y > height + 100 {
            flyer.group = (flyer.group + 1) % 50;
            flyer.wait = 0;
            flyer.colour = if flyer.colour >= 3 {
                u32::from(frame.rng.below(2) == 1)
            } else {
                flyer.colour + 1
            };
            let at = [frame.rng.below(100) - 50, frame.rng.below(710)];
            flyer.origin = frame.view.world(at);
            flyer.offset = [0, 0];
            flyer.speed = frame.rng.below(3) + 4;
            flyer.shown = 0;
            return;
        }
        if frame.rng.below(10) == 1 {
            flyer.shown = (flyer.shown + 1) % 6;
        }
        frame.out.push(Shape::Sprite {
            section,
            frame: flyer.shown + flyer.colour * 6,
            at: world,
            anchored: true,
            opacity: 255,
            tint: None,
        });
    }
    pub fn step(&mut self, frame: &mut Frame) -> bool {
        let chance = 100 - self.count.now.min(99);
        let before = self.count.now;
        // Unlike the falling families, these settle at the target either way.
        if !self.count.step(frame.rng, chance, 1, 0) {
            return false;
        }
        if self.count.now != before {
            self.level = (self.count.now * 2).clamp(30, 120);
        }
        let live = self.count.now.clamp(0, self.flyers.len() as i32) as usize;
        for flyer in &mut self.flyers[..live] {
            Self::roam(self.section, flyer, frame);
        }
        true
    }
}

/// Direction, frames and speed of each leg of a firefly's path (0x55fde4).
const LEGS: [(usize, i32, i32); 10] = [
    (0, 80, 2),
    (1, 65, 3),
    (3, 80, 3),
    (3, 40, 2),
    (2, 30, 1),
    (3, 40, 2),
    (2, 70, 3),
    (3, 40, 2),
    (3, 45, 3),
    (0, 25, 3),
];
const DIRECTIONS: [[i32; 2]; 4] = [[1, -1], [1, 1], [-1, 1], [-1, -1]];
const BULGE: [i32; 10] = [1, 5, 9, 12, 12, 2, 4, 18, 13, 9];

#[derive(Clone, Default)]
struct Firefly {
    clock: i32,
    origin: [i32; 2],
    offset: [i32; 2],
    leg: usize,
    colour: u32,
    turned: bool,
    shown: u32,
}

impl Firefly {
    fn next_leg(&mut self) {
        let before = LEGS[self.leg].0;
        self.leg = (self.leg + 1) % LEGS.len();
        self.clock = 0;
        self.turned = LEGS[self.leg].0.abs_diff(before) > 2;
        self.shown = 0;
    }
}

pub(super) struct Fireflies {
    pub count: Count,
    flies: Vec<Firefly>,
}

impl Fireflies {
    pub fn new(intensity: i32, frame: &mut Frame) -> Self {
        let flies = (0..150)
            .map(|_| {
                let clock = -frame.rng.below(10);
                let at = [frame.rng.below(700) - 60, frame.rng.below(610) - 80];
                Firefly {
                    clock,
                    origin: frame.view.world(at),
                    colour: frame.rng.below(2) as u32,
                    ..Default::default()
                }
            })
            .collect();
        let mut count = holding(4);
        count.target = intensity.clamp(1, 99);
        Self { count, flies }
    }
    pub fn update(&mut self, intensity: i32) {
        if intensity > 0 {
            self.count.target = intensity.min(99);
            self.count.ramp = Ramp::Adjust;
        }
    }
    fn roam(fly: &mut Firefly, frame: &mut Frame) {
        if fly.clock < 0 {
            fly.clock += 1;
            return;
        }
        fly.clock += 1;
        if fly.clock >= LEGS[fly.leg].1 {
            fly.origin = [fly.origin[0] + fly.offset[0], fly.origin[1] + fly.offset[1]];
            fly.offset = [0, 0];
            fly.next_leg();
        }
        let (direction, _, speed) = LEGS[fly.leg];
        let [dx, dy] = DIRECTIONS[direction];
        fly.offset[0] += dx * speed;
        let half = (fly.offset[0] + if fly.turned { 3 } else { 0 }) / 2;
        let mut y = BULGE[fly.leg] * half * half / 100 * dy / 10;
        if fly.turned {
            y = (y + dy * 2) * 10 / 8;
        }
        fly.offset[1] = y;
        let world = [fly.origin[0] + fly.offset[0], fly.origin[1] + fly.offset[1]];
        let [x, y] = frame.view.screen(world);
        let [width, height] = frame.view.size;
        if x < -50 || x > width + 100 || y < -50 || y > height + 100 {
            fly.leg = (fly.leg + 1) % LEGS.len();
            fly.turned = false;
            fly.clock = 0;
            fly.colour += 1;
            if fly.colour >= 4 {
                fly.colour = frame.rng.below(2) as u32;
            }
            // The client's entry edges assume an 800 px wide view.
            let x = if DIRECTIONS[LEGS[fly.leg].0][0] == 1 {
                -8
            } else {
                745
            };
            let y = frame.rng.below((22 - fly.colour as i32) * 30);
            fly.origin = frame.view.world([x, y]);
            fly.offset = [0, 0];
            fly.shown = 0;
            return;
        }
        if frame.rng.below(10) == 1 {
            fly.shown = (fly.shown + 1) % 6;
        }
        frame.out.push(Shape::Sprite {
            section: "firebug",
            frame: fly.shown + fly.colour * 6,
            at: world,
            anchored: true,
            opacity: 255,
            tint: None,
        });
    }
    pub fn step(&mut self, frame: &mut Frame) -> bool {
        match self.count.ramp {
            // Fireflies move one at a time, without the dice.
            Ramp::Adjust => self.count.now += (self.count.target - self.count.now).signum(),
            Ramp::Out if self.count.now < 1 => return false,
            Ramp::Out => {
                // A full swarm of 99 never wins this roll, natively.
                if frame.rng.below(100 - self.count.now.min(99)) == 1 {
                    self.count.now -= 1;
                }
            }
            Ramp::Hold | Ramp::In => {}
        }
        let live = self.count.now.clamp(0, self.flies.len() as i32) as usize;
        for fly in &mut self.flies[..live] {
            Self::roam(fly, frame);
        }
        true
    }
}
