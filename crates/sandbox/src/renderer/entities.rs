use super::*;
impl Renderer {
    pub fn npc_at(&self, scene: Scene<'_>, point: [f32; 2], time: f32) -> Option<u32> {
        if let Some(id) = self.terrain_target(&scene, point, time, true) {
            return Some(id);
        }
        let point = self.zoom.unzoom_about(point, self.zoom_anchor);
        let camera = self.camera(scene.map, scene.player.position);
        scene
            .npcs
            .records
            .values()
            .filter(|npc| npc.lookface % 10 <= 7 && !matches!(npc.kind, 25 | 26))
            .filter_map(|npc| {
                let model = scene.npcs.models.get(&(npc.lookface / 10))?;
                let ground = scene.map.project([f32::from(npc.x), f32::from(npc.y)]);
                let mut bounds = [
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::NEG_INFINITY,
                ];
                for part in &model.parts {
                    for (v, _) in model.vertices(part, time, npc.lookface % 10) {
                        bounds[0] = bounds[0].min(v[0]);
                        bounds[1] = bounds[1].min(v[1]);
                        bounds[2] = bounds[2].max(v[0]);
                        bounds[3] = bounds[3].max(v[1]);
                    }
                }
                let p = [
                    point[0] - ground[0] + camera[0],
                    point[1] - ground[1] + camera[1],
                ];
                (p[0] >= bounds[0] && p[0] <= bounds[2] && p[1] >= bounds[1] && p[1] <= bounds[3])
                    .then_some((u32::from(npc.x) + u32::from(npc.y), npc.identity))
            })
            .max()
            .map(|(_, id)| id)
    }
    pub fn reset_character(&mut self) {
        self.textures.remove("@label");
        self.textures.remove("@label-hover");
        self.portrait_fit = None;
    }
    pub fn reset_label(&mut self) {
        self.textures.remove("@label");
        self.textures.remove("@label-hover");
    }
    /// The floor item under the cursor. Native 0x493a94 draws a floor item's name in
    /// yellow above it; with names disabled that only happens on hover.
    pub fn set_ground_hover(&mut self, hover: Option<u32>) {
        self.ground_hover = hover;
    }
    /// Creature/NPC/player under the cursor: with names disabled only it keeps its label.
    pub fn set_name_hover(
        &mut self,
        npc: Option<u32>,
        actor: Option<u32>,
        cursor: Option<[f32; 2]>,
    ) {
        self.world_cursor = cursor;
        self.hover_npc = npc;
        self.hover_actor = actor;
    }
    pub fn set_ground_names(&mut self, names: HashMap<u32, String>) {
        self.ground_names = names;
    }
    pub fn set_ground(&mut self, items: Vec<(sandbox_net::ground::Item, String)>) {
        let keep: HashSet<_> = items.iter().map(|(_, p)| p.as_str()).collect();
        for (_, path) in &self.ground_items {
            if !keep.contains(path.as_str()) {
                self.textures.remove(path);
            }
        }
        self.ground_items = items;
    }
    pub fn ground_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        let point = self.unzoom_cursor(point);
        let camera = self.camera(scene.map, scene.player.position);
        self.ground_items
            .iter()
            .filter_map(|(item, path)| {
                let texture = self.textures.get(path)?;
                let ground = scene.map.project([f32::from(item.x), f32::from(item.y)]);
                let r = [
                    ground[0] - camera[0] - texture.size[0] * 0.5,
                    ground[1] - camera[1] - texture.size[1] * 0.5,
                    texture.size[0],
                    texture.size[1],
                ];
                (point[0] >= r[0]
                    && point[0] < r[0] + r[2]
                    && point[1] >= r[1]
                    && point[1] < r[1] + r[3])
                    .then_some((u32::from(item.x) + u32::from(item.y), item.identity))
            })
            .max()
            .map(|(_, id)| id)
    }
    pub(super) fn draw_ground(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
    ) {
        let camera = self.camera(scene.map, scene.player.position);
        let viewport = self.logical();
        let items = std::mem::take(&mut self.ground_items);
        for (item, path) in &items {
            if u32::from(item.x) >= scene.map.data.width
                || u32::from(item.y) >= scene.map.data.height
            {
                continue;
            }
            let tile = [f32::from(item.x), f32::from(item.y)];
            let p = scene.map.project(tile);
            let p = [p[0] - camera[0], p[1] - camera[1]];
            if p[0] < -256.0
                || p[1] < -256.0
                || p[0] > viewport[0] + 256.0
                || p[1] > viewport[1] + 256.0
            {
                continue;
            }
            self.texture(assets, path);
            if let Some(texture) = self.textures.get(path) {
                objects.push(WorldObject {
                    tile,
                    base: [1.0, 1.0],
                    scene_part: false,
                    draws: vec![Draw {
                        texture: path.clone(),
                        vertices: quad(
                            // Native Conquer.exe 0x493a94 centers both bitmap axes.
                            [p[0] - texture.size[0] * 0.5, p[1] - texture.size[1] * 0.5],
                            texture.size,
                            viewport,
                        ),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    }],
                    children: Vec::new(),
                });
            }
            if (self.show_names || self.ground_hover == Some(item.identity))
                && let Some(name) = self.ground_names.get(&item.identity).cloned()
            {
                let texture = format!("@ground-name/{}", item.identity);
                if (self.ground_labels.get(&item.identity) != Some(&name)
                    || !self.textures.contains_key(&texture))
                    && let Ok(label) = crate::labels::ground_name_scaled(&name, self.scale)
                {
                    self.upload(&texture, label);
                    self.ground_labels.insert(item.identity, name);
                }
                if self.textures.contains_key(&texture) {
                    overlays.push(Draw {
                        texture,
                        vertices: quad([p[0] - 128.0, p[1] - 35.0], [256.0, 18.0], viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
        }
        // Forget labels of items that are gone.
        let live: HashSet<u32> = items.iter().map(|(i, _)| i.identity).collect();
        let stale: Vec<u32> = self
            .ground_labels
            .keys()
            .filter(|id| !live.contains(id))
            .copied()
            .collect();
        for id in stale {
            self.ground_labels.remove(&id);
            self.textures.remove(&format!("@ground-name/{id}"));
        }
        self.ground_items = items;
    }
    pub(super) fn draw_npcs(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
        ground_draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let camera = self.camera(scene.map, scene.player.position);
        let viewport = self.logical();
        let stale: Vec<_> = self
            .npc_labels
            .keys()
            .filter(|id| !scene.npcs.records.contains_key(id))
            .copied()
            .collect();
        for id in stale {
            self.npc_labels.remove(&id);
            self.textures.remove(&format!("@npc-label/{id}"));
        }
        for npc in scene.npcs.records.values() {
            if npc.kind == 26 && npc.siege_health().is_some() {
                if let Some(parts) = scene.npcs.furniture.parts.get(&npc.lookface) {
                    let tile = [npc.x, npc.y];
                    let p = scene.map.project(tile.map(f32::from));
                    let ground = [p[0] - camera[0], p[1] - camera[1]];
                    let top = parts
                        .sprites
                        .iter()
                        .map(|part| {
                            self.furniture_part(scene.map, tile, part, time, camera).1[1]
                                - ground[1]
                        })
                        .fold(f32::INFINITY, f32::min);
                    let name = npc
                        .name
                        .as_deref()
                        .filter(|n| !n.is_empty())
                        .unwrap_or("Gate");
                    self.draw_npc_label(npc, name, ground, top, overlays, &scene.npcs.actors)?;
                }
                continue;
            }
            if matches!(npc.kind, 25 | 26)
                || u32::from(npc.x) >= scene.map.data.width
                || u32::from(npc.y) >= scene.map.data.height
                || npc.lookface % 10 > 7
            {
                continue;
            }
            let Some(model) = scene.npcs.models.get(&(npc.lookface / 10)) else {
                continue;
            };
            let tile = [f32::from(npc.x), f32::from(npc.y)];
            let point = scene.map.project(tile);
            let ground = [point[0] - camera[0], point[1] - camera[1]];
            if ground[0] < -512.0
                || ground[1] < -512.0
                || ground[0] > viewport[0] + 512.0
                || ground[1] > viewport[1] + 512.0
            {
                continue;
            }
            let mut npc_draws = Vec::new();
            if npc.kind != 14
                && let Some(shadow) = self.textures.get("@shadow")
            {
                let size = [shadow.size[0] * 1.4, shadow.size[1] * 1.4];
                npc_draws.push(Draw {
                    texture: "@shadow".into(),
                    vertices: quad(
                        [ground[0] - size[0] * 0.5, ground[1] - size[1] * 0.5],
                        size,
                        viewport,
                    ),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            let mut top = f32::INFINITY;
            let blend = crate::weapon_effects::Blend::from_d3d(model.asb, model.adb);
            let depth_write = model.asb == 5 && model.adb == 6;
            for part in &model.parts {
                self.texture(assets, &part.texture);
                let vertices = model.vertices(part, time, npc.lookface % 10);
                for (p, _) in &vertices {
                    top = top.min(p[1]);
                }
                npc_draws.push(Draw {
                    texture: part.texture.clone(),
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|index| {
                            let (p, uv) = vertices[*index as usize];
                            Vertex {
                                position: clip(
                                    [ground[0] + p[0], ground[1] + p[1]],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity: 1.0,
                            }
                        })
                        .collect(),
                    depth_test: true,
                    depth_write,
                    depth_group: npc.identity.into(),
                    scissor: None,
                    blend,
                });
            }
            if !model.effect_parts.is_empty() || !model.effect_particles.is_empty() {
                for batch in crate::world_effects::Model::sample_parts(
                    &model.effect_parts,
                    &model.effect_particles,
                    time,
                    true,
                ) {
                    self.texture(assets, &batch.texture);
                    npc_draws.push(Draw {
                        texture: batch.texture,
                        vertices: batch
                            .vertices
                            .into_iter()
                            .map(|(p, uv, opacity)| Vertex {
                                position: clip(
                                    [ground[0] + p[0], ground[1] + p[1]],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity,
                            })
                            .collect(),
                        depth_test: true,
                        depth_write: false,
                        depth_group: npc.identity.into(),
                        scissor: None,
                        blend: batch.blend,
                    });
                }
            }
            if npc.kind == 14 {
                ground_draws.extend(npc_draws);
            } else if !npc_draws.is_empty() {
                objects.push(WorldObject {
                    tile,
                    base: [1.0, 1.0],
                    scene_part: false,
                    draws: npc_draws,
                    children: Vec::new(),
                });
            }
            let owner = npc
                .name
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or(&model.name);
            let booth_name;
            let name = if npc.kind == 14 && !owner.ends_with("'s Booth") {
                booth_name = format!("{owner}'s Booth");
                &booth_name
            } else {
                owner
            };
            self.draw_npc_label(npc, name, ground, top, overlays, &scene.npcs.actors)?;
        }
        Ok(())
    }
    fn draw_npc_label(
        &mut self,
        npc: &sandbox_net::packet::NpcInfo,
        name: &str,
        ground: [f32; 2],
        top: f32,
        overlays: &mut Vec<Draw>,
        actors: &crate::actors::Scene,
    ) -> Result<()> {
        let viewport = self.logical();
        let health = npc.display_health(|key| actors.missile_pending(key));
        let height = if health.is_some() { 34. } else { 18. };
        let health_key;
        let cache_key = if let Some((hp, max)) = health {
            health_key = format!("{name}:{hp}/{max}");
            health_key.as_str()
        } else {
            name
        };
        let label = format!("@npc-label/{}", npc.identity);
        if self
            .npc_labels
            .get(&npc.identity)
            .is_none_or(|previous| previous != cache_key)
        {
            let image = if let Some((hp, max)) = health {
                crate::labels::actor_name_scaled(name, hp.into(), max, [255, 255, 255], self.scale)?
            } else {
                crate::labels::npc_name_scaled(name, self.scale)?
            };
            self.upload(&label, image);
            self.npc_labels.insert(npc.identity, cache_key.to_owned());
        }
        if top.is_finite() {
            overlays.push(Draw {
                texture: label,
                vertices: quad(
                    [
                        ground[0] - 128.0,
                        ground[1] + if npc.kind == 14 { -88.0 } else { top - height },
                    ],
                    [256.0, height],
                    viewport,
                ),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }

        Ok(())
    }
}
