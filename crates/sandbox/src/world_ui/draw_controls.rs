use super::*;
impl View {
    pub(super) fn draw_controls(&self, image: &mut RgbaImage) {
        let shift = i64::from(self.height - 768);
        for (action, rect, art) in self.content_buttons() {
            if matches!(
                action,
                Action::InspectBackground
                    | Action::InspectPower
                    | Action::InspectPowerHelp
                    | Action::InspectHelp
                    | Action::CloseInspect
                    | Action::InspectedItem(_)
            ) {
                continue;
            }
            if let Action::Social(social) = action {
                self.art(
                    image,
                    &format!("ButtonA{}", social.id()),
                    usize::from(self.pressed == Some(action)),
                    rect[0] as i64,
                    rect[1] as i64,
                );
            }
            if let Action::Hotbar(index) = action {
                match self.hotbar.slots[usize::from(index)] {
                    Some(crate::hotbar::Binding::Skill(id)) => {
                        self.skill_icon(image, id, [rect[0] + 2., rect[1] + 1., 35., 35.])
                    }
                    Some(crate::hotbar::Binding::Social(social)) => self.art(
                        image,
                        &format!("ButtonA{}", social.id()),
                        0,
                        rect[0] as i64 + 3,
                        rect[1] as i64 + 5,
                    ),
                    Some(crate::hotbar::Binding::Consumable(kind)) => {
                        let color = self.bound_item(usize::from(index)).map_or(3, |i| i.color);
                        self.item_icon(image, kind, color, rect);
                        let count = self.status.as_ref().map_or(0, |s| {
                            s.items
                                .iter()
                                .filter(|i| i.slot == 0 && i.kind == kind)
                                .count()
                        });
                        crate::labels::write_sized(
                            image,
                            &self.font,
                            &count.to_string(),
                            [rect[0] + 1., rect[1] + 1.],
                            12.,
                            [0, 0, 0],
                        );
                        crate::labels::write_sized(
                            image,
                            &self.font,
                            &count.to_string(),
                            [rect[0], rect[1]],
                            12.0,
                            if count == 0 {
                                [150, 150, 150]
                            } else {
                                [255, 255, 255]
                            },
                        );
                    }
                    None => {}
                }
            }
            if matches!(
                action,
                Action::CloseBattlePower
                    | Action::BattleHelp
                    | Action::PowerDetails(_)
                    | Action::ClosePowerDetails
                    | Action::PowerDetailsHelp
            ) {
                continue;
            }
            if let Action::Stored(id) = action
                && let Some(item) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .and_then(|w| w.items.iter().find(|i| i.identity == id))
            {
                self.item_icon(image, item.kind, item.color(), rect);
            }

            if let Action::Offer(id) = action {
                self.item_icon(image, id, 3, rect);
            }
            if matches!(self.panel, Some(Panel::Embed(_))) {
                self.draw_embed_slot(image, action, rect);
            }
            if let Some(panel) = self.panel
                && let Some(item_id) = self.craft_ui.slot_item_id(panel, action)
                && let Some(item) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == item_id))
            {
                let icon_rect = [
                    rect[0] + (rect[2] - 40.0) * 0.5,
                    rect[1] + (rect[3] - 40.0) * 0.5,
                    40.0,
                    40.0,
                ];
                self.item_icon(image, item.kind, item.color, icon_rect);
            }
            if (matches!(action,Action::Offer(id) if self.selected_offer==Some(id)))
                || (matches!(action,Action::Stored(id) if self.selected_stored==Some(id)))
            {
                selection_border(image, rect);
            }
            if let Action::Item(id) = action
                && let Some(item) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == id))
            {
                self.item_icon(image, item.kind, item.color, rect);
                if self
                    .selected_item
                    .is_some_and(|(selected, _)| selected == id)
                {
                    selection_border(image, rect);
                    for x in rect[0] as u32..(rect[0] + rect[2]) as u32 {
                        for y in [rect[1] as u32, (rect[1] + rect[3] - 1.0) as u32] {
                            if x < image.width() && y < image.height() {
                                image.put_pixel(x, y, image::Rgba([255, 220, 70, 255]));
                            }
                        }
                    }
                }
            }
            if art.is_empty() {
                continue;
            }
            let selected = match action {
                Action::PkModeToggle => self.pk_menu_open || self.pressed == Some(action),
                Action::ChatChannel => self.social_ui.channels_open || self.pressed == Some(action),
                Action::ShopRepair => self.repair,
                Action::RoleTab => self.panel == Some(Panel::Status),
                Action::Equipment => self.panel == Some(Panel::Equipment),
                Action::Proficiencies => self.panel == Some(Panel::Proficiencies),
                Action::Skills => self.panel == Some(Panel::Skills),
                Action::SkillCategory(category) => {
                    let tab = if self.panel == Some(Panel::Proficiencies) {
                        self.weapons
                    } else {
                        self.skills
                    };
                    tab.category == category
                }
                Action::FullShadow => self.preferences.full_shadow,
                Action::SimpleShadow => !self.preferences.full_shadow,
                Action::Name => self.preferences.show_names,
                Action::Counter => self.preferences.counter,
                Action::MusicSwitch => self.preferences.music_enabled,
                Action::Vsync => self.preferences.frames.vsync,
                Action::Unlimited => self.preferences.frames.unlimited,
                Action::WalkRunToggle => self.running,
                Action::MinimapToggle => self.minimap_visible,
                Action::InspectEquipment => self.inspect_mode,
                Action::ScreenMoveToggle => self.screen_move,
                _ => self.pressed == Some(action),
            };
            self.art(
                image,
                art,
                usize::from(selected),
                rect[0] as i64,
                rect[1] as i64,
            );
        }
        if self.panel == Some(Panel::Settings) {
            for (x, v) in [
                (407.0, self.preferences.music),
                (563.0, self.preferences.sound),
            ] {
                self.art(
                    image,
                    "Slider0",
                    0,
                    (x + VOLUME_TRAVEL * v) as i64,
                    265 + shift / 2,
                );
            }
        }
    }
}
