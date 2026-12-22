//! Initial server-backed scene, deliberately independent of the local profile.
use crate::{
    assets::{Assets, Result},
    character::Character,
    map::Map,
    movement::Player,
};
use sandbox_net::packet::World;
use std::path::Path;
use std::{
    collections::{BTreeSet, HashSet},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::SyncSender,
    },
};

#[derive(Default)]
pub struct Progress {
    pub stage: AtomicUsize,
    pub total: AtomicUsize,
    pub decoded: AtomicUsize,
    pub uploaded: AtomicUsize,
}
pub type Texture = (String, Option<image::RgbaImage>);
#[derive(Default)]
pub struct Reuse {
    pub character: Option<Character>,
    pub textures: HashSet<String>,
}
#[derive(PartialEq, Eq)]
pub struct HumanLook {
    identity: u32,
    body: u32,
    hair: u16,
    profession: u8,
    gear: Vec<(u8, u32, u16)>,
}
impl HumanLook {
    pub fn can_restore_portrait(&self, cached: Option<&Self>, lookface: u32, flags: u64) -> bool {
        cached == Some(self)
            && flags & 0x420 == 0
            && sandbox_net::actors::transform_id(lookface) == 0
    }

    pub fn from_world(world: &World) -> Self {
        let c = &world.character;
        let mut gear: Vec<_> = world
            .items
            .iter()
            .filter(|i| matches!(i.slot, 1 | 3 | 4 | 5 | 9))
            .map(|i| (i.slot, i.kind, i.color))
            .collect();
        gear.sort_unstable();
        Self {
            identity: c.identity,
            body: c.lookface % 10000,
            hair: c.hair,
            profession: c.profession,
            gear,
        }
    }
}
pub struct Appearance {
    pub character: Character,
    pub portrait_character: Option<Character>,
    pub audio: crate::audio::Prepared,
    pub textures: Vec<(String, image::RgbaImage)>,
}
impl Appearance {
    pub fn prepare_with_flags(root: &Path, world: &World, flags: u64) -> Result<Self> {
        let mut assets = Assets::open(root)?;
        let character = Character::load_online_with_flags(&mut assets, world, flags)?;
        let portrait_character = sandbox_net::actors::is_ghost(world.character.lookface, flags)
            .then(|| Character::load_online_human(&mut assets, world))
            .transpose()?;
        Self::prepare(&mut assets, character, portrait_character)
    }
    pub fn ghost(root: &Path, body: u32) -> Result<Self> {
        let mut assets = Assets::open(root)?;
        let character = Character::load_ghost(&mut assets, body)?;
        Self::prepare(&mut assets, character, None)
    }
    fn prepare(
        assets: &mut Assets,
        character: Character,
        portrait_character: Option<Character>,
    ) -> Result<Self> {
        let mut paths: BTreeSet<_> = character.textures().map(str::to_owned).collect();
        if let Some(portrait) = &portrait_character {
            paths.extend(portrait.textures().map(str::to_owned));
        }
        let mut textures = Vec::new();
        let mut size = 0_usize;
        for path in paths {
            let image = assets.image(&path)?;
            size = size
                .checked_add(image.as_raw().len())
                .ok_or("Appearance texture size overflow")?;
            if size > 64 * 1024 * 1024 {
                return Err("Appearance textures exceed 64 MiB".into());
            }
            textures.push((path, image));
        }
        let audio = crate::audio::Prepared::load(assets, &character)?;
        Ok(Self {
            character,
            portrait_character,
            audio,
            textures,
        })
    }
}
impl Progress {
    pub fn status(&self) -> (f32, String) {
        let total = self.total.load(Ordering::Relaxed).max(1) as f32;
        match self.stage.load(Ordering::Acquire) {
            0 => (0.45, "Reading the map…".into()),
            1 => (0.55, "Preparing your character…".into()),
            _ => {
                let done = self.uploaded.load(Ordering::Relaxed);
                (
                    0.65 + 0.23 * self.decoded.load(Ordering::Relaxed) as f32 / total
                        + 0.06 * done as f32 / total,
                    format!(
                        "Preparing the world… {done}/{}",
                        self.total.load(Ordering::Relaxed)
                    ),
                )
            }
        }
    }
}

