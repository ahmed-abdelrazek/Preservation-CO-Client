// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::weapon_effects::Blend;
use crate::{
    assets::{Assets, Result},
    character::Character,
    map::Map,
    movement::Pose,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use wgpu::util::DeviceExt;
use winit::window::Window;
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
    opacity: f32,
    brightness: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KoDisplay {
    pub normal: Option<u32>,
    pub active_xp: Option<(u32, bool)>,
    pub xp_bonus: Option<(u32, u32, std::time::Instant)>,
}
struct Draw {
    texture: String,
    vertices: Vec<Vertex>,
    depth_test: bool,
    depth_write: bool,
    depth_group: u64,
    scissor: Option<[u32; 4]>,
    blend: Blend,
}
struct WorldObject {
    tile: [f32; 2],
    base: [f32; 2],
    scene_part: bool,
    draws: Vec<Draw>,
    children: Vec<WorldObject>,
}
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub map: &'a Map,
    pub character: &'a Character,
    pub portrait_character: Option<&'a Character>,
    pub player: &'a Pose,
    pub npcs: &'a crate::npc::Scene,
}

struct Texture {
    texture: wgpu::Texture,
    bind: wgpu::BindGroup,
    size: [f32; 2],
    /// Renderer frame that last submitted or uploaded this texture.
    used: std::cell::Cell<u64>,
}
pub struct Renderer {
    map_effects: Vec<crate::world_effects::Instance>,
    ground_items: Vec<(sandbox_net::ground::Item, String)>,
    ground_hover: Option<u32>,
    hover_npc: Option<u32>,
    hover_actor: Option<u32>,
    ground_names: HashMap<u32, String>,
    ground_labels: HashMap<u32, String>,
    hud: Option<(u64, [f32; 4])>,
    hud_foreground: bool,
    hud_communication: bool,
    hud_tooltip: Option<[f32; 4]>,
    hud_drag: Option<(String, [f32; 4])>,
    tooltip_revision: Option<u64>,
    hud_item_use: Option<(usize, [f32; 4])>,
    hud_xp_bar: Option<([f32; 4], usize)>,
    /// Extra-time XP blocks: art frame and screen rectangles.
    hud_xp_blocks: Option<(usize, Vec<[f32; 4]>)>,
    hud_status: Vec<(String, [f32; 4])>,
    status_fit: HashMap<String, ([f32; 2], f32)>,
    portrait_rect: Option<[f32; 4]>,
    portrait_fit: Option<crate::paperdoll::Fit>,
    pub inspected_portrait: Option<(u32, [f32; 4])>,
    inspected_fit: Option<(sandbox_net::actors::Spawn, crate::paperdoll::Fit)>,
    equipment_revision: Option<u64>,
    equipment_slots: Vec<([f32; 4], usize, bool)>,
    equipment_started: Option<f32>,
    pub show_names: bool,
    pub full_shadow: bool,
    pub npc_overlay: bool,
    pub hero_level: u8,
    presented_view: Option<crate::scene_zoom::PresentedView>,
    presented_actors: Vec<actor_draws::ActorPick>,
    presented_ground: Vec<entities::GroundPick>,
    presented_npcs: Vec<entities::NpcPick>,
    presented_terrain: Vec<furniture::TerrainPick>,
    world_cursor: Option<[f32; 2]>,
    pub minimap_visible: bool,
    pub minimap_region: Option<String>,
    pub region_banner: Option<(String, std::time::Instant)>,
    pub autorun_effect: Option<(String, std::time::Instant, bool)>,
    pub camera_pan: [f32; 2],
    camera_shake: [f32; 2],
    pub ko_display: Option<KoDisplay>,
    speech: HashMap<String, (String, std::time::Instant, String, u64)>,
    speech_last: u64,
    hud_pigeon: Option<(std::time::Instant, [f32; 2])>,
    pub revive_started: Option<std::time::Instant>,
    pub weather: Option<sandbox_net::packet::Weather>,
    xp_pop: Option<(u32, std::time::Instant)>,
    stream: Option<crate::texture_stream::Stream>,
    warming: bool,
    warm_target: Option<wgpu::TextureView>,
    zoom: crate::scene_zoom::SceneZoom,
    zoom_anchor: [f32; 2],
    /// Windows display scale (physical pixels per logical unit). All layout, input and
    /// quads use logical units; only the surface, depth and scissors are physical.
    scale: f32,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    layout: wgpu::BindGroupLayout,
    sprites: wgpu::RenderPipeline,
    sprites_additive: wgpu::RenderPipeline,
    actor: wgpu::RenderPipeline,
    effect_alpha: wgpu::RenderPipeline,
    additive: wgpu::RenderPipeline,
    color_additive: wgpu::RenderPipeline,
    dest_additive: wgpu::RenderPipeline,
    alpha_dest: wgpu::RenderPipeline,
    inv_dest_inv_src: wgpu::RenderPipeline,
    npc_blends: [wgpu::RenderPipeline; crate::npc::BLENDS.len()],
    depth: wgpu::TextureView,
    vertex_buffer: wgpu::Buffer,
    vertex_capacity: u64,
    textures: HashMap<String, Texture>,
    linear_sampler: wgpu::Sampler,
    nearest_sampler: wgpu::Sampler,
    frame: u64,
    missing: HashSet<String>,
    minimap: Option<crate::minimap::Minimap>,
    minimap_map: Option<u32>,
    front_revision: Option<u64>,
    world_dialog_revision: Option<u64>,
    server_name: String,
    banner_scale: f32,
    npc_labels: HashMap<u32, String>,
    actor_labels: HashMap<u32, String>,
    combat_labels: HashSet<String>,
    overlay_effects_catalog: Option<(
        crate::weapon_effects::Catalog,
        sandbox_data::ini::IdPathCatalog,
    )>,
    overlay_effects: HashMap<String, Option<crate::character::CoolEffect>>,
    minimap_region_cached: Option<(String, [f32; 2])>,
}
struct CounterRunStyle {
    red: bool,
    tint: Option<(u8, [u8; 3])>,
    digit_h: f32,
    z_h: f32,
    spacing: f32,
}

