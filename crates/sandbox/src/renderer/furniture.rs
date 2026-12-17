use super::*;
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
    pub fn furniture_at(&self, scene: Scene<'_>, point: [f32; 2], time: f32) -> Option<u32> {
        self.terrain_target(&scene, point, time, false)
    }
    pub(super) fn terrain_target(
        &self,
        scene: &Scene<'_>,
        point: [f32; 2],
        time: f32,
        siege: bool,
    ) -> Option<u32> {
        let point = self.unzoom_cursor(point);
        let camera = self.camera(scene.map, scene.player.position);
        scene
            .npcs
            .records
            .values()
            .filter(|p| {
                if siege {
                    p.kind == 26 && p.siege_health().is_some()
                } else {
                    matches!(p.kind, 25 | 26) && p.sort & 32 != 0
                }
            })
            .filter_map(|p| {
                let parts = scene.npcs.furniture.parts.get(&p.lookface)?;
                parts
                    .sprites
                    .iter()
                    .any(|part| {
                        let (_, xy, i) =
                            self.furniture_part(scene.map, [p.x, p.y], part, time, camera);
                        let path = &part.frames[i];
                        self.textures.get(path).is_some_and(|texture| {
                            parts.hit(path, [point[0] - xy[0], point[1] - xy[1]], texture.size)
                        })
                    })
                    .then_some((u32::from(p.x) + u32::from(p.y), p.identity))
            })
            .max()
            .map(|p| p.1)
    }
    pub(super) fn draw_furniture(
        &mut self,
        assets: &mut Assets,
        scene: &Scene<'_>,
        time: f32,
        objects: &mut Vec<WorldObject>,
    ) {
        let f = &scene.npcs.furniture;
        if f.parts.is_empty() {
            return;
        }
        let camera = self.camera(scene.map, scene.player.position);
        let placed = scene
            .npcs
            .records
            .values()
            .filter(|p| matches!(p.kind, 25 | 26))
            .map(|p| (p.lookface, [p.x, p.y], false));
        for (face, tile, preview) in placed.chain(f.preview.map(|(face, tile)| (face, tile, true)))
        {
            let Some(parts) = f.parts.get(&face) else {
                continue;
            };
            for part in &parts.sprites {
                let (pos, xy, i) = self.furniture_part(scene.map, tile, part, time, camera);
                let path = &part.frames[i];
                self.texture(assets, path);
                let Some(texture) = self.textures.get(path) else {
                    continue;
                };
                let mut vertices = quad(xy, texture.size, self.logical());
                if preview {
                    for v in &mut vertices {
                        v.opacity = 0.62;
                    }
                }
                objects.push(WorldObject {
                    tile: pos,
                    base: part.base,
                    scene_part: true,
                    draws: vec![Draw {
                        texture: path.clone(),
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
    }
}
