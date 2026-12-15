use super::*;
impl View {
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
        if self
            .tray_buttons()
            .into_iter()
            .chain(self.revive_buttons())
            .any(|(a, r, _)| {
                inside(
                    full,
                    placed_rect(self.panel, self.inventory, logical_width(viewport), a, r),
                )
            })
        {
            return true;
        }
        let width = logical_width(viewport);
        if inside(full, self.broadcast_button_rect())
            || inside(full, self.chat_slider_knob_rect())
            || !self.inventory && inside(full, self.path_button_rect(width))
            || self
                .communication_controls()
                .iter()
                .any(|c| inside(full, c.rect))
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
            || self.pk_menu_open && inside(p, [734.0, 674.0 + extra, 200.0, 22.0])
            || self.composer_contains(p)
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
                        | Panel::Warehouse(_)
                        | Panel::Improve
                        | Panel::Enchant
                        | Panel::CraftItems
                        | Panel::Compose => {
                            let (w, h) = match panel {
                                Panel::Improve | Panel::Enchant => (190.0, 186.0),
                                Panel::CraftItems => (264.0, 306.0),
                                Panel::Compose => (224.0, 252.0),
                                _ => (self.left_panel_width() as f32, 438.0),
                            };
                            [-(logical_width(viewport) as f32 - 1024.0) * 0.5, 65.0, w, h]
                        }
                        Panel::Settings => [327.0, 237.0 + extra * 0.5, 370.0, 294.0],
                        Panel::Shortcuts => [312.0, 239.0 + extra * 0.5, 400.0, 290.0],
                        Panel::Friends => [
                            280.0,
                            120.0,
                            if self.social_ui.friend_info_open {
                                500.0
                            } else {
                                280.0
                            },
                            302.0,
                        ],
                        Panel::Team => [300.0, 140.0, 260.0, 240.0],
                        Panel::Guild => [
                            260.0,
                            110.0,
                            if self.social_ui.guild_members_open {
                                578.0
                            } else {
                                360.0
                            },
                            300.0,
                        ],
                        Panel::Trade => [250.0, 100.0, 350.0, 330.0],
                        Panel::Messages => [0.; 4],
                        Panel::Booth => [250.0, 100.0, 340.0, 286.0],
                    },
                )
            })
    }
    pub(super) fn buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        if self.social_ui.confirming_broadcast || self.social_ui.deleting_name.is_some() {
            return self.broadcast_buttons();
        }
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
}
