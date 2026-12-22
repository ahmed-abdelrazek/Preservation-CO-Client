use super::*;

const XP_SYMBOL_HEIGHT: f32 = 96.0;
const XP_SYMBOL_LIFT: f32 = 7.0;

// Conquer 0x4b79b0 places the bitmap in screen space. The digit effect
// has its own world-space anchor and follows scene magnification.
fn ko_positions(ground: [f32; 2], height: f32, size: [f32; 2], zoom: f32) -> ([f32; 2], [f32; 2]) {
    let x = ground[0] - (size[0] * 4.0 / 3.0).floor();
    let y = ground[1] - height - 140.0;
    let emblem = [x, y - (size[1] * 0.5).floor()];
    let digits = [
        ground[0] + (x + 2.0 * size[0] - ground[0]) * zoom,
        ground[1] - (height + 151.0) * zoom,
    ];
    (emblem, digits)
}

#[test]
fn ko_zoom_scales_the_digits_around_the_hero_and_keeps_the_emblem_fixed() {
    let layout = |zoom| ko_positions([512.0, 384.0], 0.0, [42.0, 21.0], zoom);
    assert_eq!(layout(1.0), ([456.0, 234.0], [540.0, 233.0]));
    assert_eq!(layout(2.0), ([456.0, 234.0], [568.0, 82.0]));
}

impl Renderer {
    pub(super) fn counter_glyph(
        &mut self,
        assets: &mut Assets,
        red: bool,
        glyph: char,
        tint: Option<(u8, [u8; 3])>,
    ) -> Option<(textures::TextureId, [f32; 2])> {
        let key = match (red, tint) {
            (true, None) => format!("@ko-red-{glyph}"),
            (true, Some((id, _))) => format!("@ko-red-{id}-{glyph}"),
            (false, None) => format!("@ko-normal-{glyph}"),
            (false, Some((id, _))) => format!("@ko-xp-{id}-{glyph}"),
        };
        if !self.textures.contains(&key) && !self.missing.contains(&key) {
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
        self.textures.get_by_name(&key).map(|(id, t)| (id, t.size))
    }
    pub(super) fn ko_emblem(
        &mut self,
        assets: &mut Assets,
    ) -> Option<(textures::TextureId, [f32; 2])> {
        let key = "@ko-emblem";
        if !self.textures.contains(key) && !self.missing.contains(key) {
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
        self.textures.get_by_name(key).map(|(id, t)| (id, t.size))
    }
    pub(super) fn draw_counter_run(
        &mut self,
        assets: &mut Assets,
        glyphs: &[char],
        style: CounterRunStyle,
    ) -> Option<CounterRun> {
        let mut items = Vec::with_capacity(glyphs.len());
        for &g in glyphs {
            let (id, size) = self.counter_glyph(assets, style.red, g, style.tint)?;
            let scale_h = if g == 'Z' { style.z_h } else { style.digit_h };
            let aspect = if size[1] > 0.0 {
                size[0] / size[1]
            } else {
                0.72
            };
            items.push((id, [scale_h * aspect, scale_h], g == 'Z'));
        }
        if items.is_empty() {
            return None;
        }
        let total_w = items.iter().map(|(_, s, _)| s[0]).sum::<f32>()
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
            let counter_start = self.scratch.arena.len();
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
                    z_h: XP_SYMBOL_HEIGHT * pop,
                    spacing: -3.0 * pop,
                },
            ) {
                let mut x = (viewport[0] - total_w - 22.0).max(8.0);
                let y = (viewport[1] - 178.0).max(8.0);
                for (texture, size, is_z) in items {
                    let dy = if is_z { -XP_SYMBOL_LIFT * pop } else { 0.0 };
                    let vertices = self.push_quad([x, y + dy], size, viewport);
                    draws.push(Draw {
                        texture,
                        vertices,
                        depth_test: false,
                        depth_write: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                    x += size[0] - 3.0 * pop;
                }
            }
            // CountK follows scene zoom. The emblem and digits have separate anchors.
            self.zoom_since(counter_start);
            // Native 0x4b79b0: above hero shows Ko emblem + zero-padded green (Cyclone) or red (Superman) digits.
            let zoom = self.zoom.factor();
            let emblem = self.ko_emblem(assets);
            let ko_size = emblem
                .map(|(_, size)| size.map(|v| (v * 2.0 / 3.0).floor()))
                .unwrap_or([42.0, 21.0]);
            let (origin, center) = ko_positions(player_ground, player_height, ko_size, zoom);
            if let Some((emblem_id, _)) = emblem {
                let vertices = self.push_quad(origin, ko_size, viewport);
                draws.push(Draw {
                    texture: emblem_id,
                    vertices,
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
                    digit_h: 34.0 * zoom,
                    z_h: 34.0 * zoom,
                    spacing: -1.5 * zoom,
                },
            ) {
                let mut x = center[0] - total_w * 0.5;
                let y = center[1] - 17.0 * zoom;
                for (texture, size, _) in items {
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
                    x += size[0] - 1.5 * zoom;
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
                for (texture, size, is_z) in items {
                    let dy = if is_z { -4.0 } else { 0.0 };
                    let vertices = self.push_quad([x, y + dy], size, viewport);
                    draws.push(Draw {
                        texture,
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
                for (texture, size, _) in items {
                    let vertices =
                        self.push_quad_with([x, y], size, viewport, |v| v.opacity = fade);
                    draws.push(Draw {
                        texture,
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
}
