//! Native static NPC models and a background, bounded appearance cache.
use crate::assets::{Assets, Result};
use sandbox_data::{
    c3::{C3Document, C3Mesh, C3Motion},
    ini::{IdPathCatalog, SectionCatalog},
};
use sandbox_net::{entities::Snapshot, packet::NpcInfo};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
    thread::JoinHandle,
};

pub struct Part {
    pub mesh: C3Mesh,
    pub texture: String,
    motion: C3Motion,
}
pub struct Model {
    pub name: String,
    pub parts: Vec<Part>,
    pub fix_dir: bool,
    pub asb: u32,
    pub adb: u32,
    pub effect_parts: Vec<crate::character::Part>,
    pub effect_particles: Vec<crate::weapon_effects::ParticleEffect>,
    interval: f32,
}
impl Model {
    pub fn load(assets: &mut Assets, appearance: u16) -> Result<Self> {
        let catalog = SectionCatalog::parse(&assets.read("ini/npc.ini")?);
        let definition = catalog
            .section(&format!("NpcType{appearance}"))
            .ok_or("NPC appearance missing from npc.ini")?;
        let fix_dir = definition
            .first("FixDir")
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(0)
            != 0;
        let asb = definition
            .first("ASB")
            .and_then(|v| v.trim().parse::<u32>().ok())
            .unwrap_or(5);
        let adb = definition
            .first("ADB")
            .and_then(|v| v.trim().parse::<u32>().ok())
            .unwrap_or(6);
        let effect_name = definition
            .first("Effect")
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"));
        let object: u32 = definition
            .first("SimpleObjID")
            .ok_or("Missing NPC object")?
            .parse()?;
        let motion_id: u32 = definition
            .first("StandByMotion")
            .ok_or("Missing NPC standby motion")?
            .parse()?;
        let objects = SectionCatalog::parse(&assets.read("ini/3DSimpleObj.ini")?);
        let object = objects
            .section(&format!("ObjIDType{object}"))
            .ok_or("Missing simple NPC object")?;
        let count: usize = object
            .first("PartAmount")
            .ok_or("Missing NPC part count")?
            .parse()?;
        if !(1..=16).contains(&count) {
            return Err("Invalid NPC part count".into());
        }
        let meshes = IdPathCatalog::parse(&assets.read("ini/3dobj.ini")?);
        let textures = IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
        let motions = IdPathCatalog::parse(&assets.read("ini/3dmotion.ini")?);
        let action = C3Document::parse(
            &assets.read(
                motions
                    .get(motion_id)
                    .ok_or("Missing NPC motion path")?
                    .as_str(),
            )?,
        )?;
        let mut parts = Vec::new();
        for index in 0..count {
            let model_id = object
                .first(&format!("Part{index}"))
                .ok_or("Missing NPC part")?
                .parse()?;
            let texture_id = object
                .first(&format!("Texture{index}"))
                .ok_or("Missing NPC texture")?
                .parse()?;
            let model = C3Document::parse(
                &assets.read(
                    meshes
                        .get(model_id)
                        .ok_or("Missing NPC model path")?
                        .as_str(),
                )?,
            )?;
            let texture = textures
                .get(texture_id)
                .ok_or("Missing NPC texture path")?
                .as_str()
                .to_owned();
            assets.image(&texture)?;
            for mesh in model.meshes {
                let motion = action
                    .motions
                    .get(parts.len())
                    .ok_or("NPC mesh/motion track mismatch")?
                    .clone();
                parts.push(Part {
                    mesh,
                    texture: texture.clone(),
                    motion,
                });
            }
        }
        if parts.is_empty()
            || parts.iter().all(|part| {
                part.mesh.opaque_indices.is_empty() && part.mesh.alpha_indices.is_empty()
            })
        {
            return Err("Empty NPC model".into());
        }
        let timing = assets.read("ini/Action.dat")?;
        let read = |offset| sandbox_net::packet::dword(&timing, offset);
        let count = read(0)? as usize;
        if count > 1_000_000 || timing.len() < 4 + count * 20 {
            return Err("Invalid NPC action timing table".into());
        }
        let interval = (0..count)
            .find(|i| read(8 + i * 20).ok() == Some(motion_id))
            .and_then(|i| read(16 + i * 20).ok())
            .unwrap_or(33)
            .max(5) as f32;
        let (effect_parts, effect_particles) = if let Some(name) = effect_name {
            match crate::weapon_effects::Catalog::load(assets)
                .and_then(|effects| effects.named(assets, name, 0, &textures))
            {
                Ok((eparts, eparticles)) => {
                    for p in &eparts {
                        let _ = assets.image(&p.texture);
                    }
                    for p in &eparticles {
                        let _ = assets.image(&p.texture);
                    }
                    (eparts, eparticles)
                }
                Err(error) => {
                    eprintln!("NPC {appearance} effect {name:?} unavailable: {error}");
                    (Vec::new(), Vec::new())
                }
            }
        } else {
            (Vec::new(), Vec::new())
        };
        Ok(Self {
            name: definition.first("Name").unwrap_or("").to_owned(),
            parts,
            fix_dir,
            asb,
            adb,
            effect_parts,
            effect_particles,
            interval,
        })
    }
    pub fn vertices(&self, part: &Part, seconds: f32, facing: u16) -> Vec<([f32; 3], [f32; 2])> {
        let facing = if self.fix_dir { 0 } else { facing };
        let frame =
            (seconds * 1000.0 / self.interval).rem_euclid(part.motion.frame_count.max(1) as f32);
        let palette: Vec<_> = (0..part.motion.bone_count)
            .map(|bone| {
                part.mesh
                    .initial_matrix
                    .multiply(part.motion.matrix_at(bone, frame))
            })
            .collect();
        let (s, c) = (-(f32::from(facing) + 1.0) * std::f32::consts::FRAC_PI_4).sin_cos();
        let (ts, tc) = (-std::f32::consts::FRAC_PI_4).sin_cos();
        part.mesh
            .vertices
            .iter()
            .map(|vertex| {
                let transform = (0..2)
                    .find(|i| vertex.bone_weights[*i] > 0.0)
                    .and_then(|i| palette.get(vertex.bone_indices[i] as usize))
                    .unwrap_or(&part.mesh.initial_matrix);
                let p = transform.transform_point(vertex.position);
                let x = p.x * c - p.y * s;
                let y = p.x * s + p.y * c;
                (
                    [
                        x * 0.75,
                        (y * ts + p.z * tc) * 0.75,
                        (y * tc - p.z * ts) * 0.75,
                    ],
                    [vertex.texture_coordinate.x, vertex.texture_coordinate.y],
                )
            })
            .collect()
    }
}

