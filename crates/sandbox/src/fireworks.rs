//! The show behind a `1009` action 26 reply, shared by sound and picture.
//! Launch ranges, ring stages and sprite motion follow Conquer.exe 5065; see
//! docs/actors-combat.md.

use sandbox_net::state::ServiceCue;
use std::time::{Duration, Instant};

/// Conquer 0x468d1d runs a client frame at most every 25 ms, and every sprite
/// moves once per frame.
pub const STEP: Duration = Duration::from_millis(25);
pub const COLOURS: u8 = 5;
pub const FRAMES: u8 = 9;
const MAX_BURSTS: usize = 12;
/// The native burst owns exactly this many sprites.
const MAX_PARTICLES: usize = 0x400;
const STALE: Duration = Duration::from_secs(1);

/// The `YinFaN` sections of `ani/weather.ani`.
pub fn frame_path(colour: u8, frame: u8) -> String {
    format!("data/firework/yinfa{colour}/{}.dds", frame + 1)
}

/// One 16×16 sprite; `position` is its top-left corner in map pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sprite {
    pub colour: u8,
    pub frame: u8,
    pub position: [i32; 2],
    pub opacity: u8,
}

#[derive(Clone, Copy)]
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// The native `rand() % n`.
    pub(crate) fn below(&mut self, n: i32) -> i32 {
        (self.next() % n.max(1) as u64) as i32
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Rise {
        y: i32,
        speed: i32,
    },
    Burst {
        step: i32,
    },
    Fall {
        from: [i32; 2],
        step: i32,
        life: i32,
    },
    Done,
}

struct Particle {
    start_x: i32,
    target: [i32; 2],
    phase: Phase,
    /// What this frame drew: position, animation frame and opacity.
    shot: Option<([i32; 2], u8, u8)>,
    /// Burst and fall sprites draw a second copy 10 px down and right.
    twin: bool,
}

impl Particle {
    /// Conquer 0x496acc.
    fn step(&mut self, centre: [i32; 2], radius: i32, rng: &mut Rng) {
        let [cx, cy] = centre;
        let [tx, ty] = self.target;
        self.shot = None;
        match self.phase {
            Phase::Rise { y, speed } => {
                if speed * 5 + cy >= y {
                    self.phase = Phase::Burst { step: 0 };
                    return;
                }
                let speed = speed + 1;
                let y = y + rng.below(5) - speed * 5;
                let x = (cx - self.start_x) * speed * speed / 600 + cx;
                self.phase = Phase::Rise { y, speed };
                self.shot = Some(([x, y], 0, 255));
                self.twin = false;
            }
            Phase::Burst { step } => {
                let steps = radius / 28 + 2;
                let seconds = (step + 1) as f32 * STEP.as_millis() as f32 * 0.0125;
                let gravity = 0.5 * seconds * seconds;
                let height = |step: i32| ((cy + (ty - cy) * step / steps) as f32 + gravity) as i32;
                let x = self.start_x + (tx - self.start_x) * step / steps;
                let frame = ((step / (steps / 8 + 1)) as f32 * 1.5).min(7.) as u8;
                self.shot = Some(([x, height(step) + steps - step], frame, 255));
                self.twin = true;
                let step = step + 1;
                self.phase = if step < steps {
                    Phase::Burst { step }
                } else {
                    let life = rng.below((((radius + 1) as f32 * 0.2) as i32).max(15)) + 10;
                    Phase::Fall {
                        from: [tx + rng.below(10), height(step)],
                        step: 0,
                        life,
                    }
                };
            }
            Phase::Fall { from, step, life } => {
                if step >= life {
                    self.phase = Phase::Done;
                    return;
                }
                let step = step + 1;
                let y = step * step / 50 + step * 4 + from[1];
                let opacity = (255 - step * 255 / life) as u8;
                self.phase = Phase::Fall { from, step, life };
                self.shot = Some(([from[0], y], FRAMES - 1, opacity));
                self.twin = true;
            }
            Phase::Done => {}
        }
    }
}

struct Burst {
    start: Instant,
    centre: [i32; 2],
    radius: i32,
    colour: u8,
    rng: Rng,
    steps: u32,
    particles: Vec<Particle>,
}

