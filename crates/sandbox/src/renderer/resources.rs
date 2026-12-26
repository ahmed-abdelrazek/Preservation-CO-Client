use super::*;
const PERIODIC_TRIM_INTERVAL: u64 = 300;
const PERIODIC_TRIM_AGE: u64 = 1800;
const PERIODIC_TRIM_MIN_BYTES: u64 = 192 * 1024 * 1024;

pub(super) fn texture_format(path: &str) -> wgpu::TextureFormat {
    // Bless (9876) stores additive light in RGB. Decoding these already
    // dim weights as sRGB before Src/Dst multiplication loses the aura.
    const AURA: &str = "c3/effect/LuckDiffuse/";
    if let Some((dir, file)) = path.split_at_checked(AURA.len())
        && dir.eq_ignore_ascii_case(AURA)
        && matches!(file.as_bytes(), [b'1'..=b'5', ..])
        && file[1..].eq_ignore_ascii_case(".dds")
    {
        return wgpu::TextureFormat::Rgba8Unorm;
    }
    wgpu::TextureFormat::Rgba8UnormSrgb
}

pub(super) fn use_nearest_sampler(path: &str) -> bool {
    // Creature nameplates include a four-pixel HP track, and 2D ground
    // sprites/tiles/labels match Conquer.exe POINT filtering (`Sprite_Prepare` /
    // `Font_Prepare` in `C3_CORE_DLL.dll`) so scene zoom stays crisp.
    matches!(path, "@label" | "@label-hover" | "@build")
        || path.starts_with("@ground-name/")
        || path
            .get(..9)
            .is_some_and(|p| p.eq_ignore_ascii_case("data/map/"))
        || path
            .get(..17)
            .is_some_and(|p| p.eq_ignore_ascii_case("data/mapitemicon/"))
        || path
            .strip_prefix("@actor-label/")
            .and_then(|id| id.parse::<u32>().ok())
            .is_some_and(|id| id < 1_000_000)
}

pub(super) fn is_pinned_texture(path: &str) -> bool {
    path.starts_with('@') && !path.starts_with("@weather/")
}

