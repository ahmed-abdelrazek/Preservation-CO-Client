use super::*;
use sandbox_net::actors::{Actor, Motion};
use std::time::Instant;

// 0x4a39f2 starts action 100 at frame zero. Keep this clock separate
// from looping weapon FX and from the server's ten-second combat window.
#[derive(Clone, Copy)]
pub(super) struct IdleClock {
    id: u32,
    body: u32,
    start: Instant,
}

impl IdleClock {
    pub(super) fn sample(
        previous: Option<Self>,
        id: u32,
        model: &Character,
        action: crate::action::Action,
        progress: &mut Option<f32>,
        now: Instant,
    ) -> Option<Self> {
        let body = model.body_id;
        if action != crate::action::Action::Idle || !(1..=4).contains(&body) {
            return None;
        }
        let clock = previous
            .filter(|p| p.id == id && p.body == body)
            .unwrap_or(Self {
                id,
                body,
                start: now,
            });
        let elapsed = now.saturating_duration_since(clock.start).as_secs_f64();
        let period = model.duration(action).as_secs_f64().max(0.001);
        *progress = Some((elapsed / period).fract() as f32);
        Some(clock)
    }
}

/// Geometry comes from the presented pose. Eligibility is checked again
/// against current server state before returning an identity.
pub(super) struct ActorPick {
    id: u32,
    visible_since: Instant,
    idle: Option<IdleClock>,
    bounds: [f32; 4],
    depth: f32,
    fallen: bool,
}

fn previous_pick<'a>(picks: &'a [ActorPick], actor: &Actor) -> Option<&'a ActorPick> {
    // Picks are appended in the scene's BTreeMap order. An ID can be reused
    // between frames, so only carry visibility through the same stay in view.
    picks
        .binary_search_by_key(&actor.spawn.identity, |pick| pick.id)
        .ok()
        .map(|index| &picks[index])
        .filter(|pick| pick.visible_since == actor.visible_since)
}

fn fallen(actor: &Actor) -> bool {
    actor.motion == Motion::Dead || actor.is_ghost() || actor.spawn.flags & 0x20 != 0
}

// 0x4b5962 gates ordinary monster labels, not the corpse or its shadow.
// The alternate 0x4b64f3 branch tests death for every sub-million ID.
fn hide_actor_label(id: u32, flags: u64, hovered: bool) -> bool {
    if hovered {
        id < 1_000_000 && flags & 0x20 != 0
    } else {
        (400_001..500_000).contains(&id) && flags & 0x820 != 0
    }
}

// 0x4b5962 sets the role color alpha to 0x66 for Invisibility.
// Keep this independent of the shadow, name and corpse fade clocks.
pub(super) fn role_alpha(flags: u64, ghost: bool) -> f32 {
    if ghost {
        0.55
    } else if flags & 0x0040_0000 != 0 {
        102. / 255.
    } else {
        1.
    }
}

// 0x4b5d53 and 0x4b5a69 use the integer role scale at +0xa8.
// Mesh bounds vary with facing, weapon light and the current animation.
fn role_offset(scale: f32, pixels: u32) -> f32 {
    let percent = (scale * 100.).round() as u32;
    (percent.saturating_mul(pixels) / 100) as f32
}

pub(super) fn name_offset(scale: f32, action: crate::action::Action) -> f32 {
    role_offset(
        scale,
        if action == crate::action::Action::Jump {
            130
        } else {
            90
        },
    ) + 12.
}

// The frame applies scene zoom after building the label quad. Snap its
// projected origin so a fractional pose height doesn't blur the HP bar.
pub(super) fn snap_label_origin(
    origin: [f32; 2],
    anchor: [f32; 2],
    zoom: f32,
    scale: f32,
) -> [f32; 2] {
    std::array::from_fn(|i| {
        let pixel = (anchor[i] + (origin[i] - anchor[i]) * zoom) * scale;
        origin[i] + (pixel.round() - pixel) / (zoom * scale)
    })
}

