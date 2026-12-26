// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::action::Action;
use crate::assets::{Assets, Result};
use sandbox_data::{
    c3::{C3Document, C3Mesh, C3Motion, Matrix4, Vector3},
    ini::{IdPathCatalog, SectionCatalog},
};

#[derive(Clone)]
pub struct Part {
    pub mesh: C3Mesh,
    pub texture: String,
    pub(crate) local: Option<C3Motion>,
    pub(crate) track: usize,
    pub(crate) effect: Option<crate::weapon_effects::Timing>,
}
#[derive(Clone)]
pub struct Character {
    pub display_scale: f32,
    pub cool: Option<CoolEffect>,
    pub cool_full: Option<CoolEffect>,
    server_owned: bool,
    /// When present, the resolved hair or helmet immediately follows the body.
    pub(crate) has_head_part: bool,
    pub parts: Vec<Part>,
    pub particles: Vec<crate::weapon_effects::ParticleEffect>,
    pub weapons: Vec<WeaponBinding>,
    /// Action effects of the equipped weapons.
    pub flashes: Vec<flashes::Flash>,
    actions: Vec<C3Document>,
    intervals: [f32; Action::ALL.len()],
    pub body_id: u32,
    pub weapon_action: u32,
    pub profession: Option<u16>,
    pub name: String,
    pub guild: String,
    pub guild_rank: String,
    pub health: u32,
    pub maximum_health: u32,
    pub monster_power: Option<MonsterPower>,
    /// Monster.dat `ActResCtrl` bit 0 (the bats): such creatures always use the plain
    /// fall. Native 0x4be685 tests bit 0 of record+0x18; that this key is the field is a
    /// hypothesis (the loader's key names are not strings in the executable).
    pub plain_death: bool,
    /// Monster.dat `BodyType`; shifts the native weapon-impact key.
    pub body_type: u32,
    flight: flight::Controls,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonsterPower {
    pub stars: u32,
    pub extra_exp: u32,
}
impl MonsterPower {
    pub fn parse(section: &sandbox_data::ini::IniSection) -> Option<Self> {
        Some(Self {
            stars: section.first("BattleLev")?.trim().parse().ok()?,
            extra_exp: section.first("ExtraExp")?.trim().parse().ok()?,
        })
    }
}
#[derive(Clone)]
pub struct CoolEffect {
    pub name: String,
    pub parts: Vec<Part>,
    pub particles: Vec<crate::weapon_effects::ParticleEffect>,
    pub delay: f32,
    pub duration: f32,
    repeat_pause: f32,
    /// Authored 3DEffect.ini `OffsetX`/`OffsetY` (pixels).
    pub offset: [f32; 2],
}
impl CoolEffect {
    pub(crate) const RAPID_ARROW: &'static str = "@rapid-arrow";

    // All 117 flying-object profiles in 5065 share simple object 10001.
    // Unlike an effect from 3DEffect.ini, it carries its own mesh motion.
    fn rapid_arrow(assets: &mut Assets, textures: &IdPathCatalog) -> Result<Self> {
        let objects = SectionCatalog::parse(&assets.read("ini/3DSimpleObj.ini")?);
        let arrow = objects
            .section("ObjIDType10001")
            .ok_or("Missing arrow object")?;
        let meshes = IdPathCatalog::parse(&assets.read("ini/3dobj.ini")?);
        let id = arrow.first("Part0").ok_or("Missing arrow part")?.parse()?;
        let path = meshes.get(id).ok_or("Missing arrow mesh")?;
        let id = arrow
            .first("Texture0")
            .ok_or("Missing arrow texture")?
            .parse()?;
        let texture = textures.get(id).ok_or("Missing arrow texture path")?;
        let mut model = C3Document::parse(&assets.read(path.as_str())?)?;
        if model.meshes.len() != 1 || model.motions.len() != 1 {
            return Err("Expected a single animated arrow mesh".into());
        }
        let part = Part {
            mesh: model.meshes.remove(0),
            texture: texture.as_str().to_owned(),
            local: model.motions.pop(),
            track: usize::MAX,
            effect: Some(crate::weapon_effects::Timing {
                interval_ms: 33.,
                blend: crate::weapon_effects::Blend::Alpha,
                projection_scale: 0.75,
                cull_clockwise: false,
            }),
        };
        Ok(Self {
            name: Self::RAPID_ARROW.into(),
            duration: part.effect_duration(),
            parts: vec![part],
            particles: Vec::new(),
            delay: 0.,
            repeat_pause: 0.,
            offset: [0.; 2],
        })
    }

