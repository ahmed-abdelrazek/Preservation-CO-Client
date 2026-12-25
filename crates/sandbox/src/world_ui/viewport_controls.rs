use super::*;
impl View {
    pub(super) fn draw_notices(&self, image: &mut RgbaImage, now: std::time::Instant) {
        for (i, notice) in self.active_notices(now).into_iter().rev().enumerate() {
            let y = 50.0 - i as f32 * 14.0;
            let tag = if notice.personal {
                [255, 0, 255]
            } else {
                [0, 255, 0]
            };
            crate::labels::write(image, &self.font, "[System]", [2.0, y], tag);
            let prefix_w: f32 = "[System]"
                .chars()
                .map(|c| self.font.metrics(c, 12.0).advance_width)
                .sum();
            let msg_color = super::render::notice_color(notice, now);
            crate::labels::write(
                image,
                &self.font,
                &notice.text,
                [2.0 + prefix_w, y],
                msg_color,
            );
        }
    }

    pub(super) fn render_gm_notice_strip(
        &self,
        gm: &sandbox_net::state::GmNotice,
        now: std::time::Instant,
    ) -> (RgbaImage, f32) {
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let body_color = super::render::gm_notice_color(gm, now);
        let tag_color = if gm.flash {
            body_color
        } else if gm.personal {
            [255, 0, 255]
        } else {
            [0, 255, 0]
        };
        let mut segments: Vec<(String, [u8; 3])> = vec![("[GM]".into(), tag_color)];
        if !gm.sender.is_empty() && !gm.sender.eq_ignore_ascii_case("SYSTEM") {
            let name_color = if gm.flash {
                body_color
            } else {
                [170, 255, 170]
            };
            let text_color = if gm.flash {
                body_color
            } else {
                [255, 255, 255]
            };
            let recipient = if gm.recipient.eq_ignore_ascii_case("ALLUSERS") {
                "All"
            } else {
                gm.recipient.as_str()
            };
            segments.push((gm.sender.clone(), name_color));
            segments.push((" speaks to ".into(), text_color));
            if !recipient.is_empty() {
                segments.push((recipient.to_owned(), name_color));
                segments.push((" : ".into(), text_color));
            } else {
                segments.push((": ".into(), text_color));
            }
        }
        segments.push((gm.text.clone(), body_color));

        let base_x = 100.0 + ((self.width.saturating_sub(1024)) / 2) as f32;
        let max_w = 912.0_f32.min((self.width as f32 - base_x - 12.0).max(120.0));
        let mut lines: Vec<Vec<(String, [u8; 3])>> = vec![Vec::new()];
        let mut line_w = 0.0_f32;
        for (seg_idx, (text, color)) in segments.into_iter().enumerate() {
            let emotes = seg_idx > 0;
            let mut rest = text.as_str();
            while !rest.is_empty() {
                let seg_w = super::chat_text::width(&font, rest);
                if line_w + seg_w <= max_w {
                    lines.last_mut().unwrap().push((rest.to_owned(), color));
                    line_w += seg_w;
                    break;
                }
                let mut pos = 0;
                while pos < rest.len() {
                    let next = super::text_edit::step_right(rest, pos, emotes);
                    if next <= pos {
                        break;
                    }
                    let candidate_w = super::chat_text::width(&font, &rest[..next]);
                    if line_w + candidate_w > max_w {
                        if pos == 0 && line_w == 0.0 {
                            pos = next;
                        }
                        break;
                    }
                    pos = next;
                }
                if pos == 0 {
                    lines.push(Vec::new());
                    line_w = 0.0;
                    continue;
                }
                let (head, tail) = rest.split_at(pos);
                lines.last_mut().unwrap().push((head.to_owned(), color));
                rest = tail;
                if !rest.is_empty() {
                    lines.push(Vec::new());
                    line_w = 0.0;
                } else {
                    line_w += super::chat_text::width(&font, head);
                }
            }
        }
        if lines.len() > 1 && lines.last().is_some_and(Vec::is_empty) {
            lines.pop();
        }
        const PAD_TOP: f32 = 4.0;
        let target_y = (((self.height as i32 - 142) / 2) - 14 * lines.len() as i32).max(80) as f32;
        let strip_h = (4 + lines.len() as u32 * 14 + 6).max(24);
        let mut strip = RgbaImage::new(self.width, strip_h);
        for (line_idx, row) in lines.into_iter().enumerate() {
            let mut x = base_x;
            let y = PAD_TOP + line_idx as f32 * 14.0;
            for (seg, color) in row {
                x = self.chat_line(&mut strip, &font, &seg, [x, y], color);
            }
        }
        (strip, (target_y - PAD_TOP).max(0.0))
    }