fn simple_shadow(actor: &Actor, now: Instant, full_shadow: bool) -> f32 {
    if full_shadow || actor.is_ghost() {
        return 0.;
    }
    shadows::simple_opacity(now.saturating_duration_since(actor.fade_started.unwrap_or(now)))
}

// Twin City transfer, 041437: the guards' ground shadows precede their
// meshes. Keep player shadows tied to the first complete appearance.
fn shadow_while_loading(actor: &Actor) -> bool {
    !actor.spawn.human() && !fallen(actor)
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
        self.flashes
            .retain(|id, _| scene.npcs.actors.records.contains_key(id));
        for id in stale {
            self.labels.actor.remove(&id);
            self.textures.remove(&format!("@actor-label/{id}"));
        }
        let now = std::time::Instant::now();
        let mut comparing = false;
        for actor in scene.npcs.actors.records.values() {
            let opacity = actor.opacity(now);
            let shadow_opacity = simple_shadow(actor, now, self.full_shadow);
            if opacity <= 0. && shadow_opacity <= 0. {
                continue;
            }
            let Some(model) = scene.npcs.actors.draw_model(actor) else {
                continue;
            };
            let mut pose = scene.npcs.actors.pose(actor, model, now, scene.map);
            let point = scene.map.project(pose.position);
            let ground = [point[0] - camera[0], point[1] - camera[1] - pose.height];
            if ground[0] < -512.
                || ground[1] < -512.
                || ground[0] > viewport[0] + 512.
                || ground[1] > viewport[1] + 512.
            {
                continue;
            }
            // Known failures retain the missing-asset fallback.
            let previous = previous_pick(&self.picking.actors, actor);
            let previous_idle = previous.and_then(|pick| pick.idle);
            let loading = opacity > 0.
                && self.stream.as_mut().is_some_and(|stream| {
                    stream.waiting_for_body(
                        model.parts.iter().map(|part| part.texture.as_str()),
                        model.has_head_part,
                        |path| self.textures.contains(path) || self.missing.contains(path),
                        || previous.is_some(),
                    )
                });
            if loading && !shadow_while_loading(actor) {
                continue;
            }
            let mut actor_draws = Vec::new();
            let ghost = actor.is_ghost();
            let part_opacity_scale = role_alpha(actor.spawn.flags, ghost);
            if shadow_opacity > 0.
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
                    |vertex| vertex.opacity = shadow_opacity,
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
            let object = |draws| WorldObject {
                tile: pose.position,
                base: [1.0, 1.0],
                scene_part: false,
                draws,
                children: Vec::new(),
            };
            // A leading or lingering shadow must never generate a pick, mesh or label.
            if loading || opacity <= 0. {
                if !actor_draws.is_empty() {
                    objects.push(object(actor_draws));
                }
                continue;
            }
            let idle = IdleClock::sample(
                previous_idle,
                actor.spawn.identity,
                model,
                pose.action,
                &mut pose.progress,
                now,
            );
            let mut bounds = [
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ];
            let mut actor_meshes = Vec::new();
            for part in &model.parts {
                if !model.track_visible(part.track, pose.action) || part.opacity(time) <= 0. {
                    continue;
                }
                let tex_id = self.texture(assets, &part.texture);
                let pickable = part.effect.is_none() && tex_id.is_some();
                let vertices = model.vertices(part, time, pose.action, pose.facing, pose.progress);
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
                    visible_since: actor.visible_since,
                    idle,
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
            let trails = if self.warming {
                Vec::new()
            } else {
                let playing = self.flashes.entry(actor.spawn.identity).or_default();
                playing.update(model, pose.action, pose.progress, pose.facing, now)
            };
            for trail in trails {
                let Some(texture) = self.texture(assets, &trail.texture) else {
                    continue;
                };
                let vertices = trail
                    .vertices
                    .into_iter()
                    .map(|(p, uv, trail_opacity)| Vertex {
                        brightness: 1.0,
                        position: clip(
                            [ground[0] + p[0], ground[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity: trail_opacity * opacity,
                    });
                let vertices = self.push_vertices(vertices);
                actor_meshes.push(Draw {
                    texture,
                    vertices,
                    depth_test: true,
                    depth_write: false,
                    depth_group: u64::from(actor.spawn.identity),
                    scissor: None,
                    blend: trail.blend,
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
                objects.push(object(actor_draws));
            }
            let selected = self.hover_actor == Some(actor.spawn.identity);
            if !bounds[0].is_finite()
                || !self.show_names && !selected
                || hide_actor_label(actor.spawn.identity, actor.spawn.flags, selected)
            {
                continue;
            }
            let zoom = self.zoom.factor();
            let feet_y = ground[1] + pose.height;
            // The original projects the name anchor before subtracting motion height.
            let name_y =
                feet_y - name_offset(model.display_scale, pose.action) - pose.height / zoom;
            let name = actor.spawn.name();
            if self.hover_actor == Some(actor.spawn.identity)
                && !fallen(actor)
                && player_labels::eligible(actor.spawn.identity, name)
                && let (Some(power), Some(monster)) = (self.hero_power, model.monster_power)
            {
                self.draw_comparison(
                    assets,
                    actor.spawn.identity,
                    monster,
                    power,
                    [ground[0], name_y - 20.],
                    overlays,
                )?;
                comparing = true;
            }
            if actor.spawn.human() {
                self.draw_speech(name, [ground[0], name_y + 4.], viewport, overlays);
            }
            let label = format!("@actor-label/{}", actor.spawn.identity);
            let health = actor.displayed_health(|key| scene.npcs.actors.missile_pending(key));
            let base_max = if model.maximum_health > 0 {
                model.maximum_health.max(actor.max_health)
            } else {
                actor.max_health
            };
            let maximum = base_max.max(u32::try_from(health).unwrap_or(u32::MAX));
            let name_color = crate::labels::actor_name_color(
                actor.spawn.identity,
                actor.spawn.level,
                actor.spawn.flags,
                self.hero_level,
                crate::labels::name_blink_on(time),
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
                    [ground[0], name_y],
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
                    name,
                    health,
                    maximum,
                    name_color,
                    self.scale,
                    actor.spawn.identity < 1_000_000,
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
                let creature = actor.spawn.identity < 1_000_000;
                let first = self.scratch.arena.len();
                if creature && health > 0 {
                    // Only the 50x4 track zooms with the world. Its source rectangle
                    // is independent of the moving name in the same cached texture.
                    let bar = snap_label_origin(
                        [
                            ground[0] - 25.,
                            feet_y - role_offset(model.display_scale, 90) + 1.,
                        ],
                        self.zoom_anchor,
                        zoom,
                        self.scale,
                    );
                    let pixels = |x: f32| (x * self.scale).round();
                    let uv = [
                        pixels(103.) / pixels(256.),
                        pixels(153.) / pixels(256.),
                        pixels(21. + lift) / pixels(34. + lift),
                        pixels(25. + lift) / pixels(34. + lift),
                    ];
                    self.push_quad_with(bar, [50., 4.], viewport, |v| {
                        v.uv = [uv[v.uv[0] as usize], uv[2 + v.uv[1] as usize]];
                        v.opacity = opacity;
                    });
                }
                let h = if creature { 18. } else { 34. } + lift;
                let origin = snap_label_origin(
                    [ground[0] - 128. / zoom, name_y - lift / zoom],
                    self.zoom_anchor,
                    zoom,
                    self.scale,
                );
                self.push_quad_with(origin, [256. / zoom, h / zoom], viewport, |v| {
                    v.uv[1] *= h / (34. + lift);
                    v.opacity = opacity;
                });
                let vertices = first..self.scratch.arena.len();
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
        if !comparing {
            self.labels.comparison = None;
        }
        Ok(picks)
    }
}

#[cfg(test)]
#[path = "../tests/actor_picking.rs"]
mod tests;
