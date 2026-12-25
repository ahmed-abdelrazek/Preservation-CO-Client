use super::*;
use sandbox_net::ground::Target;

// Measured from the 205800 Twin City recording. These three appearances
// share a baseline independent of the animated mesh's highest vertex.
fn npc_name_offset(lookface: u16, kind: u16, top: f32, has_health: bool) -> Option<f32> {
    (!has_health && top < 0. && kind != 14 && matches!(lookface / 10, 7 | 28 | 174))
        .then_some(-104.)
}

#[test]
fn recorded_npc_names_ignore_pose_height_but_exclude_booths_and_health_bars() {
    for (look, kind) in [(76, 29), (286, 29), (1746, 2)] {
        for top in [-101., -103., -105.] {
            assert_eq!(npc_name_offset(look, kind, top, false), Some(-104.));
        }
        assert_eq!(npc_name_offset(look, kind, 0., false), None);
        assert_eq!(npc_name_offset(look, 14, -100., false), None);
        assert_eq!(npc_name_offset(look, kind, -100., true), None);
    }
    assert_eq!(npc_name_offset(10, 2, -100., false), None);
}

pub(super) struct GroundPick {
    target: Target,
    origin: [f32; 2],
    size: [f32; 2],
}

fn pick_ground(picks: &[GroundPick], point: [f32; 2]) -> Option<Target> {
    picks
        .iter()
        .filter(|p| (0..2).all(|i| (p.origin[i]..p.origin[i] + p.size[i]).contains(&point[i])))
        .map(|p| p.target)
        .max_by_key(|t| {
            (
                u32::from(t.position[0]) + u32::from(t.position[1]),
                t.identity,
            )
        })
}

fn retain_ground(picks: &mut Vec<GroundPick>, items: &[(sandbox_net::ground::Item, String)]) {
    if !picks.is_empty() {
        let current: HashSet<_> = items.iter().map(|(i, _)| i.target()).collect();
        picks.retain(|p| current.contains(&p.target));
    }
}

#[test]
fn floor_pick_requires_presented_art_and_matching_live_drop() {
    let mut item = sandbox_net::ground::Item {
        identity: 12,
        kind: 9,
        color: 2,
        x: 11,
        y: 10,
        action: 1,
        raw: [0; 20],
    };
    let target = item.target();
    let pick = |target| GroundPick {
        target,
        origin: [10., 20.],
        size: [32., 16.],
    };
    let mut picks = vec![];
    retain_ground(&mut picks, &[(item.clone(), String::new())]);
    assert_eq!(pick_ground(&picks, [10., 20.]), None);
    picks.push(pick(target));
    assert_eq!(pick_ground(&picks, [10., 20.]), Some(target));
    assert_eq!(pick_ground(&picks, [42., 20.]), None);
    assert_eq!(pick_ground(&picks, [10., 36.]), None);
    item.identity = 13;
    item.y += 1;
    picks.push(pick(item.target()));
    assert_eq!(pick_ground(&picks, [12., 24.]), Some(item.target()));
    item.color += 1;
    retain_ground(&mut picks, &[(item, String::new())]);
    assert!(picks.is_empty());
}

// Screen-space bounds before zoom, published with the camera after present.
// Only the base model participates, so a looping aura cannot steal a click.
pub(super) struct NpcPick {
    id: u32,
    tile: [u16; 2],
    lookface: u16,
    kind: u16,
    bounds: [f32; 4],
}

fn pick_npc(picks: &[NpcPick], npcs: &crate::npc::Scene, [x, y]: [f32; 2]) -> Option<u32> {
    picks
        .iter()
        .filter_map(|p| {
            let [left, top, right, bottom] = p.bounds;
            if !(left..=right).contains(&x) || !(top..=bottom).contains(&y) {
                return None;
            }
            let npc = npcs.records.get(&p.id)?;
            (p.tile == [npc.x, npc.y] && p.lookface == npc.lookface && p.kind == npc.kind)
                .then_some((u32::from(npc.x) + u32::from(npc.y), p.id))
        })
        .max()
        .map(|(_, id)| id)
}
#[test]
fn npc_selection_uses_the_displayed_pose_and_current_identity() {
    let mut scene = crate::npc::Scene::default();
    let mut picks = Vec::new();
    for id in [1u8, 2] {
        let mut packet = [0u8; 20];
        packet[..16].copy_from_slice(&[20, 0, 238, 7, id, 0, 0, 0, 12, 0, id, 0, 150, 0, 2, 0]);
        let npc = sandbox_net::packet::NpcInfo::decode(&packet).unwrap();
        picks.push(NpcPick {
            id: npc.identity,
            tile: [npc.x, npc.y],
            lookface: npc.lookface,
            kind: npc.kind,
            bounds: [90., 100., 130., 180.],
        });
        scene.records.insert(npc.identity, npc);
    }
    let at = |scene: &crate::npc::Scene| pick_npc(&picks, scene, [100., 120.]);
    assert_eq!(at(&scene), Some(2));
    assert_eq!(pick_npc(&picks, &scene, [131., 120.]), None);
    scene.records.get_mut(&2).unwrap().x += 1;
    assert_eq!(at(&scene), Some(1));
    scene.records.remove(&1);
    assert_eq!(at(&scene), None);
    let npc = scene.records.get_mut(&2).unwrap();
    npc.x -= 1;
    npc.lookface += 1;
    assert_eq!(at(&scene), None);
    let npc = scene.records.get_mut(&2).unwrap();
    npc.lookface -= 1;
    npc.kind = 26;
    assert_eq!(at(&scene), None);
}

