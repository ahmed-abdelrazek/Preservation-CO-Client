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
        self.present(vec![Draw {
            texture: "@front".into(),
            vertices: quad(origin, size, viewport),
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
        }])
    }
    pub(super) fn present(&mut self, mut draws: Vec<Draw>) -> Result<bool> {
        self.frame = self.frame.wrapping_add(1);
        // All draw vertices share one growable GPU buffer. Creating one
        // buffer per draw every frame is disproportionately expensive on
        // WebGPU and also costs unnecessary native driver work.
        // Empty geometry is a no-op, but a zero-length WebGPU buffer binding
        // is invalid. Keep it out of both the packed upload and draw list.
        draws.retain(|draw| !draw.vertices.is_empty());
        let mut count = 0u32;
        let mut ranges = Vec::with_capacity(draws.len());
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
        if let Some(size) = wgpu::BufferSize::new(required) {
            // Fill the queue's staging allocation directly. A second packed
            // copy of all actor and particle geometry can be several MiB.
            let mut upload = self
                .queue
                .write_buffer_with(&self.vertex_buffer, 0, size)
                .ok_or("Unable to stage scene vertices")?;
            let mut offset = 0;
            for draw in &draws {
                let bytes = bytemuck::cast_slice(&draw.vertices);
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
                    return Ok(false);
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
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
        // A mesh's local Z buffer belongs to its actor. Preserve the painter
        // order between actors/terrain without carrying one actor's local
        // depth values into another actor at a different map position.
        for (index, group) in depth_passes(
            draws
                .iter()
                .map(|draw| draw.depth_test.then_some(draw.depth_group)),
        )
        .into_iter()
        .enumerate()
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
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
            for (draw, vertex_range) in draws[group.clone()].iter().zip(&ranges[group]) {
                let Some(texture) = self.textures.get(&draw.texture) else {
                    continue;
                };
                texture.used.set(self.frame);
                pass.set_pipeline(match (draw.depth_test, draw.depth_write, draw.blend) {
                    (false, _, Blend::Additive) => &self.sprites_additive,
                    (false, _, _) => &self.sprites,
                    (true, true, Blend::Alpha) => &self.actor,
                    (true, false, Blend::Alpha) => &self.effect_alpha,
                    (true, _, Blend::Additive) => &self.additive,
                    (true, _, Blend::ColorAdditive) => &self.color_additive,
                    (true, _, Blend::DestAdditive) => &self.dest_additive,
                    (true, _, Blend::AlphaDest) => &self.alpha_dest,
                    (true, _, Blend::InvDestInvSrc) => &self.inv_dest_inv_src,
                    (true, _, Blend::Npc(index)) => &self.npc_blends[index],
                });
                pass.set_bind_group(0, &texture.bind, &[]);
                let r = draw
                    .scissor
                    .unwrap_or([0, 0, self.config.width, self.config.height]);
                pass.set_scissor_rect(r[0], r[1], r[2], r[3]);
                pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                pass.draw(vertex_range.clone(), 0..1);
            }
        }
        self.queue.submit([encoder.finish()]);
        if let Some(frame) = frame {
            self.queue.present(frame);
        }
        Ok(true)
    }
}
