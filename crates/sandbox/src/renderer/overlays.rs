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
                let mut alpha_bounds = [
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::NEG_INFINITY,
                ];
                let mut all_bounds = alpha_bounds;
                let span = effect.duration.clamp(0.5, 8.);
                for step in 0..12 {
                    for batch in crate::world_effects::Model::sample_oriented(
                        &effect.parts,
                        &effect.particles,
                        span * step as f32 / 12.,
                        true,
                        0.,
                    ) {
                        for (p, _, _) in &batch.vertices {
                            all_bounds[0] = all_bounds[0].min(p[0]);
                            all_bounds[1] = all_bounds[1].min(p[1]);
                            all_bounds[2] = all_bounds[2].max(p[0]);
                            all_bounds[3] = all_bounds[3].max(p[1]);
                            if batch.blend == Blend::Alpha {
                                alpha_bounds[0] = alpha_bounds[0].min(p[0]);
                                alpha_bounds[1] = alpha_bounds[1].min(p[1]);
                                alpha_bounds[2] = alpha_bounds[2].max(p[0]);
                                alpha_bounds[3] = alpha_bounds[3].max(p[1]);
                            }
                        }
                    }
                }
                let bounds = if alpha_bounds.iter().all(|v| v.is_finite()) {
                    alpha_bounds
                } else {
                    all_bounds
                };
                if bounds.iter().any(|v| !v.is_finite()) {
                    return ([0., 0.], 1.);
                }
                let extent = (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]).max(1.);
                (
                    [(bounds[0] + bounds[2]) * 0.5, (bounds[1] + bounds[3]) * 0.5],
                    (cell[2].min(cell[3]) * 0.85 / extent).clamp(0.02, 4.),
                )
            });
            let middle = [cell[0] + cell[2] * 0.5, cell[1] + cell[3] * 0.5];
            for batch in crate::world_effects::Model::sample_oriented(
                &effect.parts,
                &effect.particles,
                time,
                true,
                0.,
            ) {
                self.texture(assets, &batch.texture);
                draws.push(Draw {
                    texture: batch.texture,
                    vertices: batch
                        .vertices
                        .into_iter()
                        .map(|(p, uv, opacity)| Vertex {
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
                        })
                        .collect(),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: Some(scissor),
                    blend: batch.blend,
                });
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
                self.texture(assets, &batch.texture);
                draws.push(Draw {
                    texture: batch.texture,
                    vertices: batch
                        .vertices
                        .into_iter()
                        .map(|(p, uv, opacity)| Vertex {
                            position: clip(
                                [ground[0] + p[0], ground[1] + p[1]],
                                (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                viewport,
                            ),
                            uv,
                            opacity,
                        })
                        .collect(),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: batch.blend,
                });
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
        let origin = [anchor[0] + effect.offset[0], anchor[1] + effect.offset[1]];
        for batch in crate::world_effects::Model::sample_oriented(
            &effect.parts,
            &effect.particles,
            seconds,
            looping,
            0.0,
        ) {
            self.texture(assets, &batch.texture);
            draws.push(Draw {
                texture: batch.texture,
                vertices: batch
                    .vertices
                    .into_iter()
                    .map(|(p, uv, opacity)| Vertex {
                        position: clip(
                            [origin[0] + p[0], origin[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity,
                    })
                    .collect(),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: batch.blend,
            });
        }
    }
    pub(super) fn counter_glyph(
        &mut self,
        assets: &mut Assets,
        red: bool,
        glyph: char,
        tint: Option<(u8, [u8; 3])>,
    ) -> Option<(String, [f32; 2])> {
        let key = match (red, tint) {
            (true, None) => format!("@ko-red-{glyph}"),
            (true, Some((id, _))) => format!("@ko-red-{id}-{glyph}"),
            (false, None) => format!("@ko-normal-{glyph}"),
            (false, Some((id, _))) => format!("@ko-xp-{id}-{glyph}"),
        };
        if !self.textures.contains_key(&key) && !self.missing.contains(&key) {
            let asset = if red {
                format!("c3/effect/CountR/CountR{glyph}.dds")
            } else {
                format!("c3/effect/CountB/CountB{glyph}.dds")
            };
            match assets.image(&asset) {
                Ok(raw) => {
                    let prepared = prepare_counter_glyph(&raw, tint);
                    self.upload(&key, prepared);
                }
                Err(_) => {
                    self.missing.insert(key.clone());
                }
            }
        }
        self.textures.get(&key).map(|t| (key, t.size))
    }
    pub(super) fn ko_emblem(&mut self, assets: &mut Assets) -> Option<[f32; 2]> {
        let key = "@ko-emblem";
        if !self.textures.contains_key(key) && !self.missing.contains(key) {
            match assets.image("data/pic/ko/ko.dds") {
                Ok(raw) => {
                    let opaque = raw.pixels().all(|p| p[3] == 255);
                    let prepared = if opaque {
                        image::RgbaImage::from_fn(raw.width(), raw.height(), |x, y| {
                            let [r, g, b, _] = raw.get_pixel(x, y).0;
                            let peak = r.max(g).max(b);
                            let alpha = if peak < 12 {
                                0
                            } else if peak < 48 {
                                ((u16::from(peak - 12) * 255) / 36) as u8
                            } else {
                                255
                            };
                            image::Rgba([r, g, b, alpha])
                        })
                    } else {
                        raw
                    };
                    self.upload(key, prepared);
                }
                Err(_) => {
                    self.missing.insert(key.to_owned());
                }
            }
        }
        self.textures.get(key).map(|t| t.size)
    }
    pub(super) fn draw_counter_run(
        &mut self,
        assets: &mut Assets,
        glyphs: &[char],
        style: CounterRunStyle,
    ) -> Option<CounterRun> {
        let mut items = Vec::with_capacity(glyphs.len());
        for &g in glyphs {
            let (key, size) = self.counter_glyph(assets, style.red, g, style.tint)?;
            let scale_h = if g == 'Z' { style.z_h } else { style.digit_h };
            let aspect = if size[1] > 0.0 {
                size[0] / size[1]
            } else {
                0.72
            };
            items.push((key, [scale_h * aspect, scale_h]));
        }
        if items.is_empty() {
            return None;
        }
        let total_w = items.iter().map(|(_, s)| s[0]).sum::<f32>()
            + style.spacing * (items.len().saturating_sub(1) as f32);
        Some(CounterRun { items, total_w })
    }
    pub(super) fn draw_kill_counter(
        &mut self,
        assets: &mut Assets,
        player_ground: [f32; 2],
        player_height: f32,
        draws: &mut Vec<Draw>,
    ) {
        let Some(ko) = self.ko_display else {
            self.xp_pop = None;
            return;
        };
        let viewport = self.logical();
        if let Some((xp_count, superman)) = ko.active_xp {
            // Native 0x4db83d: active XP replaces the bottom-right purple counter with large red CountK (CountR).
            let now = std::time::Instant::now();
            match self.xp_pop {
                Some((prev, _)) if prev != xp_count => self.xp_pop = Some((xp_count, now)),
                None => self.xp_pop = Some((xp_count, now)),
                _ => {}
            }
            let pop = self
                .xp_pop
                .map(|(_, started)| {
                    let e = started.elapsed().as_secs_f32();
                    if xp_count > 0 && e < 0.14 {
                        1.22 - 0.22 * (e / 0.14)
                    } else {
                        1.0
                    }
                })
                .unwrap_or(1.0);
            let glyphs: Vec<char> = xp_count
                .to_string()
                .chars()
                .chain(std::iter::once('Z'))
                .collect();
            if let Some(CounterRun { items, total_w }) = self.draw_counter_run(
                assets,
                &glyphs,
                CounterRunStyle {
                    red: true,
                    tint: None,
                    digit_h: 82.0 * pop,
                    z_h: 96.0 * pop,
                    spacing: -3.0 * pop,
                },
            ) {
                let mut x = (viewport[0] - total_w - 22.0).max(8.0);
                let y = (viewport[1] - 178.0).max(8.0);
                for (key, size) in items {
                    let dy = if key.ends_with('Z') { -7.0 * pop } else { 0.0 };
                    draws.push(Draw {
                        texture: key,
                        vertices: quad([x, y + dy], size, viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                    x += size[0] - 3.0 * pop;
                }
            }
            // Native 0x4b79b0: above hero shows Ko emblem + zero-padded green (Cyclone) or red (Superman) digits.
            let zoom = self.zoom.factor();
            let anchor_x = self.zoom_anchor[0] + (player_ground[0] - self.zoom_anchor[0]) * zoom;
            let anchor_y = self.zoom_anchor[1] + (player_ground[1] - self.zoom_anchor[1]) * zoom;
            if let Some(emblem_size) = self.ko_emblem(assets) {
                let ko_size = [emblem_size[0] * (2.0 / 3.0), emblem_size[1] * (2.0 / 3.0)];
                let ko_x = (anchor_x - ko_size[0] * 0.95)
                    .clamp(8.0, (viewport[0] - ko_size[0] - 8.0).max(8.0));
                let ko_y = (anchor_y - (player_height + 100.0) * zoom - ko_size[1] * 0.5)
                    .clamp(8.0, (viewport[1] - 150.0).max(8.0));
                draws.push(Draw {
                    texture: "@ko-emblem".into(),
                    vertices: quad([ko_x, ko_y], ko_size, viewport),
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
            let tint = if superman {
                Some((1_u8, [255, 0, 0]))
            } else {
                Some((0_u8, [0, 255, 0]))
            };
            let above: Vec<char> = format!("{:02}", xp_count).chars().collect();
            if let Some(CounterRun { items, total_w }) = self.draw_counter_run(
                assets,
                &above,
                CounterRunStyle {
                    red: false,
                    tint,
                    digit_h: 34.0,
                    z_h: 34.0,
                    spacing: -1.5,
                },
            ) {
                let mut x =
                    (anchor_x - total_w * 0.5).clamp(8.0, (viewport[0] - total_w - 8.0).max(8.0));
                let y = (anchor_y - (player_height + 126.0) * zoom)
                    .clamp(8.0, (viewport[1] - 150.0).max(8.0));
                for (key, size) in items {
                    draws.push(Draw {
                        texture: key,
                        vertices: quad([x, y], size, viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                    x += size[0] - 1.5;
                }
            }
            return;
        }
        self.xp_pop = None;
        let bonus = ko.xp_bonus.and_then(|(old_normal, added, ended_at)| {
            let elapsed = ended_at.elapsed().as_secs_f32();
            (added > 0 && elapsed < 3.0).then_some((old_normal, added, elapsed))
        });
        let shown_normal = match (ko.normal, bonus) {
            (Some(normal), Some((old_normal, added, elapsed))) => {
                let frac = (f64::from(elapsed) / 0.75).clamp(0.0, 1.0);
                Some(
                    old_normal
                        .saturating_add((f64::from(added) * frac).round() as u32)
                        .min(normal),
                )
            }
            (Some(normal), None) => Some(normal),
            (None, _) => None,
        };
        let mut center_x = (viewport[0] - 58.0).max(8.0);
        if let Some(normal) = shown_normal {
            let glyphs: Vec<char> = normal
                .to_string()
                .chars()
                .chain(std::iter::once('Z'))
                .collect();
            if let Some(CounterRun { items, total_w }) = self.draw_counter_run(
                assets,
                &glyphs,
                CounterRunStyle {
                    red: false,
                    tint: None,
                    digit_h: 48.0,
                    z_h: 56.0,
                    spacing: -2.0,
                },
            ) {
                let mut x = (viewport[0] - total_w - 20.0).max(8.0);
                center_x = x + total_w * 0.45;
                let y = (viewport[1] - 138.0).max(8.0);
                for (key, size) in items {
                    let dy = if key.ends_with('Z') { -4.0 } else { 0.0 };
                    draws.push(Draw {
                        texture: key,
                        vertices: quad([x, y + dy], size, viewport),
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                    x += size[0] - 2.0;
                }
            }
        }
        // Native 0x4dc1c7 / 0x4dc281: after active XP ends, float the red CountR bonus total above the counter for 3s.
        if let Some((_, added, elapsed)) = bonus {
            let glyphs: Vec<char> = added.to_string().chars().collect();
            if let Some(CounterRun { items, total_w }) = self.draw_counter_run(
                assets,
                &glyphs,
                CounterRunStyle {
                    red: true,
                    tint: None,
                    digit_h: 56.0,
                    z_h: 56.0,
                    spacing: -2.0,
                },
            ) {
                let fade = (1.0 - elapsed / 3.0).clamp(0.0, 1.0);
                let mut x =
                    (center_x - total_w * 0.5).clamp(8.0, (viewport[0] - total_w - 8.0).max(8.0));
                let y = (viewport[1] - 200.0 - elapsed * 10.0).max(8.0);
                for (key, size) in items {
                    let mut vertices = quad([x, y], size, viewport);
                    for v in &mut vertices {
                        v.opacity = fade;
                    }
                    draws.push(Draw {
                        texture: key,
                        vertices,
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                    x += size[0] - 2.0;
                }
            }
        }
    }
    pub(super) fn draw_portrait(
        &mut self,
        assets: &mut Assets,
        character: &Character,
        time: f32,
        rect: [f32; 4],
        draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = self.logical();
        let Some(scissor) =
            scaled_scissor(rect, self.scale, [self.config.width, self.config.height])
        else {
            return Ok(());
        };
        let fit = match self.portrait_fit {
            Some(fit) => fit,
            None => {
                let fit = crate::paperdoll::Fit::new(character)?;
                self.portrait_fit = Some(fit);
                fit
            }
        };
        for batch in crate::paperdoll::sample(character, fit, time) {
            self.texture(assets, &batch.texture);
            draws.push(Draw {
                texture: batch.texture,
                vertices: batch
                    .vertices
                    .into_iter()
                    .map(|(p, uv, opacity)| Vertex {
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
                    })
                    .collect(),
                depth_test: true,
                depth_write: batch.depth_write,
                // Outside the complete u32 identity space used by world actors.
                depth_group: 1_u64 << 32,
                scissor: Some(scissor),
                blend: batch.blend,
            });
        }
        Ok(())
    }
}
