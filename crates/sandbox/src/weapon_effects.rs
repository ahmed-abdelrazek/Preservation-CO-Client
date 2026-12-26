//! Super weapon attachments from the supplied 5065 effect catalogs.
use crate::{
    assets::{Assets, Result},
    character::Part,
};
use sandbox_data::{
    c3::C3Document,
    ini::{IdPathCatalog, SectionCatalog},
};

pub use crate::enums::weapon_effects::Blend;
impl Blend {
    pub const fn from_d3d(asb: u32, adb: u32) -> Self {
        match (asb, adb) {
            (5, 6) => Self::Alpha,
            (5, 2 | 7) => Self::Additive,
            (3, 2 | 7) => Self::ColorAdditive,
            (9, 2 | 7) => Self::DestAdditive,
            (5, 9) => Self::AlphaDest,
            (8, 4) => Self::InvDestInvSrc,
            _ => Self::Alpha,
        }
    }
}
/// The scale character, NPC and weapon models are drawn at.
pub const MODEL_SCALE: f32 = 0.75;

#[derive(Clone)]
pub struct Timing {
    pub interval_ms: f32,
    pub blend: Blend,
    pub projection_scale: f32,
    pub cull_clockwise: bool,
}

pub(crate) const ROLE_EFFECTS: [&str; 5] =
    ["LevelUp", "Tornado", "SuperSoldier", "SuperXp", "SuperXp-3"];
pub(crate) const SECOND_REBIRTH: &str = "2NDMetempsychosis";
pub(crate) const COOL_EFFECTS: [&str; 8] = [
    "warrior",
    "warrior-s",
    "fighter",
    "fighter-s",
    "archer",
    "archer-s",
    "taoist",
    "taoist-s",
];

fn cull_clockwise(name: &str, tag: Option<[u8; 4]>) -> bool {
    tag != Some(*b"2SID")
        && ROLE_EFFECTS
            .into_iter()
            .chain([
                "goldendragon",
                "phoenix",
                "fastflash",
                "goldenkylin",
                "purpleray",
                "warrior-s",
                "fighter",
                "fighter-s",
                "archer-s",
                "taoist",
                "taoist-s",
            ])
            .any(|n| n.eq_ignore_ascii_case(name))
}

