use super::*;
impl Renderer {
    pub fn draw(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        overlay: Option<(&image::RgbaImage, u64, [f32; 4])>,
    ) -> Result<bool> {
        let started = std::time::Instant::now();
        for _ in 0..2 {
            let texture = self.stream.as_mut().and_then(|stream| stream.poll());
            let Some((path, image)) = texture else {
                break;
            };
            self.prepare_texture(&path, image);
            if started.elapsed() >= std::time::Duration::from_millis(2) {
                break;
            }
        }
        let Scene {
            map,
            character,
            player,
            ..
        } = scene;
        let stream_done = started.elapsed();
        let camera = self.camera(map, player.position);
        let viewport = self.logical();
        let mut ground_draws = Vec::new();
        let mut world_objects = Vec::new();
        let mut world_overlays = Vec::new();
        for sprite in &map.sprites {
            let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
            let margin = if sprite.depth == f32::NEG_INFINITY {
                256.0
            } else {
                4096.0
            };
            if p[0] > viewport[0] || p[1] > viewport[1] || p[0] < -margin || p[1] < -margin {
                continue;
            }
            let path = &sprite.frames
                [(time * 1000.0 / sprite.interval as f32) as usize % sprite.frames.len()];
            self.texture(assets, path);
            let Some(texture) = self.textures.get(path) else {
                continue;
            };
            let size = texture.size;
            if p[0] + size[0] < 0.0 || p[1] + size[1] < 0.0 {
                continue;
            }
            let draw = Draw {
                texture: path.clone(),
                vertices: quad(p, size, viewport),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            };
            if sprite.depth == f32::NEG_INFINITY {
                ground_draws.push(draw);
            } else {
                world_objects.push(WorldObject {
                    tile: sprite.tile,
                    base: sprite.base,
                    draws: vec![draw],
                });
            }
        }
        for index in 0..self.map_effects.len() {
            let effect = &self.map_effects[index];
            let p = map.project(effect.position);
            let origin = [p[0] - camera[0], p[1] - camera[1]];
            if origin[0] < -1024.
                || origin[1] < -1024.
                || origin[0] > viewport[0] + 1024.
                || origin[1] > viewport[1] + 1024.
            {
                continue;
            }
            let position = effect.position;
            let batches = effect.model.sample(time);
            let mut effect_draws = Vec::with_capacity(batches.len());
            for batch in batches {
                self.texture(assets, &batch.texture);
                effect_draws.push(Draw {
                    texture: batch.texture,
                    vertices: batch
                        .vertices
                        .into_iter()
                        .map(|(p, uv, opacity)| Vertex {
                            position: clip(
                                [origin[0] + p[0], origin[1] + p[1]],
                                (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                viewport,
                            ),
                            uv,
                            opacity,
                        })
                        .collect(),
                    depth_test: true,
                    depth_write: false,
                    depth_group: (1_u64 << 32) + index as u64,
                    scissor: None,
                    blend: batch.blend,
                });
            }
            if !effect_draws.is_empty() {
                world_objects.push(WorldObject {
                    tile: position,
                    base: [1.0, 1.0],
                    draws: effect_draws,
                });
            }
        }
        let projected = map.project(player.position);
        let ground = [projected[0] - camera[0], projected[1] - camera[1]];
        self.zoom_anchor = ground;
        let terrain_done = started.elapsed();
        let origin = [ground[0], ground[1] - player.height];
        const SHADOW: &str = "data/pic/Shadow/simpleShadow.dds";
        if !self.textures.contains_key("@shadow") {
            let shadow = assets.image(SHADOW)?;
            let mut min = [shadow.width(), shadow.height()];
            let mut max = [0, 0];
            for (x, y, p) in shadow.enumerate_pixels() {
                if p[3] != 0 {
                    min[0] = min[0].min(x);
                    min[1] = min[1].min(y);
                    max[0] = max[0].max(x);
                    max[1] = max[1].max(y);
                }
            }
            if max[0] >= min[0] && max[1] >= min[1] {
                self.upload(
                    "@shadow",
                    image::imageops::crop_imm(
                        &shadow,
                        min[0],
                        min[1],
                        max[0] - min[0] + 1,
                        max[1] - min[1] + 1,
                    )
                    .to_image(),
                );
            }
        }
        let mut hero_draws = Vec::new();
        let local_ghost = scene.npcs.actors.local_flags & 0x400 != 0
            || matches!(scene.character.body_id, 98 | 99);
        if !local_ghost && let Some(shadow) = self.textures.get("@shadow") {
            let size = [shadow.size[0] * 1.4, shadow.size[1] * 1.4];
            hero_draws.push(Draw {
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
        let (mut action, mut action_progress) =
            player
                .action_elapsed
                .map_or((player.action, player.progress), |elapsed| {
                    player
                        .action
                        .presentation(elapsed, character.duration(player.action).as_secs_f32())
                });
        let mut attack_facing = player.facing;
        for (_, received, event) in scene.npcs.actors.events.iter().rev() {
            if let sandbox_net::combat::Event::Interaction(p) = event
                && p.target == scene.npcs.local_identity
                && p.kind == 14
                && character.health == 0
            {
                action = scene
                    .npcs
                    .actors
                    .death_actions(scene.npcs.local_identity)
                    .air;
                action_progress = Some(
                    (received.elapsed().as_secs_f32() / character.duration(action).as_secs_f32())
                        .min(1.),
                );
                break;
            }
            if let sandbox_net::combat::Event::AttackStarted(p) = event
                && p.actor == scene.npcs.local_identity
            {
                let elapsed = received.elapsed().as_secs_f32();
                let attack = crate::action::Action::Attack;
                if !crate::action::reaction_allowed(action, attack) {
                    // Still stepping: the movement pose wins, never a swing pose
                    // that would slide along the steps.
                    break;
                }
                let duration = sandbox_net::combat::attack_duration(
                    character.duration(attack),
                    scene.npcs.actors.local_flags,
                )
                .as_secs_f32();
                if elapsed < duration {
                    action = attack;
                    action_progress = Some(elapsed / duration);
                    if let Some(target) = scene.npcs.actors.records.get(&p.target) {
                        let direction = crate::motion_math::direction_towards(
                            player.position,
                            target.position.map(f32::from),
                        );
                        attack_facing = -(f32::from(direction) + 1.) * std::f32::consts::FRAC_PI_4;
                    }
                }
                break;
            }
        }
        if !matches!(
            action,
            crate::action::Action::Dead | crate::action::Action::Corpse
        ) && let Some((reaction, progress)) = scene.npcs.actors.reaction(
            scene.npcs.local_identity,
            player.position,
            character,
            std::time::Instant::now(),
        ) && crate::action::reaction_allowed(action, reaction)
        {
            action = reaction;
            action_progress = Some(progress);
            attack_facing = player.facing;
        }
        let cool = character.cool_sample(player.action, player.action_elapsed, player.cool_echo);
        let mut hero_meshes = Vec::new();
        for (part, part_time) in character.parts.iter().map(|part| (part, time)).chain(
            cool.into_iter()
                .flat_map(|(effect, seconds)| effect.parts.iter().map(move |part| (part, seconds))),
        ) {
            if part.opacity(part_time) <= 0.0 {
                continue;
            }
            self.texture(assets, &part.texture);
            let vertices =
                character.vertices(part, part_time, action, attack_facing, action_progress);
            let triangles = part
                .mesh
                .opaque_indices
                .iter()
                .chain(&part.mesh.alpha_indices)
                .map(|i| {
                    let (p, uv) = vertices[*i as usize];
                    Vertex {
                        position: clip(
                            [origin[0] + p[0], origin[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity: part.opacity(part_time)
                            * if local_ghost && part.effect.is_none() {
                                0.55
                            } else {
                                1.0
                            },
                    }
                })
                .collect();
            hero_meshes.push(Draw {
                texture: part.texture.clone(),
                vertices: triangles,
                depth_test: true,
                depth_write: !local_ghost && part.effect.is_none(),
                depth_group: 0,
                scissor: None,
                blend: part
                    .effect
                    .as_ref()
                    .map_or(Blend::Alpha, |effect| effect.blend),
            });
        }
        for (effect, effect_time) in character.particles.iter().map(|p| (p, time)).chain(
            cool.into_iter()
                .flat_map(|(c, seconds)| c.particles.iter().map(move |p| (p, seconds))),
        ) {
            let vertices = character.particle_vertices(
                effect,
                effect_time,
                action,
                attack_facing,
                action_progress,
            );
            if vertices.is_empty() {
                continue;
            }
            self.texture(assets, &effect.texture);
            hero_meshes.push(Draw {
                texture: effect.texture.clone(),
                vertices: vertices
                    .into_iter()
                    .map(|(p, uv, opacity)| Vertex {
                        position: clip(
                            [origin[0] + p[0], origin[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity,
                    })
                    .collect(),
                depth_test: true,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: effect.timing.blend,
            });
        }
        hero_meshes.sort_by_key(|a| std::cmp::Reverse(a.depth_write));
        hero_draws.extend(hero_meshes);
        if !hero_draws.is_empty() {
            world_objects.push(WorldObject {
                tile: player.position,
                base: [1.0, 1.0],
                draws: hero_draws,
            });
        }
        if !self.textures.contains_key("@label") {
            self.upload(
                "@label",
                crate::labels::image_scaled(character, self.scale)?,
            );
        }
        world_overlays.push(Draw {
            texture: "@label".into(),
            vertices: quad(
                [(origin[0] - 128.0).round(), (origin[1] - 152.0).round()],
                [256.0, 40.0],
                viewport,
            ),
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
        });
        // Magnify only the scene around the player's ground position. HUD,
        // minimap, cursors and dialogs below remain in window coordinates.
        self.draw_ground(assets, scene, &mut world_objects, &mut world_overlays);
        self.draw_npcs(assets, scene, time, &mut world_objects, &mut world_overlays)?;
        self.draw_actors(assets, scene, time, &mut world_objects, &mut world_overlays)?;
        self.draw_combat(assets, scene, &mut world_objects, &mut world_overlays)?;
        if !self.show_names {
            let npc = self.hover_npc.map(|id| format!("@npc-label/{id}"));
            let actor = self.hover_actor.map(|id| format!("@actor-label/{id}"));
            world_overlays.retain(|draw| {
                draw.texture != "@label"
                    && (!draw.texture.starts_with("@npc-label/")
                        || Some(&draw.texture) == npc.as_ref())
                    && (!draw.texture.starts_with("@actor-label/")
                        || Some(&draw.texture) == actor.as_ref())
            });
        }
        let actors_done = started.elapsed();
        let mut draws = ground_draws;
        for object in order_world_objects(world_objects) {
            draws.extend(object.draws);
        }
        draws.extend(world_overlays);
        let anchor = clip(ground, 0., viewport);
        for draw in &mut draws {
            for vertex in &mut draw.vertices {
                for (axis, origin) in anchor.iter().enumerate().take(2) {
                    vertex.position[axis] =
                        origin + (vertex.position[axis] - origin) * self.zoom.factor();
                }
            }
        }
        if !self.textures.contains_key("@build") {
            self.upload("@build", crate::labels::build_banner(&self.server_name)?);
        }
        draws.push(Draw {
            texture: "@build".into(),
            vertices: {
                // Texture pixels are physical: draw 1:1 on whole device pixels.
                let size = self.textures["@build"].size.map(|v| v / self.scale);
                let origin = [4.0, 3.0].map(|v: f32| (v * self.scale).round() / self.scale);
                quad(origin, size, viewport)
            },
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
        });
        if self.minimap_map != Some(map.id) {
            self.minimap_map = Some(map.id);
            self.minimap = None;
            match crate::minimap::Minimap::load(assets, map.id) {
                Ok(Some(minimap)) => {
                    for (key, image) in &minimap.images {
                        self.upload(key, image);
                    }
                    self.minimap = Some(minimap);
                }
                Ok(None) => {}
                Err(error) => eprintln!("Minimap unavailable: {error}"),
            }
        }
        if self.minimap_visible
            && let Some(minimap) = &self.minimap
        {
            let quads = minimap.quads(map, player.position, camera, viewport);
            let map_rect = quads.first().map(|q| q.rect);
            for item in quads {
                let mut vertices = quad(
                    [item.rect[0], item.rect[1]],
                    [item.rect[2], item.rect[3]],
                    viewport,
                );
                for vertex in &mut vertices {
                    vertex.uv = [
                        item.uv[0] + vertex.uv[0] * item.uv[2],
                        item.uv[1] + vertex.uv[1] * item.uv[3],
                    ];
                }
                draws.push(Draw {
                    texture: item.texture.into(),
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            if let Some(rect) = map_rect
                && let Some(region_name) = self
                    .minimap_region
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            {
                let needs_upload = self
                    .minimap_region_cached
                    .as_ref()
                    .is_none_or(|(cached, _)| cached != &region_name)
                    || !self.textures.contains_key("@minimap-region");
                if needs_upload && let Ok(font) = crate::labels::font() {
                    let s = self.scale;
                    let w = ((region_name.chars().count() as f32 * 8.0 + 12.0) * s).ceil() as u32;
                    let h = (20.0 * s).ceil() as u32;
                    let mut img = image::RgbaImage::new(w.max(16), h.max(16));
                    crate::labels::write_sized(
                        &mut img,
                        font.as_ref(),
                        &region_name,
                        [2.0 * s, 2.0 * s],
                        12.0 * s,
                        [0, 0, 0],
                    );
                    crate::labels::write_sized(
                        &mut img,
                        font.as_ref(),
                        &region_name,
                        [1.0 * s, 1.0 * s],
                        12.0 * s,
                        [255, 255, 80],
                    );
                    let logical_size = [img.width() as f32 / s, img.height() as f32 / s];
                    self.upload("@minimap-region", img);
                    self.minimap_region_cached = Some((region_name, logical_size));
                }
                if let Some((_, size)) = self.minimap_region_cached {
                    draws.push(Draw {
                        texture: "@minimap-region".into(),
                        vertices: quad([rect[0] + 6.0, rect[1] + 4.0], size, viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
        }
        let mut ui = Vec::new();
        if let Some((_, rect)) = self.hud {
            // Beneath the HUD image: open windows (Status, Inventory...) cover the icons.
            self.draw_status_icons(assets, scene, time, &mut ui);
            ui.push(Draw {
                texture: "@hud".into(),
                vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
            if !self.equipment_slots.is_empty() {
                let started = *self.equipment_started.get_or_insert(time);
                for (i, (slot, count)) in self.equipment_slots.iter().enumerate() {
                    let frame = quality_frame(time - started, *count);
                    ui.push(Draw {
                        texture: format!("@equipment-slot/{i}/{frame}"),
                        vertices: quad([slot[0], slot[1]], [slot[2], slot[3]], viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
            if let Some(portrait) = self.portrait_rect {
                self.draw_portrait(assets, character, time, portrait, &mut ui)?;
            }
            if let Some((frame, r)) = self.hud_item_use {
                ui.push(Draw {
                    texture: format!("@item-use/{frame}"),
                    vertices: quad([r[0], r[1]], [r[2], r[3]], viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            if let Some((frame, blocks)) = &self.hud_xp_blocks {
                for r in blocks {
                    ui.push(Draw {
                        texture: format!("@xp-block/{frame}"),
                        vertices: quad([r[0], r[1]], [r[2], r[3]], viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }
            if let Some((r, index)) = self.hud_xp_bar {
                let mut vertices = quad([r[0], r[1]], [r[2], r[3]], viewport);
                for vertex in &mut vertices {
                    vertex.uv = [(index as f32 + 0.5) / 511., 0.5];
                }
                ui.push(Draw {
                    texture: "@xp-bar".into(),
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            if self.hud_foreground {
                ui.push(Draw {
                    texture: "@hud-foreground".into(),
                    vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            self.draw_xp_fire(assets, scene, &mut ui);
            if let Some((name, started, looping)) = self.autorun_effect.clone() {
                let anchor = [ground[0], ground[1] - 72.0 - player.height * 0.5];
                self.draw_overlay_effect(assets, &name, started, looping, anchor, &mut ui);
            }
            if let Some((name, started)) = self.region_banner.clone() {
                let anchor = [viewport[0] * 0.5, viewport[1] * 0.48];
                self.draw_overlay_effect(assets, &name, started, false, anchor, &mut ui);
            }
            self.draw_kill_counter(assets, ground, player.height, &mut ui);
            let pointer_layers = self
                .hud_tooltip
                .map(|r| ("@hud-tooltip".to_owned(), r))
                .into_iter()
                .chain(self.hud_drag.clone());
            for (texture, r) in pointer_layers {
                ui.push(Draw {
                    texture,
                    vertices: quad([r[0], r[1]], [r[2], r[3]], viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
        }
        if let Some((image, revision, rect)) = overlay {
            if self.world_dialog_revision != Some(revision) {
                self.upload("@world-dialog", image);
                self.world_dialog_revision = Some(revision);
            }
            let dialog = Draw {
                texture: "@world-dialog".into(),
                vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            };
            if self.hud_above_dialog {
                ui.insert(0, dialog);
            } else {
                ui.push(dialog);
            }
        }
        draws.extend(ui);
        if self.stream.is_some() {
            let mut remaining = 8;
            for sprite in &map.sprites {
                let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
                if p[0] < -1024.0
                    || p[1] < -1024.0
                    || p[0] > viewport[0] + 512.0
                    || p[1] > viewport[1] + 512.0
                {
                    continue;
                }
                let path = &sprite.frames
                    [(time * 1000.0 / sprite.interval as f32) as usize % sprite.frames.len()];
                if self.textures.contains_key(path) || self.missing.contains(path) {
                    continue;
                }
                self.texture(assets, path);
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let content_done = started.elapsed();
        let result = self.present(draws);
        if started.elapsed() > std::time::Duration::from_millis(50) {
            eprintln!(
                "Slow scene draw (warming={}): stream={stream_done:?}, terrain={:?}, actors={:?}, HUD/prefetch={:?}, submit/present={:?}",
                self.warming,
                terrain_done - stream_done,
                actors_done - terrain_done,
                content_done - actors_done,
                started.elapsed() - content_done
            );
        }
        result
    }
}
