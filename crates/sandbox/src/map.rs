// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::assets::{Assets, Result};
use sandbox_data::{
    ini::SectionCatalog,
    map::{DMap, GameMapCatalog, MapScene, PuzzleLayout, apply_fixed_scene_layers},
};
use std::collections::{HashMap, hash_map::Entry};

pub struct Sprite {
    pub frames: Vec<String>,
    pub origin: [f32; 2],
    pub depth: f32,
    pub tile: [f32; 2],
    pub base: [f32; 2],
    pub interval: u32,
    pub scene_part: bool,
}
pub struct ParallaxLayer {
    pub move_rate_x: i32,
    pub move_rate_y: i32,
    pub sprites: Vec<Sprite>,
}
impl Sprite {
    pub fn frame(&self, seconds: f32, ahead: usize) -> &str {
        let current = (seconds * 1000.0 / self.interval as f32) as usize % self.frames.len();
        &self.frames[(current + ahead) % self.frames.len()]
    }
}
pub struct Map {
    pub gates: sandbox_net::pathing::Gates,
    pub id: u32,
    pub data: DMap,
    pub sprites: Vec<Sprite>,
    pub parallax_layers: Vec<ParallaxLayer>,
    pub extent: [f32; 2],
}
pub fn parallax_origin(camera: [f32; 2], move_rate_x: i32, move_rate_y: i32) -> [f32; 2] {
    [
        camera[0] * move_rate_x as f32 / 100.0,
        camera[1] * move_rate_y as f32 / 100.0,
    ]
}
pub fn camera_origin(player: [f32; 2], extent: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
    // Native map draw 0x481933 clamps its scroll rectangle before projection.
    // The rewrite's coordinates are measured from the puzzle's top-left.
    [0, 1].map(|axis| {
        if extent[axis] >= viewport[axis] {
            (player[axis] - viewport[axis] * 0.5).clamp(0., extent[axis] - viewport[axis])
        } else {
            (extent[axis] - viewport[axis]) * 0.5
        }
    })
}
impl Map {
    pub fn load(assets: &mut Assets, id: u32) -> Result<Self> {
        let catalog = GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
        let record = catalog
            .get(id)
            .ok_or_else(|| format!("Map {id} is not in GameMap.dat"))?;
        let path = record.dmap_path.as_str();
        // The supplied catalog points 1039 at the smaller playground.
        // MsgServer's target map matches the entry script and MiniMap.Ani.
        let path = if id == 1039 && path.eq_ignore_ascii_case("map/map/playground.DMap") {
            "map/map/target.DMap"
        } else {
            path
        };
        let bytes = assets
            .read(path)
            .map_err(|err| format!("Unable to load map {id} ({path}): {err}"))?;
        let mut data =
            DMap::parse(&bytes).map_err(|err| format!("Invalid map {id} ({path}): {err}"))?;
        drop(bytes);
        let puzzle = PuzzleLayout::parse(&assets.read(data.puzzle_path.as_str())?)?;
        let tile = record.tile_size as f32;
        if tile <= 0.0 {
            return Err("invalid map tile size".into());
        }
        let extent = [puzzle.columns as f32 * tile, puzzle.rows as f32 * tile];
        let mut animations = HashMap::new();
        let mut scenes = HashMap::new();
        let mut sprites = puzzle_sprites(assets, &puzzle, tile, &mut animations)?;
        let mut parallax_layers = Vec::new();
        for layer in &data.additional_puzzle_layers {
            for path in &layer.puzzle_paths {
                let extra = PuzzleLayout::parse(&assets.read(path.as_str())?)?;
                let layer_sprites = puzzle_sprites(assets, &extra, tile, &mut animations)?;
                parallax_layers.push(ParallaxLayer {
                    move_rate_x: layer.move_rate_x,
                    move_rate_y: layer.move_rate_y,
                    sprites: layer_sprites,
                });
            }
        }
        let project = |x: f32, y: f32| {
            [
                (x - y) * 32.0 + extent[0] * 0.5,
                (x + y - (data.height - 1) as f32) * 16.0 + extent[1] * 0.5,
            ]
        };
        for object in &data.terrain_objects {
            if !object.is_renderable() {
                continue;
            }
            let ani = animation(assets, &mut animations, object.ani_path.as_str())?;
            let p = project(object.x as f32, object.y as f32);
            sprites.push(Sprite {
                frames: frames(ani, &object.section)?,
                origin: [p[0] - object.offset_x as f32, p[1] - object.offset_y as f32],
                depth: (object.x + object.y) as f32,
                tile: [object.x as f32, object.y as f32],
                base: [object.width.max(1) as f32, object.height.max(1) as f32],
                interval: object.frame_interval_ms.max(1),
                scene_part: false,
            });
        }
        let scene_objects = data.scene_objects.clone();
        for object in scene_objects {
            if scenes.len() >= 4096 && !scenes.contains_key(object.scene_path.as_str()) {
                return Err("Too many distinct map scenes".into());
            }
            let scene = match scenes.entry(object.scene_path.as_str().to_owned()) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    entry.insert(MapScene::parse(&assets.read(object.scene_path.as_str())?)?)
                }
            };
            for part in &scene.parts {
                let x = object.x + part.scene_offset_x;
                let y = object.y + part.scene_offset_y;
                let p = [
                    (x - y) as f32 * 32.0 + extent[0] * 0.5,
                    (x + y - (data.height - 1) as i32) as f32 * 16.0 + extent[1] * 0.5,
                ];
                let ani = animation(assets, &mut animations, part.ani_path.as_str())?;
                sprites.push(Sprite {
                    frames: frames(ani, &part.section)?,
                    origin: [p[0] + part.offset_x as f32, p[1] + part.offset_y as f32],
                    depth: (x + y) as f32,
                    tile: [x as f32, y as f32],
                    base: [part.width.max(1) as f32, part.height.max(1) as f32],
                    interval: part.frame_interval_ms.max(1),
                    scene_part: true,
                });
            }
            apply_fixed_scene_layers(&mut data, object.x, object.y, scene);
        }

        sprites.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        Ok(Self {
            gates: Default::default(),
            id,
            data,
            sprites,
            parallax_layers,
            extent,
        })
    }
    pub fn project(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - p[1]) * 32.0 + self.extent[0] * 0.5,
            (p[0] + p[1] - (self.data.height - 1) as f32) * 16.0 + self.extent[1] * 0.5,
        ]
    }
    pub fn unproject(&self, p: [f32; 2]) -> [f32; 2] {
        let d = (p[0] - self.extent[0] * 0.5) / 32.0;
        let s = (p[1] - self.extent[1] * 0.5) / 16.0 + (self.data.height - 1) as f32;
        [(s + d) * 0.5, (s - d) * 0.5]
    }
    pub fn walkable(&self, p: [i32; 2]) -> bool {
        !self.gates.blocks(p) && self.base_walkable(p)
    }
    pub fn base_walkable(&self, p: [i32; 2]) -> bool {
        p[0] >= 0
            && p[1] >= 0
            && self
                .data
                .cell(p[0] as u32, p[1] as u32)
                .is_some_and(|c| c.access == 0)
    }
}
fn puzzle_sprites(
    assets: &mut Assets,
    puzzle: &PuzzleLayout,
    tile: f32,
    animations: &mut HashMap<String, SectionCatalog>,
) -> Result<Vec<Sprite>> {
    let mut sprites = Vec::new();
    if !puzzle.cell_layers.is_empty() {
        let groups: HashMap<i16, (&str, &str)> = puzzle
            .texture_groups
            .iter()
            .map(|g| (g.tile_id, (g.ani_path.as_str(), g.section.as_str())))
            .collect();
        for (i, layers) in puzzle.cell_layers.iter().enumerate() {
            let origin = [
                (i as u32 % puzzle.columns) as f32 * tile,
                (i as u32 / puzzle.columns) as f32 * tile,
            ];
            for layer in layers {
                if layer.coverage_mask == 0 {
                    continue;
                }
                let Some(&(ani_path, section)) = groups.get(&layer.tile_id) else {
                    continue;
                };
                let ani = animation(assets, animations, ani_path)?;
                let Ok(frames) = frames(ani, section) else {
                    continue;
                };
                sprites.push(Sprite {
                    frames,
                    origin,
                    depth: f32::NEG_INFINITY,
                    tile: [0.0, 0.0],
                    base: [1.0, 1.0],
                    interval: 100,
                    scene_part: false,
                });
            }
        }
        return Ok(sprites);
    }
    let ani = animation(assets, animations, puzzle.ani_path.as_str())?;
    for (i, id) in puzzle.tiles.iter().enumerate() {
        if *id < 0 {
            continue;
        }
        let frames = frames(ani, &format!("Puzzle{id}"))?;
        sprites.push(Sprite {
            frames,
            origin: [
                (i as u32 % puzzle.columns) as f32 * tile,
                (i as u32 / puzzle.columns) as f32 * tile,
            ],
            depth: f32::NEG_INFINITY,
            tile: [0.0, 0.0],
            base: [1.0, 1.0],
            interval: 100,
            scene_part: false,
        });
    }
    Ok(sprites)
}