pub struct Loaded {
    pub effects: Vec<crate::world_effects::Instance>,
    pub appearance_reused: bool,
    pub minimap: Option<crate::minimap::Minimap>,
    pub audio: Option<crate::audio::Prepared>,
    pub stream_assets: Option<Assets>,
    pub map: Map,
    pub character: Character,
    pub portrait_character: Option<Character>,
    pub player: Player,
    /// Textures this map needs that were already resident, so the loader did not
    /// upload them again; they must survive the post-transfer texture trim.
    pub retained: HashSet<String>,
}
impl Loaded {
    fn load_progress(
        root: &Path,
        world: &World,
        progress: &Progress,
        reuse: &mut Reuse,
    ) -> Result<Self> {
        let started = std::time::Instant::now();
        let mut assets = Assets::open(root)?;
        let map = Map::load(&mut assets, world.location.map)?;
        let effects = crate::world_effects::load(&mut assets, &map.data)?;
        let minimap = match crate::minimap::Minimap::load(&mut assets, map.id) {
            Ok(minimap) => minimap,
            Err(error) => {
                eprintln!("Minimap unavailable: {error}");
                None
            }
        };
        progress.stage.store(1, Ordering::Release);
        let map_elapsed = started.elapsed();
        let appearance_reused = reuse.character.is_some();
        let character = match reuse.character.take() {
            Some(c) => c,
            None => Character::load_online(&mut assets, world)?,
        };
        let portrait_character = sandbox_net::actors::is_ghost(world.character.lookface, 0)
            .then(|| Character::load_online_human(&mut assets, world))
            .transpose()?;
        let audio = if appearance_reused {
            None
        } else {
            match crate::audio::Prepared::load(&mut assets, &character) {
                Ok(audio) => Some(audio),
                Err(error) => {
                    eprintln!("Character audio unavailable: {error}");
                    None
                }
            }
        };
        for path in character
            .textures()
            .chain(portrait_character.iter().flat_map(Character::textures))
        {
            if !reuse.textures.contains(path) {
                assets.image(path)?;
            }
        }
        let mut player = Player::new(
            &map,
            Some([i32::from(world.location.x), i32::from(world.location.y)]),
            character.step_durations(),
        )?;
        // Native eight-way ordering shared with walk/jump pose calculations.
        player.facing = -(f32::from(world.location.facing) + 1.0) * std::f32::consts::FRAC_PI_4;
        eprintln!(
            "World {} CPU: map/minimap {:.3}s, character/audio {:.3}s (reused={appearance_reused})",
            world.location.map,
            map_elapsed.as_secs_f64(),
            started.elapsed().saturating_sub(map_elapsed).as_secs_f64()
        );
        Ok(Self {
            effects,
            appearance_reused,
            minimap,
            audio,
            stream_assets: Some(assets),
            map,
            character,
            portrait_character,
            player,
            retained: HashSet::new(),
        })
    }
    pub fn prepare(
        root: &Path,
        world: &World,
        progress: &Progress,
        textures: SyncSender<Texture>,
        viewport: [f32; 2],
    ) -> Result<Self> {
        Self::prepare_with_reuse(root, world, progress, textures, viewport, Reuse::default())
    }
    pub fn prepare_with_reuse(
        root: &Path,
        world: &World,
        progress: &Progress,
        textures: SyncSender<Texture>,
        viewport: [f32; 2],
        mut reuse: Reuse,
    ) -> Result<Self> {
        let mut loaded = Self::load_progress(root, world, progress, &mut reuse)?;
        let ground = loaded.map.project(loaded.player.position);
        let camera = [ground[0] - viewport[0] * 0.5, ground[1] - viewport[1] * 0.5];
        let mut paths: BTreeSet<String> = loaded
            .map
            .sprites
            .iter()
            .filter(|sprite| {
                let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
                let margin = if sprite.depth == f32::NEG_INFINITY {
                    256.0
                } else {
                    1024.0
                };
                p[0] <= viewport[0] && p[1] <= viewport[1] && p[0] >= -margin && p[1] >= -margin
            })
            .flat_map(|sprite| sprite.frames.iter().cloned())
            .collect();
        paths.extend(loaded.character.textures().map(str::to_owned));
        for effect in &loaded.effects {
            let p = loaded.map.project(effect.position);
            if (p[0] - camera[0]).abs() < viewport[0] + 1024.
                && (p[1] - camera[1]).abs() < viewport[1] + 1024.
            {
                paths.extend(effect.model.textures().map(str::to_owned));
            }
        }
        paths.insert("data/pic/Shadow/simpleShadow.dds".into());
        loaded.retained = paths
            .iter()
            .filter(|path| reuse.textures.contains(*path))
            .cloned()
            .collect();
        paths.retain(|path| !reuse.textures.contains(path));
        if paths.len() > 8192 {
            return Err("Map texture set exceeds preparation capacity".into());
        }
        progress.total.store(paths.len(), Ordering::Relaxed);
        progress.stage.store(2, Ordering::Release);
        let mut assets = loaded
            .stream_assets
            .take()
            .ok_or("Missing prepared asset reader")?;
        for path in paths {
            // Map catalogs also contain unsupported/non-image resources. Keep
            // the renderer's existing skip policy; required character textures
            // have already been validated by load_progress.
            let image = match assets.image(&path) {
                Ok(image) => Some(image),
                Err(error) => {
                    eprintln!("Skipped map texture {path}: {error}");
                    None
                }
            };
            textures
                .send((path, image))
                .map_err(|_| "World preparation cancelled")?;
            progress.decoded.fetch_add(1, Ordering::Relaxed);
        }
        loaded.stream_assets = Some(assets);
        Ok(loaded)
    }
}

