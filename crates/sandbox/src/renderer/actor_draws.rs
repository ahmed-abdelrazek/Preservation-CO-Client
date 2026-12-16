use super::*;
impl Renderer {
    pub fn actor_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        self.pick_actor(scene, point, false)
    }
    pub fn hero_at(&self, point: [f32; 2]) -> bool {
        let [x, y] = self.unzoom_cursor(point);
        let [l, t, r, b] = self.hero_bounds;
        (l..=r).contains(&x) && (t..=b).contains(&y)
    }
    pub fn skill_actor_at(&self, scene: Scene<'_>, point: [f32; 2], skill: u16) -> Option<u32> {
        self.pick_actor(scene, point, matches!(skill, 1050 | 1100))
    }
    fn pick_actor(&self, scene: Scene<'_>, point: [f32; 2], revive: bool) -> Option<u32> {
        let point = self.zoom.unzoom_about(point, self.zoom_anchor);
        let camera = self.camera(scene.map, scene.player.position);
        scene
            .npcs
            .actors
            .records
            .values()
            .filter_map(|actor| {
                let excluded = if revive {
                    !actor.spawn.human()
                        || !(actor.motion == sandbox_net::actors::Motion::Dead
                            || actor.is_ghost()
                            || actor.spawn.flags & 32 != 0)
                } else {
                    actor.motion == sandbox_net::actors::Motion::Dead
                };
                if excluded || actor.opacity(std::time::Instant::now()) <= 0. {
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
            if !self.full_shadow
                && !ghost
                && let Some(shadow) = self.textures.get("@shadow")
            {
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
            if self.full_shadow && !ghost {
                self.project_shadow(
                    &actor_meshes,
                    ground,
                    [ground[0], ground[1] + pose.height],
                    opacity,
                    &mut actor_draws,
                );
            }
            actor_draws.extend(actor_meshes);
            if !actor_draws.is_empty() {
                objects.push(WorldObject {
                    tile: pose.position,
                    base: [1.0, 1.0],
                    scene_part: false,
                    draws: actor_draws,
                    children: Vec::new(),
                });
            }
            if !top.is_finite()
                || !self.show_names && self.hover_actor != Some(actor.spawn.identity)
            {
                continue;
            }
            let name = actor.spawn.name();
            if actor.spawn.human() {
                self.draw_speech(name, [ground[0], ground[1] + top - 32.], viewport, overlays);
            }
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
            let base_max = if model.maximum_health > 0 {
                model.maximum_health.max(actor.max_health)
            } else {
                actor.max_health
            };
            let maximum = base_max.max(u32::try_from(health).unwrap_or(u32::MAX));
            let blink_on = actor.spawn.flags & 1 != 0 && ((time * 5.0) as u32 & 1 == 1);
            let name_color = crate::labels::actor_name_color(
                actor.spawn.identity,
                actor.spawn.level,
                actor.spawn.flags,
                self.hero_level,
                blink_on,
            );
            let hovered = actor.spawn.human() && self.hover_actor == Some(actor.spawn.identity);
            let guild = scene
                .npcs
                .actors
                .guild_names
                .get(&actor.spawn.guild)
                .filter(|_| actor.spawn.human());
            let rank = match actor.spawn.rank {
                0 | 1 | 50 => String::new(),
                value => sandbox_net::guild::Guild::rank_name(value),
            };
            let lift = if guild.is_some() { 16. } else { 0. };
            if hovered {
                self.draw_player_title(
                    assets,
                    scene,
                    actor.spawn.identity,
                    name,
                    [ground[0], ground[1] + top - 36.],
                    overlays,
                )?;
            }
            let label_key = format!(
                "{name}:{health}:{maximum}:{guild:?}:{rank}:{hovered}:{}:{}:{}",
                name_color[0], name_color[1], name_color[2]
            );
            if self
                .actor_labels
                .get(&actor.spawn.identity)
                .is_none_or(|old| *old != label_key)
            {
                let base = crate::labels::actor_name_scaled(
                    name, health, maximum, name_color, self.scale,
                )?;
                let image = if let Some(g) = guild {
                    crate::labels::with_guild(base, g, &rank, hovered.then_some(name), self.scale)?
                } else {
                    base
                };
                self.upload(&label, image);
                self.actor_labels.insert(actor.spawn.identity, label_key);
            }
            overlays.push(Draw {
                texture: label,
                vertices: quad(
                    [ground[0] - 128., ground[1] + top - 36. - lift],
                    [256., 34. + lift],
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
}