// A map can reference the same large ANI thousands of times. Parse each
// catalog/scene once per load instead of repeating file IO and INI parsing.
// This cache is discarded with preparation; frozen/reference assets are unchanged.
fn animation<'a>(
    assets: &mut Assets,
    cache: &'a mut HashMap<String, SectionCatalog>,
    path: &str,
) -> Result<&'a SectionCatalog> {
    if cache.len() >= 256 && !cache.contains_key(path) {
        return Err("Too many distinct map animation catalogs".into());
    }
    Ok(match cache.entry(path.to_owned()) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => entry.insert(SectionCatalog::parse(&assets.read(path)?)),
    })
}
pub(crate) fn frames(ani: &SectionCatalog, name: &str) -> Result<Vec<String>> {
    let section = ani
        .section(name)
        .ok_or_else(|| format!("Missing ANI section {name}"))?;
    let count = section
        .first("FrameAmount")
        .unwrap_or("1")
        .parse::<usize>()?;
    if count == 0 || count > 4096 {
        return Err("invalid ANI frame count".into());
    }
    (0..count)
        .map(|i| {
            section
                .first(&format!("Frame{i}"))
                .map(|s| s.replace('\\', "/"))
                .ok_or_else(|| format!("Missing {name}/Frame{i}").into())
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/map.rs"]
mod tests;