pub(super) fn should_periodic_trim(frame: u64, resident_bytes: u64) -> bool {
    frame > PERIODIC_TRIM_AGE
        && frame.is_multiple_of(PERIODIC_TRIM_INTERVAL)
        && resident_bytes > PERIODIC_TRIM_MIN_BYTES
}
impl Renderer {
    pub(super) fn texture(
        &mut self,
        assets: &mut Assets,
        path: &str,
    ) -> Option<textures::TextureId> {
        if let Some(id) = self.textures.id(path) {
            return Some(id);
        }
        if self.missing.contains(path) {
            return None;
        }
        if let Some(stream) = &mut self.stream {
            stream.request(path);
            return None;
        }
        let image = match assets.image(path) {
            Ok(image) => image,
            Err(error) => {
                eprintln!("Skipped texture {path}: {error}");
                self.missing.insert(path.to_owned());
                return None;
            }
        };
        self.upload(path, image)
    }
    pub fn prepare_texture(&mut self, path: &str, image: Option<image::RgbaImage>) {
        if self.textures.contains(path) {
            return;
        }
        if let Some(image) = image {
            self.upload(path, image);
        } else {
            self.missing.insert(path.to_owned());
        }
    }
    pub fn assets_ready(&self) -> bool {
        self.stream.as_ref().is_none_or(|stream| stream.idle())
    }
    pub fn prepared_paths(&self) -> HashSet<String> {
        self.textures
            .keys()
            .filter(|p| !p.starts_with('@'))
            .map(str::to_owned)
            .collect()
    }
    pub fn set_map_effects(&mut self, effects: Vec<crate::world_effects::Instance>) {
        self.camera_pan = [0.; 2];
        self.camera_shake = [0.; 2];
        self.picking.clear();
        self.map_effects = effects;
    }
    pub fn set_hud(
        &mut self,
        layers: crate::world_ui::GpuLayers<'_>,
        rect: [f32; 4],
        portrait: Option<[f32; 4]>,
    ) {
        let crate::world_ui::GpuLayers {
            notices,
            gm_notice,
            xp_bar,
            xp_blocks: (block_art, blocks),
            image,
            foreground,
            communication,
            tooltip,
            drag,
            revision,
            equipment,
            status_effects,
            item_use: (use_frames, activation),
        } = layers;
        self.hud_notices = notices.map(|strip| {
            if self
                .hud_notices
                .as_ref()
                .is_none_or(|(old, _)| !Arc::ptr_eq(old, strip))
            {
                self.upload("@hud-notices", strip.as_ref());
            }
            (
                Arc::clone(strip),
                rect[3] * strip.height() as f32 / image.height() as f32,
            )
        });
        self.hud_gm_notice = gm_notice.map(|(strip, y)| {
            if self
                .hud_gm_notice
                .as_ref()
                .is_none_or(|(old, _)| !Arc::ptr_eq(old, strip))
            {
                self.upload("@hud-gm-notice", strip.as_ref());
            }
            (
                Arc::clone(strip),
                [
                    rect[1] + y * rect[3] / image.height() as f32,
                    rect[3] * strip.height() as f32 / image.height() as f32,
                ],
            )
        });
        self.hud_status = status_effects
            .into_iter()
            .map(|(name, r)| {
                (
                    name,
                    [
                        rect[0] + r[0] * rect[2] / image.width() as f32,
                        rect[1] + r[1] * rect[3] / image.height() as f32,
                        r[2] * rect[2] / image.width() as f32,
                        r[3] * rect[3] / image.height() as f32,
                    ],
                )
            })
            .collect();
        if xp_bar.is_some() && !self.textures.contains("@xp-bar") {
            let palette = image::RgbaImage::from_fn(511, 1, |x, _| {
                image::Rgba(crate::xp_timer::palette(x as usize))
            });
            self.upload("@xp-bar", palette);
        }
        self.hud_xp_bar = xp_bar.map(|(r, index)| {
            (
                [
                    rect[0] + r[0] * rect[2] / image.width() as f32,
                    rect[1] + r[1] * rect[3] / image.height() as f32,
                    r[2] * rect[2] / image.width() as f32,
                    r[3] * rect[3] / image.height() as f32,
                ],
                index,
            )
        });
        if !block_art.is_empty() && !self.textures.contains("@xp-block/0") {
            for (frame, art) in block_art.iter().enumerate() {
                self.upload(&format!("@xp-block/{frame}"), art);
            }
        }
        self.hud_xp_blocks = blocks.and_then(|(frame, positions)| {
            let art = block_art.get(frame)?;
            let (w, h) = (art.width() as f32, art.height() as f32);
            Some((
                frame,
                positions
                    .into_iter()
                    .map(|p| {
                        [
                            rect[0] + p[0] * rect[2] / image.width() as f32,
                            rect[1] + p[1] * rect[3] / image.height() as f32,
                            w * rect[2] / image.width() as f32,
                            h * rect[3] / image.height() as f32,
                        ]
                    })
                    .collect(),
            ))
        });
        if !self.textures.contains("@item-use/0") {
            for (frame, image) in use_frames.iter().enumerate() {
                self.upload(&format!("@item-use/{frame}"), image);
            }
        }
        self.hud_item_use = activation.map(|(frame, r)| {
            (
                frame,
                [
                    rect[0] + r[0] * rect[2] / image.width() as f32,
                    rect[1] + r[1] * rect[3] / image.height() as f32,
                    r[2] * rect[2] / image.width() as f32,
                    r[3] * rect[3] / image.height() as f32,
                ],
            )
        });
        if let Some((slots, slot_revision)) = equipment {
            if self.equipment_revision != Some(slot_revision) {
                for (i, slot) in slots.iter().enumerate() {
                    for (frame, image) in slot.frames.iter().enumerate() {
                        self.upload(&format!("@equipment-slot/{i}/{frame}"), image);
                    }
                }
                self.equipment_revision = Some(slot_revision);
                self.equipment_started = None;
            }
            self.equipment_slots = slots
                .iter()
                .map(|slot| {
                    (
                        [
                            rect[0]
                                + (slot.rect[0]
                                    + if !slot.modal && slot.rect[0] >= 754.0 {
                                        image.width().saturating_sub(1024) as f32
                                    } else {
                                        0.0
                                    })
                                    * rect[2]
                                    / image.width() as f32,
                            rect[1] + slot.rect[1] * rect[3] / image.height() as f32,
                            slot.rect[2] * rect[2] / image.width() as f32,
                            slot.rect[3] * rect[3] / image.height() as f32,
                        ],
                        slot.frames.len(),
                        slot.modal,
                    )
                })
                .collect();
        } else {
            self.equipment_slots.clear();
            self.equipment_started = None;
        }
        if self.hud.is_none_or(|(previous, _)| previous != revision) {
            self.upload("@hud", image);
            if let Some(image) = communication {
                self.upload("@hud-communication", image);
            } else if self.hud_communication {
                self.textures.remove("@hud-communication");
            }
            if let Some(image) = foreground {
                self.upload("@hud-foreground", image);
            }
        }
        self.hud_foreground = foreground.is_some();
        self.hud_communication = communication.is_some();
        // Pointer-following layers: `revision` covers the tooltip image, and
        // only their position changes per pointer move.
        let to_screen = |origin: [f32; 2], size: [u32; 2]| {
            [
                rect[0] + origin[0] * rect[2] / image.width() as f32,
                rect[1] + origin[1] * rect[3] / image.height() as f32,
                size[0] as f32 * rect[2] / image.width() as f32,
                size[1] as f32 * rect[3] / image.height() as f32,
            ]
        };
        if let Some((tip, origin)) = tooltip {
            if self.tooltip_revision != Some(revision) {
                self.upload("@hud-tooltip", tip);
                self.tooltip_revision = Some(revision);
            }
            self.hud_tooltip = Some(to_screen(origin, [tip.width(), tip.height()]));
        } else {
            self.tooltip_revision = None;
            self.hud_tooltip = None;
        }
        self.hud_drag = match drag {
            Some((key, art, origin)) => {
                if !self.textures.contains(&key) {
                    self.upload(&key, art);
                }
                Some((key, to_screen(origin, [art.width(), art.height()])))
            }
            None => None,
        };
        self.portrait_rect = portrait;
        self.hud = Some((revision, rect));
    }
    pub fn prepare_minimap(&mut self, map: u32, minimap: Option<crate::minimap::Minimap>) {
        if let Some(minimap) = &minimap {
            for (key, image) in &minimap.images {
                self.upload(key, image);
            }
        }
        self.minimap_map = Some(map);
        self.minimap = minimap;
    }
    pub fn stop_streaming(&mut self) {
        self.stream = None;
    }
    pub fn poll_gpu(&self) -> Result<()> {
        self.device
            .poll(wgpu::PollType::Poll)
            .map_err(|error| format!("GPU warm-up poll failed: {error:?}"))?;
        Ok(())
    }
    pub fn gpu_fence(&self) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        let fence = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let callback = fence.clone();
        self.queue.on_submitted_work_done(move || {
            callback.store(true, std::sync::atomic::Ordering::Release)
        });
        fence
    }
    pub fn warm_scene(&mut self, assets: &mut Assets, scene: Scene<'_>, time: f32) -> Result<()> {
        if self.warm_target.is_none() {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("world-warmup"),
                size: wgpu::Extent3d {
                    width: self.config.width,
                    height: self.config.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.config.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            self.warm_target = Some(texture.create_view(&Default::default()));
        }
        self.warming = true;
        let result = self.draw(assets, scene, time, None);
        self.warming = false;
        result.map(|_| ())
    }
    pub fn enable_streaming(&mut self, assets: Assets) -> std::io::Result<()> {
        self.stream = Some(crate::texture_stream::Stream::start(assets)?);
        Ok(())
    }
    pub(super) fn upload(
        &mut self,
        path: &str,
        image: impl std::borrow::Borrow<image::RgbaImage>,
    ) -> Option<textures::TextureId> {
        let image: &image::RgbaImage = image.borrow();
        if image.width() > self.device.limits().max_texture_dimension_2d
            || image.height() > self.device.limits().max_texture_dimension_2d
        {
            self.missing.insert(path.to_owned());
            return None;
        }
        // Same-size refresh (animated front page, HUD revisions): write into
        // the resident texture instead of creating a new texture, view and
        // bind group every time.
        if let Some((id, existing)) = self.textures.get_by_name(path)
            && existing.size == [image.width() as f32, image.height() as f32]
        {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &existing.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                image.as_raw(),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * image.width()),
                    rows_per_image: Some(image.height()),
                },
                wgpu::Extent3d {
                    width: image.width(),
                    height: image.height(),
                    depth_or_array_layers: 1,
                },
            );
            existing.used.set(self.frame);
            return Some(id);
        }
        let texture = self.device.create_texture_with_data(
            &self.queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: image.width(),
                    height: image.height(),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: texture_format(path),
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            image.as_raw(),
        );
        let view = texture.create_view(&Default::default());
        let sampler = if use_nearest_sampler(path) {
            &self.nearest_sampler
        } else {
            &self.linear_sampler
        };
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        let byte_size = u64::from(image.width()) * u64::from(image.height()) * 4;
        Some(self.textures.insert(
            path,
            Texture {
                texture,
                bind,
                size: [image.width() as f32, image.height() as f32],
                bytes: byte_size,
                used: std::cell::Cell::new(self.frame),
            },
        ))
    }
    /// Marks resident textures as in use now, so a later trim keeps them.
    pub fn touch_textures(&self, paths: &HashSet<String>) {
        for path in paths {
            if let Some((_, texture)) = self.textures.get_by_name(path) {
                texture.used.set(self.frame);
            }
        }
    }
    /// Frame counter for `trim_textures`; advances once per submitted frame.
    pub fn frame(&self) -> u64 {
        self.frame
    }
    /// Frees path-keyed textures (map, scene and actor art) and `@weather/`
    /// caches that were neither uploaded nor drawn since `floor`. Reserved `@`
    /// UI, label and shadow textures are kept. Anything still needed is
    /// requested again on demand.
    pub fn trim_textures(&mut self, floor: u64) -> usize {
        let before = self.textures.len();
        self.textures
            .retain(|path, texture| is_pinned_texture(path) || texture.used.get() >= floor);
        before - self.textures.len()
    }
    pub fn resident_texture_bytes(&self) -> u64 {
        self.textures
            .iter()
            .filter(|(path, _)| !is_pinned_texture(path))
            .map(|(_, texture)| texture.bytes)
            .sum()
    }
    pub fn maybe_trim_textures(&mut self) -> usize {
        if self.warming || !should_periodic_trim(self.frame, self.resident_texture_bytes()) {
            return 0;
        }
        self.trim_textures(self.frame - PERIODIC_TRIM_AGE)
    }
    pub(super) fn camera(&self, map: &Map, position: [f32; 2]) -> [f32; 2] {
        let p = map.project(position);
        let shifted = [
            p[0] + self.camera_pan[0].round(),
            p[1] + self.camera_pan[1].round(),
        ];
        // Native 0x481933 applies shake after clamping. Picking uses the
        // displacement sampled for the displayed frame, including at edges.
        let origin = crate::map::camera_origin(shifted, map.extent, self.logical());
        [
            origin[0] + self.camera_shake[0],
            origin[1] + self.camera_shake[1],
        ]
    }
    /// The view's top-left corner in map pixels, and its logical size.
    pub fn view(&self, map: &Map, position: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        (self.camera(map, position), self.logical())
    }
    /// Starts loading the firework frames ahead of the first burst.
    pub fn request_fireworks(&mut self, assets: &mut Assets, colours: impl Iterator<Item = u8>) {
        for colour in colours {
            for frame in 0..crate::fireworks::FRAMES {
                self.texture(assets, &crate::fireworks::frame_path(colour, frame));
            }
        }
    }
    pub fn scroll_zoom(&mut self, lines: f32) {
        self.zoom.scroll(lines);
    }
    pub fn zoom_factor(&self) -> f32 {
        self.zoom.factor()
    }
    pub(super) fn pick_view(&self, map: &Map) -> Option<crate::scene_zoom::PresentedView> {
        self.picking.view.filter(|v| v.map == map.id)
    }
    pub fn cursor_tile(&self, map: &Map, cursor: [f32; 2]) -> Option<[i32; 2]> {
        let point = self.pick_view(map)?.map_point(cursor);
        Some(map.unproject(point).map(|v| v.round() as i32))
    }
    pub fn minimap_contains(&self, position: [f32; 2]) -> bool {
        self.minimap_visible
            && self
                .minimap
                .as_ref()
                .is_some_and(|m| m.contains(position, self.logical()))
    }
    pub fn minimap_captured(&self) -> bool {
        self.minimap_visible && self.minimap.as_ref().is_some_and(|m| m.captured())
    }
    pub fn minimap_button_at(&self, position: [f32; 2]) -> bool {
        self.minimap_visible
            && self.minimap.is_some()
            && crate::minimap::Minimap::button_at(position, self.logical()).is_some()
    }
    pub fn cancel_minimap_press(&mut self) {
        if let Some(map) = &mut self.minimap {
            map.cancel_pointer();
        }
    }
    pub fn minimap_pointer(&mut self, position: [f32; 2], down: bool) -> bool {
        if !self.minimap_visible {
            return false;
        }
        let viewport = self.logical();
        self.minimap
            .as_mut()
            .is_some_and(|minimap| minimap.pointer(position, down, viewport))
    }
}