    pub fn load(
        assets: &mut Assets,
        effects: &crate::weapon_effects::Catalog,
        textures: &IdPathCatalog,
        name: String,
    ) -> Result<Self> {
        if name == Self::RAPID_ARROW {
            return Self::rapid_arrow(assets, textures);
        }
        let (parts, particles) = effects.named(assets, &name, usize::MAX, textures)?;
        let duration = parts
            .iter()
            .map(Part::effect_duration)
            .chain(
                particles
                    .iter()
                    .map(|p| p.system.frames.len() as f32 * p.timing.interval_ms / 1000.),
            )
            .fold(0., f32::max);
        Ok(Self {
            delay: effects.delay(&name)?,
            repeat_pause: if name == crate::weapon_effects::SECOND_REBIRTH {
                effects.rebirth_pause()?
            } else {
                0.
            },
            offset: effects.offset(&name),
            name,
            parts,
            particles,
            duration,
        })
    }
    /// Role3D 0x10007850 includes the idle interval in each cycle.
    pub fn role_time(&self, elapsed: f32, looping: bool) -> Option<(f32, bool)> {
        let seconds = elapsed - self.delay;
        if !seconds.is_finite() || seconds < 0. || self.duration <= 0. {
            return None;
        }
        if looping && self.repeat_pause > 0. {
            let time = seconds % (self.duration + self.repeat_pause);
            return (time < self.duration).then_some((time, false));
        }
        (looping || seconds < self.duration).then_some((seconds, looping))
    }
    pub fn sample(&self, action: Action, elapsed: Option<f32>) -> Option<f32> {
        if action != Action::Social(sandbox_net::social::Social::Cool) {
            return None;
        }
        elapsed
            .map(|t| t - self.delay)
            .filter(|t| *t >= 0. && *t < self.duration)
    }
}
#[derive(Clone)]
pub struct WeaponBinding {
    pub item: u32,
    pub slot: sandbox_data::weapon_action::WeaponSlot,
    pub socket: &'static str,
    pub track: usize,
}
pub type ParticleVertex = ([f32; 3], [f32; 2], f32);
struct Gear {
    slot: u8,
    kind: u32,
    color: u16,
}
struct Appearance {
    name: String,
    hair: u16,
    health: u32,
    items: Vec<Gear>,
}
// Share authored key times. Keep fractional samples for smooth world travel.
pub(crate) fn effect_frame(seconds: f32, interval_ms: f32, count: u32, looping: bool) -> f32 {
    let frames = count.max(1) as f32;
    let index = seconds.max(0.) * 1000. / interval_ms;
    if !index.is_finite() {
        return 0.;
    }
    if looping {
        index.rem_euclid(frames)
    } else {
        index.min(frames - 1.)
    }
}
#[test]
fn effect_sampling_interpolates_then_wraps_or_holds() {
    assert_eq!(effect_frame(0.05, 100., 3, true), 0.5);
    assert_eq!(effect_frame(0.1, 100., 3, true), 1.);
    assert_eq!(effect_frame(0.3, 100., 3, true), 0.);
    assert_eq!(effect_frame(0.3, 100., 3, false), 2.);
}
impl Part {
    pub fn projected_triangles<'a>(
        &'a self,
        vertices: &'a [([f32; 3], [f32; 2])],
    ) -> impl Iterator<Item = &'a [u16; 3]> {
        let cull = self.effect.as_ref().is_some_and(|e| e.cull_clockwise);
        [&self.mesh.opaque_indices, &self.mesh.alpha_indices]
            .into_iter()
            .flat_map(|indices| indices.as_chunks::<3>().0)
            .filter(move |ids| {
                !cull || crate::world_effects::front_facing(ids.map(|i| vertices[i as usize].0))
            })
    }
    pub fn effect_duration(&self) -> f32 {
        self.effect.as_ref().map_or(0., |e| {
            self.local.as_ref().map_or(1, |m| m.frame_count.max(1)) as f32 * e.interval_ms / 1000.
        })
    }
    pub fn opacity(&self, seconds: f32) -> f32 {
        let Some(effect) = &self.effect else {
            return 1.0;
        };
        if self.track == usize::MAX && seconds >= self.effect_duration() {
            return 0.;
        }
        let count = self.local.as_ref().map_or(1, |m| m.frame_count.max(1));
        let frame = effect_frame(seconds, effect.interval_ms, count, self.track != usize::MAX);
        self.opacity_at_frame(frame)
    }
    pub(crate) fn opacity_at_frame(&self, frame: f32) -> f32 {
        if self
            .mesh
            .draw_keys
            .iter()
            .filter(|k| k.frame as f32 <= frame)
            .max_by_key(|k| k.frame)
            .is_some_and(|k| !k.visible)
        {
            return 0.0;
        }
        let before = self
            .mesh
            .transparency_keys
            .iter()
            .filter(|k| k.frame as f32 <= frame)
            .max_by_key(|k| k.frame);
        let after = self
            .mesh
            .transparency_keys
            .iter()
            .filter(|k| k.frame as f32 > frame)
            .min_by_key(|k| k.frame);
        let alpha = match (before, after) {
            (Some(a), Some(b)) => {
                a.alpha
                    + (b.alpha - a.alpha) * (frame - a.frame as f32) / (b.frame - a.frame) as f32
            }
            (Some(a), None) | (None, Some(a)) => a.alpha,
            _ => 1.0,
        };
        if alpha.is_finite() {
            alpha.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}
pub(crate) fn resolve_head_key(
    armet: Option<u32>,
    garment: Option<u32>,
    armor: Option<u32>,
    hair: u16,
) -> Option<u32> {
    // RoleView.dll 0x100029ab (Draw): armor/garment suppresses armet and hair.
    let suppresses_head = |kind: u32| {
        ((kind / 1000) % 1000 == 137 && (20..=90).contains(&(kind % 100)))
            || (kind / 10_000) % 100 == 18
    };
    if armor.is_some_and(suppresses_head) || garment.is_some_and(suppresses_head) {
        return None;
    }
    let hair_key = (hair != 0).then(|| 119_000 + u32::from(hair));
    // RoleView.dll 0x10001c76 (SetArmet): garment 19xxxx forces hair.
    if garment.is_some_and(|k| (k / 10_000) % 100 == 19) {
        return hair_key;
    }
    // RoleView.dll 0x10001c76 (SetArmet): armet families falling back to hair.
    let armet = armet.filter(|&kind| {
        let family = kind / 1000;
        !matches!(family, 117 | 118 | 177 | 178 | 141 | 142)
            && !(family == 112 && (kind / 10) % 10 == 8)
    });
    if let Some(kind) = armet {
        Some(kind / 10 * 10)
    } else {
        hair_key
    }
}

// Foot clips are finite segments. At 100%, hold the last authored frame;
// subtracting f32::EPSILON from a larger frame count can round back to that
// count, which the C3 reader wraps to zero.
fn step_frame(progress: f32, count: u32) -> f32 {
    (progress.clamp(0.0, 1.0) * count.max(1) as f32).min(count.saturating_sub(1) as f32)
}

mod animation;
mod assembly;
pub mod flashes;
mod flight;
mod loading;
#[cfg(test)]
#[path = "tests/character.rs"]
mod step_frame_tests;
