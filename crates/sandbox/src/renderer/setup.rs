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
        config.present_mode = wgpu::PresentMode::Fifo;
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
                Blend::Npc(index) => {
                    let (_, src_factor, dst_factor) = crate::npc::BLENDS[index];
                    wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor,
                            dst_factor,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }
                }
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
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x2,2=>Float32,3=>Float32],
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
        let npc_blends = std::array::from_fn(|i| pipeline(true, false, Blend::Npc(i)));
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
            hud_notices: None,
            hud_gm_notice: None,
            hud_communication: false,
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
            inspected_portrait: None,
            inspected_fit: None,
            equipment_revision: None,
            equipment_slots: Vec::new(),
            equipment_started: None,
            show_names: true,
            full_shadow: false,
            npc_overlay: false,
            hero_level: 1,
            hero_name_color: [255; 3],
            hero_power: None,
            picking: PickingState::default(),
            hero_flashes: Default::default(),
            flashes: HashMap::new(),
            world_cursor: None,
            minimap_visible: true,
            minimap_region: None,
            region_banner: None,
            autorun_effect: None,
            camera_pan: [0.0, 0.0],
            camera_shake: [0.; 2],
            ko_display: None,
            speech: HashMap::new(),
            speech_last: 0,
            hud_pigeon: None,
            revive_started: None,
            form_countdown: None,
            weather: Vec::new(),
            weather_art: None,
            fireworks: Vec::new(),
            xp_pop: None,
            stream: None,
            warming: false,
            warm_target: None,
            screenshot: Default::default(),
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
            npc_blends,
            depth,
            vertex_buffer,
            vertex_capacity,
            textures: textures::TextureStore::new(),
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
            labels: LabelCache::default(),
            overlay_effects_catalog: None,
            overlay_effects: HashMap::new(),
            minimap_region_cached: None,
            scratch: FrameScratch::default(),
            last_stats: RenderStats::default(),
            ground_items: Vec::new(),
            ground_hover: None,
            hover_npc: None,
            hover_actor: None,
            ground_names: HashMap::new(),
            zoom: crate::scene_zoom::SceneZoom::default(),
            zoom_anchor: [
                size.width as f32 / scale * 0.5,
                size.height as f32 / scale * 0.5,
            ],
            scale,
        })
    }
    pub fn set_vsync(&mut self, enabled: bool) {
        let mode = if enabled {
            wgpu::PresentMode::Fifo
        } else {
            // Prefer Immediate, allowing wgpu to fall back on restricted surfaces.
            wgpu::PresentMode::AutoNoVsync
        };
        if self.config.present_mode != mode {
            self.config.present_mode = mode;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.picking.clear_view();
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
            self.picking.clear_view();
            self.minimap_region_cached = None;
            self.textures.remove("@minimap-region");
            // World labels are rasterized per scale; rebuild them on the next draw.
            self.textures.retain(|name, _| {
                !(name.starts_with("@label")
                    || name.starts_with("@ground-name/")
                    || name.starts_with("@actor-label/")
                    || name.starts_with("@npc-label/")
                    || name.starts_with("@damage/"))
            });
            self.labels.clear();
        }
        self.scale = scale;
    }
    pub fn set_server_name(&mut self, name: &str) -> Result<()> {
        self.set_world_info(&crate::world_info::line(name, None, None, None, None))
    }
    pub fn set_world_info(&mut self, line: &str) -> Result<()> {
        if self.server_name != line
            || !self.textures.contains("@build")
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
}