impl Renderer {
    pub fn npc_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        if let Some(id) = self.terrain_target(&scene, point, true) {
            return Some(id);
        }
        let view = self.pick_view(scene.map)?;
        pick_npc(&self.picking.npcs, scene.npcs, view.point(point))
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
        if self.hover_actor != actor {
            sandbox_net::trace::line(format_args!("hover_actor={actor:?} cursor={cursor:?}"));
        }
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
        retain_ground(&mut self.picking.ground, &items);
        self.ground_items = items;
    }
    pub fn ground_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<Target> {
        pick_ground(
            &self.picking.ground,
            self.pick_view(scene.map)?.point(point),
        )
    }
    pub(super) fn draw_ground(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        objects: &mut Vec<WorldObject>,
        ground_labels: &mut Vec<(textures::TextureId, [f32; 2])>,
    ) -> Vec<GroundPick> {
        let mut picks = Vec::new();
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
            if let Some((texture_id, texture)) = self
                .texture(assets, path)
                .and_then(|id| self.textures.get(id).map(|t| (id, t)))
            {
                // Conquer.exe 0x493a94 centers both bitmap axes.
                let item_size = texture.size;
                let origin = [p[0] - item_size[0] * 0.5, p[1] - item_size[1] * 0.5];
                picks.push(GroundPick {
                    target: item.target(),
                    origin,
                    size: item_size,
                });
                let vertices = self.push_quad(origin, item_size, viewport);
                objects.push(WorldObject {
                    tile,
                    base: [1.0, 1.0],
                    scene_part: false,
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
            if (self.show_names || self.ground_hover == Some(item.identity))
                && let Some(name) = self.ground_names.get(&item.identity).cloned()
            {
                let texture = format!("@ground-name/{}", item.identity);
                if (self.labels.ground.get(&item.identity) != Some(&name)
                    || !self.textures.contains(&texture))
                    && let Ok(label) = crate::labels::ground_name_scaled(&name, self.scale)
                {
                    self.upload(&texture, label);
                    self.labels.ground.insert(item.identity, name);
                }
                if let Some(texture) = self.textures.id(&texture) {
                    // Conquer.exe 0x493a94 projects the item center and draws its
                    // ground name unscaled (`ShowStringEx`) after zoom.
                    let zoom = self.zoom.factor();
                    let anchor = clip(self.zoom_anchor, 0.0, viewport);
                    let gx = (anchor[0] + (p[0] - anchor[0]) * zoom - 128.0).round();
                    let gy = (anchor[1] + ((p[1] - 35.0) - anchor[1]) * zoom).round();
                    ground_labels.push((texture, [gx, gy]));
                }
            }
        }
        // Forget labels of items that are gone.
        let live: HashSet<u32> = items.iter().map(|(i, _)| i.identity).collect();
        let stale: Vec<u32> = self
            .labels
            .ground
            .keys()
            .filter(|id| !live.contains(id))
            .copied()
            .collect();
        for id in stale {
            self.labels.ground.remove(&id);
            self.textures.remove(&format!("@ground-name/{id}"));
        }
        self.ground_items = items;
        picks
    }
    pub(super) fn draw_npcs(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
        ground_draws: &mut Vec<Draw>,
    ) -> Result<Vec<NpcPick>> {
        let mut picks = Vec::with_capacity(scene.npcs.records.len());
        let camera = self.camera(scene.map, scene.player.position);
        let viewport = self.logical();
        let stale: Vec<_> = self
            .labels
            .npc
            .keys()
            .filter(|id| !scene.npcs.records.contains_key(id))
            .copied()
            .collect();
        for id in stale {
            self.labels.npc.remove(&id);
            self.textures.remove(&format!("@npc-label/{id}"));
        }
        let mut poses = FrameSamples::new();
        let mut attachments = FrameSamples::new();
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
            let Some(model) = scene.npcs.models.get(&(npc.lookface / 10)) else {
                if let Some(name) = scene.npcs.offline_label(npc) {
                    self.draw_npc_label(npc, name, ground, 0., overlays, &scene.npcs.actors)?;
                    let half = (name.chars().count() as f32 * 4.).min(128.);
                    picks.push(NpcPick {
                        id: npc.identity,
                        tile: [npc.x, npc.y],
                        lookface: npc.lookface,
                        kind: npc.kind,
                        bounds: [
                            ground[0] - half,
                            ground[1] - 18.,
                            ground[0] + half,
                            ground[1],
                        ],
                    });
                }
                continue;
            };
            let mut npc_draws = Vec::new();
            if npc.kind != 14
                && let Some((shadow_id, shadow)) = self.textures.get_by_name("@shadow")
            {
                let size = [shadow.size[0] * 1.4, shadow.size[1] * 1.4];
                let vertices = self.push_quad(
                    [ground[0] - size[0] * 0.5, ground[1] - size[1] * 0.5],
                    size,
                    viewport,
                );
                npc_draws.push(Draw {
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
            let blend = model.blend();
            let mut bounds = [
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ];
            let depth_write = model.asb == 5 && model.adb == 6;
            let facing = scene.npcs.facing(npc, model.fix_dir);
            let (motion_kind, motion_time) = scene.npcs.motion(npc.identity, time);
            for (part_index, part) in model.parts.iter().enumerate() {
                let Some(texture) = self.texture(assets, &part.texture) else {
                    continue;
                };
                let vertices = poses.sample(
                    (
                        npc.lookface / 10,
                        facing,
                        part_index,
                        motion_kind as u8,
                        (motion_time * 60.0).round() as u32,
                    ),
                    || model.vertices_for(part, motion_kind, motion_time, facing),
                    |v| v.len(),
                );
                let start = self.scratch.arena.len();
                for &index in part
                    .mesh
                    .opaque_indices
                    .iter()
                    .chain(&part.mesh.alpha_indices)
                {
                    let (p, uv) = vertices[index as usize];
                    let xy = [ground[0] + p[0], ground[1] + p[1]];
                    top = top.min(p[1]);
                    bounds[0] = bounds[0].min(xy[0]);
                    bounds[1] = bounds[1].min(xy[1]);
                    bounds[2] = bounds[2].max(xy[0]);
                    bounds[3] = bounds[3].max(xy[1]);
                    self.scratch.arena.push(Vertex {
                        brightness: 1.0,
                        position: clip(xy, (0.5 + p[2] * 0.0005).clamp(0.001, 0.999), viewport),
                        uv,
                        opacity: 1.0,
                    });
                }
                let end = self.scratch.arena.len();
                npc_draws.push(Draw {
                    texture,
                    vertices: start..end,
                    depth_test: true,
                    depth_write,
                    depth_group: npc.identity.into(),
                    scissor: None,
                    blend,
                });
            }
            if bounds.iter().all(|v| v.is_finite()) {
                picks.push(NpcPick {
                    id: npc.identity,
                    tile: [npc.x, npc.y],
                    lookface: npc.lookface,
                    kind: npc.kind,
                    bounds,
                });
            }
            if !model.effect_parts.is_empty() || !model.effect_particles.is_empty() {
                for batch in attachments.sample(
                    npc.lookface / 10,
                    || {
                        crate::world_effects::Model::sample_parts(
                            &model.effect_parts,
                            &model.effect_particles,
                            time,
                            true,
                        )
                    },
                    batch_vertices,
                ) {
                    let Some(texture) = self.texture(assets, &batch.texture) else {
                        continue;
                    };
                    let start = self.scratch.arena.len();
                    self.scratch
                        .arena
                        .extend(batch.vertices.iter().map(|&(p, uv, opacity)| Vertex {
                            brightness: 1.0,
                            position: clip(
                                [ground[0] + p[0], ground[1] + p[1]],
                                (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                viewport,
                            ),
                            uv,
                            opacity,
                        }));
                    let end = self.scratch.arena.len();
                    npc_draws.push(Draw {
                        texture,
                        vertices: start..end,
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
        Ok(picks)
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
        let fixed = npc_name_offset(npc.lookface, npc.kind, top, health.is_some());
        let height = if health.is_some() { 34. } else { 18. };
        let health_key;
        let cache_key = if let Some((hp, max)) = health {
            health_key = format!("{name}:{hp}/{max}");
            health_key.as_str()
        } else if fixed.is_some() {
            health_key = format!("fixed:{name}");
            health_key.as_str()
        } else {
            name
        };
        let label = format!("@npc-label/{}", npc.identity);
        if self
            .labels
            .npc
            .get(&npc.identity)
            .is_none_or(|previous| previous != cache_key)
        {
            let image = if let Some((hp, max)) = health {
                crate::labels::actor_name_scaled(
                    name,
                    hp.into(),
                    max,
                    [255, 255, 255],
                    self.scale,
                    false,
                )?
            } else {
                crate::labels::npc_name_scaled(name, self.scale, fixed.is_some())?
            };
            self.upload(&label, image);
            self.labels.npc.insert(npc.identity, cache_key.to_owned());
        }
        if top.is_finite()
            && let Some(texture) = self.textures.id(&label)
        {
            let vertices = self.push_quad(
                [
                    ground[0] - 128.0,
                    ground[1] + fixed.unwrap_or(if npc.kind == 14 { -88.0 } else { top - height }),
                ],
                [256.0, height],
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

        Ok(())
    }
}
