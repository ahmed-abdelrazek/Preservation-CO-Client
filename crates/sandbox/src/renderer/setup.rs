use super::*;
impl Renderer {
    pub async fn new(window: Arc<Window>) -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;
        let size = window.inner_size();
        let scale = crate::display_scale::clamp_scale(window.scale_factor()) as f32;
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("No surface format")?;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("../textured.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |depth_test: bool, depth_write: bool, blend: Blend| {
            let blend_state = match blend {
                Blend::Alpha => wgpu::BlendState::ALPHA_BLENDING,
                Blend::Additive => wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                },
                Blend::ColorAdditive => wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Src,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                },
                Blend::DestAdditive => wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Dst,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                },
                Blend::AlphaDest => wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::Dst,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                },
                Blend::InvDestInvSrc => wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::OneMinusDstAlpha,
                        dst_factor: wgpu::BlendFactor::OneMinusSrc,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                },
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 24,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x2,2=>Float32],
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragment_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: config.format,
                        blend: Some(blend_state),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(if depth_test {
                        wgpu::CompareFunction::LessEqual
                    } else {
                        wgpu::CompareFunction::Always
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let sprites = pipeline(false, false, Blend::Alpha);
        let sprites_additive = pipeline(false, false, Blend::Additive);
        let actor = pipeline(true, true, Blend::Alpha);
        let effect_alpha = pipeline(true, false, Blend::Alpha);
        let additive = pipeline(true, false, Blend::Additive);
        let color_additive = pipeline(true, false, Blend::ColorAdditive);
        let dest_additive = pipeline(true, false, Blend::DestAdditive);
        let alpha_dest = pipeline(true, false, Blend::AlphaDest);
        let inv_dest_inv_src = pipeline(true, false, Blend::InvDestInvSrc);
        let depth = depth(&device, &config);
        let vertex_capacity = 4096;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("dynamic sprite vertex buffer"),
            size: vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = |filter| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: filter,
                min_filter: filter,
                ..Default::default()
            })
        };
        let linear_sampler = sampler(wgpu::FilterMode::Linear);
        let nearest_sampler = sampler(wgpu::FilterMode::Nearest);
        Ok(Self {
            map_effects: Vec::new(),
            hud: None,
            hud_foreground: false,
            hud_tooltip: None,
            hud_drag: None,
            tooltip_revision: None,
            hud_item_use: None,
            hud_xp_bar: None,
            hud_xp_blocks: None,
            hud_status: Vec::new(),
            status_fit: HashMap::new(),
            portrait_rect: None,
            portrait_fit: None,
            equipment_revision: None,
            equipment_slots: Vec::new(),
            equipment_started: None,
            show_names: true,
            hud_above_dialog: false,
            hero_level: 1,
            minimap_visible: true,
            minimap_region: None,
            region_banner: None,
            autorun_effect: None,
            camera_pan: [0.0, 0.0],
            ko_display: None,
            xp_pop: None,
            stream: None,
            warming: false,
            warm_target: None,
            surface,
            device,
            queue,
            config,
            layout,
            sprites,
            sprites_additive,
            actor,
            effect_alpha,
            additive,
            color_additive,
            dest_additive,
            alpha_dest,
            inv_dest_inv_src,
            depth,
            vertex_buffer,
            vertex_capacity,
            textures: HashMap::new(),
            linear_sampler,
            nearest_sampler,
            frame: 0,
            missing: HashSet::new(),
            minimap: None,
            minimap_map: None,
            front_revision: None,
            world_dialog_revision: None,
            server_name: "Local preview".into(),
            banner_scale: 1.0,
            npc_labels: HashMap::new(),
            actor_labels: HashMap::new(),
            combat_labels: HashSet::new(),
            overlay_effects_catalog: None,
            overlay_effects: HashMap::new(),
            minimap_region_cached: None,
            ground_items: Vec::new(),
            ground_hover: None,
            hover_npc: None,
            hover_actor: None,
            ground_names: HashMap::new(),
            ground_labels: HashMap::new(),
            zoom: crate::scene_zoom::SceneZoom::default(),
            zoom_anchor: [
                size.width as f32 / scale * 0.5,
                size.height as f32 / scale * 0.5,
            ],
            scale,
        })
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.warm_target = None;
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.depth = depth(&self.device, &self.config);
    }
    /// Viewport in logical units: the surface size divided by the display scale.
    pub(super) fn logical(&self) -> [f32; 2] {
        [
            self.config.width as f32 / self.scale,
            self.config.height as f32 / self.scale,
        ]
    }
    pub fn set_scale(&mut self, scale: f64) {
        let scale = crate::display_scale::clamp_scale(scale) as f32;
        if scale != self.scale {
            // World labels are rasterized per scale; rebuild them on the next draw.
            self.textures.retain(|name, _| {
                !(name == "@label"
                    || name.starts_with("@ground-name/")
                    || name.starts_with("@actor-label/")
                    || name.starts_with("@npc-label/")
                    || name.starts_with("@damage/"))
            });
            self.actor_labels.clear();
            self.ground_labels.clear();
            self.npc_labels.clear();
            self.combat_labels.clear();
        }
        self.scale = scale;
    }
    pub fn set_server_name(&mut self, name: &str) -> Result<()> {
        self.set_world_info(&crate::world_info::line(name, None, None, None, None))
    }
    pub fn set_world_info(&mut self, line: &str) -> Result<()> {
        if self.server_name != line
            || !self.textures.contains_key("@build")
            || self.banner_scale != self.scale
        {
            self.upload(
                "@build",
                crate::labels::status_banner_scaled(line, self.scale)?,
            );
            self.banner_scale = self.scale;
            self.server_name = line.to_owned();
        }
        Ok(())
    }
    pub(super) fn texture(&mut self, assets: &mut Assets, path: &str) {
        if self.textures.contains_key(path) || self.missing.contains(path) {
            return;
        }
        if let Some(stream) = &mut self.stream {
            stream.request(path);
            return;
        }
        let image = match assets.image(path) {
            Ok(image) => image,
            Err(error) => {
                eprintln!("Skipped texture {path}: {error}");
                self.missing.insert(path.to_owned());
                return;
            }
        };
        self.upload(path, image);
    }
    pub fn prepare_texture(&mut self, path: &str, image: Option<image::RgbaImage>) {
        if self.textures.contains_key(path) {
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
            .cloned()
            .collect()
    }
    pub fn set_map_effects(&mut self, effects: Vec<crate::world_effects::Instance>) {
        self.map_effects = effects;
    }
    pub fn set_hud(
        &mut self,
        layers: crate::world_ui::GpuLayers<'_>,
        rect: [f32; 4],
        portrait: Option<[f32; 4]>,
    ) {
        let crate::world_ui::GpuLayers {
            xp_bar,
            xp_blocks: (block_art, blocks),
            image,
            foreground,
            tooltip,
            drag,
            revision,
            equipment,
            status_effects,
            item_use: (use_frames, activation),
        } = layers;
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
        if xp_bar.is_some() && !self.textures.contains_key("@xp-bar") {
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
        if !block_art.is_empty() && !self.textures.contains_key("@xp-block/0") {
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
        if !self.textures.contains_key("@item-use/0") {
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
                                    + if slot.rect[0] >= 754.0 {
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
                    )
                })
                .collect();
        } else {
            self.equipment_slots.clear();
            self.equipment_started = None;
        }
        if self.hud.is_none_or(|(previous, _)| previous != revision) {
            self.upload("@hud", image);
            if let Some(image) = foreground {
                self.upload("@hud-foreground", image);
            }
        }
        self.hud_foreground = foreground.is_some();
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
                if !self.textures.contains_key(&key) {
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
    pub(super) fn upload(&mut self, path: &str, image: impl std::borrow::Borrow<image::RgbaImage>) {
        let image: &image::RgbaImage = image.borrow();
        if image.width() > self.device.limits().max_texture_dimension_2d
            || image.height() > self.device.limits().max_texture_dimension_2d
        {
            self.missing.insert(path.to_owned());
            return;
        }
        // Same-size refresh (animated front page, HUD revisions): write into
        // the resident texture instead of creating a new texture, view and
        // bind group every time.
        if let Some(existing) = self.textures.get(path)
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
            return;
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
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            image.as_raw(),
        );
        let view = texture.create_view(&Default::default());
        let sampler = if matches!(path, "@label" | "@build") {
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
        self.textures.insert(
            path.to_owned(),
            Texture {
                texture,
                bind,
                size: [image.width() as f32, image.height() as f32],
                used: std::cell::Cell::new(self.frame),
            },
        );
    }
    /// Marks resident textures as in use now, so a later trim keeps them.
    pub fn touch_textures(&self, paths: &HashSet<String>) {
        for path in paths {
            if let Some(texture) = self.textures.get(path) {
                texture.used.set(self.frame);
            }
        }
    }
    /// Frame counter for `trim_textures`; advances once per submitted frame.
    pub fn frame(&self) -> u64 {
        self.frame
    }
    /// Frees path-keyed textures (map, scene and actor art) that were neither
    /// uploaded nor drawn since `floor`. Reserved `@` textures (HUD, labels,
    /// shadow) are kept. Anything still needed is requested again on demand.
    pub fn trim_textures(&mut self, floor: u64) -> usize {
        let before = self.textures.len();
        self.textures
            .retain(|path, texture| path.starts_with('@') || texture.used.get() >= floor);
        before - self.textures.len()
    }
    pub fn camera(&self, map: &Map, position: [f32; 2]) -> [f32; 2] {
        let p = map.project(position);
        let shifted = [p[0] + self.camera_pan[0], p[1] + self.camera_pan[1]];
        crate::map::camera_origin(shifted, map.extent, self.logical())
    }
    pub fn scroll_zoom(&mut self, lines: f32) {
        self.zoom.scroll(lines);
    }
    pub fn zoom_factor(&self) -> f32 {
        self.zoom.factor()
    }
    pub fn unzoom_cursor(&self, position: [f32; 2]) -> [f32; 2] {
        self.zoom.unzoom_about(position, self.zoom_anchor)
    }
    pub fn minimap_contains(&self, position: [f32; 2]) -> bool {
        self.minimap_visible
            && self
                .minimap
                .as_ref()
                .is_some_and(|m| m.contains(position, self.logical()))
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
