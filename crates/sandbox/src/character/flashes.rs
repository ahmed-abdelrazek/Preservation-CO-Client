//! Weapon swing flashes: one-shot effects that start with an action
//! (`ini/Action3DEffect.ini`). RoleView.dll `0x10002289` requests them on every
//! action change and Role3D.dll `0x10004bc0` attaches them to the weapon's socket.
//!
//! Each has a `SHAP` line on the blade (type 430 adds a glow model). C3_CORE_DLL.dll `0x10013ae0` (`Shape_Draw`)
//! draws the ribbon through the places that line has been: it keeps the last
//! `segments` positions, fills five steps between neighbours and holds the line's
//! length. A still weapon therefore shows no ribbon.
use super::*;
use crate::weapon_effects::Blend;
use sandbox_data::action_effect::Effect;
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::Instant,
};

/// A new swing of the same action shows as its progress going back.
const RESTART: f32 = 0.05;
/// Native `Shape_SetSegment` `0x10013a70`: steps drawn per remembered position.
const STEPS: u32 = 5;
/// `C3_CORE_DLL.dll 0x10013ae0` (`Shape_Draw`) records one blade position per rendered frame;
/// 60 Hz frame spacing replaces the INI's 41 ms effect interval so trails collapse promptly
/// when an attack ends.
const RIBBON_STEP_SECONDS: f32 = 1.0 / 60.0;

pub struct FlashEffect {
    pub name: String,
    /// Blade lines; the first two vertices are the line as it is now.
    pub ribbons: Vec<Part>,
    /// Models that ride the socket like a weapon glow.
    pub meshes: Vec<Part>,
    pub delay: f32,
    pub duration: f32,
}

/// What one weapon does when one action starts. `None` drops what it is playing.
#[derive(Clone)]
pub struct Flash {
    pub action: u32,
    pub track: usize,
    pub effect: Option<Arc<FlashEffect>>,
}

/// The rows that apply to the equipped weapons, with their models loaded.
pub(super) fn load(
    assets: &mut Assets,
    effects: &crate::weapon_effects::Catalog,
    textures: &IdPathCatalog,
    weapons: &[WeaponBinding],
) -> Result<Vec<Flash>> {
    let table = assets.action_effects()?;
    let mut actions: Vec<u32> = Action::ALL.iter().map(|a| a.catalog_id()).collect();
    actions.sort_unstable();
    actions.dedup();
    let mut loaded: HashMap<(String, usize), Option<Arc<FlashEffect>>> = HashMap::new();
    let mut flashes = Vec::new();
    for weapon in weapons {
        let two_hand_super_clear = matches!(
            (weapon.item / 1000) % 1000,
            510 | 530 | 540 | 560 | 561 | 580
        ) && (239..=339).contains(&(weapon.item % 1000))
            && weapon.item % 10 == 9;
        for &action in &actions {
            let row = table.get(weapon.item, action).or_else(|| {
                // `Action3DEffect.ini` stops its `=none` clear rows at `.229` for 2H weapons;
                // mirror `.229` clear rules to `.239..=339` so returning to idle drops the flash.
                two_hand_super_clear
                    .then(|| table.get(weapon.item / 1000 * 1000 + 229, action))
                    .flatten()
                    .filter(|e| matches!(e, Effect::Clear))
            });
            let effect = match row {
                None => continue,
                Some(Effect::Clear) => None,
                Some(Effect::Play(name)) => {
                    let effect = loaded
                        .entry((name.to_owned(), weapon.track))
                        .or_insert_with(|| {
                            FlashEffect::load(assets, effects, textures, name, weapon.track)
                                .inspect_err(|e| eprintln!("Weapon flash {name} unavailable: {e}"))
                                .ok()
                                .map(Arc::new)
                        });
                    match effect {
                        Some(effect) => Some(effect.clone()),
                        None => continue,
                    }
                }
            };
            flashes.push(Flash {
                action,
                track: weapon.track,
                effect,
            });
        }
    }
    Ok(flashes)
}

impl FlashEffect {
    fn load(
        assets: &mut Assets,
        effects: &crate::weapon_effects::Catalog,
        textures: &IdPathCatalog,
        name: &str,
        track: usize,
    ) -> Result<Self> {
        let (parts, particles) = effects.named(assets, name, track, textures)?;
        if !particles.is_empty() {
            return Err("Unexpected particles in a weapon flash".into());
        }
        let duration = parts.iter().map(Part::effect_duration).fold(0., f32::max);
        let (ribbons, meshes) = parts.into_iter().partition(is_ribbon);
        Ok(Self {
            name: name.to_owned(),
            delay: effects.delay(name)?,
            ribbons,
            meshes,
            duration,
        })
    }
}

/// `C3Shape::ribbon` gives each remembered position its own bone and two ends.
fn is_ribbon(part: &Part) -> bool {
    part.local
        .as_ref()
        .is_some_and(|m| m.bone_count > 1 && part.mesh.vertices.len() as u32 == m.bone_count * 2)
}

/// The two ends of the blade line, relative to the role.
type Line = [[f32; 3]; 2];

struct Live {
    track: usize,
    effect: Arc<FlashEffect>,
    started: Instant,
    /// Where each blade line was on earlier draws, oldest first.
    trails: Vec<VecDeque<(Instant, Line)>>,
}

/// Triangles of one flash layer, ready to draw.
pub struct Layer {
    pub texture: String,
    pub blend: Blend,
    pub vertices: Vec<ParticleVertex>,
}

/// The flashes one role is playing.
#[derive(Default)]
pub struct Playing {
    seen: Option<(Action, f32)>,
    live: Vec<Live>,
}