#[test]
fn role_mesh_sidedness() {
    assert!(cull_clockwise("levelup", None));
    assert!(!cull_clockwise("Tornado", Some(*b"2SID")));
    assert!(!cull_clockwise("Pigeon", None));
    assert!(cull_clockwise("Phoenix", None));
    assert!(!cull_clockwise("goldendragon", Some(*b"2SID")));
    for name in [
        "rainbow",
        "moon",
        "recovery",
        "LuckDiffuse",
        "LuckAbsorb",
        SECOND_REBIRTH,
        "warrior",
        "archer",
        "Aegis4",
        "bless",
    ] {
        assert!(!cull_clockwise(name, None));
    }
}
#[derive(Clone)]
pub struct ParticleEffect {
    pub system: sandbox_data::c3::C3ParticleSystem,
    pub texture: String,
    pub track: usize,
    pub timing: Timing,
}
pub struct Catalog {
    definitions: SectionCatalog,
    objects: IdPathCatalog,
}
impl Catalog {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        Ok(Self {
            definitions: SectionCatalog::parse(&assets.read("ini/3DEffect.ini")?),
            objects: IdPathCatalog::parse(&assets.read("ini/3DEffectObj.ini")?),
        })
    }
    pub fn parts(
        &self,
        assets: &mut Assets,
        item: u32,
        track: usize,
        textures: &IdPathCatalog,
    ) -> Result<(Vec<Part>, Vec<ParticleEffect>)> {
        if item % 10 != 9 {
            return Ok((Vec::new(), Vec::new()));
        }
        let direct = item.to_string();
        let alias = match item {
            420_239 => "Swordeffect120",
            480_239 => "Stick120",
            420_339 => "Swordeffect130",
            480_339 => "Stick130",
            421_339 => "Lightsword130",
            500_329 => "Bow130",
            900_109 => "900x09",
            _ => direct.as_str(),
        };
        let Some(entry) = self
            .definitions
            .section(&direct)
            .or_else(|| self.definitions.section(alias))
        else {
            return Ok((Vec::new(), Vec::new()));
        };
        self.named(assets, &entry.name, track, textures)
    }
    pub fn named(
        &self,
        assets: &mut Assets,
        name: &str,
        track: usize,
        textures: &IdPathCatalog,
    ) -> Result<(Vec<Part>, Vec<ParticleEffect>)> {
        let entry = self
            .definitions
            .section(name)
            .ok_or("Missing named effect")?;
        let number = |key: &str| -> Result<u32> {
            Ok(entry
                .first(key)
                .ok_or_else(|| format!("Missing effect {key}"))?
                .parse()?)
        };
        let amount = number("Amount")?;
        if amount > 16 {
            return Err("Too many weapon effect layers".into());
        }
        let interval_ms = number("FrameInterval")?.clamp(5, 1000) as f32;
        // A standalone effect (track `MAX`) is drawn at 100%: Role3D.dll
        // 0x10006500 starts every effect at scale 1 and GraphicData.dll defaults
        // its part `Scale` to 100. One bound to a model shares the model's 75%.
        let projection_scale = if track == usize::MAX {
            1.0
        } else {
            MODEL_SCALE
        };
        let mut parts = Vec::new();
        let mut particles = Vec::new();
        let mut ribbon_matrices = 0usize;
        for i in 0..amount {
            let object = number(&format!("EffectId{i}"))?;
            let texture = number(&format!("TextureId{i}"))?;
            let blend = Blend::from_d3d(number(&format!("ASB{i}"))?, number(&format!("ADB{i}"))?);
            // Texture 3601 has opaque black padding. The early club and
            // whip entries use 5/6 for the same glow as the additive 029
            // variants. Keep this compatibility fix local to those layers.
            let blend = match (name, object, texture, blend) {
                ("480009" | "480019", 2252, 3601, Blend::Alpha)
                | ("440009" | "440019", 2242, 3601, Blend::Alpha) => Blend::Additive,
                _ => blend,
            };
            let timing = Timing {
                interval_ms,
                blend,
                projection_scale,
                cull_clockwise: false,
            };
            let doc = C3Document::parse(
                &assets.read(
                    self.objects
                        .get(object)
                        .ok_or("Effect model missing")?
                        .as_str(),
                )?,
            )?;
            let texture = textures
                .get(texture)
                .ok_or("Effect texture missing")?
                .as_str()
                .to_owned();
            for shape in &doc.shapes {
                ribbon_matrices = ribbon_matrices.saturating_add(
                    shape
                        .matrices
                        .len()
                        .saturating_mul(shape.segments as usize + 1),
                );
                if ribbon_matrices > 262144 {
                    return Err("Effect ribbon history exceeds budget".into());
                }
                let (mesh, motion) = shape.ribbon()?;
                parts.push(Part {
                    mesh,
                    texture: texture.clone(),
                    local: Some(motion),
                    track,
                    effect: Some(timing.clone()),
                });
            }
            for system in doc.particles {
                particles.push(ParticleEffect {
                    system,
                    texture: texture.clone(),
                    track,
                    timing: timing.clone(),
                });
            }
            for (index, mesh) in doc.meshes.into_iter().enumerate() {
                let motion = doc
                    .motions
                    .get(index)
                    .or_else(|| doc.motions.first())
                    .ok_or("Effect motion missing")?
                    .clone();
                let cull_clockwise = cull_clockwise(name, mesh.extension_tag);
                parts.push(Part {
                    mesh,
                    texture: texture.clone(),
                    local: Some(motion),
                    track,
                    effect: Some(Timing {
                        cull_clockwise,
                        ..timing.clone()
                    }),
                });
            }
        }
        if parts.is_empty() && particles.is_empty() {
            return Err("Super weapon effect has no meshes".into());
        }
        println!(
            "Original effect {name}: {} mesh layers, {} particle layers",
            parts.len(),
            particles.len()
        );
        Ok((parts, particles))
    }
    pub fn rebirth_pause(&self) -> Result<f32> {
        let interval: u32 = self
            .definitions
            .section(SECOND_REBIRTH)
            .and_then(|s| s.first("LoopInterval"))
            .ok_or("Missing rebirth loop interval")?
            .parse()?;
        if interval > 60_000 {
            return Err("Rebirth loop interval exceeds limit".into());
        }
        Ok(interval as f32 / 1000.)
    }
    pub fn delay(&self, name: &str) -> Result<f32> {
        let delay: u32 = self
            .definitions
            .section(name)
            .and_then(|s| s.first("Delay"))
            .ok_or("Missing effect delay")?
            .parse()?;
        if delay > 60_000 {
            return Err("Effect delay exceeds limit".into());
        }
        Ok(delay as f32 / 1000.)
    }
    /// The section's authored `OffsetX`/`OffsetY` in pixels (0 when absent). Only the
    /// screen-anchored active-XP indicator applies it so far; world effects ignore it.
    pub fn offset(&self, name: &str) -> [f32; 2] {
        let section = self.definitions.section(name);
        let value = |key: &str| {
            section
                .and_then(|s| s.first(key))
                .and_then(|v| v.trim().parse::<f32>().ok())
                .filter(|v| v.abs() <= 4096.)
                .unwrap_or(0.)
        };
        [value("OffsetX"), value("OffsetY")]
    }
}
