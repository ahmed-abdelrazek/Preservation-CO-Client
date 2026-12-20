use super::*;
impl Renderer {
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
        for (sequence, received, event) in scene.npcs.actors.events.iter().rev() {
            let elapsed = received.elapsed().as_secs_f32();
            match event {
                sandbox_net::combat::Event::Interaction(p)
                    if elapsed < 1. && [2, 25].contains(&p.kind) =>
                {
                    numbers.push((p.target, p.value, elapsed))
                }
                sandbox_net::combat::Event::Spell(p) => {
                    scene.npcs.actors.visible_numbers(
                        (*sequence, *received),
                        p,
                        elapsed,
                        &mut numbers,
                    );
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
            } else if let Some(n) = scene
                .npcs
                .records
                .get(&actor_id)
                .filter(|n| n.siege_health().is_some())
            {
                (n.combat_aim().map(f32::from), 0.)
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
                && let Some(texture) = self.texture(assets, trail_texture)
            {
                let base_origin = [point[0] - camera[0], point[1] - camera[1] - height];
                let vertices = push_trail_ribbon_vertices(
                    &mut self.scratch.arena,
                    &visual.trail,
                    base_origin,
                    viewport,
                    5.2,
                );
                if !vertices.is_empty() {
                    visual_draws.push(Draw {
                        texture,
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
                if let Some(texture) = self.texture(assets, &batch.texture) {
                    let vertices =
                        self.push_vertices(batch.vertices.into_iter().map(|(p, uv, opacity)| {
                            Vertex {
                                brightness: 1.0,
                                position: clip(
                                    [
                                        ground[0] + p[0] * visual.scale,
                                        ground[1] + p[1] * visual.scale,
                                    ],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity,
                            }
                        }));
                    visual_draws.push(Draw {
                        texture,
                        vertices,
                        depth_test: true,
                        depth_write: false,
                        depth_group,
                        scissor: None,
                        blend: batch.blend,
                    });
                }
            }
            if !visual_draws.is_empty() {
                objects.push(WorldObject {
                    tile: position,
                    base: [1.0, 1.0],
                    scene_part: false,
                    draws: visual_draws,
                    children: Vec::new(),
                });
            }
        }
        let mut remaining = sandbox_net::combat::SpellEffect::MAX_TARGETS;
        for (target, value, elapsed) in numbers {
            if remaining == 0 {
                break;
            }
            let position = if target == scene.npcs.local_identity {
                scene.player.position
            } else if let Some(n) = scene
                .npcs
                .records
                .get(&target)
                .filter(|n| n.siege_health().is_some())
            {
                n.combat_aim().map(f32::from)
            } else {
                let Some(actor) = scene.npcs.actors.records.get(&target) else {
                    continue;
                };
                actor.position.map(f32::from)
            };
            remaining -= 1;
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
                for (texture, size, _) in items {
                    let vertices =
                        self.push_quad_with([x, y], size, viewport, |v| v.opacity = fade);
                    overlays.push(Draw {
                        texture,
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
            if labels.insert(name.clone()) && !self.labels.combat.contains(&name) {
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
            if let Some(texture) = self.textures.id(&name) {
                let vertices = self.push_quad(
                    [
                        point[0] - camera[0] - 16.,
                        point[1] - camera[1] - 80. - elapsed * 35.,
                    ],
                    [128., 32.],
                    viewport,
                );
                overlays.push(Draw {
                    texture,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
        }
        for name in self.labels.combat.difference(&labels) {
            self.textures.remove(name);
        }
        self.labels.combat = labels;
        Ok(())
    }
}
