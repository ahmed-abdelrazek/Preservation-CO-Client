use super::*;

fn form_digits(
    duration: std::time::Duration,
    elapsed: std::time::Duration,
) -> Option<(Vec<char>, bool)> {
    let seconds = duration.checked_sub(elapsed)?.as_secs();
    let width = if duration.as_secs() <= 100 { 2 } else { 3 };
    Some((format!("{seconds:0width$}").chars().collect(), seconds < 10))
}

#[test]
fn transformation_timer_pads_and_changes_color_in_the_last_ten_seconds() {
    use std::time::Duration;
    let sample =
        |total, elapsed| form_digits(Duration::from_secs(total), Duration::from_millis(elapsed));
    assert_eq!(sample(35, 25000), Some((vec!['1', '0'], false)));
    assert_eq!(sample(35, 25001), Some((vec!['0', '9'], true)));
    assert_eq!(sample(180, 179500), Some((vec!['0', '0', '0'], true)));
    assert_eq!(sample(35, 35001), None);
}

const MAX_WEATHER_TEXTURES: usize = 128;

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
        // These are standalone `Game3DEffect` holders that the original never
        // scales, so they are drawn at 100%. The bird still shrinks to fit a
        // window narrower than the original's.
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
    /// Conquer.exe 0x4aa3e1 uses truncated seconds, not the revive pulse.
    pub(super) fn draw_form_countdown(&mut self, assets: &mut Assets, draws: &mut Vec<Draw>) {
        let Some((start, duration)) = self.form_countdown else {
            return;
        };
        let Some((digits, urgent)) = form_digits(duration, start.elapsed()) else {
            return;
        };
        let tint = if urgent {
            (1, [255, 0, 0])
        } else {
            (2, [255, 255, 0])
        };
        let Some(run) = self.draw_counter_run(
            assets,
            &digits,
            CounterRunStyle {
                red: false,
                tint: Some(tint),
                digit_h: 44.,
                z_h: 44.,
                spacing: -2.,
            },
        ) else {
            return;
        };
        let viewport = self.logical();
        let mut x = viewport[0] - 200.;
        for (texture, size, _) in run.items {
            let vertices = self.push_quad([x, viewport[1] - 220.], size, viewport);
            draws.push(Draw {
                texture,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
            x += size[0] - 2.;
        }
    }
    /// Native `Conquer.exe 0x4a9066` / `0x4de50f`: 20-second `CountB` countdown at
    /// `(viewport_w - 80, viewport_h - 200)` with 1,000 ms steps and fade/zoom phases.
    pub(super) fn draw_revive_countdown(&mut self, assets: &mut Assets, draws: &mut Vec<Draw>) {
        let delay = sandbox_net::state::Snapshot::REVIVE_DELAY;
        let Some(started) = self.revive_started else {
            return;
        };
        let elapsed = started.elapsed();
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
    /// The `1009` firework bursts, anchored to the map: over the world and
    /// under the HUD.
    pub(super) fn draw_fireworks(
        &mut self,
        assets: &mut Assets,
        camera: [f32; 2],
        draws: &mut Vec<Draw>,
    ) {
        let viewport = self.logical();
        let mut sprites = std::mem::take(&mut self.fireworks);
        sprites.sort_unstable_by_key(|sprite| (sprite.colour, sprite.frame));
        for group in sprites.chunk_by(|a, b| (a.colour, a.frame) == (b.colour, b.frame)) {
            let path = crate::fireworks::frame_path(group[0].colour, group[0].frame);
            let Some(texture) = self.texture(assets, &path) else {
                continue;
            };
            let start = self.scratch.arena.len();
            for sprite in group {
                let corner = [
                    sprite.position[0] as f32 - camera[0],
                    sprite.position[1] as f32 - camera[1],
                ];
                let opacity = f32::from(sprite.opacity) / 255.;
                self.push_quad_with(corner, [16.; 2], viewport, |v| v.opacity = opacity);
            }
            self.zoom_since(start);
            draws.push(Draw {
                texture,
                vertices: start..self.scratch.arena.len(),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
        self.fireworks = sprites;
    }
    pub(super) fn draw_weather(
        &mut self,
        assets: &mut Assets,
        camera: [f32; 2],
        draws: &mut Vec<Draw>,
    ) {
        if self.weather.is_empty() {
            self.textures
                .retain(|path, _| !path.starts_with("@weather/"));
            return;
        }
        self.prune_weather_textures();
        let art = self
            .weather_art
            .take()
            .unwrap_or_else(|| match assets.read("ani/weather.ani") {
                Ok(catalog) => crate::weather::art(&catalog),
                Err(error) => {
                    eprintln!("Weather art unavailable: {error}");
                    Default::default()
                }
            });
        let shapes = std::mem::take(&mut self.weather);
        let viewport = self.logical();
        // Lines and dots are flat colours: one batch per colour.
        let mut flat = std::collections::BTreeMap::<u32, Vec<([[f32; 2]; 4], f32)>>::new();
        for shape in &shapes {
            match *shape {
                crate::weather::Shape::Line { from, to, color } => flat
                    .entry(color & 0xff_ffff)
                    .or_default()
                    .push((line_quad(from, to), alpha(color))),
                crate::weather::Shape::Dot { at, color } => {
                    let [x, y] = at.map(|v| v as f32);
                    flat.entry(color & 0xff_ffff).or_default().push((
                        [[x, y], [x + 2., y], [x + 2., y + 2.], [x, y + 2.]],
                        alpha(color),
                    ));
                }
                crate::weather::Shape::Sprite {
                    section,
                    frame,
                    at,
                    anchored,
                    opacity,
                    tint,
                } => {
                    let Some(path) = art.get(section).and_then(|f| f.get(frame as usize)) else {
                        continue;
                    };
                    let texture = match tint {
                        None => self.texture(assets, path),
                        Some(rgb) => self.tinted(assets, path, rgb),
                    };
                    let Some(texture) = texture else {
                        continue;
                    };
                    let key = tint.map_or_else(|| path.clone(), |rgb| tint_key(path, rgb));
                    let Some(size) = self.textures.get_by_name(&key).map(|(_, t)| t.size) else {
                        continue;
                    };
                    let camera = if anchored { camera } else { [0.; 2] };
                    let corner = [at[0] as f32 - camera[0], at[1] as f32 - camera[1]];
                    let opacity = f32::from(opacity) / 255.;
                    let start = self.scratch.arena.len();
                    self.push_quad_with(corner, size, viewport, |v| v.opacity = opacity);
                    self.zoom_since(start);
                    let end = self.scratch.arena.len();
                    match draws.last_mut() {
                        Some(last) if last.texture == texture && last.vertices.end == start => {
                            last.vertices.end = end;
                        }
                        _ => draws.push(overlay_draw(texture, start..end)),
                    }
                }
            }
        }
        for (rgb, quads) in flat {
            let key = format!("@weather/{rgb:06x}");
            let Some(texture) = self.textures.id(&key).or_else(|| {
                let [_, r, g, b] = rgb.to_be_bytes();
                self.upload(
                    &key,
                    image::RgbaImage::from_pixel(1, 1, image::Rgba([r, g, b, 255])),
                )
            }) else {
                continue;
            };
            let vertices = self.push_vertices(quads.iter().flat_map(|(corners, opacity)| {
                [0, 1, 2, 0, 2, 3].map(|i| Vertex {
                    position: clip(corners[i], 0.9, viewport),
                    uv: [0.5, 0.5],
                    opacity: *opacity,
                    brightness: 1.,
                })
            }));
            self.zoom_since(vertices.start);
            draws.push(overlay_draw(texture, vertices));
        }
        self.weather = shapes;
        self.weather_art = Some(art);
    }
    fn prune_weather_textures(&mut self) {
        let count = self
            .textures
            .keys()
            .filter(|path| path.starts_with("@weather/"))
            .count();
        if count < MAX_WEATHER_TEXTURES {
            return;
        }
        let recent = self.frame.saturating_sub(1);
        self.textures
            .retain(|path, texture| !path.starts_with("@weather/") || texture.used.get() >= recent);
        let remaining = self
            .textures
            .keys()
            .filter(|path| path.starts_with("@weather/"))
            .count();
        if remaining >= MAX_WEATHER_TEXTURES {
            self.textures
                .retain(|path, _| !path.starts_with("@weather/"));
        }
    }
    /// A copy of `path` multiplied by `rgb`, for coloured rain splashes.
    fn tinted(&mut self, assets: &mut Assets, path: &str, rgb: u32) -> Option<textures::TextureId> {
        let key = tint_key(path, rgb);
        if let Some(id) = self.textures.id(&key) {
            return Some(id);
        }
        let mut image = assets.image(path).ok()?;
        let [_, r, g, b] = rgb.to_be_bytes();
        for pixel in image.pixels_mut() {
            for (channel, tint) in pixel.0.iter_mut().zip([r, g, b]) {
                *channel = (u16::from(*channel) * u16::from(tint) / 255) as u8;
            }
        }
        self.upload(&key, image)
    }
}

fn tint_key(path: &str, rgb: u32) -> String {
    format!("@weather/{rgb:06x}/{path}")
}

fn alpha(argb: u32) -> f32 {
    f32::from(argb.to_be_bytes()[0]) / 255.
}

/// The corners of a one-pixel line between two pixel centres.
fn line_quad(from: [i32; 2], to: [i32; 2]) -> [[f32; 2]; 4] {
    let [a, b] = [from, to].map(|p| p.map(|v| v as f32 + 0.5));
    let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    let length = dx.hypot(dy);
    let [nx, ny] = if length < 1. {
        [0.5, 0.]
    } else {
        [-dy / length * 0.5, dx / length * 0.5]
    };
    let end = if length < 1. { [a[0], a[1] + 1.] } else { b };
    [
        [a[0] + nx, a[1] + ny],
        [end[0] + nx, end[1] + ny],
        [end[0] - nx, end[1] - ny],
        [a[0] - nx, a[1] - ny],
    ]
}

fn overlay_draw(texture: textures::TextureId, vertices: std::ops::Range<usize>) -> Draw {
    Draw {
        texture,
        vertices,
        depth_test: false,
        depth_write: false,
        depth_group: 0,
        scissor: None,
        blend: Blend::Alpha,
    }
}
