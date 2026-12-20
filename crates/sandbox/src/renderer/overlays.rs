use super::*;
impl Renderer {
    /// Native status icons are looping 3D effects (StatusTips.ini `Effect=`).
    /// The framing of the effect inside its 30x30 cell is not recovered from the
    /// original, so each effect is fitted to its cell from sampled bounds.
    pub(super) fn draw_status_icons(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        draws: &mut Vec<Draw>,
    ) {
        let viewport = self.logical();
        let physical = [self.config.width, self.config.height];
        let cells = std::mem::take(&mut self.hud_status);
        for (name, cell) in &cells {
            let Some(effect) = scene.npcs.actors.effects.get(name) else {
                continue;
            };
            let Some(scissor) = scaled_scissor(*cell, self.scale, physical) else {
                continue;
            };
            let (center, scale) = *self.status_fit.entry(name.clone()).or_insert_with(|| {
                super::player_labels::effect_fit(effect, cell[2].min(cell[3]) * 0.85, false)
            });
            let middle = [cell[0] + cell[2] * 0.5, cell[1] + cell[3] * 0.5];
            for batch in crate::world_effects::Model::sample_oriented(
                &effect.parts,
                &effect.particles,
                time,
                true,
                0.,
            ) {
                if let Some(texture) = self.texture(assets, &batch.texture) {
                    let vertices =
                        self.push_vertices(batch.vertices.into_iter().map(|(p, uv, opacity)| {
                            Vertex {
                                brightness: 1.0,
                                position: clip(
                                    [
                                        middle[0] + (p[0] - center[0]) * scale,
                                        middle[1] + (p[1] - center[1]) * scale,
                                    ],
                                    0.5,
                                    viewport,
                                ),
                                uv,
                                opacity,
                            }
                        }));
                    draws.push(Draw {
                        texture,
                        vertices,
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: Some(scissor),
                        blend: batch.blend,
                    });
                }
            }
        }
        self.hud_status = cells;
    }
    pub(super) fn draw_xp_fire(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        draws: &mut Vec<Draw>,
    ) {
        let viewport = self.logical();
        for visual in scene.npcs.actors.visuals() {
            let Some(remaining) = visual.xp_fire else {
                continue;
            };
            if !visual.visible {
                continue;
            }
            let Some(screen) =
                crate::xp_timer::fire_position(remaining, [viewport[0] as u32, viewport[1] as u32])
            else {
                continue;
            };
            let Some(effect) = scene.npcs.actors.effects.get(&visual.name) else {
                continue;
            };
            let seconds = (visual.started.elapsed().as_secs_f32() - visual.delay) - effect.delay;
            if seconds < 0. {
                continue;
            }
            let ground = [screen[0] + effect.offset[0], screen[1] + effect.offset[1]];
            for batch in crate::world_effects::Model::sample_oriented(
                &effect.parts,
                &effect.particles,
                seconds,
                visual.looping,
                visual.rotation,
            ) {
                if let Some(texture) = self.texture(assets, &batch.texture) {
                    let vertices =
                        self.push_vertices(batch.vertices.into_iter().map(|(p, uv, opacity)| {
                            Vertex {
                                brightness: 1.0,
                                position: clip(
                                    [ground[0] + p[0], ground[1] + p[1]],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity,
                            }
                        }));
                    draws.push(Draw {
                        texture,
                        vertices,
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: batch.blend,
                    });
                }
            }
        }
    }
    pub(super) fn load_overlay_effect(
        &mut self,
        assets: &mut Assets,
        name: &str,
    ) -> Option<crate::character::CoolEffect> {
        if let Some(cached) = self.overlay_effects.get(name) {
            return cached.clone();
        }
        if self.overlay_effects_catalog.is_none()
            && let (Ok(catalog), Ok(tex_bytes)) = (
                crate::weapon_effects::Catalog::load(assets),
                assets.read("ini/3dtexture.ini"),
            )
        {
            self.overlay_effects_catalog =
                Some((catalog, sandbox_data::ini::IdPathCatalog::parse(&tex_bytes)));
        }
        let loaded = self
            .overlay_effects_catalog
            .as_ref()
            .and_then(|(catalog, textures)| {
                crate::character::CoolEffect::load(assets, catalog, textures, name.to_owned()).ok()
            });
        if self.overlay_effects.len() >= 32 {
            self.overlay_effects.clear();
        }
        self.overlay_effects.insert(name.to_owned(), loaded.clone());
        loaded
    }
    pub(super) fn draw_overlay_effect(
        &mut self,
        assets: &mut Assets,
        name: &str,
        started: std::time::Instant,
        looping: bool,
        anchor: [f32; 2],
        draws: &mut Vec<Draw>,
    ) {
        let viewport = self.logical();
        let Some(effect) = self.load_overlay_effect(assets, name) else {
            return;
        };
        let seconds = started.elapsed().as_secs_f32() - effect.delay;
        if seconds < 0.0 || (!looping && seconds >= effect.duration) {
            return;
        }
        let scale = if name == "Pigeon" {
            (viewport[0] / 1024.).min(1.)
        } else {
            1.
        };
        let origin = [anchor[0] + effect.offset[0], anchor[1] + effect.offset[1]];
        for batch in crate::world_effects::Model::sample_oriented(
            &effect.parts,
            &effect.particles,
            seconds,
            looping,
            0.0,
        ) {
            if let Some(texture) = self.texture(assets, &batch.texture) {
                let vertices =
                    self.push_vertices(batch.vertices.into_iter().map(|(p, uv, opacity)| Vertex {
                        brightness: 1.0,
                        position: clip(
                            [origin[0] + p[0] * scale, origin[1] + p[1] * scale],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity,
                    }));
                draws.push(Draw {
                    texture,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: batch.blend,
                });
            }
        }
    }
    /// Native `Conquer.exe 0x4a9066` / `0x4de50f`: 20-second `CountB` countdown at
    /// `(viewport_w - 80, viewport_h - 200)` with 1,000 ms steps and fade/zoom phases.
    pub(super) fn draw_revive_countdown(&mut self, assets: &mut Assets, draws: &mut Vec<Draw>) {
        let Some(started) = self.revive_started else {
            return;
        };
        let elapsed = started.elapsed();
        let delay = sandbox_net::state::Snapshot::REVIVE_DELAY;
        if elapsed >= delay {
            return;
        }
        let remaining = delay.as_secs() - elapsed.as_secs();
        let phase = elapsed.subsec_nanos() as f32 / 1_000_000_000.0;
        let (scale, opacity) = if phase < 0.4 {
            (1.0, (phase / 0.4).clamp(0.0, 1.0))
        } else if phase < 0.75 {
            (1.0, 1.0)
        } else {
            let t = ((phase - 0.75) / 0.5).clamp(0.0, 1.0);
            (1.0 + t, 1.0 - t)
        };
        if opacity <= 0.01 {
            return;
        }
        let glyphs: Vec<char> = remaining.to_string().chars().collect();
        let Some(CounterRun { items, total_w }) = self.draw_counter_run(
            assets,
            &glyphs,
            CounterRunStyle {
                red: false,
                tint: None,
                digit_h: 44.0 * scale,
                z_h: 44.0 * scale,
                spacing: -2.0 * scale,
            },
        ) else {
            return;
        };
        let viewport = self.logical();
        let total_h = 44.0 * scale;
        let mut x =
            (viewport[0] - 80.0 - total_w * 0.5).clamp(8.0, (viewport[0] - total_w - 8.0).max(8.0));
        let y = (viewport[1] - 200.0 - total_h * 0.5)
            .clamp(8.0, (viewport[1] - total_h - 8.0).max(8.0));
        for (texture, size, _) in items {
            let vertices = self.push_quad_with([x, y], size, viewport, |v| v.opacity = opacity);
            draws.push(Draw {
                texture,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
            x += size[0] - 2.0 * scale;
        }
    }
    pub(super) fn draw_portrait(
        &mut self,
        assets: &mut Assets,
        character: &Character,
        time: f32,
        rect: [f32; 4],
        remote: Option<&sandbox_net::actors::Spawn>,
        draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = self.logical();
        let Some(scissor) =
            scaled_scissor(rect, self.scale, [self.config.width, self.config.height])
        else {
            return Ok(());
        };

        let fit = if let Some(spawn) = remote {
            if let Some((cached, fit)) = &self.inspected_fit
                && cached == spawn
            {
                *fit
            } else {
                let fit = crate::paperdoll::Fit::new(character)?;
                self.inspected_fit = Some((spawn.clone(), fit));
                fit
            }
        } else {
            match self.portrait_fit {
                Some(fit) => fit,
                None => {
                    let fit = crate::paperdoll::Fit::new(character)?;
                    self.portrait_fit = Some(fit);
                    fit
                }
            }
        };
        for batch in crate::paperdoll::sample(character, fit, time) {
            if let Some(texture) = self.texture(assets, &batch.texture) {
                let vertices =
                    self.push_vertices(batch.vertices.into_iter().map(|(p, uv, opacity)| Vertex {
                        brightness: 1.0,
                        position: clip(
                            [
                                rect[0] + p[0] * rect[2] / crate::paperdoll::SIZE[0] as f32,
                                rect[1] + p[1] * rect[3] / crate::paperdoll::SIZE[1] as f32,
                            ],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity,
                    }));
                draws.push(Draw {
                    texture,
                    vertices,
                    depth_test: true,
                    depth_write: batch.depth_write,
                    // Outside the complete u32 identity space used by world actors.
                    depth_group: (1_u64 << 32) + u64::from(remote.is_some()),
                    scissor: Some(scissor),
                    blend: batch.blend,
                });
            }
        }
        Ok(())
    }
    pub(super) fn draw_weather(&mut self, time: f32, draws: &mut Vec<Draw>) {
        let Some(weather) = self.weather else {
            return;
        };
        if weather.weather_type <= 1 || weather.intensity <= 0 {
            return;
        }
        let (key, rgba, speed, size, slant): (&str, [u8; 4], f32, [f32; 2], f32) =
            match weather.weather_type {
                // Rain
                2 => (
                    "@weather/rain",
                    [185, 215, 255, 165],
                    680.0,
                    [1.5, 16.0],
                    -0.22,
                ),
                // Snow / Snowstorm
                3 | 11 => (
                    "@weather/snow",
                    [245, 250, 255, 210],
                    110.0,
                    [3.5, 3.5],
                    0.18,
                ),
                // Flowers / Leaves / Cherry Blossoms / Dandelion / Firefly
                4 | 6 | 7 => (
                    "@weather/petal",
                    [255, 195, 220, 200],
                    85.0,
                    [5.0, 4.0],
                    0.35,
                ),
                5 => ("@weather/leaf", [215, 145, 65, 210], 95.0, [6.0, 4.0], 0.45),
                8 => (
                    "@weather/firefly",
                    [235, 255, 140, 220],
                    45.0,
                    [3.0, 3.0],
                    0.6,
                ),
                9 => (
                    "@weather/seed",
                    [255, 255, 240, 190],
                    60.0,
                    [4.0, 4.0],
                    0.35,
                ),
                // Clouds
                10 => (
                    "@weather/cloud",
                    [235, 240, 250, 55],
                    35.0,
                    [96.0, 28.0],
                    0.0,
                ),
                _ => return,
            };
        let Some(texture) = self
            .textures
            .id(key)
            .or_else(|| self.upload(key, image::RgbaImage::from_pixel(1, 1, image::Rgba(rgba))))
        else {
            return;
        };
        let viewport = self.logical();
        let count = (weather.intensity as usize / 6).clamp(12, 180);
        let dir_rad = (weather.direction as f32).to_radians();
        let wind_x = dir_rad.sin() * 90.0 + slant * speed;
        for i in 0..count {
            let h1 = ((i as u32).wrapping_mul(2654435761) % 1000) as f32 / 1000.0;
            let h2 = ((i as u32).wrapping_mul(2246822519) % 1000) as f32 / 1000.0;
            let h3 = ((i as u32).wrapping_mul(3266489917) % 1000) as f32 / 1000.0;
            let x = (h1 * viewport[0] + time * (wind_x + (h3 - 0.5) * 40.0))
                .rem_euclid(viewport[0] + 64.0)
                - 32.0;
            let y = (h2 * viewport[1] + time * (speed * (0.8 + h3 * 0.4)))
                .rem_euclid(viewport[1] + 64.0)
                - 32.0;
            let vertices = self.push_quad([x, y], size, viewport);
            draws.push(Draw {
                texture,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
    }
}