/// Reuse an explicit private probe snapshot for a headless content check.
/// This opens no sockets or audio devices and is not a live-session claim.
fn raw(value: &serde_json::Value, max: usize) -> Result<Vec<u8>> {
    let hex = value.as_str().ok_or("Missing raw packet hex")?;
    if hex.len() > max * 2
        || !hex.len().is_multiple_of(2)
        || !hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Invalid bounded packet hex".into());
    }
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| Ok(u8::from_str_radix(std::str::from_utf8(b)?, 16)?))
        .collect()
}
pub fn read_snapshot(input: &Path) -> Result<(World, serde_json::Value)> {
    if std::fs::metadata(input)?.len() > 1024 * 1024 {
        return Err("Snapshot exceeds size limit".into());
    }
    let report: serde_json::Value = serde_json::from_slice(&std::fs::read(input)?)?;
    let number = |key: &str| -> Result<u32> {
        Ok(report["world"][key]
            .as_u64()
            .ok_or("Missing world number")?
            .try_into()?)
    };
    let items = report["world"]["items"]
        .as_array()
        .ok_or("Missing item snapshot")?;
    if items.len() > 512 {
        return Err("Too many snapshot items".into());
    }
    let world = World {
        character: sandbox_net::packet::user_info(&raw(&report["character"]["rawHex"], 104)?)?,
        location: sandbox_net::packet::WorldLocation {
            map: number("map")?,
            x: number("x")?.try_into()?,
            y: number("y")?.try_into()?,
            facing: number("facing")?.try_into()?,
        },
        items: items
            .iter()
            .map(|item| {
                Ok(sandbox_net::packet::ItemInfo::decode(&raw(
                    &item["rawHex"],
                    44,
                )?)?)
            })
            .collect::<Result<Vec<_>>>()?,
    };
    if world.location.facing > 7 {
        return Err("Invalid server facing".into());
    }
    Ok((world, report))
}

pub use validation::check_snapshot;
mod capture;
pub use capture::{captured_entities, captured_status};
#[cfg(test)]
#[path = "tests/online_world.rs"]
mod tests;
mod validation;