    pub(super) fn draw_gm_notice(&self, image: &mut RgbaImage, now: std::time::Instant) {
        if let Some(gm) = self.active_gm_notice(now) {
            let (strip, y) = self.render_gm_notice_strip(gm, now);
            image::imageops::overlay(image, &strip, 0, y.round() as i64);
        }
    }

    pub(super) fn draw_viewport_controls(&self, image: &mut RgbaImage) {
        if !self.gpu_pointer {
            let now = std::time::Instant::now();
            self.draw_notices(image, now);
            self.draw_gm_notice(image, now);
        }
        // Native 2D status icons (e.g. Nobility KnightIcon_* from effect.ani) when no 3D effect applies.
        for cell in self.status_cells() {
            if cell.effect.is_some() {
                continue;
            }
            if let Some(icon_name) = &cell.icon
                && let Some(frames) = self.art.get(icon_name)
                && let Some(icon) = frames.first()
            {
                let cropped = crop_opaque(icon);
                let target = (cell.rect[2].min(cell.rect[3]) * 0.85).max(1.0);
                let max_dim = cropped.width().max(cropped.height()).max(1) as f32;
                let w = ((cropped.width() as f32 * target / max_dim).round() as u32).max(1);
                let h = ((cropped.height() as f32 * target / max_dim).round() as u32).max(1);
                let mut scaled =
                    image::imageops::resize(&cropped, w, h, image::imageops::FilterType::Lanczos3);
                let x = (cell.rect[0] + (cell.rect[2] - w as f32) * 0.5).round() as i64;
                let y = (cell.rect[1] + (cell.rect[3] - h as f32) * 0.5).round() as i64;
                // Match the GPU status pass underneath the HUD. Blend only the
                // icon-sized intersection, preserving translucent window pixels.
                image::imageops::overlay(&mut scaled, image, -x, -y);
                image::imageops::replace(image, &scaled, x, y);
            }
        }
        // Left-edge chat line limiter [Slider0] + Check Broadcast [ad_query] above it.
        let knob = self.chat_slider_knob_rect();
        self.art(
            image,
            "Slider0",
            usize::from(self.pressed == Some(Action::ChatSlider)),
            knob[0] as i64,
            knob[1] as i64,
        );
        let bc = self.broadcast_button_rect();
        if self.art.contains_key("ad_query") {
            self.art(
                image,
                "ad_query",
                usize::from(self.broadcasts_open || self.pressed == Some(Action::CheckBroadcast)),
                bc[0] as i64,
                bc[1] as i64,
            );
        } else {
            let mut box_img = RgbaImage::from_pixel(20, 20, image::Rgba([32, 42, 64, 210]));
            border_rgba(
                &mut box_img,
                [0.0, 0.0, 20.0, 20.0],
                image::Rgba([205, 180, 90, 255]),
            );
            image::imageops::overlay(image, &box_img, bc[0] as i64 + 1, bc[1] as i64 + 1);
            crate::labels::write(
                image,
                &self.font,
                "B",
                [bc[0] + 6.0, bc[1] + 4.0],
                [255, 230, 120],
            );
        }
        // Top-right Path Finding [0-304] / [path_auto] below minimap (native 0x413470).
        // Hidden while the top-right Inventory panel is open so it does not clip through.
        if !self.inventory {
            let pr = self.path_button_rect(self.width);
            if self.art.contains_key("path_auto") {
                let frame = if self.pressed == Some(Action::PathFinding) {
                    3
                } else if self.path_open || self.hover == Some(Action::PathFinding) {
                    1
                } else {
                    0
                };
                self.art(image, "path_auto", frame, pr[0] as i64, pr[1] as i64);
            } else {
                let mut btn = RgbaImage::from_pixel(
                    pr[2] as u32,
                    pr[3] as u32,
                    image::Rgba([26, 30, 38, 220]),
                );
                border_rgba(
                    &mut btn,
                    [0.0, 0.0, pr[2], pr[3]],
                    image::Rgba([196, 175, 118, 255]),
                );
                image::imageops::overlay(image, &btn, pr[0] as i64, pr[1] as i64);
                crate::labels::write(
                    image,
                    &self.font,
                    "Path Finding",
                    [pr[0] + 10.0, pr[1] + 5.0],
                    [245, 235, 200],
                );
            }
        }

        if self.path_open {
            let main = self.path_main_menu_rect(self.width);
            let categories = self.map_destinations.categories_for_map(self.current_map);
            let count = categories.len().min(12);
            if self.art.contains_key("path_title") {
                self.art(image, "path_title", 0, main[0] as i64, main[1] as i64);
            } else {
                let mut hdr = RgbaImage::from_pixel(170, 32, image::Rgba([18, 28, 52, 235]));
                border_rgba(
                    &mut hdr,
                    [0.0, 0.0, 170.0, 32.0],
                    image::Rgba([90, 145, 220, 255]),
                );
                image::imageops::overlay(image, &hdr, main[0] as i64, main[1] as i64);
                crate::labels::write(
                    image,
                    &self.font,
                    "Pathfinding",
                    [main[0] + 38.0, main[1] + 8.0],
                    [255, 230, 140],
                );
            }
            if categories.is_empty() {
                let row_y = main[1] + 32.0;
                if self.art.contains_key("path_target") {
                    self.art(image, "path_target", 0, main[0] as i64, row_y as i64);
                }
                crate::labels::write(
                    image,
                    &self.font,
                    "No destinations",
                    [main[0] + 31.0, row_y + 8.0],
                    [200, 200, 200],
                );
            } else {
                for (i, cat) in categories.iter().take(12).enumerate() {
                    let row_y = main[1] + 32.0 + i as f32 * 32.0;
                    let hovered = self.hover == Some(Action::PathCategory(i));
                    let pressed = self.pressed == Some(Action::PathCategory(i));
                    let active_parent = self.path_category == Some(i)
                        && !self.map_destinations.children(cat.id).is_empty();
                    if self.art.contains_key("path_target") {
                        let frame = if pressed {
                            3
                        } else if hovered || active_parent {
                            1
                        } else {
                            0
                        };
                        self.art(image, "path_target", frame, main[0] as i64, row_y as i64);
                    } else {
                        let fill = if hovered || active_parent {
                            image::Rgba([38, 64, 112, 235])
                        } else {
                            image::Rgba([20, 30, 54, 230])
                        };
                        let mut row = RgbaImage::from_pixel(170, 32, fill);
                        border_rgba(
                            &mut row,
                            [0.0, 0.0, 170.0, 32.0],
                            image::Rgba([70, 115, 185, 255]),
                        );
                        image::imageops::overlay(image, &row, main[0] as i64, row_y as i64);
                    }
                    let color = if hovered || active_parent {
                        [255, 235, 130]
                    } else {
                        [255, 255, 255]
                    };
                    crate::labels::write(
                        image,
                        &self.font,
                        &cat.title,
                        [main[0] + 31.0, row_y + 8.0],
                        color,
                    );
                }
            }
            let bottom_y = main[1] + 32.0 + count.max(1) as f32 * 32.0;
            if self.art.contains_key("path_bottom") {
                self.art(image, "path_bottom", 0, main[0] as i64, bottom_y as i64);
            }
            if let Some(sub) = self.path_sub_menu_rect(self.width, self.height)
                && let Some(cat_idx) = self.path_category
                && let Some(cat) = categories.get(cat_idx)
            {
                let kids = self.map_destinations.children(cat.id);
                let sub_count = kids.len().min(12);
                if self.art.contains_key("path_menutitle") {
                    self.art(image, "path_menutitle", 0, sub[0] as i64, sub[1] as i64);
                } else {
                    let mut cap = RgbaImage::from_pixel(170, 17, image::Rgba([18, 28, 52, 235]));
                    border_rgba(
                        &mut cap,
                        [0.0, 0.0, 170.0, 17.0],
                        image::Rgba([90, 145, 220, 255]),
                    );
                    image::imageops::overlay(image, &cap, sub[0] as i64, sub[1] as i64);
                }
                for (j, dest) in kids.into_iter().take(12).enumerate() {
                    let row_y = sub[1] + 17.0 + j as f32 * 32.0;
                    let hovered = self.hover == Some(Action::PathSub(j));
                    let pressed = self.pressed == Some(Action::PathSub(j));
                    if self.art.contains_key("path_target") {
                        let frame = if pressed {
                            3
                        } else if hovered {
                            1
                        } else {
                            0
                        };
                        self.art(image, "path_target", frame, sub[0] as i64, row_y as i64);
                    } else {
                        let fill = if hovered {
                            image::Rgba([38, 64, 112, 235])
                        } else {
                            image::Rgba([20, 30, 54, 230])
                        };
                        let mut row = RgbaImage::from_pixel(170, 32, fill);
                        border_rgba(
                            &mut row,
                            [0.0, 0.0, 170.0, 32.0],
                            image::Rgba([70, 115, 185, 255]),
                        );
                        image::imageops::overlay(image, &row, sub[0] as i64, row_y as i64);
                    }
                    let color = if hovered {
                        [255, 235, 130]
                    } else {
                        [255, 255, 255]
                    };
                    crate::labels::write(
                        image,
                        &self.font,
                        &dest.title,
                        [sub[0] + 31.0, row_y + 8.0],
                        color,
                    );
                }
                let sub_bottom_y = sub[1] + 17.0 + sub_count as f32 * 32.0;
                if self.art.contains_key("path_bottom") {
                    self.art(image, "path_bottom", 0, sub[0] as i64, sub_bottom_y as i64);
                }
            }
        }
        self.draw_inspection(image);
    }
}
