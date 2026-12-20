use super::*;
pub(super) struct TerrainPick {
    id: u32,
    face: u16,
    kind: u16,
    tile: [u16; 2],
    sprite: usize,
    frame: usize,
    origin: [f32; 2],
    size: [f32; 2],
}

fn pick_terrain(
    picks: &[TerrainPick],
    npcs: &crate::npc::Scene,
    point: [f32; 2],
    siege: bool,
) -> Option<u32> {
    picks
        .iter()
        .filter_map(|part| {
            let local = [point[0] - part.origin[0], point[1] - part.origin[1]];
            if !(0..2).all(|axis| (0.0..part.size[axis]).contains(&local[axis])) {
                return None;
            }
            let p = npcs.records.get(&part.id)?;
            if p.lookface != part.face || p.kind != part.kind || [p.x, p.y] != part.tile {
                return None;
            }
            if siege {
                if p.kind != 26 || p.siege_health().is_none() {
                    return None;
                }
            } else if p.sort & 32 == 0 {
                return None;
            }
            let shape = npcs.furniture.parts.get(&part.face)?;
            let path = shape.sprites.get(part.sprite)?.frames.get(part.frame)?;
            shape
                .hit(path, local, part.size)
                .then_some((u32::from(p.x) + u32::from(p.y), p.identity))
        })
        .max()
        .map(|(_, id)| id)
}
#[test]
fn terrain_selection_tracks_the_displayed_mask_and_rejects_replaced_gates() {
    let mut scene = crate::npc::Scene::default();
    let mut raw = [0u8; 20];
    raw[..8].copy_from_slice(&[20, 0, 238, 7, 123, 0, 0, 0]);
    let mut gate = sandbox_net::packet::NpcInfo::decode(&raw).unwrap();
    gate.kind = 26;
    gate.siege_hp = Some((50, 100));
    gate.lookface = 241;
    scene.records.insert(123, gate);
    let mut shape = crate::npc::furniture::Shape::default();
    shape.sprites.push(crate::map::Sprite {
        frames: vec!["a".into(), "b".into()],
        origin: [0.; 2],
        depth: 0.,
        tile: [0.; 2],
        base: [1.; 2],
        interval: 100,
        scene_part: true,
    });
    for (x, name) in [(0, "a"), (1, "b")] {
        let mut img = image::RgbaImage::new(2, 1);
        img.put_pixel(x, 0, image::Rgba([255; 4]));
        shape.set_test_mask(name, &img);
    }
    scene.furniture.parts.insert(241, shape);
    let mut picks = [TerrainPick {
        id: 123,
        face: 241,
        kind: 26,
        tile: [0, 0],
        sprite: 0,
        frame: 0,
        origin: [12., 6.],
        size: [2., 1.],
    }];
    let a = [12.5, 6.5];
    let b = [13.5, 6.5];
    assert_eq!(pick_terrain(&picks, &scene, a, true), Some(123));
    assert_eq!(pick_terrain(&picks, &scene, b, true), None);
    picks[0].frame = 1;
    assert_eq!(pick_terrain(&picks, &scene, a, true), None);
    assert_eq!(pick_terrain(&picks, &scene, b, true), Some(123));
    assert_eq!(pick_terrain(&picks, &scene, b, false), None);
    scene.records.get_mut(&123).unwrap().sort = 32;
    assert_eq!(pick_terrain(&picks, &scene, b, false), Some(123));
    scene.records.get_mut(&123).unwrap().lookface = 240;
    assert_eq!(pick_terrain(&picks, &scene, b, true), None);
    scene.records.clear();
    assert_eq!(pick_terrain(&picks, &scene, b, false), None);
}

impl Renderer {
    pub(super) fn furniture_part(
        &self,
        map: &Map,
        tile: [u16; 2],
        part: &crate::map::Sprite,
        time: f32,
        camera: [f32; 2],
    ) -> ([f32; 2], [f32; 2], usize) {
        let pos = [tile[0] as f32 + part.tile[0], tile[1] as f32 + part.tile[1]];
        let p = map.project(pos);
        let xy = [
            p[0] + part.origin[0] - camera[0],
            p[1] + part.origin[1] - camera[1],
        ];
        (
            pos,
            xy,
            (time * 1000. / part.interval as f32) as usize % part.frames.len(),
        )
    }
    pub fn furniture_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        self.terrain_target(&scene, point, false)
    }
    pub(super) fn terrain_target(
        &self,
        scene: &Scene<'_>,
        point: [f32; 2],
        siege: bool,
    ) -> Option<u32> {
        let point = self.pick_view(scene.map)?.point(point);
        pick_terrain(&self.picking.terrain, scene.npcs, point, siege)
    }
    pub(super) fn draw_furniture(
        &mut self,
        assets: &mut Assets,
        scene: &Scene<'_>,
        time: f32,
        objects: &mut Vec<WorldObject>,
    ) -> Vec<TerrainPick> {
        let f = &scene.npcs.furniture;
        let mut picks = Vec::new();
        if f.parts.is_empty() {
            return picks;
        }
        let camera = self.camera(scene.map, scene.player.position);
        let placed = scene
            .npcs
            .records
            .values()
            .filter(|p| matches!(p.kind, 25 | 26))
            .map(|p| (p.lookface, [p.x, p.y], Some(p)));
        for (face, tile, record) in placed.chain(f.preview.map(|(face, tile)| (face, tile, None))) {
            let Some(parts) = f.parts.get(&face) else {
                continue;
            };
            for (sprite, part) in parts.sprites.iter().enumerate() {
                let (pos, xy, i) = self.furniture_part(scene.map, tile, part, time, camera);
                let path = &part.frames[i];
                let Some((texture_id, texture)) = self
                    .texture(assets, path)
                    .and_then(|id| self.textures.get(id).map(|t| (id, t)))
                else {
                    continue;
                };
                let size = texture.size;
                let logical = self.logical();
                let preview = record.is_none();
                if let Some(p) = record
                    && ((p.kind == 26 && p.siege_health().is_some()) || p.sort & 32 != 0)
                {
                    picks.push(TerrainPick {
                        id: p.identity,
                        face,
                        kind: p.kind,
                        tile,
                        sprite,
                        frame: i,
                        origin: xy,
                        size,
                    });
                }
                let vertices = self.push_quad_with(xy, size, logical, |v| {
                    if preview {
                        v.opacity = 0.62;
                    }
                });
                objects.push(WorldObject {
                    tile: pos,
                    base: part.base,
                    scene_part: true,
                    draws: vec![Draw {
                        texture: texture_id,
                        vertices,
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    }],
                    children: Vec::new(),
                });
            }
        }
        picks
    }
}
