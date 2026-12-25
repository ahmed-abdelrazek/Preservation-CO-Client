use super::*;
impl View {
    pub fn pointer(&mut self, cursor: [f32; 2], viewport: [f32; 2]) {
        self.route_pointer(cursor, viewport, false);
    }
    pub fn route_pointer(&mut self, cursor: [f32; 2], viewport: [f32; 2], covered: bool) {
        // A carried icon or captured slider still follows the real pointer
        // when an NPC page covers the controls beneath it.
        if covered && self.hover.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        let mut p = Self::point(cursor, viewport);
        p[0] += (logical_width(viewport).saturating_sub(1024)) as f32 * 0.5;
        if self.move_whisper(p) {
            self.cursor = p;
            return;
        }
        if p != self.cursor {
            self.cursor = p;
            // With GPU pointer layers the tooltip and carried icon move as
            // quads, so only the drag-start transition needs a recompose
            // (it suppresses the tooltip).
            if let Some(drag) = &mut self.drag {
                let was_active = drag.active;
                drag.active |= (p[0] - drag.origin[0]).hypot(p[1] - drag.origin[1]) >= 6.0;
                if drag.active && (!self.gpu_pointer || !was_active) {
                    self.revision = self.revision.wrapping_add(1);
                }
            } else if !self.gpu_pointer
                && matches!(self.hover, Some(Action::Item(_) | Action::UnlockItem(_)))
            {
                self.revision = self.revision.wrapping_add(1);
            }
        }
        let hover = if covered {
            None
        } else {
            self.buttons()
                .into_iter()
                .rev()
                .find(|(a, r, _)| {
                    if self.battle_power
                        && !self.market_modal()
                        && self.drop_confirmation.is_none()
                        && self.over_power_panel(p)
                        && !matches!(
                            a,
                            Action::CloseBattlePower
                                | Action::PowerDetails(_)
                                | Action::ClosePowerDetails
                                | Action::PowerDetailsHelp
                                | Action::BattleHelp
                                | Action::Communication(_)
                        )
                    {
                        return false;
                    }
                    let r =
                        placed_rect(self.panel, self.inventory, logical_width(viewport), *a, *r);
                    inside(p, r)
                        && (*a != Action::Xp
                            || self.art["Progress42"][0]
                                .get_pixel((p[0] - r[0]) as u32, (p[1] - r[1]) as u32)[3]
                                > 16)
                })
                .map(|b| b.0)
        };
        if hover != self.hover {
            self.hover = hover;
            if self.path_open
                && let Some(Action::PathCategory(index)) = hover
                && self.path_category != Some(index)
            {
                self.path_category = Some(index);
            }
            self.revision = self.revision.wrapping_add(1);
        }
        if let Some(action @ (Action::Music | Action::Sound | Action::FpsLimit)) = self.pressed {
            self.slider_at(
                action,
                p[0] - (logical_width(viewport).saturating_sub(1024)) as f32 * 0.5,
            );
        } else if self.pressed == Some(Action::ChatSlider) {
            self.chat_slider_at(p[1]);
        } else if matches!(
            self.pressed,
            Some(Action::ChatInputFocus | Action::RecipientFocus)
        ) {
            let field = if self.pressed == Some(Action::ChatInputFocus) {
                social_panels::SocialTextField::Chat
            } else {
                social_panels::SocialTextField::Recipient
            };
            self.footer_field_hit(field, p[0], true);
        }
    }
    fn slider_at(&mut self, action: Action, x: f32) {
        if action == Action::FpsLimit {
            let previous = self.preferences.frames;
            self.preferences.frames.select(x);
            if previous != self.preferences.frames {
                self.revision = self.revision.wrapping_add(1);
            }
            return;
        }
        let origin = if action == Action::Music {
            407.0
        } else {
            563.0
        };
        let value = ((x - origin) / VOLUME_TRAVEL).clamp(0.0, 1.0);
        let slot = if action == Action::Music {
            &mut self.preferences.music
        } else {
            &mut self.preferences.sound
        };
        if (*slot - value).abs() > 0.001 {
            *slot = value;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn press(&mut self, cursor: [f32; 2], viewport: [f32; 2]) {
        self.pointer(cursor, viewport);
        if !matches!(
            self.hover,
            Some(
                Action::Faces
                    | Action::Face(_)
                    | Action::FaceHelp
                    | Action::FacePage(_)
                    | Action::PickChannel(_)
                    | Action::ChatChannel
                    | Action::ChatRecipients
                    | Action::PickRecipient(_)
                    | Action::SetPkMode(_)
                    | Action::PkModeToggle
            )
        ) {
            self.close_pk_menu();
        }
        if self.carrying() {
            self.pressed = self.hover;
            return;
        }
        if self.repair {
            self.pointer(cursor, viewport);
            self.pressed = self.hover;
            self.drag = None;
            return;
        }
        if self.hover != Some(Action::BankAmount) {
            self.bank_focus = false;
        }
        let keeps_text_focus = matches!(
            self.hover,
            Some(
                Action::ChatInputFocus
                    | Action::RecipientFocus
                    | Action::SendChat
                    | Action::Faces
                    | Action::Face(_)
                    | Action::FacePage(_)
                    | Action::FaceHelp
                    | Action::ChatChannel
                    | Action::PickChannel(_)
                    | Action::ChatRecipients
                    | Action::PickRecipient(_)
                    | Action::SaveRecipient
                    | Action::TradeSilverFocus
                    | Action::TradeEmoneyFocus
                    | Action::GuildBulletinFocus
                    | Action::BoothHawkFocus
                    | Action::BoothPriceMode(_)
                    | Action::PromptInput
                    | Action::Contribution(1602)
                    | Action::Communication(
                        communication::Control::Input
                            | communication::Control::BlockName
                            | communication::Control::Compose
                            | communication::Control::Send
                            | communication::Control::Emotes
                            | communication::Control::Emote(_)
                            | communication::Control::Turn(_)
                    )
            )
        );
        if !keeps_text_focus {
            self.clear_text_focus();
        }
        if matches!(
            self.hover,
            Some(Action::ChatInputFocus | Action::RecipientFocus)
        ) {
            let field = if self.hover == Some(Action::ChatInputFocus) {
                self.social_ui.recipient_cursor.clear_selection();
                social_panels::SocialTextField::Chat
            } else {
                self.social_ui.chat_cursor.clear_selection();
                social_panels::SocialTextField::Recipient
            };
            self.social_ui.active_input = Some(field);
            self.footer_field_hit(field, self.cursor[0], false);
        }
        if self.path_open
            && !matches!(
                self.hover,
                Some(Action::PathFinding | Action::PathCategory(_) | Action::PathSub(_))
            )
        {
            self.path_open = false;
            self.path_category = None;
        }
        self.pressed = self.hover;
        if self.pressed == Some(Action::Communication(communication::Control::Window)) {
            self.start_whisper_drag();
            return;
        }
        let source = match self.pressed {
            Some(Action::SkillTray) => self.selected_skill.map(DragSource::FooterSkill),
            Some(Action::TraySkill(id) | Action::SelectSkill(id)) if self.footer_eligible(id) => {
                Some(DragSource::Shortcut {
                    from: None,
                    binding: crate::hotbar::Binding::Skill(id),
                })
            }
            Some(Action::Social(action)) => Some(DragSource::Shortcut {
                from: None,
                binding: crate::hotbar::Binding::Social(action),
            }),
            Some(Action::Hotbar(index)) => {
                self.hotbar.slots[usize::from(index)].map(|binding| DragSource::Shortcut {
                    from: Some(usize::from(index)),
                    binding,
                })
            }
            Some(Action::Item(id)) => self
                .status
                .as_ref()
                .and_then(|s| s.items.iter().find(|i| i.identity == id))
                .cloned()
                .map(DragSource::Owned),
            Some(Action::Offer(kind)) => {
                if let Some(Panel::Shop(npc)) = self.panel {
                    Some(DragSource::Offer { npc, kind })
                } else {
                    None
                }
            }
            Some(Action::Stored(id)) => {
                if let Some(Panel::Warehouse(npc)) = self.panel {
                    self.status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .and_then(|w| w.items.iter().find(|i| i.identity == id))
                        .cloned()
                        .map(|item| DragSource::Stored { npc, item })
                } else {
                    None
                }
            }
            _ => None,
        };
        self.drag = source.map(|source| Drag {
            source,
            origin: self.cursor,
            active: false,
            latched: false,
        });
        if let Some(action @ (Action::Music | Action::Sound | Action::FpsLimit)) = self.pressed {
            self.slider_at(action, Self::point(cursor, viewport)[0]);
        } else if self.pressed == Some(Action::ChatSlider) {
            self.chat_slider_at(Self::point(cursor, viewport)[1]);
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn cancel_pointer(&mut self) {
        self.social_ui.comm.strip.cancel_drag();
        if self.drag.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        if self.pressed.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn audible_windows(&self) -> crate::audio::Windows {
        let ui = &self.social_ui;
        let flags = [
            self.inventory,
            self.actions_open,
            self.broadcasts_open,
            self.path_open,
            self.modal(),
            ui.blacklist_open,
            ui.chat_log_open,
            ui.comm.settings,
            ui.comm.help.is_some(),
            ui.comm.peer.is_some() && !ui.whisper_minimized,
            ui.friend_info_open,
            self.panel == Some(Panel::Team) && ui.team_options_open && self.captain(),
            ui.cancel_unlock.is_some(),
            ui.trial_page.is_some(),
            ui.guild_view == guild_panel::Tab::Members && self.panel == Some(Panel::Guild),
            ui.face_page.is_some(),
            self.status
                .as_ref()
                .is_some_and(|s| s.inspected_equipment.is_some()),
            self.status
                .as_ref()
                .is_some_and(|s| s.pending_prompt.is_some()),
        ];
        crate::audio::Windows {
            panel: self.panel,
            overlays: flags
                .into_iter()
                .fold(0, |bits, flag| bits << 1 | u32::from(flag)),
            training: None,
        }
    }
    /// The cue for releasing the pressed button: two buttons replace the click.
    /// Whether a local refusal is waiting to be heard.
    pub fn take_refusal(&self) -> bool {
        self.refused.take()
    }
    pub fn release_cue(&self) -> crate::audio::Ui {
        use crate::audio::Ui;
        match self.pressed {
            Some(Action::Allocate(_)) => Ui::AddPoint,
            Some(Action::ShopPrevious | Action::ShopNext)
                if matches!(self.panel, Some(Panel::Shop(_))) =>
            {
                Ui::ChangePage
            }
            _ => Ui::Click,
        }
    }
    pub fn button_released(&self) -> bool {
        self.pressed == self.hover
            && self.hand_cursor()
            && self.drag.is_none()
            && !matches!(
                self.hover,
                Some(
                    Action::Music
                        | Action::FpsLimit
                        | Action::Sound
                        | Action::ChatSlider
                        | Action::RecipientFocus
                        | Action::ChatInputFocus
                )
            )
    }
    pub fn hovered(&self) -> bool {
        self.hover.is_some_and(|a| {
            !matches!(
                a,
                Action::Health
                    | Action::MarketBackground
                    | Action::InspectBackground
                    | Action::TradeItem(..)
                    | Action::BoothListing(_)
                    | Action::Mana
                    | Action::Hotbar(_)
                    | Action::Item(_)
                    | Action::Offer(_)
                    | Action::Stored(_)
                    | Action::SkillTray
                    | Action::TraySkill(_)
                    | Action::TrayPage(_)
            )
        })
    }
    /// Whether the pointer cursor should become the hand. `hovered` keeps its
    /// meaning as an input gate; this only decides the cursor shape.
    pub fn hand_cursor(&self) -> bool {
        self.hovered() && !self.chat_text_hover() && !self.hover.is_some_and(keeps_normal_cursor)
    }
    pub fn carrying(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.latched)
    }
    pub fn item_hovered(&self) -> bool {
        matches!(
            self.hover,
            Some(Action::Item(_) | Action::Offer(_) | Action::Stored(_))
        )
    }
    pub(super) fn tooltip_allowed(&self, action: Action) -> bool {
        if action == Action::Communication(communication::Control::Heart) {
            return self.peer_spouse().is_some();
        }
        if tooltip_skill_id(action, self.selected_skill).is_some() {
            return true;
        }
        if matches!(action, Action::StatusIcon(_)) {
            return true;
        }
        if matches!(action, Action::Entry(_)) {
            return true;
        }
        if let Action::Hotbar(index) = action {
            return matches!(
                self.hotbar.slots[usize::from(index)],
                Some(crate::hotbar::Binding::Consumable(_) | crate::hotbar::Binding::Skill(_))
            );
        }
        if matches!(
            action,
            Action::CraftMainSlot
                | Action::CraftMatSlot
                | Action::CraftGridSlot(_)
                | Action::CraftComposeSlot(_)
        ) {
            return self
                .panel
                .is_some_and(|panel| self.craft_ui.slot_item_id(panel, action).is_some());
        }
        if matches!(
            action,
            Action::Health
                | Action::Mana
                | Action::Xp
                | Action::Stamina
                | Action::WalkRunToggle
                | Action::MinimapToggle
                | Action::InspectEquipment
                | Action::ScreenMoveToggle
                | Action::ChatSlider
                | Action::CheckBroadcast
                | Action::PathCategory(_)
                | Action::PathSub(_)
                | Action::UnlockItem(_)
                | Action::InspectedItem(_)
        ) {
            return true;
        }
        self.buttons()
            .into_iter()
            .rev()
            .find(|(a, _, _)| *a == action)
            .is_some_and(|(_, rect, _)| rect[1] < 627.0 + (self.height - 768) as f32)
    }
    pub fn cancel_inspect(&mut self) -> bool {
        let active = self.inspect_mode;
        self.set_inspect_mode(false);
        active
    }

    pub fn right_click(&mut self, cursor: [f32; 2], viewport: [f32; 2]) -> Command {
        self.pointer(cursor, viewport);
        if self.carrying() {
            self.cancel_pointer();
            return Command::None;
        }
        self.cancel_pointer();
        if self.repair {
            self.repair = false;
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        if self.drop_confirmation.is_none()
            && let Some(action) = self.hover
        {
            if let Action::Item(id) = action
                && self.panel == Some(Panel::ItemLock)
            {
                return self.select_lock_item(id);
            }
            if let Action::Hotbar(index) = action {
                return self.activate_hotbar(usize::from(index));
            }
            if let Action::Social(action) = action {
                return Command::Social(action);
            }
            if let Action::Offer(kind) = action {
                return self.offer_command(kind);
            }
            if let Action::Item(id) = action
                && let Some(panel) = self.panel
                && matches!(
                    panel,
                    Panel::Embed(_)
                        | Panel::Improve
                        | Panel::Enchant
                        | Panel::CraftItems
                        | Panel::Compose
                )
            {
                if let Some(item) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == id && i.slot == 0))
                    .cloned()
                {
                    let owned = self.status.as_ref().map_or(&[][..], |s| &s.items);
                    match self.craft_ui.right_click_assign(panel, &item, owned) {
                        Ok(true) => self.revision = self.revision.wrapping_add(1),
                        Ok(false) => {}
                        Err(msg) => return Command::Notice(msg.into()),
                    }
                }
                return Command::None;
            }

            // A shop never turns inventory use into a sale. Selling is an
            // explicit drop into the shop; warehouse right-click still stores.
            if let Action::Item(id) = action
                && matches!(self.panel, Some(Panel::Shop(_)))
            {
                return self.item_command(id, None);
            }
            if self.panel == Some(Panel::Booth)
                && let Action::Item(id) = action
            {
                return self.price_item(id);
            }
            if let Some(command) = self.service_command(action) {
                return command;
            }
            if let Action::Item(id) = action {
                return self.item_command(id, None);
            }
        }
        Command::None
    }
}

pub(super) fn double_click_equipped_target(
    source: &DragSource,
    hover: Option<Action>,
    last_click: Option<(u32, std::time::Instant)>,
    now: std::time::Instant,
) -> Option<u32> {
    if let DragSource::Owned(item) = source
        && item.slot != 0
        && hover == Some(Action::Item(item.identity))
        && last_click.is_some_and(|(old, time)| {
            old == item.identity
                && now.saturating_duration_since(time) < std::time::Duration::from_millis(400)
        })
    {
        Some(item.identity)
    } else {
        None
    }
}
