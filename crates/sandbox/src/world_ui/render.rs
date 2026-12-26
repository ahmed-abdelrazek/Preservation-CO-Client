use super::*;

// The text starts at the bag column. The icon occupies the gutter to its left.
pub(super) const ITEM_TEXT_X: u32 = 72;

fn bag_tip_origin([w, h]: [u32; 2], [tw, th]: [u32; 2], rect: [f32; 4]) -> [u32; 2] {
    let x = (rect[0] as u32).saturating_sub(ITEM_TEXT_X);
    let y = (rect[1] + rect[3]) as u32;
    [x.min(w.saturating_sub(tw)), y.min(h.saturating_sub(th))]
}

#[test]
fn bag_tooltip_tracks_its_slot_and_stays_in_the_viewport() {
    for w in [800, 1024, 1366, 1920] {
        let slot = [w as f32 - 242., 157., 40., 40.];
        assert_eq!(bag_tip_origin([w, 600], [176, 116], slot), [w - 314, 197]);
        let last = [w as f32 - 70., 329., 40., 40.];
        assert_eq!(bag_tip_origin([w, 600], [250, 320], last), [w - 250, 280]);
    }
}

#[test]
fn notice_pulse_reuses_the_hud_and_expires_without_another_message() {
    use std::time::Duration;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(
        &mut assets,
        std::env::temp_dir().join("notice_strip_test.ini"),
    )
    .unwrap();
    view.gpu_pointer = true;
    let revision = view.revision;
    view.push_local_notice("Test notice".into());
    view.push_local_notice("Test notice".into());
    let start = view.notices.local[0].created;
    view.update_notice_strip(start);
    let first = view.notices.strip.clone().unwrap();
    assert!(first.pixels().any(|p| p[3] > 0));
    view.update_notice_strip(start + Duration::from_millis(1));
    assert!(Arc::ptr_eq(&first, view.notices.strip.as_ref().unwrap()));
    view.update_notice_strip(start + Duration::from_millis(460));
    assert_ne!(first, *view.notices.strip.as_ref().unwrap());
    view.update_notice_strip(start + Duration::from_secs(15));
    assert!(view.notices.strip.is_none());
    assert_eq!(view.revision, revision);
}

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

#[test]
fn gm_notice_renders_in_center_of_screen_not_bottom_left_chat_and_expires() {
    use std::time::Duration;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(
        &mut assets,
        std::env::temp_dir().join("gm_notice_center_test.ini"),
    )
    .unwrap();
    let mut snap = super::tests::test_snapshot();
    let created = std::time::Instant::now();
    snap.gm_notice = Some(sandbox_net::state::GmNotice {
        id: 7,
        sender: "SYSTEM".into(),
        recipient: "ALLUSERS".into(),
        text: "Damage 2357-2840".into(),
        created,
        flash: false,
        personal: false,
        color: 0xffff00,
    });
    view.update(snap);
    let character = crate::character::Character::load(&mut assets, 3).unwrap();
    let layers = view.gpu_layers(&character);
    let (strip, y) = layers.gm_notice.expect("center GM notice strip");
    assert!((290.0..=305.0).contains(&y), "unexpected center y={y}");
    let mut has_center_px = false;
    for py in 0..strip.height() {
        for px in 100..strip.width() {
            if strip.get_pixel(px, py).0[3] > 0 {
                has_center_px = true;
                break;
            }
        }
    }
    assert!(has_center_px);
    // Bottom-left chat area should have no GM pixels.
    let hud_img = layers.image;
    let mut chat_px = false;
    for py in 580..620 {
        for px in 4..80 {
            if hud_img.get_pixel(px, py).0[0] > 200 && hud_img.get_pixel(px, py).0[2] > 200 {
                chat_px = true;
            }
        }
    }
    assert!(!chat_px);

    view.update_notice_strip(created + Duration::from_secs(16));
    assert!(view.notices.gm_strip.is_none());
}

