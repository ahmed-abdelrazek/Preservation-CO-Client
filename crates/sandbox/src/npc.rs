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

// Source and destination factors in npc.ini, using the D3DBLEND values.
// Keep these separate from the weapon effect catalog's compatibility rules.
use wgpu::BlendFactor as Factor;
pub const BLENDS: [((u32, u32), Factor, Factor); 6] = [
    ((7, 9), Factor::DstAlpha, Factor::Dst),
    ((9, 4), Factor::Dst, Factor::OneMinusSrc),
    ((4, 10), Factor::OneMinusSrc, Factor::OneMinusDst),
    ((5, 10), Factor::SrcAlpha, Factor::OneMinusDst),
    ((2, 5), Factor::One, Factor::SrcAlpha),
    ((8, 7), Factor::OneMinusDstAlpha, Factor::DstAlpha),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MotionKind {
    StandBy,
    Rest,
    Blaze,
}

pub struct Part {
    pub mesh: C3Mesh,
    pub texture: String,
    standby: C3Motion,
    rest: Option<C3Motion>,
    blaze: Option<C3Motion>,
}
pub struct Model {
    pub name: String,
    pub parts: Vec<Part>,
    pub fix_dir: bool,
    pub asb: u32,
    pub adb: u32,
    pub effect_parts: Vec<crate::character::Part>,
    pub effect_particles: Vec<crate::weapon_effects::ParticleEffect>,
    intervals: [f32; 3],
}
/// Shared by all appearances in a single background load.
pub struct Catalog {
    definitions: SectionCatalog,
    server_profiles: SectionCatalog,
    objects: SectionCatalog,
    meshes: IdPathCatalog,
    textures: IdPathCatalog,
    motions: IdPathCatalog,
    intervals: HashMap<u32, u32>,
    effects: std::cell::OnceCell<crate::weapon_effects::Catalog>,
}
impl Catalog {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let timing = assets.read("ini/Action.dat")?;
        let read = |offset| sandbox_net::packet::dword(&timing, offset);
        let count = read(0)? as usize;
        if count > 1_000_000 || timing.len() < 4 + count * 20 {
            return Err("Invalid NPC action timing table".into());
        }
        let mut intervals = HashMap::new();
        for i in 0..count {
            intervals
                .entry(read(8 + i * 20)?)
                .or_insert(read(16 + i * 20)?);
        }
        Ok(Self {
            definitions: SectionCatalog::parse(&assets.read("ini/npc.ini")?),
            // TQServer/GameServer/ini/npc.ini supplies these object and motion pairs.
            // All use ordinary 5/6 blending and free direction. The server's
            // zero-padded NpcType034 also attaches the foot03 effect.
            // Baseline English labels are used only if the spawn has no name.
            server_profiles: SectionCatalog::parse(
                b"[NpcType34]\nName=CtPrcssngBsnssm\nSimpleObjID=212\nStandByMotion=999006100\nEffect=foot03\n\
                  [NpcType324]\nName=AngelQuinlan\nSimpleObjID=6\nStandByMotion=999113100\n\
                  [NpcType938]\nName=IMHdngBkLftPnts\nSimpleObjID=265\nStandByMotion=999265100\n\
                  [NpcType939]\nName=HideRightBook\nSimpleObjID=265\nStandByMotion=999265100\n",
            ),
            objects: SectionCatalog::parse(&assets.read("ini/3DSimpleObj.ini")?),
            meshes: IdPathCatalog::parse(&assets.read("ini/3dobj.ini")?),
            textures: IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?),
            motions: IdPathCatalog::parse(&assets.read("ini/3dmotion.ini")?),
            intervals,
            effects: Default::default(),
        })
    }
    fn effects(&self, assets: &mut Assets) -> Result<&crate::weapon_effects::Catalog> {
        if self.effects.get().is_none() {
            let _ = self
                .effects
                .set(crate::weapon_effects::Catalog::load(assets)?);
        }
        Ok(self.effects.get().expect("initialized NPC effects"))
    }
    pub fn model(&self, assets: &mut Assets, appearance: u16) -> Result<Model> {
        let key = format!("NpcType{appearance}");
        let import = if appearance == 873 && self.definitions.section(&key).is_none() {
            Some(SectionCatalog::parse(
                &assets.read("compatibility/5721/npc873/npc.ini")?,
            ))
        } else {
            None
        };
        let definition = self
            .definitions
            .section(&key)
            .or_else(|| self.server_profiles.section(&key))
            .or_else(|| import.as_ref()?.section(&key))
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
        let standby = definition
            .first("StandByMotion")
            .ok_or("Missing NPC standby motion")?;
        // 5721 spells the shared object-16 animation key with an extra zero.
        let motion_id: u32 = if import.is_some() {
            if object != 16 || standby != "9991100100" {
                return Err("Unexpected NPC 873 profile".into());
            }
            999110100
        } else {
            standby.parse()?
        };
        let path = |source: &str| -> Result<String> {
            if import.is_none() {
                return Ok(source.to_owned());
            }
            match source.to_ascii_lowercase().as_str() {
                "c3/npc/9990110100.c3" => Ok("compatibility/5721/npc873/9990110100.c3".into()),
                "c3/texture/9990110.dds" => Ok("compatibility/5721/npc873/9990110.dds".into()),
                _ => Err("Unexpected 5065 object-16 asset mapping".into()),
            }
        };
        let object = self
            .objects
            .section(&format!("ObjIDType{object}"))
            .ok_or("Missing simple NPC object")?;
        let count: usize = object
            .first("PartAmount")
            .ok_or("Missing NPC part count")?
            .parse()?;
        if !(1..=16).contains(&count) {
            return Err("Invalid NPC part count".into());
        }
        let (meshes, textures, motions) = (&self.meshes, &self.textures, &self.motions);
        let action = C3Document::parse(
            &assets.read(&path(
                motions
                    .get(motion_id)
                    .ok_or("Missing NPC motion path")?
                    .as_str(),
            )?)?,
        )?;
        let load_optional_motion = |assets: &mut Assets, id: Option<u32>| -> Option<C3Document> {
            let path = motions.get(id?)?;
            C3Document::parse(&assets.read(path.as_str()).ok()?).ok()
        };
        let rest_id = (import.is_none())
            .then(|| {
                definition
                    .first("RestMotion")
                    .and_then(|v| v.trim().parse::<u32>().ok())
                    .filter(|&id| id != 0 && id != motion_id)
            })
            .flatten();
        let blaze_id = (import.is_none())
            .then(|| {
                definition
                    .first("BlazeMotion")
                    .and_then(|v| v.trim().parse::<u32>().ok())
                    .filter(|&id| id != 0 && id != motion_id)
            })
            .flatten();
        let rest_doc = load_optional_motion(assets, rest_id);
        let blaze_doc = load_optional_motion(assets, blaze_id);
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
                &assets.read(&path(
                    meshes
                        .get(model_id)
                        .ok_or("Missing NPC model path")?
                        .as_str(),
                )?)?,
            )?;
            let texture = path(
                textures
                    .get(texture_id)
                    .ok_or("Missing NPC texture path")?
                    .as_str(),
            )?;
            assets.image(&texture)?;
            for mesh in model.meshes {
                let idx = parts.len();
                let standby = action
                    .motions
                    .get(idx)
                    .ok_or("NPC mesh/motion track mismatch")?
                    .clone();
                let rest = rest_doc
                    .as_ref()
                    .and_then(|doc| doc.motions.get(idx).cloned());
                let blaze = blaze_doc
                    .as_ref()
                    .and_then(|doc| doc.motions.get(idx).cloned());
                parts.push(Part {
                    mesh,
                    texture: texture.clone(),
                    standby,
                    rest,
                    blaze,
                });
            }
        }
        if parts.iter().any(|p| p.rest.is_none()) {
            for p in &mut parts {
                p.rest = None;
            }
        }
        if parts.iter().any(|p| p.blaze.is_none()) {
            for p in &mut parts {
                p.blaze = None;
            }
        }
        if parts.is_empty()
            || parts.iter().all(|part| {
                part.mesh.opaque_indices.is_empty() && part.mesh.alpha_indices.is_empty()
            })
        {
            return Err("Empty NPC model".into());
        }
        let interval_for = |id: u32| self.intervals.get(&id).copied().unwrap_or(33).max(5) as f32;
        let intervals = [
            interval_for(motion_id),
            rest_id.map_or(33.0, interval_for),
            blaze_id.map_or(33.0, interval_for),
        ];
        let (effect_parts, effect_particles) = if let Some(name) = effect_name {
            match self
                .effects(assets)
                .and_then(|effects| effects.named(assets, name, 0, textures))
                .map(crate::world_effects::full_size)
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
        Ok(Model {
            name: if import.is_some() {
                "ZhangChenjun"
            } else {
                definition.first("Name").unwrap_or("")
            }
            .to_owned(),
            parts,
            fix_dir,
            asb,
            adb,
            effect_parts,
            effect_particles,
            intervals,
        })
    }
}
impl Model {
    pub fn blend(&self) -> crate::weapon_effects::Blend {
        use crate::weapon_effects::Blend;
        BLENDS
            .iter()
            .position(|(pair, _, _)| *pair == (self.asb, self.adb))
            .map_or_else(|| Blend::from_d3d(self.asb, self.adb), Blend::Npc)
    }
    pub fn has_motion(&self, kind: MotionKind) -> bool {
        let Some(first) = self.parts.first() else {
            return false;
        };
        match kind {
            MotionKind::StandBy => true,
            MotionKind::Rest => first.rest.is_some(),
            MotionKind::Blaze => first.blaze.is_some(),
        }
    }

