use super::*;
impl View {
    pub(super) fn draw_viewport_controls(&self, image: &mut RgbaImage) {
        let now = std::time::Instant::now();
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
                let scaled =
                    image::imageops::resize(&cropped, w, h, image::imageops::FilterType::Lanczos3);
                image::imageops::overlay(
                    image,
                    &scaled,
                    (cell.rect[0] + (cell.rect[2] - w as f32) * 0.5).round() as i64,
                    (cell.rect[1] + (cell.rect[3] - h as f32) * 0.5).round() as i64,
                );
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
        if let Some(inspected) = self
            .status
            .as_ref()
            .and_then(|s| s.inspected_equipment.as_ref())
        {
            let mut panel = RgbaImage::from_pixel(220, 276, image::Rgba([18, 20, 26, 230]));
            border_rgba(
                &mut panel,
                [0.0, 0.0, 220.0, 276.0],
                image::Rgba([196, 175, 118, 255]),
            );
            image::imageops::overlay(image, &panel, 266, 110);
            crate::labels::write(
                image,
                &self.font,
                &format!("Equipment: {}", inspected.target_name),
                [276.0, 118.0],
                [255, 225, 120],
            );
            self.art(
                image,
                "Button5",
                usize::from(self.pressed == Some(Action::CloseInspect)),
                468,
                116,
            );
            for (i, item) in inspected.items.iter().take(16).enumerate() {
                let slot_r = [
                    276.0 + (i % 4) as f32 * 48.0,
                    148.0 + (i / 4) as f32 * 48.0,
                    40.0,
                    40.0,
                ];
                let mut cell = RgbaImage::from_pixel(40, 40, image::Rgba([12, 14, 18, 200]));
                border_rgba(
                    &mut cell,
                    [0.0, 0.0, 40.0, 40.0],
                    image::Rgba([120, 120, 130, 220]),
                );
                image::imageops::overlay(image, &cell, slot_r[0] as i64, slot_r[1] as i64);
                self.item_icon(image, item.kind, item.color, slot_r);
            }
        }
    }
}