pub(super) fn gm_notice_color(
    notice: &sandbox_net::state::GmNotice,
    now: std::time::Instant,
) -> [u8; 3] {
    if notice.flash {
        let frame = (now.saturating_duration_since(notice.created).as_millis() * 38 / 1000) as u64;
        let g = 119 + ((frame * 5) % 137) as u8;
        return [0, g, 0];
    }
    let [_, r, g, b] = notice.color.to_be_bytes();
    [r, g, b]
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
    #[cfg(any(test, feature = "dev-checks"))]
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
        if let Some(Action::Item(id)) = self.hover
            && self.bag.0.contains(&Some(id))
        {
            return bag_tip_origin([self.width, self.height], size, rect);
        }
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
        if let DragSource::FooterSkill(id)
        | DragSource::Shortcut {
            binding: crate::hotbar::Binding::Skill(id),
            ..
        } = drag.source
        {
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
        if start.elapsed() >= std::time::Duration::from_millis(2925) {
            return None;
        }
        let [x, y, _, h] = viewport_rect(viewport);
        // Conquer.exe 0x455d84 draws the bird 20 px above the top of the
        // broadcast text; the effect's `OffsetY` 37 is added on top.
        let anchor = self.broadcast_row_y() - 20.;
        Some((start, [x, y + anchor * h / self.height as f32]))
    }
    fn update_notice_strip(&mut self, now: std::time::Instant) {
        if let Some(gm) = self.active_gm_notice(now) {
            let color = gm_notice_color(gm, now);
            let emote_tick = if gm.text.contains('#') {
                self.social_ui.face_tick
            } else {
                0
            };
            let key = (gm.id, self.width, self.height, color, emote_tick);
            if self.notices.gm_key != Some(key) || self.notices.gm_strip.is_none() {
                let (strip, y) = self.render_gm_notice_strip(gm, now);
                self.notices.gm_key = Some(key);
                self.notices.gm_strip = Some((Arc::new(strip), y));
            }
        } else {
            self.notices.gm_key = None;
            self.notices.gm_strip = None;
        }
        // A 38 Hz pulse changes at most three lines, independent of the HUD.
        let active = self.active_notices(now);
        if active.is_empty() {
            self.notices.rows.clear();
            self.notices.strip = None;
            return;
        }
        if self
            .notices
            .strip
            .as_ref()
            .is_some_and(|s| s.width() == self.width)
            && self
                .notices
                .rows
                .iter()
                .map(|(text, personal, color)| (text, *personal, *color))
                .eq(active
                    .iter()
                    .map(|n| (&n.text, n.personal, notice_color(n, now))))
        {
            return;
        }
        // The lowest line begins at y=50. Include its descenders and shadow.
        let mut strip = RgbaImage::new(self.width, 80);
        self.draw_notices(&mut strip, now);
        self.notices.rows = active
            .iter()
            .map(|n| (n.text.clone(), n.personal, notice_color(n, now)))
            .collect();
        self.notices.strip = Some(Arc::new(strip));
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
        self.update_notice_strip(now);
        let restore_visible = self
            .status
            .as_ref()
            .and_then(|s| s.restorable_form_at(now))
            .is_some();
        if restore_visible != self.notices.restore_visible {
            self.notices.restore_visible = restore_visible;
            self.revision = self.revision.wrapping_add(1);
        }
        if self.exp_gain.is_some_and(|(_, at)| {
            now.saturating_duration_since(at) >= std::time::Duration::from_secs(2)
        }) {
            self.exp_gain = None;
            if self.exp_visible {
                self.revision = self.revision.wrapping_add(1);
            }
        }
        let revive_locked = self
            .status
            .as_ref()
            .is_some_and(|s| s.revive_controls_visible() && !s.revive_ready_at(now));
        if revive_locked != self.notices.revive_locked {
            self.notices.revive_locked = revive_locked;
            self.revision = self.revision.wrapping_add(1);
        }
        let status_effects = self
            .status_cells()
            .into_iter()
            .filter_map(|c| Some((c.effect?, c.rect)))
            .collect();
        self.render(character);
        let tooltip = self.render_cache.tooltip.as_ref().map(|(image, rect)| {
            let [x, y] = self.tooltip_origin([image.width(), image.height()], *rect);
            (image, [x as f32, y as f32])
        });
        GpuLayers {
            notices: self.notices.strip.as_ref(),
            gm_notice: self.notices.gm_strip.as_ref().map(|(img, y)| (img, *y)),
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

            image: self
                .render_cache
                .underlay
                .as_ref()
                .expect("HUD underlay composed"),
            foreground: self.render_cache.foreground.as_ref(),
            communication: self.render_cache.communication.as_ref(),
            revision: self.revision,
            equipment: self.equipment_frames(),
            item_use: (&self.art["ItemUse"], self.activation_frame()),
            status_effects,
        }
    }
}
