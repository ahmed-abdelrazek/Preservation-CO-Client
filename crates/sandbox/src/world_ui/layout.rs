use super::*;
use sandbox_net::state::SystemNotice;

impl NoticeState {
    // Live status updates replace the server snapshot. Keep local feedback
    // independent of those updates, but share the three visible HUD slots.
    pub(super) fn active<'a>(
        &'a self,
        session: &'a [SystemNotice],
        now: std::time::Instant,
    ) -> Vec<&'a SystemNotice> {
        let ttl = std::time::Duration::from_secs(15);
        // Both sources are bounded to three entries. Refreshed duplicates
        // can have newer timestamps than later entries in either source.
        let mut visible: Vec<&SystemNotice> = Vec::with_capacity(6);
        for notice in session.iter().chain(&self.local) {
            if now.saturating_duration_since(notice.created) < ttl {
                if let Some(old) = visible.iter_mut().find(|old| old.text == notice.text) {
                    if old.created < notice.created {
                        *old = notice;
                    }
                } else {
                    visible.push(notice);
                }
            }
        }
        visible.sort_by_key(|n| n.created);
        visible.drain(..visible.len().saturating_sub(3));
        visible
    }
}

impl View {
    pub(super) fn rect(&self, key: &str) -> [f32; 4] {
        let Some(s) = self.gui.section(key) else {
            return [0.0; 4];
        };
        ["x", "y", "w", "h"].map(|k| s.first(k).and_then(|v| v.parse().ok()).unwrap_or(0.0))
    }
    pub fn select_hotbar_profile(&mut self, realm: &str, identity: u32) -> Result<bool> {
        let changed = self
            .hotbar
            .select_profile(&self.prefs_path, realm, identity)?;
        if changed {
            self.activation = None;
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(changed)
    }
    pub(super) fn hotbar_rect(&self, index: usize) -> [f32; 4] {
        let origin = self.rect("130-1021");
        [
            origin[0] + index as f32 * 41.0,
            627.0 + origin[1] + (self.height - 768) as f32,
            40.0,
            37.0,
        ]
    }
    pub(super) fn hotbar_target(&self) -> Option<usize> {
        // Use the same topmost control that handled pointer movement.
        match self.hover {
            Some(Action::Hotbar(index)) => Some(usize::from(index)),
            _ => None,
        }
    }
    pub(super) fn bound_item(&self, index: usize) -> Option<&sandbox_net::packet::ItemInfo> {
        let crate::hotbar::Binding::Consumable(kind) =
            self.hotbar.slots.get(index).copied().flatten()?
        else {
            return None;
        };
        let status = self.status.as_ref()?;
        self.bag.0.iter().flatten().find_map(|id| {
            status
                .items
                .iter()
                .find(|i| i.identity == *id && i.slot == 0 && i.kind == kind)
        })
    }
    pub fn activate_hotbar(&mut self, index: usize) -> Command {
        let mut had_bound_item = false;
        let command = match self.hotbar.slots.get(index).copied().flatten() {
            Some(crate::hotbar::Binding::Skill(id)) => {
                // Never route shortcuts through the immediate self-cast path.
                if self.footer_eligible(id) {
                    self.selected_skill = Some(id);
                    self.skills_open = false;
                    self.revision = self.revision.wrapping_add(1);
                }
                Command::None
            }
            Some(crate::hotbar::Binding::Social(action)) => Command::Social(action),
            Some(crate::hotbar::Binding::Consumable(_)) => {
                if let Some(item) = self.bound_item(index) {
                    had_bound_item = true;
                    self.item_command(item.identity, None)
                } else {
                    Command::None
                }
            }
            None => Command::None,
        };
        if matches!(command, Command::Item { kind: 4, .. })
            || (had_bound_item && self.refused.get())
        {
            self.activation = Some((index, std::time::Instant::now()));
        }
        command
    }
    pub(super) fn activation_frame(&self) -> Option<(usize, [f32; 4])> {
        let (slot, start) = self.activation?;
        let frame = crate::hotbar::use_frame(start.elapsed())?;
        Some((frame, self.activation_rect(slot, frame)))
    }
    pub(super) fn activation_rect(&self, slot: usize, frame: usize) -> [f32; 4] {
        let r = placed_rect(
            self.panel,
            self.inventory,
            self.width,
            Action::Hotbar(slot as u8),
            self.hotbar_rect(slot),
        );
        let image = &self.art["ItemUse"][frame];
        [
            // Native 0x437c46 uses one-based columns: (slot+1)*41-101
            // relative to the grid, and HUD top+30. Keep padded registration.
            r[0] + 41.0 - 101.0,
            627.0 + 30.0 + (self.height - 768) as f32,
            image.width() as f32,
            image.height() as f32,
        ]
    }
    pub fn pointer_captured(&self) -> bool {
        self.pressed.is_some() || self.drag.is_some()
    }
    /// Server calendar for status expiry dates; never the host date.
    pub fn set_clock(&mut self, clock: sandbox_net::telemetry::Snapshot) {
        self.clock = clock;
    }
    /// Status icon slots from the server-fed attributes (native UserAttribMgr),
    /// in HUD space at StatusTips.ini's panel offset.
    pub(super) fn status_cells(&self) -> Vec<crate::status_panel::Cell> {
        let Some(status) = &self.status else {
            return Vec::new();
        };
        if status.status_icons.is_empty() {
            return Vec::new();
        }
        // Owner request (December 12): sit a little higher than the ini offset.
        let mut origin = self.status_tips.place.offset.map(|v| v as f32);
        origin[1] -= STATUS_PANEL_LIFT;
        let mut cells = crate::status_panel::cells(
            &self.status_tips,
            &status.status_icons,
            origin,
            std::time::Instant::now(),
        );
        // Both status passes and the tooltip hit targets use the same uncovered cells.
        if let Some([x, y, w, h]) = self.panel_bounds(self.width, self.height) {
            cells.retain(|cell| {
                let [left, top, width, height] = cell.rect;
                left >= x + w || top >= y + h || left + width <= x || top + height <= y
            });
        }
        cells
    }
    pub fn set_map(&mut self, map: u32) {
        if self.current_map != map {
            self.current_map = map;
            self.path_category = None;
            self.path_open = false;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn pk_mode(&self) -> u8 {
        self.status.as_ref().map_or(3, |s| s.pk_mode)
    }
    pub(super) fn pk_mode_art(&self) -> &'static str {
        match self.pk_mode() {
            0 => "Button47",
            1 => "Button49",
            2 => "Button48",
            _ => "Button412",
        }
    }
    pub fn close_pk_menu(&mut self) {
        if self.social_ui.channels_open
            || self.social_ui.recipients_open
            || self.social_ui.face_page.is_some()
        {
            self.social_ui.face_page = None;
            self.social_ui.channels_open = false;
            self.social_ui.recipients_open = false;
            self.revision = self.revision.wrapping_add(1);
        }
        if self.pk_menu_open {
            self.pk_menu_open = false;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn set_running(&mut self, running: bool) {
        if self.running != running {
            self.running = running;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn set_inspect_mode(&mut self, active: bool) {
        if self.inspect_mode != active {
            if active {
                self.social_ui.target_pick = None;
                self.repair = false;
            }
            self.inspect_mode = active;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn push_local_notice(&mut self, text: String) {
        let now = std::time::Instant::now();
        self.notices.local.retain(|n| {
            now.saturating_duration_since(n.created) < std::time::Duration::from_secs(15)
        });
        if let Some(existing) = self.notices.local.iter_mut().find(|n| n.text == text) {
            existing.created = now;
            existing.flash_until = Some(now + std::time::Duration::from_secs(3));
        } else {
            if self.notices.local.len() >= 3 {
                self.notices.local.remove(0);
            }
            self.notices.sequence = self.notices.sequence.wrapping_add(1);
            self.notices.local.push(sandbox_net::state::SystemNotice {
                id: self.notices.sequence,
                personal: false,
                color: 0xff0000,
                text,
                created: now,
                flash_until: None,
            });
        }
        if !self.gpu_pointer {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(super) fn compose_gem_slots(&self) -> usize {
        self.status
            .as_ref()
            .map_or(0, |s| self.craft_ui.compose_gems(&s.items))
    }
    pub(super) fn active_notices(
        &self,
        now: std::time::Instant,
    ) -> Vec<&sandbox_net::state::SystemNotice> {
        let session = self
            .status
            .as_ref()
            .map_or(&[][..], |s| s.system_notices.as_slice());
        self.notices.active(session, now)
    }
    pub(super) fn active_gm_notice(
        &self,
        now: std::time::Instant,
    ) -> Option<&sandbox_net::state::GmNotice> {
        let ttl = std::time::Duration::from_secs(15);
        self.status
            .as_ref()?
            .gm_notice
            .as_ref()
            .filter(|g| now.saturating_duration_since(g.created) < ttl)
    }
    pub(super) fn chat_bottom_y(&self) -> f32 {
        (self.height as f32 - 148.0).max(120.0)
    }
    pub(super) fn chat_slider_knob_rect(&self) -> [f32; 4] {
        let top = self.chat_bottom_y() - (self.chat_lines.saturating_sub(1)) as f32 * 14.0;
        [2.0, (top - 24.0).max(52.0), 22.0, 24.0]
    }
    pub(super) fn chat_slider_at(&mut self, y: f32) {
        let lines = 1.0 + ((self.chat_bottom_y() - (y + 12.0)) / 14.0);
        let lines = (lines.round() as usize).clamp(1, 20);
        if self.chat_lines != lines {
            self.chat_lines = lines;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(super) fn broadcast_button_rect(&self) -> [f32; 4] {
        let knob = self.chat_slider_knob_rect();
        [2.0, (knob[1] - 24.0).max(28.0), 22.0, 22.0]
    }
    pub(super) fn path_button_rect(&self, width: u32) -> [f32; 4] {
        [(width as f32 - 104.0).max(8.0), 140.0, 100.0, 25.0]
    }
    pub(super) fn path_main_menu_rect(&self, width: u32) -> [f32; 4] {
        let count = self
            .map_destinations
            .categories_for_map(self.current_map)
            .len()
            .clamp(1, 12);
        let x = (width as f32 - 170.0 - 4.0).max(8.0);
        let h = 32.0 + count as f32 * 32.0 + 17.0;
        [x, 166.0, 170.0, h]
    }
    pub(super) fn path_sub_menu_rect(&self, width: u32, height: u32) -> Option<[f32; 4]> {
        if !self.path_open {
            return None;
        }
        let cat_idx = self.path_category?;
        let categories = self.map_destinations.categories_for_map(self.current_map);
        let cat = categories.get(cat_idx)?;
        let kids = self.map_destinations.children(cat.id);
        if kids.is_empty() {
            return None;
        }
        let main = self.path_main_menu_rect(width);
        Some(path_sub_menu_rect_for(main, cat_idx, kids.len(), height))
    }
    pub(super) fn path_mark_text(&self, action: Action) -> Option<&str> {
        let categories = self.map_destinations.categories_for_map(self.current_map);
        let mark = match action {
            Action::PathCategory(i) => categories.get(i).map(|d| d.mark.as_str()),
            Action::PathSub(j) => self.path_category.and_then(|ci| {
                let cat = categories.get(ci)?;
                self.map_destinations
                    .children(cat.id)
                    .get(j)
                    .map(|d| d.mark.as_str())
            }),
            _ => None,
        }?;
        (!mark.is_empty()).then_some(mark)
    }
    pub(super) fn status_icon_lines(&self, id: u32) -> Vec<crate::item_catalog::TooltipLine> {
        let now = std::time::Instant::now();
        let Some(status) = &self.status else {
            return Vec::new();
        };
        let Some((tip, icon)) = self
            .status_tips
            .tips
            .get(&id)
            .zip(status.status_icons.iter().find(|i| i.id == id))
        else {
            return Vec::new();
        };
        let expiry = self.clock.calendar_after(icon.received, icon.seconds);
        let mut lines = crate::status_panel::lines(
            tip,
            icon,
            now,
            crate::status_panel::Extra {
                expiry,
                training_points: status.online_training_points,
                mentor_power: status.social.mentor_power,
                nobility: status.nobility.as_ref(),
            },
        );
        if tip.id == 44
            && status.social.mentor_power.is_none()
            && let Some(row) = status
                .social
                .mentors
                .iter()
                .find(|m| m.is_mentor && m.online && m.shared > 0)
        {
            lines.insert(
                lines.len().min(1),
                (
                    format!("{} shares {} battle power.", row.name, row.shared),
                    [255, 255, 255],
                ),
            );
        }
        lines
            .into_iter()
            .map(|(text, color)| crate::item_catalog::TooltipLine { text, color })
            .collect()
    }
    /// 3D effects the status panel needs loaded (bounded by the panel size).
    pub fn status_effect_names(&self) -> Vec<String> {
        self.status_cells()
            .into_iter()
            .filter_map(|c| c.effect)
            .take(25)
            .collect()
    }
}
