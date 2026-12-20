use super::*;
use sandbox_net::actors::{Actor, Motion};
use std::time::Instant;

/// Geometry comes from the presented pose. Eligibility is checked again
/// against current server state before returning an identity.
pub(super) struct ActorPick {
    id: u32,
    bounds: [f32; 4],
    depth: f32,
    fallen: bool,
}

fn fallen(actor: &Actor) -> bool {
    actor.motion == Motion::Dead || actor.is_ghost() || actor.spawn.flags & 0x20 != 0
}

#[derive(Clone, Copy, PartialEq)]
enum Preference {
    Neutral,
    Creature,
    Player,
}

fn preference(actors: &crate::actors::Scene, skill: u16) -> Preference {
    let definition = actors
        .learned
        .iter()
        .find(|s| s.identity == skill)
        .and_then(|s| {
            actors
                .magic
                .as_ref()?
                .records
                .get(&(skill.into(), s.level.into()))
        });
    match definition {
        // 0x478bb2 only adds mask 4 or 8 on the fallback actor path.
        Some(d) if d.target_flags() & 7 == 0 => {
            if d.number(24) == 1 {
                Preference::Creature
            } else {
                Preference::Player
            }
        }
        _ => Preference::Neutral,
    }
}

fn pick_displayed(
    picks: &[ActorPick],
    actors: &crate::actors::Scene,
    [x, y]: [f32; 2],
    skill: Option<u16>,
    pk_mode: u8,
    now: Instant,
) -> Option<u32> {
    let eligible = picks.iter().filter(|pick| {
        let [left, top, right, bottom] = pick.bounds;
        if !(left..=right).contains(&x) || !(top..=bottom).contains(&y) {
            return false;
        }
        let Some(actor) = actors.records.get(&pick.id) else {
            return false;
        };
        if actor.opacity(now) <= 0. || fallen(actor) != pick.fallen {
            return false;
        }
        match skill {
            Some(1050 | 1100) => pick.fallen && actor.spawn.human(),
            Some(_) => !pick.fallen,
            None => actor.motion != Motion::Dead && actor.spawn.flags & 0x20 == 0,
        }
    });
    let Some(skill) = skill else {
        return eligible
            .max_by(|a, b| a.depth.total_cmp(&b.depth))
            .map(|p| p.id);
    };
    let prefer = preference(actors, skill);
    let marked = |p: &ActorPick| actors.records[&p.id].spawn.flags & 0xc001 != 0;
    // 0x4c96c1 walks backwards. Its depth exceptions are directional,
    // so these comparisons cannot be expressed as a global sort key.
    eligible
        .rev()
        .reduce(|current, next| {
            let player = current.id >= 1_000_000;
            let next_player = next.id >= 1_000_000;
            if pk_mode == 1 && player && !next_player {
                return next;
            }
            if next.depth < current.depth && !(pk_mode == 3 && !marked(current) && marked(next)) {
                return current;
            }
            match prefer {
                Preference::Creature if !player && next_player => current,
                Preference::Player if player && !next_player => current,
                _ => next,
            }
        })
        .map(|p| p.id)
}