    pub fn motion_duration(&self, kind: MotionKind) -> f32 {
        let Some(first) = self.parts.first() else {
            return 0.0;
        };
        let (motion, interval) = match kind {
            MotionKind::Rest => first
                .rest
                .as_ref()
                .map_or((&first.standby, self.intervals[0]), |m| {
                    (m, self.intervals[1])
                }),
            MotionKind::Blaze => first
                .blaze
                .as_ref()
                .map_or((&first.standby, self.intervals[0]), |m| {
                    (m, self.intervals[2])
                }),
            MotionKind::StandBy => (&first.standby, self.intervals[0]),
        };
        (motion.frame_count.max(1) as f32 * interval) / 1000.0
    }

    pub fn vertices(&self, part: &Part, seconds: f32, facing: u16) -> Vec<([f32; 3], [f32; 2])> {
        self.vertices_for(part, MotionKind::StandBy, seconds, facing)
    }

    pub fn vertices_for(
        &self,
        part: &Part,
        kind: MotionKind,
        seconds: f32,
        facing: u16,
    ) -> Vec<([f32; 3], [f32; 2])> {
        let facing = if self.fix_dir { 0 } else { facing };
        let (motion, interval, finite) = match kind {
            MotionKind::Rest => part
                .rest
                .as_ref()
                .map_or((&part.standby, self.intervals[0], false), |m| {
                    (m, self.intervals[1], true)
                }),
            MotionKind::Blaze => part
                .blaze
                .as_ref()
                .map_or((&part.standby, self.intervals[0], false), |m| {
                    (m, self.intervals[2], true)
                }),
            MotionKind::StandBy => (&part.standby, self.intervals[0], false),
        };
        let count = motion.frame_count.max(1);
        let raw = seconds.max(0.0) * 1000.0 / interval;
        let frame = if finite {
            raw.clamp(0.0, count.saturating_sub(1) as f32)
        } else {
            raw.rem_euclid(count as f32)
        };
        let palette: Vec<_> = (0..motion.bone_count)
            .map(|bone| {
                part.mesh
                    .initial_matrix
                    .multiply(motion.matrix_at(bone, frame))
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

/// Whether the original closes cell `p` around this NPC. Conquer.exe 0x4c8f63
/// writes access 1 on the cell's top layer when the NPC enters view, by the
/// NPC's type: a 3x3 block, its own cell, or a booth shape that turns with it.
pub(crate) fn closes_cell(npc: &NpcInfo, p: [i32; 2]) -> bool {
    let [x, y] = [p[0] - i32::from(npc.x), p[1] - i32::from(npc.y)];
    let block = x.abs() <= 1 && y.abs() <= 1;
    match npc.kind {
        1..=7 | 10 | 29 => block,
        9 | 15 | 16 | 21..=23 => x == 0 && y == 0,
        // Table 0x5360e8, five cells for each facing.
        14 => {
            block
                && match (npc.lookface % 10) % 4 {
                    0 => y == 0,
                    2 => x == 0,
                    _ => x == 0 || y == 0,
                }
        }
        _ => false,
    }
}

#[derive(Clone, Copy, Debug)]
struct MotionState {
    kind: MotionKind,
    started: f32,
    last_blaze: Option<f32>,
    hit: bool,
    rng: u32,
}

impl MotionState {
    fn new(id: u32, time: f32) -> Self {
        Self {
            kind: MotionKind::StandBy,
            started: time,
            last_blaze: None,
            hit: false,
            rng: id.wrapping_mul(0x9e37_79b9) ^ 1,
        }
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
    pub offline_names: BTreeMap<u32, String>,
    pub furniture: furniture::Furniture,
    // Contact turns are local to this observer. Preserve the wire lookface
    // for picking, interaction checks and later server replacements.
    contact_facing: HashMap<u32, u16>,
    motions: HashMap<u32, MotionState>,
    // Invalidate only when a server snapshot replaces the NPC records.
    scanned: bool,
    failed: HashSet<u16>,
    job: Option<JoinHandle<Vec<ModelResult>>>,
}
impl Scene {
    /// Marks an NPC as hit-tested by the pointer or clicked (RoleView.dll 0x1000347b).
    pub fn note_hit(&mut self, id: u32) {
        if !self.records.contains_key(&id) {
            return;
        }
        self.motions
            .entry(id)
            .or_insert_with(|| MotionState::new(id, 0.0))
            .hit = true;
    }

    /// Advances per-NPC StandBy / Rest / Blaze motion states per RoleView.dll 0x100034af.
    pub fn advance_motions(&mut self, time: f32) {
        for (&id, npc) in &self.records {
            if matches!(npc.kind, 25 | 26) {
                continue;
            }
            let Some(model) = self.models.get(&(npc.lookface / 10)) else {
                continue;
            };
            let state = self
                .motions
                .entry(id)
                .or_insert_with(|| MotionState::new(id, time));
            if time < state.started {
                state.started = time;
            }
            if state.hit {
                state.hit = false;
                if state.kind != MotionKind::Blaze
                    && model.has_motion(MotionKind::Blaze)
                    && state.last_blaze.is_none_or(|t| time - t >= 20.0)
                {
                    state.kind = MotionKind::Blaze;
                    state.started = time;
                    state.last_blaze = Some(time);
                }
            }
            let duration = model.motion_duration(state.kind);
            if duration <= 0.0 {
                continue;
            }
            if state.kind == MotionKind::StandBy && time - state.started >= duration * 100.0 {
                state.started = time;
            }
            while time - state.started >= duration {
                if state.kind != MotionKind::StandBy {
                    state.kind = MotionKind::StandBy;
                    state.started = time;
                    break;
                }
                state.started += duration;
                state.rng = state
                    .rng
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223);
                if (state.rng >> 16) % 30 == 15 && model.has_motion(MotionKind::Rest) {
                    state.kind = MotionKind::Rest;
                    state.started = time;
                    break;
                }
            }
        }
    }

    pub fn motion(&self, id: u32, time: f32) -> (MotionKind, f32) {
        self.motions
            .get(&id)
            .map_or((MotionKind::StandBy, time), |s| {
                (s.kind, (time - s.started).max(0.0))
            })
    }
    pub fn face_contact(&mut self, id: u32, player: [u16; 2]) {
        let Some(npc) = self.records.get(&id) else {
            return;
        };
        // Conquer.exe 0x4cbb39 skips these kinds after sending 2031.
        if matches!(npc.kind, 9 | 10 | 14 | 21..=23) || npc.lookface % 10 > 7 {
            return;
        }
        // 0x481caa and 0x4b47b8 cancel each other's rotation. A zero
        // displacement takes the same branch as negative Y.
        let facing = sandbox_net::entities::direction_towards([npc.x, npc.y], player).unwrap_or(4);
        self.contact_facing.insert(id, facing);
    }

    pub fn facing(&self, npc: &NpcInfo, fixed: bool) -> u16 {
        if fixed {
            0
        } else {
            self.contact_facing
                .get(&npc.identity)
                .copied()
                .unwrap_or(npc.lookface % 10)
        }
    }

    /// Keep shared ghost resources. Dropping the other job handles prevents
    /// late results from entering the next map without blocking the renderer.
    pub(crate) fn reset_for_map_transfer(&mut self) {
        let ghosts = std::mem::take(&mut self.actors.ghosts);
        *self = Self::default();
        self.actors.ghosts = ghosts;
    }

    pub fn offline_label(&self, npc: &NpcInfo) -> Option<&str> {
        if !self.failed.contains(&(npc.lookface / 10)) {
            return None;
        }
        self.offline_names.get(&npc.identity).map(String::as_str)
    }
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
        let records: BTreeMap<_, _> = snapshot
            .npcs
            .into_iter()
            .map(|npc| (npc.identity, npc))
            .collect();
        self.contact_facing.retain(|id, _| {
            records
                .get(id)
                .is_some_and(|npc| self.records.get(id) == Some(npc))
        });
        self.motions.retain(|id, _| {
            records.get(id).is_some_and(|npc| {
                self.records
                    .get(id)
                    .is_some_and(|old| old.lookface / 10 == npc.lookface / 10)
            })
        });
        self.records = records;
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
            let (mut assets, catalog) = match Assets::open(&root).and_then(|mut assets| {
                let catalog = Catalog::load(&mut assets)?;
                Ok((assets, catalog))
            }) {
                Ok(pair) => pair,
                Err(error) => {
                    return missing
                        .into_iter()
                        .map(|id| (id, Err(error.to_string())))
                        .collect();
                }
            };
            missing
                .into_iter()
                .map(|id| {
                    (
                        id,
                        catalog.model(&mut assets, id).map_err(|e| e.to_string()),
                    )
                })
                .collect()
        }));
    }
}

#[cfg(test)]
#[path = "tests/npc.rs"]
mod tests;
