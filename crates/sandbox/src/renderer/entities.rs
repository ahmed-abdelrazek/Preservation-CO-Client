use super::*;
impl Renderer {
    pub fn npc_at(&self, scene: Scene<'_>, point: [f32; 2], time: f32) -> Option<u32> {
        let point = self.zoom.unzoom_about(point, self.zoom_anchor);
        let camera = self.camera(scene.map, scene.player.position);
        scene
            .npcs
            .records
            .values()
            .filter(|npc| npc.lookface % 10 <= 7)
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
        self.portrait_fit = None;
    }
    /// The floor item under the cursor. Native 0x493a94 draws a floor item's name in
    /// yellow above it; with names disabled that only happens on hover.
    pub fn set_ground_hover(&mut self, hover: Option<u32>) {
        self.ground_hover = hover;
    }
    /// Creature/NPC/player under the cursor: with names disabled only it keeps its label.
    pub fn set_name_hover(&mut self, npc: Option<u32>, actor: Option<u32>) {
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
    pub fn actor_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        let point = self.zoom.unzoom_about(point, self.zoom_anchor);
        let camera = self.camera(scene.map, scene.player.position);
        scene
            .npcs
            .actors
            .records
            .values()
            .filter_map(|actor| {
                if actor.motion == sandbox_net::actors::Motion::Dead
                    || actor.opacity(std::time::Instant::now()) <= 0.
                {
                    return None;
                }
                let model = scene.npcs.actors.model(actor)?;
                let pose = scene
                    .npcs
                    .actors
                    .pose(actor, model, std::time::Instant::now());
                let p = scene.map.project(pose.position);
                let ground = [p[0] - camera[0], p[1] - camera[1] - pose.height];
                let mut bounds = [
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::NEG_INFINITY,
                ];
                for part in model.parts.iter().filter(|p| p.effect.is_none()) {
                    for (p, _) in model.vertices(part, 0., pose.action, pose.facing, pose.progress)
                    {
                        bounds[0] = bounds[0].min(p[0]);
                        bounds[1] = bounds[1].min(p[1]);
                        bounds[2] = bounds[2].max(p[0]);
                        bounds[3] = bounds[3].max(p[1]);
                    }
                }
                (point[0] >= ground[0] + bounds[0]
                    && point[0] <= ground[0] + bounds[2]
                    && point[1] >= ground[1] + bounds[1]
                    && point[1] <= ground[1] + bounds[3])
                    .then_some((actor.spawn.identity, pose.position[0] + pose.position[1]))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
    pub(super) fn draw_actors(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = self.logical();
        let camera = self.camera(scene.map, scene.player.position);
        let stale: Vec<_> = self
            .actor_labels
            .keys()
            .filter(|id| !scene.npcs.actors.records.contains_key(id))
            .copied()
            .collect();
        for id in stale {
            self.actor_labels.remove(&id);
            self.textures.remove(&format!("@actor-label/{id}"));
        }
        let now = std::time::Instant::now();
        for actor in scene.npcs.actors.records.values() {
            let opacity = actor.opacity(now);
            if opacity <= 0. {
                continue;
            }
            let Some(model) = scene.npcs.actors.model(actor) else {
                continue;
            };
            let pose = scene.npcs.actors.pose(actor, model, now);
            let point = scene.map.project(pose.position);
            let ground = [point[0] - camera[0], point[1] - camera[1] - pose.height];
            if ground[0] < -512.
                || ground[1] < -512.
                || ground[0] > viewport[0] + 512.
                || ground[1] > viewport[1] + 512.
            {
                continue;
            }
            let mut actor_draws = Vec::new();
            let ghost = actor.is_ghost();
            let part_opacity_scale = if ghost { 0.55 } else { 1.0 };
            if !ghost && let Some(shadow) = self.textures.get("@shadow") {
                let size = shadow.size.map(|n| n * 1.4 * model.display_scale);
                let mut vertices = quad(
                    [
                        point[0] - camera[0] - size[0] * 0.5,
                        point[1] - camera[1] - size[1] * 0.5,
                    ],
                    size,
                    viewport,
                );
                for vertex in &mut vertices {
                    vertex.opacity = opacity;
                }
                actor_draws.push(Draw {
                    texture: "@shadow".into(),
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            let mut top = f32::INFINITY;
            let mut actor_meshes = Vec::new();
            for part in &model.parts {
                if part.opacity(time) <= 0. {
                    continue;
                }
                self.texture(assets, &part.texture);
                let vertices = model.vertices(part, time, pose.action, pose.facing, pose.progress);
                for (p, _) in &vertices {
                    top = top.min(p[1]);
                }
                actor_meshes.push(Draw {
                    texture: part.texture.clone(),
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|i| {
                            let (p, uv) = vertices[*i as usize];
                            Vertex {
                                position: clip(
                                    [ground[0] + p[0], ground[1] + p[1]],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity: part.opacity(time) * opacity * part_opacity_scale,
                            }
                        })
                        .collect(),
                    depth_test: true,
                    depth_write: !ghost && part.effect.is_none(),
                    depth_group: u64::from(actor.spawn.identity),
                    scissor: None,
                    blend: part.effect.as_ref().map_or(Blend::Alpha, |e| e.blend),
                });
            }
            for effect in &model.particles {
                self.texture(assets, &effect.texture);
                let vertices = model
                    .particle_vertices(effect, time, pose.action, pose.facing, pose.progress)
                    .into_iter()
                    .map(|(p, uv, particle_opacity)| Vertex {
                        position: clip(
                            [ground[0] + p[0], ground[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity: particle_opacity * opacity,
                    })
                    .collect();
                actor_meshes.push(Draw {
                    texture: effect.texture.clone(),
                    vertices,
                    depth_test: true,
                    depth_write: false,
                    depth_group: u64::from(actor.spawn.identity),
                    scissor: None,
                    blend: effect.timing.blend,
                });
            }
            actor_meshes.sort_by_key(|a| std::cmp::Reverse(a.depth_write));
            actor_draws.extend(actor_meshes);
            if !actor_draws.is_empty() {
                objects.push(WorldObject {
                    tile: pose.position,
                    base: [1.0, 1.0],
                    draws: actor_draws,
                });
            }
            if !top.is_finite()
                || !self.show_names && self.hover_actor != Some(actor.spawn.identity)
            {
                continue;
            }
            let name = actor.spawn.name();
            let label = format!("@actor-label/{}", actor.spawn.identity);
            let health = if actor.motion == sandbox_net::actors::Motion::Dead {
                0
            } else {
                actor
                    .attributes
                    .get(&0)
                    .copied()
                    .unwrap_or(u64::from(actor.spawn.health))
            };
            let maximum = model.maximum_health;
            let blink_on = actor.spawn.flags & 1 != 0 && ((time * 5.0) as u32 & 1 == 1);
            let name_color = crate::labels::actor_name_color(
                actor.spawn.identity,
                actor.spawn.level,
                actor.spawn.flags,
                self.hero_level,
                blink_on,
            );
            let label_key = format!(
                "{name}:{health}:{maximum}:{}:{}:{}",
                name_color[0], name_color[1], name_color[2]
            );
            if self
                .actor_labels
                .get(&actor.spawn.identity)
                .is_none_or(|old| *old != label_key)
            {
                self.upload(
                    &label,
                    crate::labels::actor_name_scaled(
                        name, health, maximum, name_color, self.scale,
                    )?,
                );
                self.actor_labels.insert(actor.spawn.identity, label_key);
            }
            overlays.push(Draw {
                texture: label,
                vertices: quad(
                    [ground[0] - 128., ground[1] + top - 36.],
                    [256., 34.],
                    viewport,
                )
                .into_iter()
                .map(|mut vertex| {
                    vertex.opacity *= opacity;
                    vertex
                })
                .collect(),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
        Ok(())
    }
    pub(super) fn draw_combat(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = self.logical();
        let camera = self.camera(scene.map, scene.player.position);
        let mut labels = HashSet::new();
        let mut numbers = Vec::new();
        for (_, received, event) in scene.npcs.actors.events.iter().rev() {
            let elapsed = received.elapsed().as_secs_f32();
            match event {
                sandbox_net::combat::Event::Interaction(p)
                    if elapsed < 1. && [2, 25].contains(&p.kind) =>
                {
                    numbers.push((p.target, p.value, elapsed))
                }
                sandbox_net::combat::Event::Spell(p) if elapsed < 3. => {
                    for (id, value, delay) in scene.npcs.actors.spell_numbers(p) {
                        let shown = elapsed - delay;
                        if (0. ..1.).contains(&shown) {
                            numbers.push((id, value, shown));
                        }
                    }
                }
                _ => {}
            }
        }
        let visuals: Vec<_> = scene
            .npcs
            .actors
            .visuals()
            .into_iter()
            .chain(
                scene
                    .npcs
                    .actors
                    .soul_visuals(scene.player.position, std::time::Instant::now()),
            )
            .collect();
        for (visual_index, visual) in visuals.into_iter().enumerate() {
            if visual.xp_fire.is_some() {
                continue;
            }
            let actor_id = visual.actor;
            let elapsed = visual.started.elapsed().as_secs_f32() - visual.delay;
            let (position, height) = if let Some(position) = visual.fixed_position {
                (position, 0.)
            } else if actor_id == scene.npcs.local_identity {
                (scene.player.position, scene.player.height)
            } else {
                let Some(actor) = scene.npcs.actors.records.get(&actor_id) else {
                    continue;
                };
                let Some(model) = scene.npcs.actors.model(actor) else {
                    continue;
                };
                let pose = scene
                    .npcs
                    .actors
                    .pose(actor, model, std::time::Instant::now());
                (pose.position, pose.height)
            };
            let point = scene.map.project(position);
            let ground = [
                point[0] - camera[0] + visual.offset[0],
                point[1] - camera[1] - height + visual.offset[1],
            ];
            if !visual.visible {
                continue;
            }
            let Some(effect) = scene.npcs.actors.effects.get(&visual.name) else {
                continue;
            };
            let seconds = elapsed - effect.delay;
            if seconds < 0. || !visual.looping && seconds >= effect.duration {
                continue;
            }
            let depth_group = if visual.fixed_position.is_some() {
                (1u64 << 48) | visual_index as u64
            } else if actor_id == scene.npcs.local_identity {
                0
            } else {
                u64::from(actor_id)
            };
            let batches = crate::world_effects::Model::sample_oriented(
                &effect.parts,
                &effect.particles,
                seconds,
                visual.looping,
                visual.rotation,
            );
            let mut visual_draws = Vec::with_capacity(batches.len() + 1);
            if visual.trail.len() >= 2
                && let Some(trail_texture) = &visual.trail_texture
            {
                let base_origin = [point[0] - camera[0], point[1] - camera[1] - height];
                let vertices = trail_ribbon_vertices(&visual.trail, base_origin, viewport, 5.2);
                if !vertices.is_empty() {
                    self.texture(assets, trail_texture);
                    visual_draws.push(Draw {
                        texture: trail_texture.clone(),
                        vertices,
                        depth_test: true,
                        depth_write: false,
                        depth_group,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
            for batch in batches {
                self.texture(assets, &batch.texture);
                visual_draws.push(Draw {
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
                    depth_group,
                    scissor: None,
                    blend: batch.blend,
                });
            }
            if !visual_draws.is_empty() {
                objects.push(WorldObject {
                    tile: position,
                    base: [1.0, 1.0],
                    draws: visual_draws,
                });
            }
        }
        for (target, value, elapsed) in numbers.into_iter().take(64) {
            let position = if target == scene.npcs.local_identity {
                scene.player.position
            } else {
                let Some(actor) = scene.npcs.actors.records.get(&target) else {
                    continue;
                };
                actor.position.map(f32::from)
            };
            let point = scene.map.project(position);
            let tint = (target == scene.npcs.local_identity).then_some((2_u8, [255, 255, 0]));
            let pop = if elapsed < 0.15 {
                1.18 - 0.18 * (elapsed / 0.15)
            } else {
                1.0
            };
            let fade = if elapsed > 0.75 {
                ((1.0 - elapsed) / 0.25).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let text = value.to_string();
            let glyphs: Vec<char> = text.chars().collect();
            let spacing = -1.5 * pop;
            if let Some(CounterRun { items, total_w }) = self.draw_counter_run(
                assets,
                &glyphs,
                CounterRunStyle {
                    red: false,
                    tint,
                    digit_h: 28.0 * pop,
                    z_h: 28.0 * pop,
                    spacing,
                },
            ) {
                let mut x = point[0] - camera[0] - total_w * 0.5;
                let y = point[1] - camera[1] - 88.0 - elapsed * 42.0;
                for (key, size) in items {
                    let mut vertices = quad([x, y], size, viewport);
                    for v in &mut vertices {
                        v.opacity = fade;
                    }
                    overlays.push(Draw {
                        texture: key,
                        vertices,
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                    x += size[0] + spacing;
                }
                continue;
            }
            let name = format!("@damage/{value}");
            if labels.insert(name.clone()) && !self.combat_labels.contains(&name) {
                let mut label = image::RgbaImage::new(
                    (128. * self.scale).round() as u32,
                    (32. * self.scale).round() as u32,
                );
                crate::labels::write_sized(
                    &mut label,
                    crate::labels::font()?.as_ref(),
                    &text,
                    [2. * self.scale, 2. * self.scale],
                    20. * self.scale,
                    [255, 255, 255],
                );
                self.upload(&name, label);
            }
            overlays.push(Draw {
                texture: name,
                vertices: quad(
                    [
                        point[0] - camera[0] - 16.,
                        point[1] - camera[1] - 80. - elapsed * 35.,
                    ],
                    [128., 32.],
                    viewport,
                ),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
        for name in self.combat_labels.difference(&labels) {
            self.textures.remove(name);
        }
        self.combat_labels = labels;
        Ok(())
    }
    pub(super) fn draw_npcs(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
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
            if u32::from(npc.x) >= scene.map.data.width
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
            if let Some(shadow) = self.textures.get("@shadow") {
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
                    depth_write: true,
                    depth_group: npc.identity.into(),
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            if !npc_draws.is_empty() {
                objects.push(WorldObject {
                    tile,
                    base: [1.0, 1.0],
                    draws: npc_draws,
                });
            }
            let name = npc
                .name
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or(&model.name);
            let label = format!("@npc-label/{}", npc.identity);
            if self
                .npc_labels
                .get(&npc.identity)
                .is_none_or(|previous| previous != name)
            {
                self.upload(&label, crate::labels::npc_name_scaled(name, self.scale)?);
                self.npc_labels.insert(npc.identity, name.to_owned());
            }
            if top.is_finite() {
                overlays.push(Draw {
                    texture: label,
                    vertices: quad(
                        [ground[0] - 128.0, ground[1] + top - 18.0],
                        [256.0, 18.0],
                        viewport,
                    ),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
        }
        Ok(())
    }
    pub fn draw_front(&mut self, image: &image::RgbaImage, revision: u64) -> Result<bool> {
        self.draw_front_scaled(image, revision, false)
    }
    pub fn draw_front_movie(&mut self, image: &image::RgbaImage, revision: u64) -> Result<bool> {
        self.draw_front_scaled(image, revision, true)
    }
    pub(super) fn draw_front_scaled(
        &mut self,
        image: &image::RgbaImage,
        revision: u64,
        movie: bool,
    ) -> Result<bool> {
        if self.front_revision != Some(revision) {
            self.upload("@front", image);
            self.front_revision = Some(revision);
        }
        let viewport = self.logical();
        let (origin, size) = if movie {
            let r = crate::frontend_layout::intro_movie_rect(viewport);
            ([r.0, r.1], [r.2, r.3])
        } else {
            ([0., 0.], viewport)
        };
        self.present(vec![Draw {
            texture: "@front".into(),
            vertices: quad(origin, size, viewport),
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
        }])
    }
    pub(super) fn present(&mut self, mut draws: Vec<Draw>) -> Result<bool> {
        self.frame = self.frame.wrapping_add(1);
        // All draw vertices share one growable GPU buffer. Creating one
        // buffer per draw every frame is disproportionately expensive on
        // WebGPU and also costs unnecessary native driver work.
        // Empty geometry is a no-op, but a zero-length WebGPU buffer binding
        // is invalid. Keep it out of both the packed upload and draw list.
        draws.retain(|draw| !draw.vertices.is_empty());
        let mut vertices = Vec::new();
        let mut ranges = Vec::with_capacity(draws.len());
        for draw in &draws {
            let start = vertices.len() as u32;
            vertices.extend_from_slice(&draw.vertices);
            ranges.push(start..vertices.len() as u32);
        }
        let vertex_bytes = bytemuck::cast_slice(&vertices);
        if vertex_bytes.len() as u64 > self.vertex_capacity {
            let required = vertex_bytes.len() as u64;
            let capacity = required
                .checked_next_power_of_two()
                .ok_or("Sprite vertex-buffer size overflow")?;
            if capacity > self.device.limits().max_buffer_size {
                return Err(format!(
                    "Sprite vertex buffer requires {required} bytes, device limit is {}",
                    self.device.limits().max_buffer_size
                )
                .into());
            }
            self.vertex_capacity = capacity;
            self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("dynamic sprite vertex buffer (grown)"),
                size: self.vertex_capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !vertex_bytes.is_empty() {
            self.queue
                .write_buffer(&self.vertex_buffer, 0, vertex_bytes);
        }
        let frame = if self.warming {
            None
        } else {
            Some(match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(frame)
                | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                    self.surface.configure(&self.device, &self.config);
                    return Ok(false);
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                    return Ok(false);
                }
                wgpu::CurrentSurfaceTexture::Validation => {
                    return Err("Surface validation failed".into());
                }
            })
        };
        let view = if let Some(frame) = &frame {
            frame.texture.create_view(&Default::default())
        } else {
            self.warm_target
                .as_ref()
                .ok_or("Missing warm-up target")?
                .clone()
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // A mesh's local Z buffer belongs to its actor. Preserve the painter
        // order between actors/terrain without carrying one actor's local
        // depth values into another actor at a different map position.
        for (index, group) in depth_passes(
            draws
                .iter()
                .map(|draw| draw.depth_test.then_some(draw.depth_group)),
        )
        .into_iter()
        .enumerate()
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: if index == 0 {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            for (draw, vertex_range) in draws[group.clone()].iter().zip(&ranges[group]) {
                let Some(texture) = self.textures.get(&draw.texture) else {
                    continue;
                };
                texture.used.set(self.frame);
                pass.set_pipeline(match (draw.depth_test, draw.depth_write, draw.blend) {
                    (false, _, Blend::Additive) => &self.sprites_additive,
                    (false, _, _) => &self.sprites,
                    (true, true, Blend::Alpha) => &self.actor,
                    (true, false, Blend::Alpha) => &self.effect_alpha,
                    (true, _, Blend::Additive) => &self.additive,
                    (true, _, Blend::ColorAdditive) => &self.color_additive,
                    (true, _, Blend::DestAdditive) => &self.dest_additive,
                    (true, _, Blend::AlphaDest) => &self.alpha_dest,
                    (true, _, Blend::InvDestInvSrc) => &self.inv_dest_inv_src,
                });
                pass.set_bind_group(0, &texture.bind, &[]);
                let r = draw
                    .scissor
                    .unwrap_or([0, 0, self.config.width, self.config.height]);
                pass.set_scissor_rect(r[0], r[1], r[2], r[3]);
                pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                pass.draw(vertex_range.clone(), 0..1);
            }
        }
        self.queue.submit([encoder.finish()]);
        if let Some(frame) = frame {
            self.queue.present(frame);
        }
        Ok(true)
    }
}