impl Renderer {
    pub fn actor_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        self.pick_actor(scene, point, None, 0)
    }
    pub fn hero_at(&self, point: [f32; 2]) -> bool {
        let Some(view) = self.picking.view else {
            return false;
        };
        let [x, y] = view.point(point);
        let [l, t, r, b] = view.hero_bounds;
        (l..=r).contains(&x) && (t..=b).contains(&y)
    }
    pub fn skill_actor_at(
        &self,
        scene: Scene<'_>,
        point: [f32; 2],
        skill: u16,
        pk_mode: u8,
    ) -> Option<u32> {
        self.pick_actor(scene, point, Some(skill), pk_mode)
    }
    fn pick_actor(
        &self,
        scene: Scene<'_>,
        point: [f32; 2],
        skill: Option<u16>,
        pk_mode: u8,
    ) -> Option<u32> {
        let view = self.pick_view(scene.map)?;
        pick_displayed(
            &self.picking.actors,
            &scene.npcs.actors,
            view.point(point),
            skill,
            pk_mode,
            Instant::now(),
        )
    }
    pub(super) fn draw_actors(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
    ) -> Result<Vec<ActorPick>> {
        let mut picks = Vec::with_capacity(scene.npcs.actors.records.len());
        let viewport = self.logical();
        let camera = self.camera(scene.map, scene.player.position);
        let stale: Vec<_> = self
            .labels
            .actor
            .keys()
            .filter(|id| !scene.npcs.actors.records.contains_key(id))
            .copied()
            .collect();
        for id in stale {
            self.labels.actor.remove(&id);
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
                && let Some((shadow_id, shadow)) = self.textures.get_by_name("@shadow")
            {
                let size = shadow.size.map(|n| n * 1.4 * model.display_scale);
                let vertices = self.push_quad_with(
                    [
                        point[0] - camera[0] - size[0] * 0.5,
                        point[1] - camera[1] - size[1] * 0.5,
                    ],
                    size,
                    viewport,
                    |vertex| vertex.opacity = opacity,
                );
                actor_draws.push(Draw {
                    texture: shadow_id,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            let mut top = f32::INFINITY;
            let mut bounds = [
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ];
            let mut actor_meshes = Vec::new();
            for part in &model.parts {
                if part.opacity(time) <= 0. {
                    continue;
                }
                let tex_id = self.texture(assets, &part.texture);
                let pickable = part.effect.is_none() && tex_id.is_some();
                let vertices = model.vertices(part, time, pose.action, pose.facing, pose.progress);
                for (p, _) in &vertices {
                    top = top.min(p[1]);
                }
                if let Some(texture) = tex_id {
                    let part_opacity = part.opacity(time) * opacity * part_opacity_scale;
                    let start = self.scratch.arena.len();
                    for &i in part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                    {
                        let (p, uv) = vertices[i as usize];
                        let xy = [ground[0] + p[0], ground[1] + p[1]];
                        if pickable {
                            bounds[0] = bounds[0].min(xy[0]);
                            bounds[1] = bounds[1].min(xy[1]);
                            bounds[2] = bounds[2].max(xy[0]);
                            bounds[3] = bounds[3].max(xy[1]);
                        }
                        self.scratch.arena.push(Vertex {
                            brightness: 1.0,
                            position: clip(xy, (0.5 + p[2] * 0.0005).clamp(0.001, 0.999), viewport),
                            uv,
                            opacity: part_opacity,
                        });
                    }
                    let end = self.scratch.arena.len();
                    actor_meshes.push(Draw {
                        texture,
                        vertices: start..end,
                        depth_test: true,
                        depth_write: !ghost && part.effect.is_none(),
                        depth_group: u64::from(actor.spawn.identity),
                        scissor: None,
                        blend: part.effect.as_ref().map_or(Blend::Alpha, |e| e.blend),
                    });
                }
            }
            if bounds.iter().all(|v| v.is_finite()) {
                picks.push(ActorPick {
                    id: actor.spawn.identity,
                    bounds,
                    depth: pose.position[0] + pose.position[1],
                    fallen: fallen(actor),
                });
            }
            for effect in &model.particles {
                let Some(texture) = self.texture(assets, &effect.texture) else {
                    continue;
                };
                let vertices = model
                    .particle_vertices(effect, time, pose.action, pose.facing, pose.progress)
                    .into_iter()
                    .map(|(p, uv, particle_opacity)| Vertex {
                        brightness: 1.0,
                        position: clip(
                            [ground[0] + p[0], ground[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity: particle_opacity * opacity,
                    });
                let vertices = self.push_vertices(vertices);
                actor_meshes.push(Draw {
                    texture,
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
            let health = actor.displayed_health(|key| scene.npcs.actors.missile_pending(key));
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
                .labels
                .actor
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
                self.labels.actor.insert(actor.spawn.identity, label_key);
            }
            if let Some(label_id) = self.textures.id(&label) {
                let vertices = self.push_quad_with(
                    [ground[0] - 128., ground[1] + top - 36. - lift],
                    [256., 34. + lift],
                    viewport,
                    |vertex| vertex.opacity *= opacity,
                );
                overlays.push(Draw {
                    texture: label_id,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
        }
        Ok(picks)
    }
}

#[cfg(test)]
#[path = "../tests/actor_picking.rs"]
mod tests;