struct CounterRun {
    items: Vec<(String, [f32; 2])>,
    total_w: f32,
}

fn prepare_counter_glyph(raw: &image::RgbaImage, tint: Option<(u8, [u8; 3])>) -> image::RgbaImage {
    let opaque = raw.pixels().all(|p| p[3] == 255);
    let keyed = image::RgbaImage::from_fn(raw.width(), raw.height(), |x, y| {
        let [r, g, b, a] = raw.get_pixel(x, y).0;
        let out_a = if opaque {
            let lum = f32::from(r.max(g).max(b)) / 255.0;
            (255.0 * lum.powf(0.65)).round().clamp(0.0, 255.0) as u8
        } else {
            a
        };
        match tint {
            None => image::Rgba([r, g, b, out_a]),
            Some((_, [tr, tg, tb])) => image::Rgba([
                ((u16::from(r) * u16::from(tr)) / 255) as u8,
                ((u16::from(g) * u16::from(tg)) / 255) as u8,
                ((u16::from(b) * u16::from(tb)) / 255) as u8,
                out_a,
            ]),
        }
    });
    crop_opaque(&keyed)
}

/// Removes outer transparent padding on both axes from CountB/CountR glyphs so visible
/// pixel heights, tight kerning and badge centering match the native 3D quad bounds.
pub(crate) fn crop_opaque(src: &image::RgbaImage) -> image::RgbaImage {
    let mut min_x = src.width();
    let mut max_x = 0_u32;
    let mut min_y = src.height();
    let mut max_y = 0_u32;
    for y in 0..src.height() {
        for x in 0..src.width() {
            if src.get_pixel(x, y)[3] > 16 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x > max_x || min_y > max_y {
        return src.clone();
    }
    let left = min_x.saturating_sub(1);
    let top = min_y.saturating_sub(1);
    let right = (max_x + 1).min(src.width().saturating_sub(1));
    let bottom = (max_y + 1).min(src.height().saturating_sub(1));
    image::imageops::crop_imm(src, left, top, right - left + 1, bottom - top + 1).to_image()
}

fn quality_frame(seconds: f32, count: usize) -> usize {
    // Native 0x465658: elapsed milliseconds / 100, then frame-count modulo.
    if count == 0 || !seconds.is_finite() || seconds < 0.0 {
        return 0;
    }
    (seconds * 10.0).floor() as usize % count
}
/// A scissor for a rectangle in logical units, in physical surface pixels.
fn scaled_scissor(rect: [f32; 4], scale: f32, physical: [u32; 2]) -> Option<[u32; 4]> {
    scissor_rect(rect.map(|v| v * scale), physical)
}
fn scissor_rect(rect: [f32; 4], viewport: [u32; 2]) -> Option<[u32; 4]> {
    if !rect.iter().all(|v| v.is_finite()) || rect[2] <= 0.0 || rect[3] <= 0.0 {
        return None;
    }
    let left = rect[0].floor().clamp(0.0, viewport[0] as f32) as u32;
    let top = rect[1].floor().clamp(0.0, viewport[1] as f32) as u32;
    let right = (rect[0] + rect[2]).ceil().clamp(0.0, viewport[0] as f32) as u32;
    let bottom = (rect[1] + rect[3]).ceil().clamp(0.0, viewport[1] as f32) as u32;
    (right > left && bottom > top).then_some([
        left,
        top,
        right.saturating_sub(left),
        bottom.saturating_sub(top),
    ])
}
fn trail_ribbon_vertices(
    trail: &[[f32; 2]],
    base_origin: [f32; 2],
    viewport: [f32; 2],
    head_half_width: f32,
) -> Vec<Vertex> {
    if trail.len() < 2 {
        return Vec::new();
    }
    let last = trail.len() - 1;
    let mut slices = Vec::with_capacity(trail.len());
    for (i, pt) in trail.iter().enumerate() {
        let delta = if i == 0 {
            [trail[0][0] - trail[1][0], trail[0][1] - trail[1][1]]
        } else if i == last {
            [trail[i - 1][0] - trail[i][0], trail[i - 1][1] - trail[i][1]]
        } else {
            [
                trail[i - 1][0] - trail[i + 1][0],
                trail[i - 1][1] - trail[i + 1][1],
            ]
        };
        let len = delta[0].hypot(delta[1]);
        let (tx, ty) = if len > 1e-4 {
            (delta[0] / len, delta[1] / len)
        } else {
            (0.0, -1.0)
        };
        let frac = i as f32 / last as f32;
        let hw = head_half_width * (1.0 - 0.85 * frac).max(0.12);
        let nx = -ty * hw;
        let ny = tx * hw;
        let cx = base_origin[0] + pt[0];
        let cy = base_origin[1] + pt[1];
        let u = 0.95 * (1.0 - frac);
        let center_opacity = 0.72 * (1.0 - frac).powf(1.35);
        slices.push((
            Vertex {
                brightness: 1.0,
                position: clip([cx + nx, cy + ny], 0.5, viewport),
                uv: [u, 0.0],
                opacity: 0.0,
            },
            Vertex {
                brightness: 1.0,
                position: clip([cx, cy], 0.5, viewport),
                uv: [u, 0.5],
                opacity: center_opacity,
            },
            Vertex {
                brightness: 1.0,
                position: clip([cx - nx, cy - ny], 0.5, viewport),
                uv: [u, 1.0],
                opacity: 0.0,
            },
        ));
    }
    let mut vertices = Vec::with_capacity(last * 12);
    for pair in slices.windows(2) {
        let (a_l, a_c, a_r) = pair[0];
        let (b_l, b_c, b_r) = pair[1];
        vertices.extend([a_l, a_c, b_l, b_l, a_c, b_c, a_c, a_r, b_c, b_c, a_r, b_r]);
    }
    vertices
}
fn depth_passes(groups: impl Iterator<Item = Option<u64>>) -> Vec<std::ops::Range<usize>> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut length = 0;
    let mut current = None;
    for (index, group) in groups.enumerate() {
        if let Some(actor) = group {
            if current.is_some_and(|previous| previous != actor) {
                result.push(start..index);
                start = index;
            }
            current = Some(actor);
        }
        length = index + 1;
    }
    result.push(start..length);
    result
}
/// Native `Conquer.exe 0x4908a3` (`InMyBase`) footprint test for `C2DMapTerrainObjPart`.
fn in_scene_part_base(part: &WorldObject, tile: [f32; 2]) -> bool {
    let x = tile[0].round();
    let y = tile[1].round();
    x > part.tile[0] - part.base[0]
        && x <= part.tile[0]
        && y > part.tile[1] - part.base[1]
        && y <= part.tile[1]
}
fn order_world_objects(mut objects: Vec<WorldObject>) -> Vec<WorldObject> {
    objects.sort_by(|a, b| (a.tile[0] + a.tile[1]).total_cmp(&(b.tile[0] + b.tile[1])));
    let mut scene_parts = Vec::new();
    let mut others = Vec::new();
    for object in objects {
        if object.scene_part {
            scene_parts.push(object);
        } else {
            others.push(object);
        }
    }
    let mut ordered = Vec::with_capacity(scene_parts.len() + others.len());
    for part in scene_parts {
        insert_world_object(&mut ordered, part);
    }
    for object in others {
        if let Some(host) = ordered
            .iter_mut()
            .rfind(|part| part.scene_part && in_scene_part_base(part, object.tile))
        {
            insert_world_object(&mut host.children, object);
        } else {
            insert_world_object(&mut ordered, object);
        }
    }
    ordered
}
/// Inserts `new` into isometric painter order (`Conquer.exe 0x48b224` / `0x4818f4`).
fn insert_world_object(ordered: &mut Vec<WorldObject>, new: WorldObject) {
    let [nx, ny] = new.tile;
    let [nw, nh] = new.base;
    let new_sum = nx + ny;
    let mut after_idx: Option<usize> = None;

    for idx in 0..ordered.len() {
        let [ox, oy] = ordered[idx].tile;
        let [ow, oh] = ordered[idx].base;
        let old_sum = ox + oy;
        let x_overlap = (nx - nw + 1.0) <= ox && (ox - ow + 1.0) <= nx;
        let y_overlap = (ny - nh + 1.0) <= oy && (oy - oh + 1.0) <= ny;

        let behind = if x_overlap {
            Some(ny < oy)
        } else if y_overlap {
            Some(nx < ox)
        } else {
            None
        };

        if let Some(is_behind) = behind {
            if is_behind {
                let mut pos = idx;
                while let Some(prev) = pos.checked_sub(1) {
                    if after_idx.is_some_and(|after| prev <= after) {
                        break;
                    }
                    let cur_sum = ordered[prev].tile[0] + ordered[prev].tile[1];
                    if cur_sum != old_sum && cur_sum <= new_sum {
                        break;
                    }
                    pos = prev;
                }
                ordered.insert(pos, new);
                return;
            }
            let mut after = idx;
            while after + 1 < ordered.len() {
                let cur_sum = ordered[after + 1].tile[0] + ordered[after + 1].tile[1];
                if cur_sum != old_sum && new_sum <= cur_sum {
                    break;
                }
                after += 1;
            }
            after_idx = Some(after);
        }
    }

    if let Some(after) = after_idx {
        ordered.insert(after + 1, new);
        return;
    }
    let pos = ordered
        .iter()
        .position(|o| new_sum < o.tile[0] + o.tile[1])
        .unwrap_or(ordered.len());
    ordered.insert(pos, new);
}
fn clip(p: [f32; 2], z: f32, viewport: [f32; 2]) -> [f32; 3] {
    [
        p[0] / viewport[0] * 2.0 - 1.0,
        1.0 - p[1] / viewport[1] * 2.0,
        z,
    ]
}
fn quad(p: [f32; 2], size: [f32; 2], viewport: [f32; 2]) -> Vec<Vertex> {
    let points = [
        ([p[0], p[1]], [0.0, 0.0]),
        ([p[0] + size[0], p[1]], [1.0, 0.0]),
        ([p[0] + size[0], p[1] + size[1]], [1.0, 1.0]),
        ([p[0], p[1] + size[1]], [0.0, 1.0]),
    ];
    [0, 1, 2, 0, 2, 3]
        .map(|i| Vertex {
            brightness: 1.0,
            position: clip(points[i].0, 0.9, viewport),
            uv: points[i].1,
            opacity: 1.0,
        })
        .to_vec()
}
fn depth(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}

/// A render call samples one time. Instances can reuse local vertices
/// before translation, without sharing their draw order or depth buffers.
struct FrameSamples<K, V> {
    entries: HashMap<K, Vec<V>>,
    remaining: usize,
    scratch: Vec<V>,
}
impl<K: Eq + std::hash::Hash, V> FrameSamples<K, V> {
    fn new() -> Self {
        Self {
            entries: HashMap::new(),
            remaining: 65_536,
            scratch: Vec::new(),
        }
    }
    fn sample(
        &mut self,
        key: K,
        build: impl FnOnce() -> Vec<V>,
        vertices: impl FnOnce(&[V]) -> usize,
    ) -> &[V] {
        match self.entries.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let data = build();
                let cost = vertices(&data).max(1);
                if cost > self.remaining {
                    self.scratch = data;
                    &self.scratch
                } else {
                    self.remaining -= cost;
                    entry.insert(data)
                }
            }
        }
    }
}
fn batch_vertices(batches: &[crate::paperdoll::Batch]) -> usize {
    batches.iter().map(|b| b.vertices.len()).sum()
}

mod actor_draws;
mod combat_draws;
mod counters;
mod entities;
mod frame;
mod furniture;
mod interface;
mod overlays;
pub(crate) mod player_labels;
mod presentation;
mod resources;
mod setup;
mod shadows;
mod speech;

#[cfg(test)]
#[path = "../tests/renderer_actor_depth.rs"]
mod actor_depth_tests;
#[cfg(test)]
#[path = "../tests/renderer.rs"]
mod tests;
