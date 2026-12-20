// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use super::{
    MAXIMUM_MAP_OBJECTS, checked_area, checked_count, fixed_string, invalid, virtual_path,
};
use crate::{ContentError, SliceReader, VirtualPath};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MapCell {
    pub access: i16,
    pub surface: i16,
    pub elevation: i16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MapPortal {
    pub x: i32,
    pub y: i32,
    pub index: i32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerrainObject {
    pub ani_path: VirtualPath,
    pub section: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub frame_interval_ms: u32,
}

impl TerrainObject {
    #[must_use]
    pub const fn is_renderable(&self) -> bool {
        self.width > 0 && self.height > 0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapSceneObject {
    pub scene_path: VirtualPath,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapEffectObject {
    pub effect: String,
    pub world_x: i32,
    pub world_y: i32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapSoundObject {
    pub sound_path: VirtualPath,
    pub world_x: i32,
    pub world_y: i32,
    pub range: u32,
    pub volume: u32,
    pub interval_ms: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapTransformedEffectObject {
    pub effect: String,
    pub world_x: i32,
    pub world_y: i32,
    pub transform_bits: [u32; 6],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapEffectTransform {
    pub vertical_radians: f32,
    pub horizontal_radians: f32,
    pub scale: [f32; 3],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapAdditionalPuzzleLayer {
    pub insertion_index: u32,
    pub move_rate_x: i32,
    pub move_rate_y: i32,
    pub state_words: [u32; 3],
    pub puzzle_paths: Vec<VirtualPath>,
}

impl MapEffectObject {
    #[must_use]
    pub fn map_position(&self, map_width: u32) -> [f32; 2] {
        effect_map_position(self.world_x, self.world_y, map_width)
    }
}

impl MapTransformedEffectObject {
    #[must_use]
    pub fn map_position(&self, map_width: u32) -> [f32; 2] {
        effect_map_position(self.world_x, self.world_y, map_width)
    }

    #[must_use]
    pub fn transform(&self) -> MapEffectTransform {
        MapEffectTransform {
            vertical_radians: f32::from_bits(self.transform_bits[1]),
            horizontal_radians: f32::from_bits(self.transform_bits[2]),
            scale: [
                f32::from_bits(self.transform_bits[3]),
                f32::from_bits(self.transform_bits[4]),
                f32::from_bits(self.transform_bits[5]),
            ],
        }
    }
}

fn effect_map_position(world_x: i32, world_y: i32, map_width: u32) -> [f32; 2] {
    let difference = (world_x as f32 - map_width as f32 * 32.0) / 64.0;
    let sum = (world_y as f32 - 16.0) / 32.0;
    [difference + sum, sum - difference]
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DMap {
    pub header: [u32; 2],
    pub puzzle_path: VirtualPath,
    pub width: u32,
    pub height: u32,
    pub cells: Vec<MapCell>,
    pub row_checksums: Vec<u32>,
    pub portals: Vec<MapPortal>,
    pub scene_objects: Vec<MapSceneObject>,
    pub terrain_objects: Vec<TerrainObject>,
    pub effect_objects: Vec<MapEffectObject>,
    pub sound_objects: Vec<MapSoundObject>,
    pub transformed_effect_objects: Vec<MapTransformedEffectObject>,

    pub additional_layer_prefix: Option<u32>,
    pub additional_puzzle_layers: Vec<MapAdditionalPuzzleLayer>,
    pub trailing_bytes: Vec<u8>,
}

impl DMap {
    pub fn parse(bytes: &[u8]) -> Result<Self, ContentError> {
        let mut reader = SliceReader::new("DMap", bytes);
        let header = [reader.read_u32_le()?, reader.read_u32_le()?];
        let puzzle = fixed_string(&mut reader, 260)?;
        let width = reader.read_u32_le()?;
        let height = reader.read_u32_le()?;
        let cell_count = checked_area(width, height, "DMap")?;
        // Six bytes per cell; row checksums are read afterwards.
        super::ensure_payload(reader.remaining(), cell_count, 6, "DMap")?;
        let mut cells = Vec::with_capacity(cell_count);
        let mut row_checksums = Vec::with_capacity(height as usize);
        for _ in 0..height {
            for _ in 0..width {
                cells.push(MapCell {
                    access: reader.read_i16_le()?,
                    surface: reader.read_i16_le()?,
                    elevation: reader.read_i16_le()?,
                });
            }
            row_checksums.push(reader.read_u32_le()?);
        }

        let portal_count =
            checked_count(reader.read_i32_le()?, MAXIMUM_MAP_OBJECTS, "portal count")?;
        let mut portals = Vec::with_capacity(portal_count as usize);
        for _ in 0..portal_count {
            portals.push(MapPortal {
                x: reader.read_i32_le()?,
                y: reader.read_i32_le()?,
                index: reader.read_i32_le()?,
            });
        }

        let object_count =
            checked_count(reader.read_i32_le()?, MAXIMUM_MAP_OBJECTS, "object count")?;
        let mut scene_objects = Vec::new();
        let mut terrain_objects = Vec::new();
        let mut effect_objects = Vec::new();
        let mut sound_objects = Vec::new();
        let mut transformed_effect_objects = Vec::new();

        let extended_object_layout = header[0] == 1005;
        for index in 0..object_count {
            let mut object_type = reader.read_i32_le()?;
            if object_type == 0 {
                object_type = reader.read_i32_le()?;
            }
            match object_type {
                1 => scene_objects.push(MapSceneObject {
                    scene_path: virtual_path(&fixed_string(&mut reader, 260)?, "DMap scene")?,
                    x: reader.read_i32_le()?,
                    y: reader.read_i32_le()?,
                }),
                4 | 24 => terrain_objects.push(TerrainObject {
                    ani_path: virtual_path(&fixed_string(&mut reader, 260)?, "DMap terrain")?,
                    section: fixed_string(&mut reader, 128)?,
                    x: reader.read_i32_le()?,
                    y: reader.read_i32_le()?,
                    width: reader.read_i32_le()?,
                    height: reader.read_i32_le()?,
                    offset_x: reader.read_i32_le()?,
                    offset_y: reader.read_i32_le()?,
                    frame_interval_ms: reader.read_u32_le()?,
                }),
                10 => effect_objects.push(MapEffectObject {
                    effect: fixed_string(&mut reader, 64)?,
                    world_x: reader.read_i32_le()?,
                    world_y: reader.read_i32_le()?,
                }),

                19 if extended_object_layout => {
                    transformed_effect_objects.push(MapTransformedEffectObject {
                        effect: fixed_string(&mut reader, 64)?,
                        world_x: reader.read_i32_le()?,
                        world_y: reader.read_i32_le()?,
                        transform_bits: [
                            reader.read_u32_le()?,
                            reader.read_u32_le()?,
                            reader.read_u32_le()?,
                            reader.read_u32_le()?,
                            reader.read_u32_le()?,
                            reader.read_u32_le()?,
                        ],
                    });
                }
                // Conquer.exe 0x0048aec3 has no classic type-19 branch and 0 exist in 5065 assets.
                19 => reader.skip(72)?,

                15 if extended_object_layout => sound_objects.push(MapSoundObject {
                    sound_path: virtual_path(&fixed_string(&mut reader, 260)?, "DMap sound")?,
                    world_x: reader.read_i32_le()?,
                    world_y: reader.read_i32_le()?,
                    range: reader.read_u32_le()?,
                    volume: reader.read_u32_le()?,
                    interval_ms: reader.read_u32_le()?,
                }),
                // Conquer.exe 0x0049cb4d / NDsound.dll 0x100055f0: 276-byte continuous emitter.
                15 => {
                    let path = fixed_string(&mut reader, 260)?;
                    let world_x = reader.read_i32_le()?;
                    let world_y = reader.read_i32_le()?;
                    let range = reader.read_u32_le()?;
                    let volume = reader.read_u32_le()?;
                    if !path.is_empty() {
                        sound_objects.push(MapSoundObject {
                            sound_path: virtual_path(&path, "DMap sound")?,
                            world_x,
                            world_y,
                            range,
                            volume,
                            interval_ms: 0,
                        });
                    }
                }
                _ => {
                    return Err(invalid(format!(
                        "unsupported DMap object type {object_type} at index {index}"
                    )));
                }
            }
        }
        let (additional_layer_prefix, additional_puzzle_layers) = if extended_object_layout
            && reader.remaining() != 0
        {
            if reader.remaining() < 8 {
                return Err(invalid("truncated version-1005 additional-layer header"));
            }
            let prefix = reader.read_u32_le()?;
            let layer_count = reader.read_u32_le()?;
            if layer_count > MAXIMUM_MAP_OBJECTS {
                return Err(invalid(format!(
                    "version-1005 additional-layer count {layer_count} is unreasonable"
                )));
            }
            let mut layers = Vec::with_capacity(layer_count as usize);
            for layer_index in 0..layer_count {
                let insertion_index = reader.read_u32_le()?;
                let layer_type = reader.read_u32_le()?;
                if layer_type != 4 {
                    return Err(invalid(format!(
                        "unsupported version-1005 scene layer type {layer_type} at index {layer_index}"
                    )));
                }
                let move_rate_x = reader.read_i32_le()?;
                let move_rate_y = reader.read_i32_le()?;
                let state_words = [
                    reader.read_u32_le()?,
                    reader.read_u32_le()?,
                    reader.read_u32_le()?,
                ];
                let object_count = reader.read_u32_le()?;
                if object_count > MAXIMUM_MAP_OBJECTS {
                    return Err(invalid(format!(
                        "version-1005 scene layer {layer_index} object count {object_count} is unreasonable"
                    )));
                }
                let mut puzzle_paths = Vec::with_capacity(object_count as usize);
                for object_index in 0..object_count {
                    let object_type = reader.read_u32_le()?;
                    if object_type != 8 {
                        return Err(invalid(format!(
                            "unsupported version-1005 scene-layer object type {object_type} at layer {layer_index} object {object_index}"
                        )));
                    }
                    puzzle_paths.push(virtual_path(
                        &fixed_string(&mut reader, 260)?,
                        "DMap additional puzzle",
                    )?);
                }
                layers.push(MapAdditionalPuzzleLayer {
                    insertion_index,
                    move_rate_x,
                    move_rate_y,
                    state_words,
                    puzzle_paths,
                });
            }
            (Some(prefix), layers)
        } else if reader.remaining() >= 4 {
            // Conquer.exe 0x00481548 / 0x0048f57d: classic scene layers follow objects.
            let layer_count = checked_count(
                reader.read_i32_le()?,
                MAXIMUM_MAP_OBJECTS,
                "classic scene layer count",
            )?;
            let mut layers = Vec::with_capacity(layer_count as usize);
            for layer_index in 0..layer_count {
                let insertion_index = reader.read_u32_le()?;
                let layer_type = reader.read_u32_le()?;
                if layer_type != 4 {
                    return Err(invalid(format!(
                        "unsupported classic scene layer type {layer_type} at index {layer_index}"
                    )));
                }
                let move_rate_x = reader.read_i32_le()?;
                let move_rate_y = reader.read_i32_le()?;
                let object_count = checked_count(
                    reader.read_i32_le()?,
                    MAXIMUM_MAP_OBJECTS,
                    "classic scene layer object count",
                )?;
                let mut puzzle_paths = Vec::with_capacity(object_count as usize);
                for object_index in 0..object_count {
                    let object_type = reader.read_u32_le()?;
                    match object_type {
                        8 => {
                            let path = fixed_string(&mut reader, 260)?;
                            if !path.is_empty() {
                                puzzle_paths.push(virtual_path(&path, "DMap additional puzzle")?);
                            }
                        }
                        // Conquer.exe 0x004a1e44 (`C2DMapSceneObj`): 260 + 128 + 6 * 4 = 412 bytes.
                        3 => reader.skip(412)?,
                        _ => {
                            return Err(invalid(format!(
                                "unsupported classic scene-layer object type {object_type} at layer {layer_index} object {object_index}"
                            )));
                        }
                    }
                }
                layers.push(MapAdditionalPuzzleLayer {
                    insertion_index,
                    move_rate_x,
                    move_rate_y,
                    state_words: [0; 3],
                    puzzle_paths,
                });
            }
            (None, layers)
        } else {
            (None, Vec::new())
        };
        let trailing_bytes = reader.read_exact(reader.remaining())?.to_vec();
        Ok(Self {
            header,
            puzzle_path: virtual_path(&puzzle, "DMap")?,
            width,
            height,
            cells,
            row_checksums,
            portals,
            scene_objects,
            terrain_objects,
            effect_objects,
            sound_objects,
            transformed_effect_objects,
            additional_layer_prefix,
            additional_puzzle_layers,
            trailing_bytes,
        })
    }

    pub fn cell(&self, x: u32, y: u32) -> Option<MapCell> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = usize::try_from(y)
            .ok()?
            .checked_mul(usize::try_from(self.width).ok()?)?
            .checked_add(usize::try_from(x).ok()?)?;
        self.cells.get(index).copied()
    }
}

#[cfg(test)]
#[path = "../tests/map_dmap.rs"]
mod tests;
