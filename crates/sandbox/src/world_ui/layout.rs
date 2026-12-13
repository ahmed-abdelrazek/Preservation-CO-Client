use super::*;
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
        (0..10).find(|index| {
            let rect = placed_rect(
                self.panel,
                self.inventory,
                self.width,
                Action::Hotbar(*index as u8),
                self.hotbar_rect(*index),
            );
            inside(self.cursor, rect)
        })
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
        let command = match self.hotbar.slots.get(index).copied().flatten() {
            Some(crate::hotbar::Binding::Social(action)) => Command::Social(action),
            Some(crate::hotbar::Binding::Consumable(_)) => self
                .bound_item(index)
                .map_or(Command::None, |item| self.item_command(item.identity, None)),
            None => Command::None,
        };
        if matches!(command, Command::Item { kind: 4, .. }) {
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
        // Windows open at the left edge sit above the icons; a covered icon can
        // be neither seen nor hovered.
        if matches!(
            self.panel,
            Some(
                Panel::Status
                    | Panel::Equipment
                    | Panel::Skills
                    | Panel::Proficiencies
                    | Panel::Shop(_)
                    | Panel::Warehouse(_)
            )
        ) {
            let window = [0.0, 65.0, self.left_panel_width() as f32, 438.0];
            cells.retain(|c| {
                c.rect[0] >= window[0] + window[2]
                    || c.rect[1] >= window[1] + window[3]
                    || c.rect[0] + c.rect[2] <= window[0]
                    || c.rect[1] + c.rect[3] <= window[1]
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
    pub fn set_running(&mut self, running: bool) {
        if self.running != running {
            self.running = running;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn set_inspect_mode(&mut self, active: bool) {
        if self.inspect_mode != active {
            self.inspect_mode = active;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn push_local_notice(&mut self, text: String) {
        let now = std::time::Instant::now();
        self.local_notices.retain(|n| {
            now.saturating_duration_since(n.created) < std::time::Duration::from_secs(15)
        });
        if let Some(existing) = self.local_notices.iter_mut().find(|n| n.text == text) {
            existing.created = now;
            existing.flash_until = Some(now + std::time::Duration::from_secs(3));
        } else {
            if self.local_notices.len() >= 3 {
                self.local_notices.remove(0);
            }
            self.local_notice_sequence = self.local_notice_sequence.wrapping_add(1);
            self.local_notices.push(sandbox_net::state::SystemNotice {
                id: self.local_notice_sequence,
                text,
                created: now,
                flash_until: None,
            });
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub(super) fn active_notices(
        &self,
        now: std::time::Instant,
    ) -> Vec<&sandbox_net::state::SystemNotice> {
        let ttl = std::time::Duration::from_secs(15);
        let source = self
            .status
            .as_ref()
            .map_or(self.local_notices.as_slice(), |s| {
                s.system_notices.as_slice()
            });
        source
            .iter()
            .filter(|n| now.saturating_duration_since(n.created) < ttl)
            .take(3)
            .collect()
    }
    pub(super) fn chat_bottom_y(&self) -> f32 {
        (self.height as f32 - 148.0).max(120.0)
    }
    pub(super) fn chat_slider_knob_rect(&self) -> [f32; 4] {
        let top = self.chat_bottom_y() - (self.chat_lines.saturating_sub(1)) as f32 * 16.0;
        [2.0, (top - 24.0).max(52.0), 22.0, 24.0]
    }
    pub(super) fn chat_slider_at(&mut self, y: f32) {
        let lines = 1.0 + ((self.chat_bottom_y() - (y + 12.0)) / 16.0);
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
        let expiry = self.clock.calendar_after(now, icon.remaining(now));
        crate::status_panel::lines(
            tip,
            icon,
            now,
            crate::status_panel::Extra {
                expiry,
                training_points: status.online_training_points,
                nobility: status.nobility.as_ref(),
            },
        )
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
    pub fn set_viewport(&mut self, viewport: [f32; 2]) {
        let height = logical_height(viewport);
        let width = logical_width(viewport);
        if self.height != height || self.width != width {
            self.width = width;
            self.height = height;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(super) fn point(cursor: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
        let r = reference_rect(viewport);
        if r[2] <= 0.0 {
            return [-1.0; 2];
        }
        [
            (cursor[0] - r[0]) * 1024.0 / r[2],
            (cursor[1] - r[1]) * 1024.0 / r[2],
        ]
    }
    pub(super) fn left_panel_width(&self) -> u32 {
        if matches!(self.panel, Some(Panel::Shop(id)) if self.catalog.shops.get(&id).is_some_and(|s| s.currency == 1))
        {
            self.cp_shop_width
        } else {
            272
        }
    }
    pub fn contains(&self, cursor: [f32; 2], viewport: [f32; 2]) -> bool {
        let p = Self::point(cursor, viewport);
        let full = [
            p[0] + logical_width(viewport).saturating_sub(1024) as f32 * 0.5,
            p[1],
        ];
        if self.tray_buttons().iter().any(|(a, r, _)| {
            inside(
                full,
                placed_rect(self.panel, self.inventory, logical_width(viewport), *a, *r),
            )
        }) {
            return true;
        }
        let width = logical_width(viewport);
        if inside(full, self.broadcast_button_rect())
            || inside(full, self.chat_slider_knob_rect())
            || inside(full, self.path_button_rect(width))
            || self.broadcasts_open && inside(full, [100.0, 80.0, 420.0, 320.0])
            || self.path_open && inside(full, self.path_main_menu_rect(width))
            || self
                .path_sub_menu_rect(width, logical_height(viewport))
                .is_some_and(|r| inside(full, r))
            || self
                .status
                .as_ref()
                .is_some_and(|s| s.inspected_equipment.is_some())
                && inside(full, [266.0, 110.0, 220.0, 276.0])
        {
            return true;
        }
        let extra = logical_height(viewport) as f32 - 768.0;
        self.modal()
            || self.actions_open && inside(p, [283.0, 628.0 + extra, 458.0, 56.0])
            || self.inventory
                && inside(
                    p,
                    [
                        754.0 + (self.width.saturating_sub(1024)) as f32 * 0.5,
                        0.0,
                        270.0,
                        502.0,
                    ],
                )
            || self.battle_power
                && inside(
                    p,
                    [
                        262.0 - (self.width.saturating_sub(1024)) as f32 * 0.5,
                        95.0,
                        257.0,
                        408.0,
                    ],
                )
            || above_footer_hit(p, extra)
            || inside(
                p,
                footer_band(logical_width(viewport), logical_height(viewport)),
            )
            || self.panel.is_some_and(|panel| {
                inside(
                    p,
                    match panel {
                        Panel::Status
                        | Panel::Equipment
                        | Panel::Skills
                        | Panel::Proficiencies
                        | Panel::Shop(_)
                        | Panel::Warehouse(_) => [
                            -(logical_width(viewport) as f32 - 1024.0) * 0.5,
                            65.0,
                            self.left_panel_width() as f32,
                            438.0,
                        ],
                        Panel::Settings => [327.0, 237.0 + extra * 0.5, 370.0, 294.0],
                        Panel::Shortcuts => [312.0, 239.0 + extra * 0.5, 400.0, 290.0],
                    },
                )
            })
    }
    pub(super) fn buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        if let Some(p) = &self.purchase {
            let y = 263.0 + (self.height - 768) as f32 * 0.5;
            let mut buttons = vec![
                (
                    Action::PurchaseConfirm,
                    [391., y + 167., 75., 24.],
                    "ExeConfirm",
                ),
                (
                    Action::PurchaseCancel,
                    [521., y + 167., 75., 24.],
                    "ExeCancel",
                ),
            ];
            if !p.confirm {
                buttons.push((Action::PurchaseAmount, [450., y + 40., 110., 22.], ""));
                for (n, x, art) in [
                    (2, 491., "VipNO02"),
                    (5, 523., "VipNO05"),
                    (10, 555., "VipNO10"),
                    (0, 587., "VipNOMax"),
                ] {
                    buttons.push((Action::PurchaseMore(n), [x, y + 65., 30., 20.], art));
                }
            }
            return buttons;
        }
        if self.drop_confirmation.is_some() {
            let dy = ((self.height - 768) / 2) as f32;
            return vec![
                (
                    Action::ConfirmDrop,
                    [413.0, 390.0 + dy, 62.0, 20.0],
                    "Button0",
                ),
                (
                    Action::CancelDrop,
                    [535.0, 390.0 + dy, 62.0, 20.0],
                    "Button7",
                ),
            ];
        }
        self.content_buttons()
    }
    pub(super) fn content_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let mut b = Vec::new();
        for cell in self.status_cells() {
            b.push((Action::StatusIcon(cell.id), cell.rect, ""));
        }
        for entry in Entry::ALL {
            let mut rect = entry.bounds();
            rect[1] += (self.height - 768) as f32;
            b.push((Action::Entry(entry), rect, entry.artwork()));
        }
        for (id, action, art) in [
            (1503, Action::Status, "Button40"),
            (1007, Action::Inventory, "Button42"),
            (1026, Action::Unavailable("Friends"), "Button41"),
            (1013, Action::Unavailable("Capture"), "Button412"),
            (1024, Action::Unavailable("Guild"), "Check62"),
            (1009, Action::Actions, "Button44"),
            (1010, Action::Unavailable("Trade"), "Button45"),
            (1011, Action::Unavailable("Team"), "Button46"),
            (1008, Action::Settings, "Button43"),
            (1006, Action::Unavailable("Messages"), "Button410"),
            // SkillBtn.dds is a Friend caption in this corpus. The actual
            // tall Skill control wraps over the second Dialog4 atlas's rows.
            (1022, Action::SkillTray, ""),
            (1012, Action::WalkRunToggle, "Check40"),
            (1015, Action::MinimapToggle, "Check43"),
            (1016, Action::InspectEquipment, "Button411"),
            (1023, Action::ScreenMoveToggle, "Check46"),
            (1501, Action::Health, ""),
            (
                1502,
                if self.display_capacities()[1] == Some(0) {
                    Action::Health
                } else {
                    Action::Mana
                },
                "",
            ),
        ] {
            let mut r = self.rect(&format!("130-{id}"));
            r[1] += 627.0 + (self.height - 768) as f32;
            b.push((action, r, art));
        }
        let shift = (self.height - 768) as f32;
        for index in 0..10 {
            b.push((Action::Hotbar(index as u8), self.hotbar_rect(index), ""));
        }
        if self.actions_open {
            b.push((
                Action::CloseActions,
                [716.0, 635.0 + shift, 12.0, 12.0],
                "Button5",
            ));
            for social in sandbox_net::social::Social::ALL {
                let mut rect = self.rect(&format!("140-{}", social.control()));
                rect[0] += 283.0;
                rect[1] += 628.0 + shift;
                b.push((Action::Social(social), rect, ""));
            }
        }
        // The ring is behind the orb: its rectangular bounds must not steal
        // health/mana pointer hits. Reinsert the two halves above the ring.
        for a in [Action::Health, Action::Mana] {
            if let Some(button) = b.iter().find(|(action, _, _)| *action == a).cloned() {
                b.push(button);
            }
        }
        b.push((Action::Xp, [0.0, 677.0 + shift, 92.0, 92.0], ""));
        b.push((Action::Stamina, [42.0, 685.0 + shift, 8.0, 70.0], ""));
        b.push((Action::Experience, [99.0, 724.0 + shift, 398.0, 8.0], ""));
        if matches!(
            self.panel,
            Some(Panel::Status | Panel::Equipment | Panel::Skills | Panel::Proficiencies)
        ) {
            for (action, key, art) in [
                (Action::CloseTop, "131-1027", "Button5"),
                (Action::Close, "131-1029", "Button3"),
                (Action::Help, "131-1667", "Button4"),
                (Action::RoleTab, "131-1504", "Check61"),
                (Action::BattlePower, "131-1464", ""),
                (Action::Equipment, "131-1506", "Check64"),
                (Action::Proficiencies, "131-1505", "Check63"),
                (Action::Skills, "131-1028", "Check65"),
            ] {
                let mut r = self.rect(key);
                r[1] += 65.0;
                b.push((action, r, art));
            }
        }
        match self.panel {
            Some(Panel::Proficiencies) => {
                for (category, art) in [(0, "Button90"), (1, "Button91"), (2, "Button92")] {
                    b.push((
                        Action::SkillCategory(category),
                        [44. + f32::from(category) * 66., 417., 64., 21.],
                        art,
                    ));
                }
                b.push((
                    Action::SkillPage(false),
                    [223., 350., 17., 17.],
                    "Button203",
                ));
                b.push((Action::SkillPage(true), [223., 384., 17., 17.], "Button204"));
                for (i, p) in self
                    .proficiency_group()
                    .into_iter()
                    .skip(self.weapons.page * 6)
                    .take(6)
                    .enumerate()
                {
                    b.push((
                        Action::Proficiency(p.identity),
                        [57., 187. + i as f32 * 38., 160., 37.],
                        "",
                    ));
                }
            }
            Some(Panel::Skills) => {
                for (category, art) in [(2, "Button200"), (0, "Button201"), (1, "Button202")] {
                    let column = if category == 2 {
                        0
                    } else if category == 0 {
                        1
                    } else {
                        2
                    };
                    b.push((
                        Action::SkillCategory(category),
                        [44. + column as f32 * 66., 417., 64., 21.],
                        art,
                    ));
                }
                b.push((
                    Action::SkillPage(false),
                    [223., 350., 17., 17.],
                    "Button203",
                ));
                b.push((Action::SkillPage(true), [223., 384., 17., 17.], "Button204"));
                for (i, skill) in self
                    .skill_group(self.skills.category)
                    .into_iter()
                    .skip(self.skills.page * 6)
                    .take(6)
                    .enumerate()
                {
                    b.push((
                        Action::SelectSkill(skill.identity),
                        [57., 187. + i as f32 * 38., 37., 37.],
                        "",
                    ));
                }
            }
            Some(Panel::Status) => {
                for (action, key, art) in [
                    (Action::Base, "132-1150", "Button71"),
                    (Action::Details, "132-1151", "Button72"),
                ] {
                    let mut r = self.rect(key);
                    r[0] += 40.0;
                    r[1] += 120.0;
                    b.push((action, r, art));
                }
                if !self.details && self.available_points() > 0 {
                    for (index, key) in [
                        (0, "132-1565"),
                        (1, "132-1562"),
                        (2, "132-1563"),
                        (3, "132-1564"),
                    ] {
                        let mut r = self.rect(key);
                        r[0] += 40.0;
                        r[1] += 120.0;
                        b.push((Action::Allocate(index), r, "Button70"));
                    }
                }
            }
            Some(Panel::Settings) => {
                for (action, key, art) in [
                    (Action::CloseTop, "138-1535", "Button5"),
                    (Action::Close, "138-1531", "Button3"),
                    (Action::Help, "138-1667", "Button4"),
                    (Action::Exit, "138-1070", "Button103"),
                    (Action::FullShadow, "138-1072", "Button104"),
                    (Action::SimpleShadow, "138-1077", "Button105"),
                    (Action::Window800, "138-1076", "Button100"),
                    (Action::Window1024, "138-1079", "Button100"),
                    (Action::Fullscreen, "138-1078", "Button101"),
                    (Action::FullscreenAlt, "138-1080", "Button101"),
                    (
                        Action::Unavailable("Character deletion"),
                        "138-1532",
                        "Button102",
                    ),
                    (Action::Shortcuts, "138-1081", "Button107"),
                    (
                        Action::Unavailable("Additional settings"),
                        "138-1082",
                        "Button108",
                    ),
                    (Action::Name, "138-1083", "Check100"),
                    (Action::Counter, "138-1087", "Check101"),
                ] {
                    let mut r = self.rect(key);
                    r[0] += 327.0;
                    r[1] += 237.0 + (self.height - 768) as f32 * 0.5;
                    b.push((action, r, art));
                }
                let y = 265.0 + (self.height - 768) as f32 * 0.5;
                b.push((Action::Music, [407.0, y, 92.0, 36.0], ""));
                b.push((Action::Sound, [563.0, y, 92.0, 36.0], ""));
            }
            Some(Panel::Shortcuts) => {
                let y = (self.height - 768) as f32 * 0.5;
                b.push((Action::CloseTop, [683.0, 262.0 + y, 15.0, 13.0], "Button5"));
                b.push((Action::Close, [601.0, 494.0 + y, 62.0, 20.0], "Button3"));
                b.push((
                    Action::ResetBindings,
                    [588.0, 455.0 + y, 58.0, 20.0],
                    "Button321",
                ));
                for i in 0..5 {
                    b.push((
                        Action::Binding(i),
                        [454.0, 313.0 + y + i as f32 * 30.0, 86.0, 24.0],
                        "",
                    ));
                }
            }
            Some(Panel::Warehouse(id)) => {
                b.extend(warehouse_base_buttons());
                if let Some(w) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .filter(|w| w.npc == id)
                {
                    for (i, item) in w
                        .items
                        .iter()
                        .skip(self.shop_page * 20)
                        .take(20)
                        .enumerate()
                    {
                        b.push((
                            Action::Stored(item.identity),
                            [
                                20.0 + (i % 5) as f32 * 43.0,
                                233.0 + (i / 5) as f32 * 43.0,
                                40.0,
                                40.0,
                            ],
                            "",
                        ));
                    }
                }
            }
            Some(Panel::Shop(npc)) => {
                if self
                    .catalog
                    .shops
                    .get(&npc)
                    .is_some_and(|s| s.currency == 0)
                {
                    b.push((Action::ShopRepair, [33., 289., 62., 20.], "Button110"));
                }
                b.push((Action::Close, [200.0, 289.0, 43.0, 16.0], "Button121"));
                b.push((Action::ShopHelp, [143.0, 289.0, 43.0, 20.0], "Button444"));
                b.push((
                    Action::ShopPrevious,
                    [243.0, 220.0, 16.0, 16.0],
                    "Button203",
                ));
                b.push((Action::ShopNext, [243.0, 255.0, 16.0, 16.0], "Button204"));
                if let Some(shop) = self.catalog.shops.get(&npc) {
                    for (i, id) in shop
                        .items
                        .iter()
                        .skip(self.shop_page * 20)
                        .take(20)
                        .enumerate()
                    {
                        b.push((
                            Action::Offer(*id),
                            [
                                24.0 + (i % 5) as f32 * 43.0,
                                103.0 + (i / 5) as f32 * 43.0,
                                40.0,
                                40.0,
                            ],
                            "",
                        ));
                    }
                }
            }
            Some(Panel::Equipment) => {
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
                    let mut r = self.rect(&format!("135-{key}"));
                    r[0] += 40.0;
                    r[1] += 120.0;
                    if let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.slot == slot))
                    {
                        b.push((Action::Item(item.identity), r, ""));
                    }
                }
            }
            None => {}
        }
        if self.inventory {
            b.push((Action::Inventory, [924.0, 447.0, 62.0, 20.0], "Button121"));
            b.push((
                Action::Unavailable("Inventory help"),
                [799.0, 447.0, 62.0, 20.0],
                "Button4",
            ));
            b.push((
                Action::Unavailable("Silver transfer"),
                [825.0, 390.0, 58.0, 20.0],
                "Button120",
            ));
            b.push((
                Action::Unavailable("CP purchase"),
                [814.0, 403.0, 60.0, 36.0],
                "EmoneyNavigation",
            ));
            if let Some(status) = &self.status {
                for (i, id) in self.bag.0.iter().enumerate() {
                    let Some(item) =
                        id.and_then(|id| status.items.iter().find(|item| item.identity == id))
                    else {
                        continue;
                    };
                    b.push((
                        Action::Item(item.identity),
                        [
                            782.0 + (i % 5) as f32 * 43.0,
                            28.0 + (i / 5) as f32 * 43.0,
                            40.0,
                            40.0,
                        ],
                        "",
                    ));
                }
            }
        }
        for (key, action, art) in [
            ("145-1092", Action::ClearChat, "Button514"),
            ("145-1095", Action::Unavailable("Chat log"), "Button512"),
            ("145-1543", Action::Unavailable("Send chat"), "Button511"),
            (
                "145-1185",
                Action::Unavailable("Chat recipients"),
                "Button510",
            ),
            (
                "145-1545",
                Action::Unavailable("Chat recipient selection"),
                "Button57",
            ),
            ("145-1094", Action::Unavailable("Chat channel"), "Button50"),
            (
                "145-1096",
                Action::Unavailable("Chat emoticons"),
                "Button513",
            ),
        ] {
            let mut r = self.rect(key);
            r[0] += 82.0;
            r[1] += 697.0 + (self.height - 768) as f32;
            b.push((action, r, art));
        }
        if self.battle_power {
            b.push((Action::BattleHelp, [312.0, 445.0, 63.0, 20.0], "Button4"));
            b.push((
                Action::CloseBattlePower,
                [412.0, 445.0, 63.0, 20.0],
                "Button3",
            ));
        }
        b.push((Action::CheckBroadcast, self.broadcast_button_rect(), ""));
        b.push((Action::ChatSlider, self.chat_slider_knob_rect(), ""));
        b.push((Action::PathFinding, self.path_button_rect(self.width), ""));
        if self.broadcasts_open {
            b.push((Action::CloseBroadcast, [502.0, 86.0, 13.0, 13.0], ""));
        }
        if self.path_open {
            let main = self.path_main_menu_rect(self.width);
            let categories = self.map_destinations.categories_for_map(self.current_map);
            for (i, _) in categories.iter().take(12).enumerate() {
                b.push((
                    Action::PathCategory(i),
                    [main[0], main[1] + 32.0 + i as f32 * 32.0, 170.0, 32.0],
                    "",
                ));
            }
            if let Some(sub) = self.path_sub_menu_rect(self.width, self.height)
                && let Some(cat_idx) = self.path_category
                && let Some(cat) = categories.get(cat_idx)
            {
                let kids = self.map_destinations.children(cat.id);
                for (j, _) in kids.into_iter().take(12).enumerate() {
                    b.push((
                        Action::PathSub(j),
                        [sub[0], sub[1] + 17.0 + j as f32 * 32.0, 170.0, 32.0],
                        "",
                    ));
                }
            }
        }
        if let Some(inspected) = self
            .status
            .as_ref()
            .and_then(|s| s.inspected_equipment.as_ref())
        {
            b.push((Action::CloseInspect, [468.0, 116.0, 13.0, 13.0], ""));
            for (i, item) in inspected.items.iter().take(16).enumerate() {
                b.push((
                    Action::InspectedItem(item.identity),
                    [
                        276.0 + (i % 4) as f32 * 48.0,
                        148.0 + (i / 4) as f32 * 48.0,
                        40.0,
                        40.0,
                    ],
                    "",
                ));
            }
        }
        b.extend(self.tray_buttons());
        b
    }
}
