use super::*;

#[test]
fn repeated_notice_pulses_in_red_and_settles_after_three_seconds() {
    use std::time::{Duration, Instant};
    let created = Instant::now();
    let n = sandbox_net::state::SystemNotice {
        id: 1,
        created,
        text: "PK mode".into(),
        personal: true,
        color: 0xff0000,
        flash_until: Some(created + Duration::from_secs(3)),
    };
    let sample = |ms| notice_color(&n, created + Duration::from_millis(ms));
    assert_eq!(sample(0), [255, 0, 0]);
    assert_eq!(sample(460), [119, 0, 0]);
    assert_eq!(sample(950), [255, 0, 0]);
    assert_eq!(sample(3000), [255, 0, 0]);
}

pub(super) fn notice_color(
    notice: &sandbox_net::state::SystemNotice,
    now: std::time::Instant,
) -> [u8; 3] {
    if let Some(until) = notice.flash_until {
        if now >= until {
            return [255, 0, 0];
        }
        // Native 0x47ac60 takes eight red levels per draw. Use the recorded
        // 38 FPS as a timebase so a faster GPU doesn't accelerate the pulse.
        let frame =
            (now.saturating_duration_since(notice.created).as_millis() * 38 / 1000 % 36) as u8;
        let step = frame.min(35 - frame);
        return [255 - 8 * step, 0, 0];
    }
    let [_, r, g, b] = notice.color.to_be_bytes();
    [r, g, b]
}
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
        if let DragSource::FooterSkill(id) = drag.source {
            let icon = self
                .art
                .get(&format!("@skill/{id}"))
                .or_else(|| self.art.get("@skill/default"))?
                .first()?;
            return Some((
                format!("@hud-drag/skill/{id}"),
                icon,
                [
                    self.cursor[0] - icon.width() as f32 * 0.5,
                    self.cursor[1] - icon.height() as f32 * 0.5,
                ],
            ));
        }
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
    pub fn pigeon_effect(&self, viewport: [f32; 2]) -> Option<(std::time::Instant, [f32; 2])> {
        let (_, start) = self.social_ui.comm.pigeon?;
        if start.elapsed().as_secs_f32() >= 3. {
            return None;
        }
        let [x, y, _, h] = viewport_rect(viewport);
        let line = self.chat_slider_knob_rect()[1] - 8.;
        Some((start, [x, y + line * h / self.height as f32 - 37.]))
    }
    pub fn gpu_layers(&mut self, character: &Character) -> GpuLayers<'_> {
        self.flash_whispers();
        let tick = (self.status_epoch.elapsed().as_millis() / 200) as u64;
        if tick != self.social_ui.face_tick {
            self.social_ui.face_tick = tick;
            if self.social_ui.face_page.is_some()
                || self.social_ui.comm.faces.is_some()
                || (self.social_ui.comm.peer.is_some()
                    && !self.social_ui.whisper_minimized
                    && self.social_ui.whisper_input.contains('#'))
                || self.social_ui.chat_input.contains('#')
                || self.status.as_ref().is_some_and(|s| {
                    s.messages
                        .iter()
                        .rev()
                        .filter(|m| m.id > self.chat_after)
                        .take(self.chat_lines)
                        .any(|m| m.text.contains('#'))
                })
            {
                self.revision = self.revision.wrapping_add(1);
            }
        }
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
        let flash_tick = active_notices.iter().fold(0u64, |key, n| {
            (key << 8) | u64::from(notice_color(n, now)[0])
        });
        if active_notices.len() != self.notice_count || flash_tick != self.notice_flash_tick {
            self.notice_count = active_notices.len();
            self.notice_flash_tick = flash_tick;
            self.revision = self.revision.wrapping_add(1);
        }
        let revive_locked = self
            .status
            .as_ref()
            .and_then(|s| s.revive_started)
            .is_some_and(|start| {
                now.saturating_duration_since(start) < std::time::Duration::from_secs(20)
            });
        if revive_locked != self.revive_locked {
            self.revive_locked = revive_locked;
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
}
