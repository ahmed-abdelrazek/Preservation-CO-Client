use super::*;
impl View {
    pub(super) fn art(&self, image: &mut RgbaImage, name: &str, frame: usize, x: i64, y: i64) {
        if let Some(frames) = self.art.get(name) {
            image::imageops::overlay(image, &frames[frame.min(frames.len() - 1)], x, y);
        }
    }
    pub(super) fn item_icon(&self, image: &mut RgbaImage, kind: u32, color: u16, rect: [f32; 4]) {
        if let Some(icon) = self.catalog.icons.get(&self.catalog.icon_key(kind, color)) {
            let scale = (rect[2] / icon.width() as f32)
                .min(rect[3] / icon.height() as f32)
                .min(1.0);
            let w = (icon.width() as f32 * scale).round().max(1.0) as u32;
            let h = (icon.height() as f32 * scale).round().max(1.0) as u32;
            let fitted = image::imageops::resize(icon, w, h, image::imageops::FilterType::Lanczos3);
            image::imageops::overlay(
                image,
                &fitted,
                (rect[0] + (rect[2] - w as f32) * 0.5) as i64,
                (rect[1] + (rect[3] - h as f32) * 0.5) as i64,
            );
        }
    }
    pub(super) fn slice(
        &self,
        image: &mut RgbaImage,
        name: &str,
        frame: usize,
        source: [u32; 4],
        dest: [i64; 2],
    ) {
        let src = &self.art[name][frame];
        let crop = image::imageops::crop_imm(src, source[0], source[1], source[2], source[3]);
        image::imageops::overlay(image, &crop.to_image(), dest[0], dest[1]);
    }
    pub(super) fn available_points(&self) -> u64 {
        let confirmed = self
            .status
            .as_ref()
            .and_then(|s| s.attributes.get(&11))
            .copied()
            .unwrap_or(0);
        self.allocation
            .as_ref()
            .map_or(confirmed, |a| confirmed.min(a.expected[4]))
    }
    pub(super) fn value(&self, key: u32) -> String {
        if let Some(allocation) = &self.allocation
            && let Some(index) = [16, 17, 15, 14, 11].iter().position(|k| *k == key)
        {
            return allocation.expected[index].to_string();
        }
        self.status
            .as_ref()
            .and_then(|s| s.attributes.get(&key))
            .map_or_else(|| "--".into(), ToString::to_string)
    }
    pub fn maximum_health(&self) -> Option<u64> {
        self.status.as_ref().and_then(|s| self.vitals.maxima(s)[0])
    }
    pub fn prepare_portrait(&mut self, assets: &mut Assets, character: &Character) {
        if self.panel != Some(Panel::Equipment) {
            return;
        }
        let key = format!(
            "{}:{}:{:?}",
            character.body_id,
            character.weapon_action,
            character
                .parts
                .iter()
                .map(|p| (&p.texture, &p.mesh.name))
                .collect::<Vec<_>>()
        );
        if self.portrait_key == key {
            return;
        }
        self.portrait_key = key;
        match crate::paperdoll::Fit::new(character)
            .and_then(|fit| crate::paperdoll::render(assets, character, fit, 0.0))
        {
            Ok(image) => self.portrait = Some(image),
            Err(error) => {
                self.portrait = None;
                eprintln!("Equipment portrait unavailable: {error}");
            }
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn portrait_rect(&self, viewport: [f32; 2]) -> Option<[f32; 4]> {
        if self.panel != Some(Panel::Equipment) {
            return None;
        }
        let r = viewport_rect(viewport);
        let sx = r[2] / self.width as f32;
        let sy = r[3] / self.height as f32;
        Some([
            r[0] + crate::paperdoll::ORIGIN[0] as f32 * sx,
            r[1] + crate::paperdoll::ORIGIN[1] as f32 * sy,
            crate::paperdoll::SIZE[0] as f32 * sx,
            crate::paperdoll::SIZE[1] as f32 * sy,
        ])
    }
    /// HUD-space origin of a tooltip of `size` for the hovered control `rect`.
    /// It follows the cursor, or hangs from the control when there is none.
    pub(super) fn tooltip_origin(&self, size: [u32; 2], rect: [f32; 4]) -> [u32; 2] {
        let [width, height] = size;
        if matches!(self.hover, Some(Action::StatusIcon(_))) {
            let x = rect[0]
                .max(0.0)
                .min(self.width.saturating_sub(width) as f32) as u32;
            let y = (rect[1] + rect[3] + 2.0)
                .max(0.0)
                .min(self.height.saturating_sub(height) as f32) as u32;
            return [x, y];
        }
        if matches!(
            self.hover,
            Some(Action::PathCategory(_) | Action::PathSub(_))
        ) {
            return path_tooltip_origin(size, rect, self.height);
        }
        let cursor = if self.cursor[0] >= 0.0 {
            self.cursor
        } else {
            [rect[0] + 56.0, rect[1] + rect[3]]
        };
        let x = (cursor[0] - 56.0)
            .max(0.0)
            .min(self.width.saturating_sub(width) as f32) as u32;
        let above_footer = rect[1] >= 697.0 + (self.height - 768) as f32;
        let y = (if above_footer {
            rect[1] - height as f32 - 6.0
        } else {
            cursor[1] + 18.0
        })
        .max(0.0)
        .min(self.height.saturating_sub(height) as f32) as u32;
        [x, y]
    }
    /// The carried icon, if a drag is active: texture key, art, HUD origin.
    pub(super) fn drag_layer(&self) -> Option<(String, &RgbaImage, [f32; 2])> {
        let drag = self.drag.as_ref().filter(|d| d.active)?;
        if let DragSource::Shortcut {
            binding: crate::hotbar::Binding::Social(social),
            ..
        } = &drag.source
        {
            let name = format!("ButtonA{}", social.id());
            let art = &self.art.get(&name)?[0];
            return Some((
                format!("@hud-drag/{name}"),
                art,
                [self.cursor[0] - 17.0, self.cursor[1] - 17.0],
            ));
        }
        let key = self
            .catalog
            .icon_key(drag.source.icon().0, drag.source.icon().1);
        let icon = self.catalog.icons.get(&key)?;
        Some((
            format!("@hud-drag/{key}"),
            icon,
            [self.cursor[0] - 20.0, self.cursor[1] - 20.0],
        ))
    }
    pub fn gpu_layers(&mut self, character: &Character) -> GpuLayers<'_> {
        let xp_row = self
            .tray_buttons()
            .iter()
            .any(|(_, r, _)| r[1] == 545.0 + 50.0 + (self.height - 768) as f32);
        if self.xp_row_logged != Some(xp_row) {
            self.xp_row_logged = Some(xp_row);
            sandbox_net::trace::line(format_args!(
                "xp row visible={xp_row} dismissed={} ready={} group={} open={}",
                self.xp_dismissed,
                self.status.as_ref().is_some_and(|s| s.xp_ready()),
                self.skill_group(1).len(),
                self.skills_open
            ));
        }
        if !self.gpu_pointer {
            // Drop any baked tooltip/drag from the cache composed so far.
            self.gpu_pointer = true;
            self.revision = self.revision.wrapping_add(1);
        }
        // A hovered status tooltip shows a live countdown: recompose once a second.
        if matches!(self.hover, Some(Action::StatusIcon(_))) {
            let second = self.status_epoch.elapsed().as_secs();
            if second != self.status_tick {
                self.status_tick = second;
                self.revision = self.revision.wrapping_add(1);
            }
        }
        let now = std::time::Instant::now();
        let active_notices = self.active_notices(now);
        let flashing = active_notices
            .iter()
            .any(|n| n.flash_until.is_some_and(|until| until > now));
        let flash_tick = (self.status_epoch.elapsed().as_millis() / 250) as u64;
        if active_notices.len() != self.notice_count
            || (flashing && flash_tick != self.notice_flash_tick)
        {
            self.notice_count = active_notices.len();
            self.notice_flash_tick = flash_tick;
            self.revision = self.revision.wrapping_add(1);
        }
        let status_effects = self
            .status_cells()
            .into_iter()
            .filter_map(|c| Some((c.effect?, c.rect)))
            .collect();
        self.render(character);
        let tooltip = self.tooltip.as_ref().map(|(image, rect)| {
            let [x, y] = self.tooltip_origin([image.width(), image.height()], *rect);
            (image, [x as f32, y as f32])
        });
        GpuLayers {
            tooltip,
            drag: self.drag_layer(),
            xp_bar: self
                .status
                .as_ref()
                .filter(|s| {
                    let flags = s.attributes.get(&26).copied().unwrap_or(0);
                    flags & 0x10 != 0 && flags & 0x84_0000 == 0 && flags & 0x20 == 0
                })
                .and_then(|s| s.xp_started)
                .and_then(|start| crate::xp_timer::bar(start.elapsed(), [self.width, self.height])),
            xp_blocks: (
                self.art.get("XpBlock").map_or(&[], Vec::as_slice),
                self.status.as_ref().and_then(|s| {
                    let flags = s.attributes.get(&26).copied().unwrap_or(0);
                    if flags & 0x10 != 0 || flags & 0x20 != 0 || flags & 0x84_0000 == 0 {
                        return None;
                    }
                    let extra = u32::try_from(*s.attributes.get(&22)?).ok()?;
                    crate::xp_timer::blocks(
                        extra,
                        s.xp_active_since?.elapsed(),
                        [self.width, self.height],
                    )
                }),
            ),

            image: self.underlay.as_ref().expect("HUD underlay composed"),
            foreground: self.foreground.as_ref(),
            revision: self.revision,
            equipment: self.equipment_frames(),
            item_use: (&self.art["ItemUse"], self.activation_frame()),
            status_effects,
        }
    }
    pub fn equipment_frames(&self) -> Option<(&[SlotFrames], u64)> {
        (self.panel == Some(Panel::Equipment) || self.inventory)
            .then_some((&self.slot_frames, self.slot_revision))
    }
    pub(super) fn prepare_slots(&mut self, background: &RgbaImage) {
        let key = format!(
            "{:?}:{}:{:?}:{:?}:{:?}",
            self.panel == Some(Panel::Equipment),
            self.inventory,
            self.selected_item.map(|i| i.0),
            self.bag.0,
            self.status
                .iter()
                .flat_map(|s| &s.items)
                .map(|i| (i.identity, i.kind, i.color, i.slot))
                .collect::<Vec<_>>()
        );
        if self.slot_key == key {
            return;
        }
        let items = self.status.as_ref().map_or(&[][..], |s| s.items.as_slice());
        let mut controls = Vec::new();
        if self.panel == Some(Panel::Equipment) {
            for (slot, key) in [
                (1, 1672),
                (2, 1674),
                (3, 1678),
                (4, 1677),
                (5, 1675),
                (6, 1673),
                (7, 1679),
                (8, 1676),
                (9, 1680),
            ] {
                if slot == 5
                    && self.status.as_ref().is_some_and(|s| {
                        !crate::item_catalog::offhand_visible(s.character.profession, &s.items)
                    })
                {
                    continue;
                }
                let r = self.rect(&format!("135-{key}"));
                controls.push((
                    slot,
                    [r[0] + 40.0, r[1] + 120.0, r[2], r[3]],
                    items.iter().find(|i| i.slot == slot),
                ));
            }
        }
        if self.inventory {
            for (i, identity) in self.bag.0.iter().enumerate() {
                controls.push((
                    0,
                    [
                        782.0 + (i % 5) as f32 * 43.0,
                        28.0 + (i / 5) as f32 * 43.0,
                        40.0,
                        40.0,
                    ],
                    identity.and_then(|id| items.iter().find(|item| item.identity == id)),
                ));
            }
        }
        let mut slots = Vec::new();
        for (slot, rect, item) in controls {
            let effect = item.and_then(|i| quality_effect(i.kind, slot));
            let mut frames = Vec::new();
            for frame in 0..if effect.is_some() { 8 } else { 1 } {
                let mut image = image::imageops::crop_imm(
                    background,
                    rect[0] as u32 - 2,
                    rect[1] as u32 - 2,
                    rect[2] as u32 + 4,
                    rect[3] as u32 + 4,
                )
                .to_image();
                if let Some(effect) = effect {
                    // 0x465658 draws the 64x64 source to the item control extent,
                    // before the icon, preserving the authored colors and alpha.
                    let source = &self.art[effect][frame];
                    let crop = image::imageops::crop_imm(
                        source,
                        0,
                        0,
                        64.min(source.width()),
                        64.min(source.height()),
                    );
                    let light = image::imageops::resize(
                        &*crop,
                        rect[2] as u32,
                        rect[3] as u32,
                        image::imageops::FilterType::Triangle,
                    );
                    image::imageops::overlay(&mut image, &light, 2, 2);
                }
                if let Some(item) = item {
                    let local = [2.0, 2.0, rect[2], rect[3]];
                    self.item_icon(&mut image, item.kind, item.color, local);
                    if self.selected_item.is_some_and(|i| i.0 == item.identity) {
                        selection_border(&mut image, local);
                    }
                }
                frames.push(image);
            }
            slots.push(SlotFrames {
                rect: [rect[0] - 2.0, rect[1] - 2.0, rect[2] + 4.0, rect[3] + 4.0],
                frames,
            });
        }
        self.slot_frames = slots;
        self.slot_key = key;
        self.slot_revision = self.slot_revision.wrapping_add(1);
    }
    pub fn display_capacities(&self) -> [Option<u64>; 2] {
        self.status
            .as_ref()
            .map_or([None; 2], |s| self.vitals.maxima(s))
    }
    pub(super) fn experience_values(&self) -> Option<(u64, u64)> {
        let s = self.status.as_ref()?;
        Some((
            *s.attributes.get(&5)?,
            self.experience.maximum(s.character.level)?,
        ))
    }
    pub(super) fn vertical(
        &self,
        image: &mut RgbaImage,
        art: (&str, usize),
        size: [u32; 2],
        origin: [i64; 2],
        range: (u64, u64),
    ) {
        let Some((crop, y_offset)) = vertical_slice(&self.art[art.0][art.1], size, range, false)
        else {
            return;
        };
        image::imageops::overlay(image, &crop, origin[0], origin[1] + y_offset);
    }
    pub(super) fn vertical_top_down(
        &self,
        image: &mut RgbaImage,
        art: (&str, usize),
        size: [u32; 2],
        origin: [i64; 2],
        range: (u64, u64),
    ) {
        let Some((crop, y_offset)) = vertical_slice(&self.art[art.0][art.1], size, range, true)
        else {
            return;
        };
        image::imageops::overlay(image, &crop, origin[0], origin[1] + y_offset);
    }
    pub(super) fn draw_chat(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else {
            return;
        };
        let messages: Vec<_> = s
            .messages
            .iter()
            .filter(|m| m.id > self.chat_after)
            .rev()
            .take(self.chat_lines)
            .collect();
        let count = messages.len();
        let knob = self.chat_slider_knob_rect();
        let ceiling = knob[1] + knob[3];
        let bottom = self.chat_bottom_y();
        for (i, msg) in messages.into_iter().rev().enumerate() {
            let y = bottom - (count - 1 - i) as f32 * 16.0;
            if y < ceiling {
                continue;
            }
            let mut x = 4.0;
            for (segment, color) in format_chat_segments(msg) {
                if segment.is_empty() {
                    continue;
                }
                crate::labels::write(image, &self.font, &segment, [x, y], color);
                x += segment
                    .chars()
                    .map(|c| self.font.metrics(c, 12.0).advance_width)
                    .sum::<f32>();
            }
        }
    }
    pub(super) fn draw_viewport_controls(&self, image: &mut RgbaImage) {
        let now = std::time::Instant::now();
        for (i, notice) in self.active_notices(now).into_iter().enumerate() {
            let y = 22.0 + i as f32 * 16.0;
            crate::labels::write(image, &self.font, "[System]", [2.0, y], [0, 255, 0]);
            let prefix_w: f32 = "[System]"
                .chars()
                .map(|c| self.font.metrics(c, 12.0).advance_width)
                .sum();
            let flashing_black = notice.flash_until.is_some_and(|u| u > now)
                && ((now.saturating_duration_since(notice.created).as_millis() / 250) % 2 == 1);
            let msg_color = if flashing_black {
                [0, 0, 0]
            } else {
                [255, 0, 0]
            };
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
            let mut btn =
                RgbaImage::from_pixel(pr[2] as u32, pr[3] as u32, image::Rgba([26, 30, 38, 220]));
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
        if self.broadcasts_open {
            let mut panel = RgbaImage::from_pixel(420, 320, image::Rgba([18, 20, 26, 225]));
            border_rgba(
                &mut panel,
                [0.0, 0.0, 420.0, 320.0],
                image::Rgba([196, 175, 118, 255]),
            );
            image::imageops::overlay(image, &panel, 100, 80);
            crate::labels::write(
                image,
                &self.font,
                "Broadcast Messages",
                [112.0, 88.0],
                [255, 225, 120],
            );
            self.art(
                image,
                "Button5",
                usize::from(self.pressed == Some(Action::CloseBroadcast)),
                502,
                86,
            );
            let rows = self
                .status
                .as_ref()
                .map_or(&[][..], |s| s.broadcasts.as_slice());
            if rows.is_empty() {
                crate::labels::write(
                    image,
                    &self.font,
                    "No broadcast messages.",
                    [116.0, 122.0],
                    [210, 210, 210],
                );
            } else {
                for (i, b) in rows.iter().rev().take(12).enumerate() {
                    let msg = if b.sender.is_empty() {
                        b.text.clone()
                    } else {
                        format!("[{}]: {}", b.sender, b.text)
                    };
                    crate::labels::write(
                        image,
                        &self.font,
                        &msg,
                        [114.0, 118.0 + i as f32 * 22.0],
                        [255, 240, 180],
                    );
                }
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
    pub(super) fn draw_badge(&self, image: &mut RgbaImage) {
        if let Some(status) = &self.status {
            let value = sandbox_net::battle_power::calculate(status)
                .total()
                .to_string();
            let glyphs: Vec<&RgbaImage> = value
                .bytes()
                .filter_map(|b| {
                    b.checked_sub(b'0')
                        .and_then(|i| self.count_b.get(usize::from(i))?.as_ref())
                })
                .collect();
            if glyphs.len() == value.len() && !glyphs.is_empty() {
                let spacing = -2.0_f32;
                let base_h = 28.0_f32;
                let raw_w: f32 = glyphs
                    .iter()
                    .map(|g| {
                        let aspect = if g.height() > 0 {
                            g.width() as f32 / g.height() as f32
                        } else {
                            0.72
                        };
                        base_h * aspect
                    })
                    .sum::<f32>()
                    + spacing * (glyphs.len().saturating_sub(1) as f32);
                let fit = if raw_w > 34.0 { 34.0 / raw_w } else { 1.0 };
                let target_h = (base_h * fit).max(12.0);
                let resized: Vec<RgbaImage> = glyphs
                    .into_iter()
                    .map(|g| {
                        let aspect = if g.height() > 0 {
                            g.width() as f32 / g.height() as f32
                        } else {
                            0.72
                        };
                        let w = (target_h * aspect).round().max(1.0) as u32;
                        let h = target_h.round() as u32;
                        image::imageops::resize(g, w, h, image::imageops::FilterType::Lanczos3)
                    })
                    .collect();
                let total_w = resized.iter().map(|g| g.width() as f32).sum::<f32>()
                    + spacing * (resized.len().saturating_sub(1) as f32);
                let mut x = (29.5 - total_w * 0.5).max(1.0);
                let y = (97.0 - target_h * 0.5).round() as i64;
                for g in resized {
                    image::imageops::overlay(image, &g, x.round() as i64, y);
                    x += g.width() as f32 + spacing;
                }
                return;
            }
            let width = value
                .chars()
                .map(|c| self.number_font.metrics(c, 25.0).advance_width)
                .sum::<f32>();
            crate::labels::write_sized(
                image,
                &self.number_font,
                &value,
                [(29.5 - width * 0.5).max(1.0), 84.5],
                25.0,
                [255; 3],
            );
        }
    }
    pub(super) fn draw_battle_power(&self, image: &mut RgbaImage) {
        self.art(image, "Dialog60", 0, 262, 95);
        self.art(
            image,
            "Button4",
            usize::from(self.pressed == Some(Action::BattleHelp)),
            312,
            445,
        );
        if let Some(s) = &self.status {
            let bp = sandbox_net::battle_power::calculate(s);
            for (value, y) in [
                (bp.level, 48),
                (bp.rebirth, 84),
                (bp.quality, 120),
                (bp.sockets, 156),
                (bp.gems, 192),
                (bp.upgrades, 228),
                (bp.other, 264),
                (bp.total(), 310),
            ] {
                crate::labels::write(
                    image,
                    &self.font,
                    &value.to_string(),
                    [402.0, 95.0 + y as f32],
                    [255, 255, 255],
                );
            }
        }
        self.art(
            image,
            "Button3",
            usize::from(self.pressed == Some(Action::CloseBattlePower)),
            412,
            445,
        );
    }
    pub(super) fn draw_purchase(&self, image: &mut RgbaImage) {
        let Some(p) = &self.purchase else {
            return;
        };
        let x = 321.0 + (self.width.saturating_sub(1024) / 2) as f32;
        let y = 263.0 + (self.height - 768) as f32 * 0.5;
        self.art(image, "VipInfoBG", 0, x as i64, y as i64);
        self.art(image, "VipInfo1", 0, (x + 21.) as i64, (y + 130.) as i64);
        self.item_icon(image, p.item, 3, [x + 38., y + 38., 64., 64.]);
        let name = self.catalog.name(p.item);
        let write = |image: &mut RgbaImage, text: &str, offset: [f32; 2], color| {
            crate::labels::write_sized(
                image,
                &self.number_font,
                text,
                [x + offset[0], y + offset[1]],
                12.,
                color,
            );
        };
        write(image, &name, [25., 132.], [255, 255, 255]);
        if p.confirm {
            let price = self.catalog.items.get(&p.item).map_or(0, |i| i.cp_price);
            let amount = p.amount().unwrap_or(0);
            write(
                image,
                "Are you sure you want to spend",
                [130., 20.],
                [255, 255, 255],
            );
            write(
                image,
                &format!(
                    "{} CPs",
                    crate::currency::text(u64::from(price) * u64::from(amount))
                ),
                [130., 45.],
                [255, 255, 0],
            );
            write(
                image,
                &format!("on {amount} {name}(s)?"),
                [130., 75.],
                [255, 255, 255],
            );
        } else {
            write(
                image,
                "Please enter the amount you want to buy.",
                [130., 20.],
                [255, 255, 255],
            );
            self.art(image, "VipInfo2", 0, (x + 129.) as i64, (y + 40.) as i64);
            write(image, &format!("{}|", p.text), [132., 42.], [255, 255, 255]);
            write(image, "More", [130., 65.], [255, 255, 255]);
            write(image, "At most, you can buy", [130., 95.], [255, 255, 255]);
            write(
                image,
                &format!("{} more", self.purchase_maximum(p)),
                [187., 111.],
                [255, 255, 0],
            );
            write(image, &format!("{name}(s)"), [170., 125.], [255, 255, 0]);
        }
        for (a, r, art) in self.buttons() {
            if !art.is_empty() {
                self.art(
                    image,
                    art,
                    usize::from(self.pressed == Some(a)),
                    (r[0] + (self.width.saturating_sub(1024) / 2) as f32) as i64,
                    r[1] as i64,
                );
            }
        }
    }
    pub(super) fn draw_drop(&self, image: &mut RgbaImage) {
        let Some((id, _)) = self.drop_confirmation else {
            return;
        };
        let dx = i64::from(self.width - 1024) / 2;
        let dy = i64::from(self.height - 768) / 2;
        let dim = RgbaImage::from_pixel(self.width, self.height, image::Rgba([0, 0, 0, 150]));
        image::imageops::overlay(image, &dim, 0, 0);
        self.art(image, "Dialog15", 0, 367 + dx, 329 + dy);
        let name = self
            .status
            .as_ref()
            .and_then(|s| s.items.iter().find(|i| i.identity == id))
            .map(|i| self.catalog.name(i.kind))
            .unwrap_or_else(|| "this item".into());
        crate::labels::write(
            image,
            &self.font,
            &format!("Drop {name}?"),
            [385.0 + dx as f32, 350.0 + dy as f32],
            [255, 80, 80],
        );
        for (action, r, art) in self.buttons() {
            self.art(
                image,
                art,
                usize::from(self.pressed == Some(action)),
                r[0] as i64 + dx,
                r[1] as i64,
            );
        }
    }
}
