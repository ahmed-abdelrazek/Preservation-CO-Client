// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use super::{DMap, MapCell, MapScene};

pub fn apply_fixed_scene_layers(dmap: &mut DMap, scene_x: i32, scene_y: i32, scene: &MapScene) {
    for part in &scene.parts {
        let part_x = scene_x + part.scene_offset_x;
        let part_y = scene_y + part.scene_offset_y;
        for row in 0..part.height {
            for column in 0..part.width {
                let Some(layer) = part.cells.get((row * part.width + column) as usize) else {
                    continue;
                };
                let x = part_x - column as i32;
                let y = part_y - row as i32;
                let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
                    continue;
                };
                if x >= dmap.width || y >= dmap.height {
                    continue;
                }
                let index = y as usize * dmap.width as usize + x as usize;
                let previous = dmap.cells[index];
                dmap.cells[index] = MapCell {
                    access: layer.mask as i16,
                    surface: layer.terrain as i16,
                    elevation: previous.elevation.wrapping_add(layer.altitude as i16),
                };
            }
        }
    }
}

#[cfg(test)]
#[path = "../tests/map_collision.rs"]
mod tests;