impl Playing {
    /// Follow the role's pose and return what to draw this frame. The first
    /// sighting starts nothing, as the native initial `SetAction` passes no flash
    /// flag (Conquer.exe `0x4a464f`).
    pub fn update(
        &mut self,
        model: &Character,
        action: Action,
        progress: Option<f32>,
        facing: f32,
        now: Instant,
    ) -> Vec<Layer> {
        let age = |from: Instant| now.saturating_duration_since(from).as_secs_f32();
        // A changed weapon or body takes its playing flashes with it.
        self.live.retain(|live| {
            age(live.started) < live.effect.delay + live.effect.duration
                && model.flashes.iter().any(|f| {
                    f.track == live.track
                        && f.effect
                            .as_ref()
                            .is_some_and(|e| Arc::ptr_eq(e, &live.effect))
                })
        });
        let at = progress.unwrap_or(0.);
        let changed = self
            .seen
            .is_some_and(|(seen, was)| seen != action || at + RESTART < was);
        self.seen = Some((action, at));
        let id = action.catalog_id();
        for flash in model.flashes.iter().filter(|f| changed && f.action == id) {
            match &flash.effect {
                None => self.live.retain(|live| live.track != flash.track),
                // Role3D does not restart an effect the part is already playing.
                Some(effect) => {
                    if !self
                        .live
                        .iter()
                        .any(|l| l.track == flash.track && l.effect.name == effect.name)
                    {
                        self.live.push(Live {
                            track: flash.track,
                            effect: effect.clone(),
                            started: now,
                            trails: vec![VecDeque::new(); effect.ribbons.len()],
                        });
                    }
                }
            }
        }
        let mut drawn = Vec::new();
        for live in &mut self.live {
            let seconds = age(live.started) - live.effect.delay;
            if seconds < 0. {
                continue;
            }
            for part in &live.effect.meshes {
                let Some(timing) = &part.effect else {
                    continue;
                };
                let opacity = part.opacity(seconds);
                if opacity <= 0. {
                    continue;
                }
                let points = model.vertices(part, seconds, action, facing, progress);
                drawn.push(Layer {
                    texture: part.texture.clone(),
                    blend: timing.blend,
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|&i| (points[i as usize].0, points[i as usize].1, opacity))
                        .collect(),
                });
            }
            for (part, history) in live.effect.ribbons.iter().zip(&mut live.trails) {
                let (Some(timing), Some(motion)) = (&part.effect, &part.local) else {
                    continue;
                };
                let current = model.vertices(part, seconds, action, facing, progress);
                let segments = motion.bone_count - 1;
                let step = RIBBON_STEP_SECONDS;
                history.push_back((now, [current[0].0, current[1].0]));
                // Keep one sample older than the ribbon reaches, to interpolate from.
                while history.len() > 2 && age(history[1].0) > segments as f32 * step {
                    history.pop_front();
                }
                let reach = history.front().map_or(0., |first| age(first.0));
                let lines: Vec<Line> = (0..=segments)
                    .rev()
                    .map(|back| back as f32 * step)
                    .map(|back| sample(history, now, back.min(reach)))
                    .collect();
                drawn.push(Layer {
                    texture: part.texture.clone(),
                    blend: timing.blend,
                    vertices: ribbon(&lines),
                });
            }
        }
        drawn
    }
}

/// The line `back` seconds before `now`, between the draws either side of it.
fn sample(history: &VecDeque<(Instant, Line)>, now: Instant, back: f32) -> Line {
    let age = |at: Instant| now.saturating_duration_since(at).as_secs_f32();
    let newer = history
        .iter()
        .position(|(at, _)| age(*at) <= back)
        .unwrap_or(history.len() - 1);
    if newer == 0 {
        return history[0].1;
    }
    let ((from, a), (to, b)) = (history[newer - 1], history[newer]);
    let span = age(from) - age(to);
    let t = if span > 0. {
        ((age(from) - back) / span).clamp(0., 1.)
    } else {
        1.
    };
    [0, 1].map(|end| lerp(a[end], b[end], t))
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// Native `0x10013ae0`: between neighbouring lines both ends move straight, then
/// the first end is pushed out from the second to the newer line's length. The
/// texture runs from 0 at the oldest step to 0.95 at the newest.
fn ribbon(lines: &[Line]) -> Vec<ParticleVertex> {
    let mut steps: Vec<Line> = lines.first().copied().into_iter().collect();
    for pair in lines.windows(2) {
        let length = distance(pair[1][0], pair[1][1]);
        for k in 1..=STEPS {
            let t = k as f32 / STEPS as f32;
            let end = lerp(pair[0][1], pair[1][1], t);
            let tip = lerp(pair[0][0], pair[1][0], t);
            let now = distance(tip, end);
            let tip = if now > 0. {
                lerp(end, tip, length / now)
            } else {
                tip
            };
            steps.push([tip, end]);
        }
    }
    let count = steps.len().saturating_sub(1);
    let mut vertices = Vec::with_capacity(count * 6);
    let u = |i: usize| 0.95 * i as f32 / count as f32;
    for (i, pair) in steps.windows(2).enumerate() {
        let corner = |step: usize, end: usize| (pair[step - i][end], [u(step), end as f32], 1.);
        vertices.extend([
            corner(i, 0),
            corner(i, 1),
            corner(i + 1, 0),
            corner(i + 1, 0),
            corner(i, 1),
            corner(i + 1, 1),
        ]);
    }
    vertices
}

#[cfg(test)]
#[path = "../tests/flashes.rs"]
mod tests;
