use super::*;

fn zoom_vertices(vertices: &mut [Vertex], anchor: [f32; 3], factor: f32) {
    if factor == 1.0 {
        return;
    }
    for vertex in vertices {
        for (axis, origin) in anchor.iter().enumerate().take(2) {
            vertex.position[axis] = origin + (vertex.position[axis] - origin) * factor;
        }
    }
}

#[test]
fn active_ko_and_fire_leave_the_view_at_double_zoom_without_moving_the_hud() {
    let viewport = [1024.0, 768.0];
    let anchor = clip([512.0, 384.0], 0.0, viewport);
    let mut vertices = [[909.0, 628.0], [880.0, 590.0], [100.0, 638.0]].map(|point| Vertex {
        position: clip(point, 0.5, viewport),
        uv: [0.0; 2],
        brightness: 1.0,
        opacity: 1.0,
    });
    let original = vertices.map(|v| v.position);
    zoom_vertices(&mut vertices[1..], anchor, 1.0);
    assert_eq!(vertices.map(|v| v.position), original);
    zoom_vertices(&mut vertices[1..], anchor, 2.0);
    assert_eq!(vertices[0].position, original[0]);
    assert!(vertices[1].position[0] > 1.0);
    assert!(vertices[2].position[1] < -1.0);
    assert_eq!(vertices[2].position[2], 0.5);
}

impl Renderer {
    pub(super) fn zoom_since(&mut self, start: usize) {
        let anchor = clip(self.zoom_anchor, 0.0, self.logical());
        zoom_vertices(&mut self.scratch.arena[start..], anchor, self.zoom.factor());
    }

