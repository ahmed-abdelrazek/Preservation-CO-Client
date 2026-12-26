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
    texture: textures::TextureId,
    vertices: std::ops::Range<usize>,
    depth_test: bool,
    depth_write: bool,
    depth_group: u64,
    scissor: Option<[u32; 4]>,
    blend: Blend,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum PipelineKey {
    Sprites,
    SpritesAdditive,
    Actor,
    EffectAlpha,
    Additive,
    ColorAdditive,
    DestAdditive,
    AlphaDest,
    InvDestInvSrc,
    Npc(usize),
}
impl PipelineKey {
    fn for_draw(depth_test: bool, depth_write: bool, blend: Blend) -> Self {
        match (depth_test, depth_write, blend) {
            (false, _, Blend::Additive) => Self::SpritesAdditive,
            (false, _, _) => Self::Sprites,
            (true, true, Blend::Alpha) => Self::Actor,
            (true, false, Blend::Alpha) => Self::EffectAlpha,
            (true, _, Blend::Additive) => Self::Additive,
            (true, _, Blend::ColorAdditive) => Self::ColorAdditive,
            (true, _, Blend::DestAdditive) => Self::DestAdditive,
            (true, _, Blend::AlphaDest) => Self::AlphaDest,
            (true, _, Blend::InvDestInvSrc) => Self::InvDestInvSrc,
            (true, _, Blend::Npc(index)) => Self::Npc(index),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct BatchKey {
    pipeline: PipelineKey,
    texture: textures::TextureId,
    scissor: [u32; 4],
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct DrawBatch {
    key: BatchKey,
    vertices: std::ops::Range<u32>,
}
/// Coalesces consecutive draws that share pipeline, texture, scissor, and
/// contiguous vertex ranges without reordering any draw calls.
fn plan_batches_into(
    draws: &[Draw],
    ranges: &[std::ops::Range<u32>],
    full_scissor: [u32; 4],
    out: &mut Vec<DrawBatch>,
) {
    out.clear();
    for (draw, range) in draws.iter().zip(ranges) {
        let key = BatchKey {
            pipeline: PipelineKey::for_draw(draw.depth_test, draw.depth_write, draw.blend),
            texture: draw.texture,
            scissor: draw.scissor.unwrap_or(full_scissor),
        };
        if let Some(last) = out.last_mut()
            && last.key == key
            && last.vertices.end == range.start
        {
            last.vertices.end = range.end;
        } else {
            out.push(DrawBatch {
                key,
                vertices: range.clone(),
            });
        }
    }
}

#[cfg(test)]
fn plan_batches(
    draws: &[Draw],
    ranges: &[std::ops::Range<u32>],
    full_scissor: [u32; 4],
) -> Vec<DrawBatch> {
    let mut batches = Vec::with_capacity(draws.len());
    plan_batches_into(draws, ranges, full_scissor, &mut batches);
    batches
}

/// Groups map puzzle tile draws by `TextureId` so `plan_batches_into` can merge
/// repeated terrain tiles without disturbing parallax or floor-NPC layers.
fn sort_ground_tiles(tiles: &mut [Draw]) {
    tiles.sort_unstable_by_key(|draw| draw.texture.0);
}

#[derive(Default)]
struct PickingState {
    hero_idle: Option<actor_draws::IdleClock>,
    view: Option<crate::scene_zoom::PresentedView>,
    actors: Vec<actor_draws::ActorPick>,
    ground: Vec<entities::GroundPick>,
    npcs: Vec<entities::NpcPick>,
    terrain: Vec<furniture::TerrainPick>,
}
impl PickingState {
    fn clear(&mut self) {
        self.hero_idle = None;
        self.view = None;
        self.actors.clear();
        self.ground.clear();
        self.npcs.clear();
        self.terrain.clear();
    }
    fn clear_view(&mut self) {
        self.view = None;
    }
}
#[derive(Default)]
struct LabelCache {
    comparison: Option<player_labels::Comparison>,
    npc: HashMap<u32, String>,
    actor: HashMap<u32, String>,
    ground: HashMap<u32, String>,
    combat: HashSet<String>,
}
impl LabelCache {
    fn clear(&mut self) {
        self.comparison = None;
        self.npc.clear();
        self.actor.clear();
        self.ground.clear();
        self.combat.clear();
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RenderStats {
    pub passes: usize,
    pub batches: usize,
    pub draws: usize,
    pub vertices: u32,
    pub resident_textures: usize,
    pub resident_texture_bytes: u64,
}
#[derive(Default)]
struct FrameScratch {
    arena: Vec<Vertex>,
    draws: Vec<Draw>,
    ranges: Vec<std::ops::Range<u32>>,
    batches: Vec<DrawBatch>,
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
    bytes: u64,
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
    hud: Option<(u64, [f32; 4])>,
    hud_foreground: bool,
    hud_notices: Option<(Arc<image::RgbaImage>, f32)>,
    hud_gm_notice: Option<(Arc<image::RgbaImage>, [f32; 2])>,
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
    hero_name_color: [u8; 3],
    pub hero_power: Option<u32>,
    picking: PickingState,
    /// Weapon action effects playing on the local player and on other roles.
    hero_flashes: crate::character::flashes::Playing,
    flashes: HashMap<u32, crate::character::flashes::Playing>,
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
    pub form_countdown: Option<(std::time::Instant, std::time::Duration)>,
    /// The latest weather frame, and the art it draws from.
    pub weather: Vec<crate::weather::Shape>,
    weather_art: Option<crate::weather::Art>,
    pub fireworks: Vec<crate::fireworks::Sprite>,
    xp_pop: Option<(u32, std::time::Instant)>,
    stream: Option<crate::texture_stream::Stream>,
    warming: bool,
    warm_target: Option<wgpu::TextureView>,
    screenshot: screenshot::State,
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
    textures: textures::TextureStore<Texture>,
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
    labels: LabelCache,
    overlay_effects_catalog: Option<(
        crate::weapon_effects::Catalog,
        sandbox_data::ini::IdPathCatalog,
    )>,
    overlay_effects: HashMap<String, Option<crate::character::CoolEffect>>,
    minimap_region_cached: Option<(String, [f32; 2])>,
    scratch: FrameScratch,
    last_stats: RenderStats,
}
struct CounterRunStyle {
    red: bool,
    tint: Option<(u8, [u8; 3])>,
    digit_h: f32,
    z_h: f32,
    spacing: f32,
}

struct CounterRun {
    items: Vec<(textures::TextureId, [f32; 2], bool)>,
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
fn push_trail_ribbon_vertices(
    arena: &mut Vec<Vertex>,
    trail: &[[f32; 2]],
    base_origin: [f32; 2],
    viewport: [f32; 2],
    head_half_width: f32,
) -> std::ops::Range<usize> {
    let start = arena.len();
    if trail.len() < 2 {
        return start..start;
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
    arena.reserve(last * 12);
    for pair in slices.windows(2) {
        let (a_l, a_c, a_r) = pair[0];
        let (b_l, b_c, b_r) = pair[1];
        arena.extend([a_l, a_c, b_l, b_l, a_c, b_c, a_c, a_r, b_c, b_c, a_r, b_r]);
    }
    start..arena.len()
}
#[cfg(test)]
fn trail_ribbon_vertices(
    trail: &[[f32; 2]],
    base_origin: [f32; 2],
    viewport: [f32; 2],
    head_half_width: f32,
) -> Vec<Vertex> {
    let mut arena = Vec::new();
    push_trail_ribbon_vertices(&mut arena, trail, base_origin, viewport, head_half_width);
    arena
}
const MAX_DEPTH_SLICES_PER_PASS: usize = 128;

#[derive(Clone, Debug, Eq, PartialEq)]
struct DepthPassPlan {
    draws: std::ops::Range<usize>,
    slices: Vec<(std::ops::Range<usize>, usize)>,
    slice_count: usize,
}

/// Packs consecutive depth-tested actor/effect groups into one `RenderPass` using
/// non-overlapping Z slices (`MAX_DEPTH_SLICES_PER_PASS`), splitting into a fresh
/// pass only when the slice budget is exhausted.
fn plan_depth_passes(
    groups: impl Iterator<Item = Option<u64>>,
    max_slices: usize,
) -> Vec<DepthPassPlan> {
    let max_slices = max_slices.max(1);
    let mut result = Vec::new();
    let mut pass_start = 0;
    let mut length = 0;
    let mut current_group: Option<u64> = None;
    let mut current_ordinal = 0usize;
    let mut slice_count = 0usize;
    let mut open_slice: Option<(usize, usize)> = None;
    let mut slices = Vec::new();

    for (index, group) in groups.enumerate() {
        match group {
            Some(actor) => {
                if current_group == Some(actor) {
                    if open_slice.is_none() {
                        open_slice = Some((index, current_ordinal));
                    }
                } else {
                    if let Some((start, ordinal)) = open_slice.take() {
                        slices.push((start..index, ordinal));
                    }
                    if slice_count >= max_slices {
                        result.push(DepthPassPlan {
                            draws: pass_start..index,
                            slices: std::mem::take(&mut slices),
                            slice_count,
                        });
                        pass_start = index;
                        slice_count = 0;
                    }
                    current_group = Some(actor);
                    current_ordinal = slice_count;
                    slice_count += 1;
                    open_slice = Some((index, current_ordinal));
                }
            }
            None => {
                if let Some((start, ordinal)) = open_slice.take() {
                    slices.push((start..index, ordinal));
                }
            }
        }
        length = index + 1;
    }
    if let Some((start, ordinal)) = open_slice.take() {
        slices.push((start..length, ordinal));
    }
    result.push(DepthPassPlan {
        draws: pass_start..length,
        slices,
        slice_count,
    });
    result
}

/// Maps local mesh depth `z` in `[0, 1]` into a back-to-front disjoint Z slice
/// so earlier painter-ordered actors (`group_ordinal = 0`) sit behind later ones.
fn remap_slice_z(z: f32, group_ordinal: usize, slice_count: usize) -> f32 {
    if slice_count <= 1 {
        return z;
    }
    let width = 1.0 / slice_count as f32;
    let margin = width * 0.01;
    let span = width - 2.0 * margin;
    let back = (slice_count - 1 - group_ordinal) as f32;
    let lo = back * width + margin;
    lo + z.clamp(0.0, 1.0) * span
}

#[cfg(test)]
fn depth_passes(groups: impl Iterator<Item = Option<u64>>) -> Vec<std::ops::Range<usize>> {
    plan_depth_passes(groups, 1)
        .into_iter()
        .map(|plan| plan.draws)
        .collect()
}
/// Native `Conquer.exe 0x4908a3` (`InMyBase`) footprint test for `C2DMapTerrainObjPart`.
fn in_scene_part_base(part: &WorldObject, [x, y]: [f32; 2]) -> bool {
    x > part.tile[0] - part.base[0]
        && x <= part.tile[0]
        && y > part.tile[1] - part.base[1]
        && y <= part.tile[1]
}
fn order_world_objects(mut objects: Vec<WorldObject>) -> Vec<WorldObject> {
    // The native layer compares integer cells. The vertices already contain
    // the continuous pose, so rounding the sort key cannot snap movement.
    for object in &mut objects {
        object.tile = object.tile.map(f32::round);
    }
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
            .find(|part| part.scene_part && in_scene_part_base(part, object.tile))
        {
            // 0x49070d stops at the first child in front, without the
            // interactive layer's adjustment for adjacent equal-depth runs.
            let index = host
                .children
                .iter()
                .position(|child| {
                    footprint_behind(&object, child).unwrap_or_else(|| {
                        object.tile[0] + object.tile[1] < child.tile[0] + child.tile[1]
                    })
                })
                .unwrap_or(host.children.len());
            host.children.insert(index, object);
        } else {
            insert_world_object(&mut ordered, object);
        }
    }
    ordered
}
fn footprint_behind(new: &WorldObject, old: &WorldObject) -> Option<bool> {
    let [nx, ny] = new.tile;
    let [nw, nh] = new.base;
    let [ox, oy] = old.tile;
    let [ow, oh] = old.base;
    if nx - nw + 1. <= ox && ox - ow + 1. <= nx {
        Some(ny < oy)
    } else if ny - nh + 1. <= oy && oy - oh + 1. <= ny {
        Some(nx < ox)
    } else {
        None
    }
}

/// Inserts `new` into isometric painter order (`Conquer.exe 0x48b224` / `0x4818f4`).
fn insert_world_object(ordered: &mut Vec<WorldObject>, new: WorldObject) {
    let new_sum = new.tile[0] + new.tile[1];
    // Only the final lower bound survives. Scan its run once, even if
    // hundreds of actors and effects occupy the same cell.
    let after_run = |idx: usize| {
        let old_sum = ordered[idx].tile[0] + ordered[idx].tile[1];
        let mut after = idx;
        while after + 1 < ordered.len() {
            let cur_sum = ordered[after + 1].tile[0] + ordered[after + 1].tile[1];
            if cur_sum != old_sum && new_sum <= cur_sum {
                break;
            }
            after += 1;
        }
        after
    };
    let mut last_overlap = None;
    for (idx, old) in ordered.iter().enumerate() {
        if let Some(is_behind) = footprint_behind(&new, old) {
            if is_behind {
                let old_sum = old.tile[0] + old.tile[1];
                let after_idx = last_overlap.map(after_run);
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
            last_overlap = Some(idx);
        }
    }

    if let Some(after) = last_overlap.map(after_run) {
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
fn push_quad_into(
    arena: &mut Vec<Vertex>,
    p: [f32; 2],
    size: [f32; 2],
    viewport: [f32; 2],
) -> std::ops::Range<usize> {
    let start = arena.len();
    let points = [
        ([p[0], p[1]], [0.0, 0.0]),
        ([p[0] + size[0], p[1]], [1.0, 0.0]),
        ([p[0] + size[0], p[1] + size[1]], [1.0, 1.0]),
        ([p[0], p[1] + size[1]], [0.0, 1.0]),
    ];
    arena.extend([0, 1, 2, 0, 2, 3].map(|i| Vertex {
        brightness: 1.0,
        position: clip(points[i].0, 0.9, viewport),
        uv: points[i].1,
        opacity: 1.0,
    }));
    start..arena.len()
}
#[cfg(test)]
fn quad(p: [f32; 2], size: [f32; 2], viewport: [f32; 2]) -> Vec<Vertex> {
    let mut arena = Vec::new();
    push_quad_into(&mut arena, p, size, viewport);
    arena
}
impl Renderer {
    pub fn last_stats(&self) -> RenderStats {
        self.last_stats
    }
    fn push_quad(
        &mut self,
        p: [f32; 2],
        size: [f32; 2],
        viewport: [f32; 2],
    ) -> std::ops::Range<usize> {
        push_quad_into(&mut self.scratch.arena, p, size, viewport)
    }
    fn push_quad_with(
        &mut self,
        p: [f32; 2],
        size: [f32; 2],
        viewport: [f32; 2],
        mut edit: impl FnMut(&mut Vertex),
    ) -> std::ops::Range<usize> {
        let range = push_quad_into(&mut self.scratch.arena, p, size, viewport);
        for vertex in &mut self.scratch.arena[range.clone()] {
            edit(vertex);
        }
        range
    }
    fn push_vertices(&mut self, iter: impl IntoIterator<Item = Vertex>) -> std::ops::Range<usize> {
        let start = self.scratch.arena.len();
        self.scratch.arena.extend(iter);
        start..self.scratch.arena.len()
    }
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
mod screenshot;
mod setup;
mod shadows;
mod speech;
mod textures;

#[cfg(test)]
#[path = "../tests/renderer_actor_depth.rs"]
mod actor_depth_tests;
#[cfg(test)]
#[path = "../tests/renderer.rs"]
mod tests;
