use super::*;

pub(super) fn equipped_arrows(status: &sandbox_net::state::Snapshot) -> Option<u16> {
    if status.active_form().is_some()
        || status.is_ghost()
        || !status
            .items
            .iter()
            .any(|item| item.slot == 4 && item.kind / 1000 == 500)
    {
        return None;
    }
    let pack = status
        .items
        .iter()
        .find(|item| item.slot == 5 && (1_050_000..1_060_000).contains(&item.kind));
    Some(pack.map_or(0, |item| u16::from_le_bytes([item.raw[12], item.raw[13]])))
}

impl View {
    pub fn render(&mut self, character: &Character) -> (&RgbaImage, u64) {
        if self
            .render_cache
            .image
            .as_ref()
            .is_none_or(|(revision, _)| *revision != self.revision)
        {
            let shift = i64::from(self.height - 768);
            let mut image = RgbaImage::new(1024, self.height);
            let mut pending_tooltip = None;
            let mut gpu_tooltip = None;
            // Native 0x436338: orb backing, colored gauges, then the four
            // authored frame rectangles. Their alpha supplies the glass sheen.
            self.art(&mut image, "Progress45", 0, 0, 627 + shift);
            let capacities = self.display_capacities();
            let full_health = capacities[1] == Some(0);
            for (key, art, frame, x) in [
                (0, "Progress40", usize::from(full_health) * 2, 4_i64),
                (2, "Progress41", 0, 52_i64),
            ] {
                if key == 2 && full_health {
                    continue;
                }
                let maximum = capacities[key as usize / 2].or_else(|| {
                    (key == 0 && character.maximum_health > 0)
                        .then_some(u64::from(character.maximum_health))
                });
                if let Some(max) = maximum.filter(|v| *v > 0) {
                    let current = self
                        .status
                        .as_ref()
                        .and_then(|s| s.attributes.get(&key).copied())
                        .unwrap_or(u64::from(character.health));
                    let src = &self.art[art][frame];
                    if let Some([sx, sy, w, h]) = gauge_crop(src, current, max) {
                        let width = w.min(if key == 0 {
                            if full_health { 86 } else { 36 }
                        } else {
                            34
                        });
                        let crop = image::imageops::crop_imm(src, sx, sy, width, h);
                        image::imageops::overlay(
                            &mut image,
                            &crop.to_image(),
                            x,
                            681 + shift + i64::from(sy),
                        );
                    }
                }
            }
            if let Some(stamina) = self
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&9))
                .copied()
            {
                self.vertical(
                    &mut image,
                    ("Progress46", 0),
                    [8, 70],
                    [42, 685 + shift],
                    (stamina, 100),
                );
                if stamina > 100 {
                    self.vertical_top_down(
                        &mut image,
                        ("Progress47", 0),
                        [8, 35],
                        [42, 685 + shift],
                        (stamina - 100, 50),
                    );
                }
            }
            self.slice(
                &mut image,
                "Dialog4",
                0,
                [0, 112, 256, 144],
                [0, 624 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                0,
                [0, 0, 256, 54],
                [256, 715 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                1,
                [0, 0, 256, 54],
                [512, 715 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                1,
                [0, 64, 256, 54],
                [768, 715 + shift],
            );
            for frame in 0..4 {
                self.art(
                    &mut image,
                    "Dialog5",
                    frame,
                    82 + frame as i64 * 256,
                    695 + shift,
                );
            }
            if self.actions_open {
                self.art(&mut image, "Dialog22", 0, 283, 628 + shift);
            }
            if let Some(xp) = self
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&28))
                .copied()
            {
                self.vertical(
                    &mut image,
                    ("Progress42", 0),
                    [92, 92],
                    [0, 677 + shift],
                    (xp, 100),
                );
            }
            if let Some((current, maximum)) = self.experience_values().filter(|(_, m)| *m > 0) {
                let width = (u128::from(current.min(maximum)) * 398 / u128::from(maximum)) as u32;
                for y in 0..4_u32 {
                    let color = if y == 0 {
                        [241, 208, 110, 255]
                    } else if y < 3 {
                        [232, 163, 38, 255]
                    } else {
                        [171, 145, 108, 255]
                    };
                    for x in 0..width {
                        image.put_pixel(99 + x, 724 + self.height - 768 + y, image::Rgba(color));
                    }
                }
            }
            let arrows = self.status.as_ref().and_then(equipped_arrows);
            let [lock_x, _, lock_width, _] = Entry::ItemLock.bounds();
            let row_end = lock_x + lock_width;
            if let Some(amount) = arrows {
                // Conquer 0x4aa6c8 uses the same quiver for every arrow type.
                let x = row_end + 7.;
                let y = 642 + shift;
                self.art(&mut image, "NoArrow", 0, x as i64, y);
                let text = amount.to_string();
                for (offset, ink) in [(-1., [0, 0, 0]), (0., [255, 255, 255])] {
                    crate::labels::write_sized(
                        &mut image,
                        &self.font,
                        &text,
                        [x + offset, y as f32 + offset],
                        12.,
                        ink,
                    );
                }
            }
            if self.exp_visible {
                let x = if arrows.is_some() {
                    row_end + 48.
                } else {
                    275.
                };
                let text = self.experience_values().map_or_else(
                    || format!("EXP: {}", self.value(5)),
                    |(v, m)| format_level_exp_display(v, m),
                );
                let y = 675.0 + shift as f32;
                crate::labels::write_sized(
                    &mut image,
                    &self.font,
                    &text,
                    [x, y],
                    15.0,
                    [1, 245, 70],
                );
                if let Some((delta, at)) = self.exp_gain
                    && at.elapsed() < std::time::Duration::from_secs(2)
                {
                    let gain = format!("+{delta}");
                    crate::labels::write_sized(
                        &mut image,
                        &self.font,
                        &gain,
                        [x + 90., y],
                        15.0,
                        [1, 245, 70],
                    );
                }
            }
            self.draw_panels(&mut image, character);
            self.draw_controls(&mut image);
            if let Some((tip, rect)) = self.hover_tooltip(character) {
                if self.gpu_pointer {
                    gpu_tooltip = Some((tip, rect));
                } else {
                    let [x, y] = self.tooltip_origin([tip.width(), tip.height()], rect);
                    pending_tooltip = Some((tip, x, y));
                }
            }
            let mut image = if self.width > 1024 {
                let mut wide = footer_backing(&image, self.width);
                let status = matches!(
                    self.panel,
                    Some(
                        Panel::Status
                            | Panel::Equipment
                            | Panel::Skills
                            | Panel::Proficiencies
                            | Panel::Shop(_)
                            | Panel::Warehouse(_)
                            | Panel::Improve
                            | Panel::Embed(_)
                            | Panel::Enchant
                            | Panel::CraftItems
                            | Panel::Compose
                    )
                )
                .then(|| {
                    let width = self.left_panel_width();
                    let status = image::imageops::crop_imm(&image, 0, 65, width, 438).to_image();
                    for y in 65..503 {
                        for x in 0..width {
                            image.put_pixel(x, y, image::Rgba([0; 4]));
                        }
                    }
                    status
                });
                let inventory = self.inventory.then(|| {
                    let panel = image::imageops::crop_imm(&image, 754, 0, 270, 502).to_image();
                    for y in 0..502 {
                        for x in 754..1024 {
                            image.put_pixel(x, y, image::Rgba([0; 4]));
                        }
                    }
                    panel
                });
                image::imageops::overlay(&mut wide, &image, i64::from((self.width - 1024) / 2), 0);
                if let Some(panel) = inventory {
                    image::imageops::overlay(&mut wide, &panel, i64::from(self.width - 270), 0);
                }
                // The original left edge was clipped by the game window.
                // Reflect only the gold right rim about the orb's authored
                // center to close its missing left rim in the exposed gutter.
                let cap = exposed_gauge_rim(&self.art["Dialog4"][0]);
                image::imageops::overlay(
                    &mut wide,
                    &cap,
                    i64::from((self.width - 1024) / 2) - 6,
                    668 + i64::from(self.height - 768),
                );
                if let Some(status) = status {
                    image::imageops::overlay(&mut wide, &status, 0, 65);
                }
                wide
            } else {
                image
            };
            self.draw_chat(&mut image);
            self.render_social_panels(&mut image);
            self.draw_viewport_controls(&mut image);
            self.draw_skill_controls(&mut image);
            // Software portraits are evidence only; native redraws animate the
            // cached slot patches on the GPU without changing the HUD bitmap.
            if self.has_item_slots() && (self.portrait.is_some() || !self.gpu_pointer) {
                for slot in self.slot_frames.iter().filter(|s| !s.modal) {
                    image::imageops::overlay(
                        &mut image,
                        &slot.frames[0],
                        slot.rect[0] as i64
                            + if slot.rect[0] >= 754.0 {
                                i64::from(self.width - 1024)
                            } else {
                                0
                            },
                        slot.rect[1] as i64,
                    );
                }
            }
            if self.battle_power {
                self.draw_battle_power(&mut image);
            }
            if self.panel == Some(Panel::Equipment)
                && let Some(portrait) = &self.portrait
            {
                image::imageops::overlay(
                    &mut image,
                    portrait,
                    crate::paperdoll::ORIGIN[0],
                    crate::paperdoll::ORIGIN[1],
                );
            }
            // The communication controls are picked above the equipment and
            // inspection windows. Keep that order for animated GPU slots and
            // portraits too. The ordinary avatar strip needs no extra layer.
            let controls = self.communication_controls();
            let separate = self.gpu_pointer
                && self.has_item_slots()
                && controls.iter().any(|c| {
                    use communication::Control::*;
                    matches!(c.action, Background | Window | List | HelpWindow)
                });
            if separate {
                let mut layer = RgbaImage::new(self.width, self.height);
                self.draw_communication_controls(&mut layer, controls);
                self.render_cache.underlay = Some(image.clone());
                image::imageops::overlay(&mut image, &layer, 0, 0);
                self.render_cache.communication = Some(layer);
            } else {
                self.draw_communication_controls(&mut image, controls);
                self.render_cache.underlay = Some(image.clone());
                self.render_cache.communication = None;
            }
            let mut foreground = RgbaImage::new(self.width, self.height);
            let mut has_foreground = false;
            if self.market_modal() {
                self.draw_market_dialog(&mut foreground);
                has_foreground = true;
            } else if self.social_ui.confirming_broadcast || self.social_ui.deleting_name.is_some()
            {
                self.draw_broadcast_confirmation(&mut foreground);
                has_foreground = true;
            } else if self.purchase.is_some() {
                self.draw_purchase(&mut foreground);
                has_foreground = true;
            } else if self.drop_confirmation.is_some() {
                self.draw_drop(&mut foreground);
                has_foreground = true;
            }
            let allow_tip = !self.modal()
                || matches!(self.hover, Some(Action::UnlockItem(_)))
                    && self
                        .market_dialog_buttons()
                        .iter()
                        .any(|b| Some(b.0) == self.hover);
            if allow_tip && let Some((tip, x, y)) = pending_tooltip {
                image::imageops::overlay(&mut foreground, &tip, i64::from(x), i64::from(y));
                has_foreground = true;
            }
            self.render_cache.foreground = has_foreground.then_some(foreground);
            self.render_cache.tooltip = if allow_tip { gpu_tooltip } else { None };

            if !self.gpu_pointer && self.drag.as_ref().is_some_and(|d| d.active) {
                let mut layer = self.render_cache.foreground.take();
                if let Some((_, icon, [x, y])) = self.drag_layer() {
                    let image =
                        layer.get_or_insert_with(|| RgbaImage::new(self.width, self.height));
                    image::imageops::overlay(image, icon, x as i64, y as i64);
                }
                self.render_cache.foreground = layer;
            }
            if let Some(foreground) = &self.render_cache.foreground {
                image::imageops::overlay(&mut image, foreground, 0, 0);
            }
            self.render_cache.image = Some((self.revision, image));
        }
        let (revision, image) = self.render_cache.image.as_ref().expect("HUD composed");
        (image, *revision)
    }
}