pub mod furniture;
type ModelResult = (u16, std::result::Result<Model, String>);
#[derive(Default)]
pub struct Scene {
    pub local_identity: u32,
    pub actors: crate::actors::Scene,
    pub revision: Option<u64>,
    pub records: BTreeMap<u32, NpcInfo>,
    pub models: HashMap<u16, Model>,
    pub furniture: furniture::Furniture,
    // Invalidate only when a server snapshot replaces the NPC records.
    scanned: bool,
    failed: HashSet<u16>,
    job: Option<JoinHandle<Vec<ModelResult>>>,
}
impl Scene {
    /// At the 256-appearance cap, free appearances no visible NPC uses so new
    /// ones can still load instead of staying invisible for the whole session.
    fn evict_unneeded(&mut self) {
        if self.models.len() + self.failed.len() < 256 {
            return;
        }
        let needed: HashSet<u16> = self
            .records
            .values()
            .filter(|p| !matches!(p.kind, 25 | 26))
            .map(|npc| npc.lookface / 10)
            .collect();
        self.models.retain(|id, _| needed.contains(id));
        self.failed.retain(|id| needed.contains(id));
    }
    pub fn ready(&self) -> bool {
        self.job.is_none()
            && (self.models.len() + self.failed.len() >= 256
                || self
                    .records
                    .values()
                    .filter(|p| !matches!(p.kind, 25 | 26))
                    .all(|npc| {
                        self.models.contains_key(&(npc.lookface / 10))
                            || self.failed.contains(&(npc.lookface / 10))
                    }))
    }
    pub fn replace(&mut self, snapshot: Snapshot) {
        self.actors.events = snapshot.events;
        self.actors.replace(snapshot.actors);
        self.actors.siege_tiles.clear();
        self.actors.siege_tiles.extend(
            snapshot
                .npcs
                .iter()
                .filter(|npc| npc.siege_health().is_some())
                .map(|npc| (npc.identity, npc.combat_aim())),
        );
        self.revision = Some(snapshot.revision);
        self.scanned = false;
        self.furniture.invalidate();
        self.records = snapshot
            .npcs
            .into_iter()
            .map(|npc| (npc.identity, npc))
            .collect();
    }
    pub fn poll(&mut self, root: &Path) {
        self.actors.poll(root);
        self.furniture.poll(root, &self.records);
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            if let Ok(results) = self.job.take().expect("finished NPC job").join() {
                for (appearance, result) in results {
                    match result {
                        Ok(model) => {
                            self.models.insert(appearance, model);
                        }
                        Err(error) => {
                            eprintln!("NPC appearance {appearance} unavailable: {error}");
                            self.failed.insert(appearance);
                        }
                    }
                }
            } else {
                // Suppress retries after a failed worker until the next session.
                self.failed
                    .extend(self.records.values().map(|npc| npc.lookface / 10));
            }
        }
        if self.job.is_some() || self.scanned {
            return;
        }
        self.evict_unneeded();
        let capacity = 256_usize.saturating_sub(self.models.len() + self.failed.len());
        let missing: Vec<_> = self
            .records
            .values()
            .filter(|p| !matches!(p.kind, 25 | 26))
            .map(|npc| npc.lookface / 10)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter(|id| !self.models.contains_key(id) && !self.failed.contains(id))
            .take(capacity)
            .collect();
        if missing.is_empty() {
            self.scanned = true;
            return;
        }
        let root: PathBuf = root.to_owned();
        self.job = Some(std::thread::spawn(move || {
            let mut assets = match Assets::open(&root) {
                Ok(assets) => assets,
                Err(error) => {
                    return missing
                        .into_iter()
                        .map(|id| (id, Err(error.to_string())))
                        .collect();
                }
            };
            missing
                .into_iter()
                .map(|id| (id, Model::load(&mut assets, id).map_err(|e| e.to_string())))
                .collect()
        }));
    }
}

#[cfg(test)]
#[path = "tests/npc.rs"]
mod tests;
