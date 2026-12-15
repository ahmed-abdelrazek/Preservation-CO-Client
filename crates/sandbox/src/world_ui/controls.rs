use super::*;
impl View {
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
            (1026, Action::Friends, "Button41"),
            (1013, Action::PkModeToggle, self.pk_mode_art()),
            (1024, Action::Guild, "Check62"),
            (1009, Action::Actions, "Button44"),
            (1010, Action::Trade, "Button45"),
            (1011, Action::Team, "Button46"),
            (1008, Action::Settings, "Button43"),
            (1006, Action::Messages, "Button410"),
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
        if self.pk_menu_open {
            for (mode, x, art) in [
                (0_u8, 734.0, "Button47"),
                (2_u8, 784.0, "Button48"),
                (1_u8, 834.0, "Button49"),
                (3_u8, 884.0, "Button412"),
            ] {
                b.push((Action::SetPkMode(mode), [x, 674.0 + shift, 48.0, 22.0], art));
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
        self.add_panel_buttons(&mut b);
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
            ("145-1095", Action::ChatLog, "Button512"),
            ("145-1543", Action::SendChat, "Button511"),
            ("145-1185", Action::ChatRecipients, "Button510"),
            ("145-1545", Action::SaveRecipient, self.recipient_art()),
            ("145-1094", Action::ChatChannel, self.channel_art()),
            ("145-1542", Action::ChatInputFocus, ""),
            ("145-1544", Action::RecipientFocus, ""),
            ("145-1096", Action::Faces, "Button513"),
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
        if !self.inventory {
            b.push((Action::PathFinding, self.path_button_rect(self.width), ""));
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
        b.extend(self.revive_buttons());
        b.extend(self.social_buttons());
        b.extend(
            self.communication_controls()
                .into_iter()
                .map(|c| (Action::Communication(c.action), c.rect, "")),
        );
        b
    }
}