impl Burst {
    /// One ellipse of targets, two thirds as tall as it is wide.
    fn ring(&mut self, across: f32) {
        let [cx, cy] = self.centre;
        let spacing = match self.radius {
            501.. => 8.,
            301.. => 6.,
            _ => 4.,
        };
        let down = across * 0.666_666_7;
        let mut offset = -across;
        while offset < across && self.particles.len() < MAX_PARTICLES {
            let x = (cx as f32 + offset) as i32;
            let y = (cy as f32 + (across * across - offset * offset).sqrt() * down / across) as i32;
            for y in [y, 2 * cy - y] {
                let start_x = cx + self.rng.below(170) - 80;
                let speed = self.rng.below(self.radius / 20 + 1) + 2;
                self.particles.push(Particle {
                    start_x,
                    target: [x, y],
                    phase: Phase::Rise { y: cy + 200, speed },
                    shot: None,
                    twin: false,
                });
            }
            offset += spacing;
        }
    }
    /// Conquer 0x496f15: the rings join on the first four frames.
    fn step(&mut self) {
        let radius = self.radius as f32;
        match self.steps {
            0 => {
                self.ring(radius * 0.25);
                self.ring(radius / 12.);
            }
            1 => self.ring(radius * 0.5),
            2 => self.ring(radius * 2. / 3.),
            3 => self.ring(radius),
            _ => {}
        }
        for particle in &mut self.particles {
            particle.step(self.centre, self.radius, &mut self.rng);
        }
        self.steps += 1;
    }
    fn done(&self) -> bool {
        self.steps > 4
            && self
                .particles
                .iter()
                .all(|particle| matches!(particle.phase, Phase::Done))
    }
}

#[derive(Default)]
pub struct Fireworks {
    last_cue: Option<(Instant, u64)>,
    bursts: Vec<Burst>,
}

impl Fireworks {
    /// Schedules the three native bursts for each unheard reply. `origin` is
    /// the map position of the view's top-left corner at this moment: the
    /// bursts stay there while the camera moves on. Returns whether any were
    /// added.
    pub fn launch(
        &mut self,
        cues: &[(u64, Instant, ServiceCue)],
        origin: [f32; 2],
        view: [f32; 2],
        now: Instant,
    ) -> bool {
        let mut launched = false;
        for &(sequence, received, cue) in cues {
            let key = (received, sequence);
            if cue != ServiceCue::Fireworks || self.last_cue.is_some_and(|last| key <= last) {
                continue;
            }
            self.last_cue = Some(key);
            if now.saturating_duration_since(received) >= STALE || self.bursts.len() >= MAX_BURSTS {
                continue;
            }
            let mut rng = Rng(sequence);
            // (delay base, delay span, radius base, radius span)
            for (wait, spread, smallest, range) in [
                (0, 1, 260, 160),
                (700, 300, 260, 120),
                (1000, 600, 200, 300),
            ] {
                let delay = wait + rng.below(spread);
                let colour = rng.below(i32::from(COLOURS)) as u8 + 1;
                let radius = (smallest + rng.below(range)).clamp(5, 400);
                let above = rng.below(200);
                let across = rng.below(200);
                self.bursts.push(Burst {
                    start: received + Duration::from_millis(delay as u64),
                    centre: [
                        origin[0] as i32 + view[0] as i32 / 2 - 100 + across,
                        origin[1] as i32 + view[1] as i32 / 2 - above,
                    ],
                    radius,
                    colour,
                    rng: Rng(rng.next()),
                    steps: 0,
                    particles: Vec::new(),
                });
            }
            launched = true;
        }
        launched
    }
    /// Moves every due burst up to `now`. Returns how many began, one
    /// `firework1.wav` each.
    pub fn advance(&mut self, now: Instant) -> usize {
        let mut began = 0;
        self.bursts.retain_mut(|burst| {
            let Some(age) = now.checked_duration_since(burst.start) else {
                return true;
            };
            if burst.steps == 0 {
                if age > STALE {
                    return false;
                }
                began += 1;
            }
            let due = age.as_millis() / STEP.as_millis() + 1;
            while u128::from(burst.steps) < due && !burst.done() {
                burst.step();
            }
            !burst.done()
        });
        began
    }
    pub fn sprites(&self) -> impl Iterator<Item = Sprite> + '_ {
        self.bursts.iter().flat_map(|burst| {
            burst.particles.iter().flat_map(move |particle| {
                particle
                    .shot
                    .into_iter()
                    .flat_map(move |([x, y], frame, opacity)| {
                        let sprite = |shift| Sprite {
                            colour: burst.colour,
                            frame,
                            position: [x + shift, y + shift],
                            opacity,
                        };
                        std::iter::once(sprite(0)).chain(particle.twin.then(|| sprite(10)))
                    })
            })
        })
    }
    /// Colours still to be shown, so their frames can be loaded ahead.
    pub fn colours(&self) -> impl Iterator<Item = u8> + '_ {
        (1..=COLOURS).filter(|colour| self.bursts.iter().any(|b| b.colour == *colour))
    }
    /// Map change or sign-out. Replies already handled stay handled.
    pub fn clear(&mut self) {
        self.bursts.clear();
    }
}

#[cfg(test)]
#[path = "tests/fireworks.rs"]
mod tests;
