use super::*;
impl Renderer {
    pub fn draw_front(&mut self, image: &image::RgbaImage, revision: u64) -> Result<bool> {
        self.draw_front_scaled(image, revision, false)
    }
    pub fn draw_front_movie(&mut self, image: &image::RgbaImage, revision: u64) -> Result<bool> {
        self.draw_front_scaled(image, revision, true)
    }
    pub(super) fn draw_front_scaled(
        &mut self,
        image: &image::RgbaImage,
        revision: u64,
        movie: bool,
    ) -> Result<bool> {
        if self.front_revision != Some(revision) {
            self.upload("@front", image);
            self.front_revision = Some(revision);
        }
        let viewport = self.logical();
        let (origin, size) = if movie {
            let r = crate::frontend_layout::intro_movie_rect(viewport);
            ([r.0, r.1], [r.2, r.3])
        } else {
            ([0., 0.], viewport)
        };
        let Some(front_id) = self.textures.id("@front") else {
            return Ok(false);
        };
        self.scratch.arena.clear();
        let vertices = self.push_quad(origin, size, viewport);
        let mut draws = std::mem::take(&mut self.scratch.draws);
        draws.clear();
        draws.push(Draw {
            texture: front_id,
            vertices,
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
        });
        self.screenshot.requested = false;
        self.present(draws)
    }
    pub(super) fn present(&mut self, mut draws: Vec<Draw>) -> Result<bool> {
        self.frame = self.frame.wrapping_add(1);
        // All draw vertices share one growable GPU buffer. Creating one
        // buffer per draw every frame is disproportionately expensive on
        // WebGPU and also costs unnecessary native driver work.
        // Empty geometry is a no-op, but a zero-length WebGPU buffer binding
        // is invalid. Keep empty draws and non-resident textures out of both
        // the packed upload and draw list.
        draws.retain(|draw| !draw.vertices.is_empty() && self.textures.get(draw.texture).is_some());
        let mut count = 0u32;
        let mut ranges = std::mem::take(&mut self.scratch.ranges);
        ranges.clear();
        for draw in &draws {
            let start = count;
            count = count
                .checked_add(u32::try_from(draw.vertices.len())?)
                .ok_or("Too many vertices in one frame")?;
            ranges.push(start..count);
        }
        let required = u64::from(count) * std::mem::size_of::<Vertex>() as u64;
        if required > self.vertex_capacity {
            let capacity = required
                .checked_next_power_of_two()
                .ok_or("Sprite vertex-buffer size overflow")?;
            if capacity > self.device.limits().max_buffer_size {
                return Err(format!(
                    "Sprite vertex buffer requires {required} bytes, device limit is {}",
                    self.device.limits().max_buffer_size
                )
                .into());
            }
            self.vertex_capacity = capacity;
            self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("dynamic sprite vertex buffer (grown)"),
                size: self.vertex_capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        let pass_plans = plan_depth_passes(
            draws
                .iter()
                .map(|draw| draw.depth_test.then_some(draw.depth_group)),
            MAX_DEPTH_SLICES_PER_PASS,
        );
        for plan in &pass_plans {
            if plan.slice_count > 1 {
                for (slice_draws, ordinal) in &plan.slices {
                    for draw in &draws[slice_draws.clone()] {
                        for vertex in &mut self.scratch.arena[draw.vertices.clone()] {
                            vertex.position[2] =
                                remap_slice_z(vertex.position[2], *ordinal, plan.slice_count);
                        }
                    }
                }
            }
        }
        if let Some(size) = wgpu::BufferSize::new(required) {
            // Fill the queue's staging allocation directly. A second packed
            // copy of all actor and particle geometry can be several MiB.
            let mut upload = self
                .queue
                .write_buffer_with(&self.vertex_buffer, 0, size)
                .ok_or("Unable to stage scene vertices")?;
            let mut offset = 0;
            for draw in &draws {
                let bytes = bytemuck::cast_slice(&self.scratch.arena[draw.vertices.clone()]);
                upload
                    .slice(offset..offset + bytes.len())
                    .copy_from_slice(bytes);
                offset += bytes.len();
            }
        }
        let frame = if self.warming {
            None
        } else {
            Some(match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(frame)
                | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                    self.surface.configure(&self.device, &self.config);
                    self.scratch.arena.clear();
                    draws.clear();
                    self.scratch.draws = draws;
                    self.scratch.ranges = ranges;
                    return Ok(false);
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                    self.scratch.arena.clear();
                    draws.clear();
                    self.scratch.draws = draws;
                    self.scratch.ranges = ranges;
                    return Ok(false);
                }
                wgpu::CurrentSurfaceTexture::Validation => {
                    return Err("Surface validation failed".into());
                }
            })
        };
        let view = if let Some(frame) = &frame {
            frame.texture.create_view(&Default::default())
        } else {
            self.warm_target
                .as_ref()
                .ok_or("Missing warm-up target")?
                .clone()
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // Replay the same prepared draws only for F12. Swapchain textures
        // need not support COPY_SRC on every backend.
        let capture = self.begin_screenshot();
        let views = std::iter::once(&view).chain(capture.iter().map(|c| &c.view));
        let mut batches = std::mem::take(&mut self.scratch.batches);
        let mut total_batches = 0usize;
        // Partition depth-tested actors into disjoint Z slices so up to 128
        // painter-ordered actors share a single RenderPass without cross-actor
        // depth interference.
        for (view, (index, plan)) in
            views.flat_map(|v| std::iter::repeat(v).zip(pass_plans.iter().enumerate()))
        {
            let group = plan.draws.clone();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: if index == 0 {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let full_scissor = [0, 0, self.config.width, self.config.height];
            plan_batches_into(
                &draws[group.clone()],
                &ranges[group],
                full_scissor,
                &mut batches,
            );
            total_batches += batches.len();
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            let mut last_pipeline: Option<PipelineKey> = None;
            let mut last_texture: Option<textures::TextureId> = None;
            let mut last_scissor: Option<[u32; 4]> = None;
            for batch in &batches {
                let Some(texture) = self.textures.get(batch.key.texture) else {
                    continue;
                };
                texture.used.set(self.frame);
                if last_pipeline != Some(batch.key.pipeline) {
                    pass.set_pipeline(match batch.key.pipeline {
                        PipelineKey::SpritesAdditive => &self.sprites_additive,
                        PipelineKey::Sprites => &self.sprites,
                        PipelineKey::Actor => &self.actor,
                        PipelineKey::EffectAlpha => &self.effect_alpha,
                        PipelineKey::Additive => &self.additive,
                        PipelineKey::ColorAdditive => &self.color_additive,
                        PipelineKey::DestAdditive => &self.dest_additive,
                        PipelineKey::AlphaDest => &self.alpha_dest,
                        PipelineKey::InvDestInvSrc => &self.inv_dest_inv_src,
                        PipelineKey::Npc(index) => &self.npc_blends[index],
                    });
                    last_pipeline = Some(batch.key.pipeline);
                }
                if last_texture != Some(batch.key.texture) {
                    pass.set_bind_group(0, &texture.bind, &[]);
                    last_texture = Some(batch.key.texture);
                }
                if last_scissor != Some(batch.key.scissor) {
                    let r = batch.key.scissor;
                    pass.set_scissor_rect(r[0], r[1], r[2], r[3]);
                    last_scissor = Some(r);
                }
                pass.draw(batch.vertices.clone(), 0..1);
            }
        }
        if let Some(capture) = &capture {
            capture.copy(&mut encoder);
        }
        self.queue.submit([encoder.finish()]);
        if let Some(capture) = capture {
            self.save_screenshot(capture);
        }
        if let Some(frame) = frame {
            self.queue.present(frame);
        }
        self.last_stats = RenderStats {
            passes: pass_plans.len(),
            batches: total_batches,
            draws: draws.len(),
            vertices: count,
            resident_textures: self.textures.len(),
            resident_texture_bytes: self.resident_texture_bytes(),
        };
        self.scratch.arena.clear();
        draws.clear();
        batches.clear();
        self.scratch.draws = draws;
        self.scratch.ranges = ranges;
        self.scratch.batches = batches;
        Ok(true)
    }
}