    pub fn draw(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        overlay: Option<(&image::RgbaImage, u64, [f32; 4])>,
    ) -> Result<bool> {
        let started = std::time::Instant::now();
        let mut lifted = *scene.player;
        lifted.height = scene
            .npcs
            .actors
            .hero_height(scene.character, started, lifted.height);
        let scene = Scene {
            player: &lifted,
            ..scene
        };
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
        let (shake, shade) = scene.npcs.actors.map_effects_at(started);
        self.camera_shake = shake;
        let camera = self.camera(map, player.position);
        let viewport = self.logical();
        // Map bitmaps sample sRGB textures in linear space. The native
        // multiplier ranges from 0x22 to 0xff, above the sRGB linear toe.
        let brightness = if shade == 255 {
            1.
        } else {
            ((f32::from(shade) / 255. + 0.055) / 1.055).powf(2.4)
        };
        self.scratch.arena.clear();
        let mut ground_draws = std::mem::take(&mut self.scratch.draws);
        ground_draws.clear();
        let mut world_objects = Vec::new();
        let mut world_overlays = Vec::new();
        let mut upcoming = Vec::new();
        for layer in &map.parallax_layers {
            let scale = layer.cover_scale(map.extent, viewport);
            let layer_cam =
                crate::map::parallax_origin(camera, layer.move_rate_x, layer.move_rate_y);
            for sprite in &layer.sprites {
                let p = [
                    sprite.origin[0] * scale - layer_cam[0],
                    sprite.origin[1] * scale - layer_cam[1],
                ];
                if p[0] > viewport[0]
                    || p[1] > viewport[1]
                    || p[0] < -256.0 * scale
                    || p[1] < -256.0 * scale
                {
                    continue;
                }
                let path = sprite.frame(time, 0);
                if self.stream.is_some() && sprite.frames.len() > 1 {
                    upcoming.push(sprite.frame(time, 1));
                }
                let Some(texture_id) = self.texture(assets, path) else {
                    continue;
                };
                let Some(texture) = self.textures.get(texture_id) else {
                    continue;
                };
                let size = texture.size.map(|v| v * scale);
                if p[0] + size[0] < 0.0 || p[1] + size[1] < 0.0 {
                    continue;
                }
                let vertices =
                    self.push_quad_with(p, size, viewport, |v| v.brightness = brightness);
                ground_draws.push(Draw {
                    texture: texture_id,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
        }
        let tile_start = ground_draws.len();
        map.sprite_grid.query_rect(
            true,
            [camera[0] - 256.0, camera[1] - 256.0],
            [camera[0] + viewport[0], camera[1] + viewport[1]],
            |idx| {
                let sprite = &map.sprites[idx];
                let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
                if p[0] > viewport[0] || p[1] > viewport[1] || p[0] < -256.0 || p[1] < -256.0 {
                    return;
                }
                let path = sprite.frame(time, 0);
                let Some(texture_id) = self.texture(assets, path) else {
                    return;
                };
                let Some(texture) = self.textures.get(texture_id) else {
                    return;
                };
                let size = texture.size;
                if p[0] + size[0] < 0.0 || p[1] + size[1] < 0.0 {
                    return;
                }
                if self.stream.is_some() && sprite.frames.len() > 1 {
                    upcoming.push(sprite.frame(time, 1));
                }
                let vertices =
                    self.push_quad_with(p, size, viewport, |v| v.brightness = brightness);
                ground_draws.push(Draw {
                    texture: texture_id,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            },
        );
        map.sprite_grid.query_rect(
            false,
            [camera[0] - 4096.0, camera[1] - 4096.0],
            [camera[0] + viewport[0], camera[1] + viewport[1]],
            |idx| {
                let sprite = &map.sprites[idx];
                let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
                if p[0] > viewport[0] || p[1] > viewport[1] || p[0] < -4096.0 || p[1] < -4096.0 {
                    return;
                }
                let path = sprite.frame(time, 0);
                let Some(texture_id) = self.texture(assets, path) else {
                    return;
                };
                let Some(texture) = self.textures.get(texture_id) else {
                    return;
                };
                let size = texture.size;
                if p[0] + size[0] < 0.0 || p[1] + size[1] < 0.0 {
                    return;
                }
                if self.stream.is_some() && sprite.frames.len() > 1 {
                    upcoming.push(sprite.frame(time, 1));
                }
                let vertices =
                    self.push_quad_with(p, size, viewport, |v| v.brightness = brightness);
                world_objects.push(WorldObject {
                    tile: sprite.tile,
                    base: sprite.base,
                    scene_part: sprite.scene_part,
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
            },
        );
        sort_ground_tiles(&mut ground_draws[tile_start..]);
        let mut map_samples = FrameSamples::new();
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
            let scale = effect.scale;
            let batches = map_samples.sample(
                (Arc::as_ptr(&effect.model), effect.rotation.to_bits()),
                || effect.model.sample_with_rotation(time, effect.rotation),
                batch_vertices,
            );
            let mut effect_draws = Vec::with_capacity(batches.len());
            for batch in batches {
                if let Some(texture) = self.texture(assets, &batch.texture) {
                    let vertices =
                        self.push_vertices(batch.vertices.iter().map(|&(p, uv, opacity)| Vertex {
                            brightness: 1.0,
                            position: clip(
                                [origin[0] + p[0] * scale[0], origin[1] + p[1] * scale[1]],
                                (0.5 + p[2] * scale[2] * 0.0005).clamp(0.001, 0.999),
                                viewport,
                            ),
                            uv,
                            opacity,
                        }));
                    effect_draws.push(Draw {
                        texture,
                        vertices,
                        depth_test: true,
                        depth_write: false,
                        depth_group: (1_u64 << 32) + index as u64,
                        scissor: None,
                        blend: batch.blend,
                    });
                }
            }
            if !effect_draws.is_empty() {
                world_objects.push(WorldObject {
                    tile: position,
                    base: [1.0, 1.0],
                    scene_part: false,
                    draws: effect_draws,
                    children: Vec::new(),
                });
            }
        }
        let projected = map.project(player.position);
        let ground = [projected[0] - camera[0], projected[1] - camera[1]];
        self.zoom_anchor = ground;
        let terrain_done = started.elapsed();
        let origin = [ground[0], ground[1] - player.height];
        const SHADOW: &str = "data/pic/Shadow/simpleShadow.dds";
        if !self.textures.contains("@shadow") {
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
        // Keep the corpse opaque until the matching model is installed, even on a cold load.
        let local_ghost = matches!(scene.character.body_id, 98 | 99);
        if !self.full_shadow
            && !local_ghost
            && let Some((shadow_id, shadow)) = self.textures.get_by_name("@shadow")
        {
            let size = [shadow.size[0] * 1.4, shadow.size[1] * 1.4];
            let vertices = self.push_quad_with(
                [ground[0] - size[0] * 0.5, ground[1] - size[1] * 0.5],
                size,
                viewport,
                |vertex| vertex.opacity = shadows::simple_opacity(std::time::Duration::ZERO),
            );
            hero_draws.push(Draw {
                texture: shadow_id,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
        let (base_action, base_progress) =
            player
                .action_elapsed
                .map_or((player.action, player.progress), |elapsed| {
                    player
                        .action
                        .presentation(elapsed, character.duration(player.action).as_secs_f32())
                });
        let (action, mut action_progress, attack_facing) = scene.npcs.actors.hero_combat_pose(
            base_action,
            base_progress,
            player.position,
            player.facing,
            character,
            local_ghost,
            character.health,
            started,
        );
        let hero_idle = actor_draws::IdleClock::sample(
            self.picking.hero_idle,
            scene.npcs.local_identity,
            character,
            action,
            &mut action_progress,
            started,
        );
        let cool = character.cool_sample(player.action, player.action_elapsed, player.cool_echo);
        let trails = if self.warming {
            Vec::new()
        } else {
            self.hero_flashes
                .update(character, action, action_progress, attack_facing, started)
        };
        let mut hero_meshes_bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        let mut hero_meshes = Vec::new();
        for (part, part_time) in character.parts.iter().map(|part| (part, time)).chain(
            cool.into_iter()
                .flat_map(|(effect, seconds)| effect.parts.iter().map(move |part| (part, seconds))),
        ) {
            if !character.track_visible(part.track, action) || part.opacity(part_time) <= 0.0 {
                continue;
            }
            let texture = self.texture(assets, &part.texture);
            let vertices =
                character.vertices(part, part_time, action, attack_facing, action_progress);
            if part.effect.is_none() {
                for (p, _) in &vertices {
                    for i in 0..2 {
                        hero_meshes_bounds[i] = hero_meshes_bounds[i].min(origin[i] + p[i]);
                        hero_meshes_bounds[i + 2] = hero_meshes_bounds[i + 2].max(origin[i] + p[i]);
                    }
                }
            }
            let Some(texture) = texture else {
                continue;
            };
            let part_opacity = part.opacity(part_time)
                * if part.effect.is_none() {
                    actor_draws::role_alpha(scene.npcs.actors.local_flags, local_ghost)
                } else {
                    1.0
                };
            let triangles =
                self.push_vertices(part.projected_triangles(&vertices).flatten().map(|i| {
                    let (p, uv) = vertices[*i as usize];
                    Vertex {
                        brightness: 1.0,
                        position: clip(
                            [origin[0] + p[0], origin[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity: part_opacity,
                    }
                }));
            hero_meshes.push(Draw {
                texture,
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
            let Some(texture) = self.texture(assets, &effect.texture) else {
                continue;
            };
            let vertices =
                self.push_vertices(vertices.into_iter().map(|(p, uv, opacity)| Vertex {
                    brightness: 1.0,
                    position: clip(
                        [origin[0] + p[0], origin[1] + p[1]],
                        (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                        viewport,
                    ),
                    uv,
                    opacity,
                }));
            hero_meshes.push(Draw {
                texture,
                vertices,
                depth_test: true,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: effect.timing.blend,
            });
        }
        for trail in trails {
            let Some(texture) = self.texture(assets, &trail.texture) else {
                continue;
            };
            let vertices =
                self.push_vertices(trail.vertices.into_iter().map(|(p, uv, opacity)| Vertex {
                    brightness: 1.0,
                    position: clip(
                        [origin[0] + p[0], origin[1] + p[1]],
                        (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                        viewport,
                    ),
                    uv,
                    opacity,
                }));
            hero_meshes.push(Draw {
                texture,
                vertices,
                depth_test: true,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: trail.blend,
            });
        }
        hero_meshes.sort_by_key(|a| std::cmp::Reverse(a.depth_write));
        if self.full_shadow && !local_ghost {
            self.project_shadow(&hero_meshes, origin, ground, 1., &mut hero_draws);
        }
        hero_draws.extend(hero_meshes);
        if !hero_draws.is_empty() {
            world_objects.push(WorldObject {
                tile: player.position,
                base: [1.0, 1.0],
                scene_part: false,
                draws: hero_draws,
                children: Vec::new(),
            });
        }
        let hero_hover = self.hover_actor.is_none()
            && self.world_cursor.is_some_and(|p| {
                let p = self.zoom.unzoom_about(p, ground);
                hero_meshes_bounds[0] <= p[0]
                    && p[0] <= hero_meshes_bounds[2]
                    && hero_meshes_bounds[1] <= p[1]
                    && p[1] <= hero_meshes_bounds[3]
            });
        let color = crate::labels::player_name_color(
            scene.npcs.actors.local_flags,
            crate::labels::name_blink_on(time),
        );
        if color != self.hero_name_color {
            self.reset_label();
            self.hero_name_color = color;
        }
        let hero_label = if hero_hover { "@label-hover" } else { "@label" };
        let lift = 16.;
        if !self.textures.contains(hero_label) {
            self.upload(
                hero_label,
                crate::labels::hero_label(character, self.scale, hero_hover, color)?,
            );
        }
        let zoom = self.zoom.factor();
        let name_y = ground[1]
            - actor_draws::name_offset(character.display_scale, action)
            - player.height / zoom;
        let show_hero = scene.npcs.actors.local_flags & 0x20 == 0;
        if hero_hover && show_hero {
            self.draw_player_title(
                assets,
                scene,
                scene.npcs.local_identity,
                &character.name,
                [origin[0], name_y],
                &mut world_overlays,
            )?;
        }
        if show_hero && let Some(hero_label_id) = self.textures.id(hero_label) {
            let vertices = self.push_quad(
                actor_draws::snap_label_origin(
                    [origin[0] - 128. / zoom, name_y - lift / zoom],
                    ground,
                    zoom,
                    self.scale,
                ),
                [256.0 / zoom, (27. + lift) / zoom],
                viewport,
            );
            world_overlays.push(Draw {
                texture: hero_label_id,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
        self.draw_speech(
            "",
            [origin[0], origin[1] - 122.],
            viewport,
            &mut world_overlays,
        );
        // Magnify only the scene around the player's ground position. HUD,
        // minimap, cursors and dialogs below remain in window coordinates.
        let terrain_picks = self.draw_furniture(assets, &scene, time, &mut world_objects);
        let mut ground_labels = Vec::new();
        let ground_picks = self.draw_ground(assets, scene, &mut world_objects, &mut ground_labels);
        let npc_picks = self.draw_npcs(
            assets,
            scene,
            time,
            &mut world_objects,
            &mut world_overlays,
            &mut ground_draws,
        )?;
        let actor_picks =
            self.draw_actors(assets, scene, time, &mut world_objects, &mut world_overlays)?;
        self.draw_combat(assets, scene, &mut world_objects, &mut world_overlays)?;
        if !self.show_names {
            let npc = self.hover_npc.map(|id| format!("@npc-label/{id}"));
            let actor = self.hover_actor.map(|id| format!("@actor-label/{id}"));
            let textures = &self.textures;
            world_overlays.retain(|draw| {
                let Some(name) = textures.name(draw.texture) else {
                    return false;
                };
                (hero_hover || name != "@label")
                    && (!name.starts_with("@npc-label/") || npc.as_deref() == Some(name))
                    && (!name.starts_with("@actor-label/") || actor.as_deref() == Some(name))
            });
        }
        let actors_done = started.elapsed();
        let mut draws = ground_draws;
        for object in order_world_objects(world_objects) {
            draws.extend(object.draws);
            for child in object.children {
                draws.extend(child.draws);
            }
        }
        draws.extend(world_overlays);
        self.zoom_since(0);
        for (texture, origin) in ground_labels {
            let vertices = self.push_quad(origin, [256.0, 18.0], viewport);
            draws.push(Draw {
                texture,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
        self.draw_interface(assets, scene, time, overlay, ground, &mut draws)?;
        if let Some(stream) = self.stream.as_mut() {
            let mut remaining = 8;
            for path in upcoming {
                if !self.textures.contains(path)
                    && !self.missing.contains(path)
                    && stream.prefetch(path)
                {
                    remaining -= 1;
                    if remaining == 4 {
                        break;
                    }
                }
            }
            let min_prefetch = [camera[0] - 1024.0, camera[1] - 1024.0];
            let max_prefetch = [
                camera[0] + viewport[0] + 512.0,
                camera[1] + viewport[1] + 512.0,
            ];
            for ground in [true, false] {
                map.sprite_grid
                    .query_rect(ground, min_prefetch, max_prefetch, |idx| {
                        if remaining == 0 {
                            return;
                        }
                        let sprite = &map.sprites[idx];
                        let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
                        if p[0] < -1024.0
                            || p[1] < -1024.0
                            || p[0] > viewport[0] + 512.0
                            || p[1] > viewport[1] + 512.0
                        {
                            return;
                        }
                        let path = sprite.frame(time, 0);
                        if self.textures.contains(path)
                            || self.missing.contains(path)
                            || !stream.prefetch(path)
                        {
                            return;
                        }
                        remaining -= 1;
                    });
            }
        }
        let content_done = started.elapsed();
        let result = self.present(draws);
        if matches!(result, Ok(true)) && !self.warming {
            self.picking.actors = actor_picks;
            self.picking.hero_idle = hero_idle;
            self.picking.ground = ground_picks;
            self.picking.npcs = npc_picks;
            self.picking.terrain = terrain_picks;
            self.picking.view = Some(crate::scene_zoom::PresentedView {
                map: map.id,
                camera,
                anchor: ground,
                zoom: self.zoom,
                hero_bounds: hero_meshes_bounds,
            });
            self.maybe_trim_textures();
        }
        if started.elapsed() > std::time::Duration::from_millis(50) {
            let stats = self.last_stats;
            eprintln!(
                "Slow scene draw (warming={}): stream={stream_done:?}, terrain={:?}, actors={:?}, HUD/prefetch={:?}, submit/present={:?}, passes={}, batches={}, draws={}, verts={}, vram={:.1}MiB",
                self.warming,
                terrain_done - stream_done,
                actors_done - terrain_done,
                content_done - actors_done,
                started.elapsed() - content_done,
                stats.passes,
                stats.batches,
                stats.draws,
                stats.vertices,
                stats.resident_texture_bytes as f64 / (1024.0 * 1024.0),
            );
        }
        result
    }
}
