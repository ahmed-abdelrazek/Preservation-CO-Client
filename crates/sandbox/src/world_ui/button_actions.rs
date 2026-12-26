use super::*;
impl View {
    pub fn release(&mut self) -> Command {
        let pressed = self.pressed.take();
        self.revision = self.revision.wrapping_add(1);
        match pressed {
            Some(Action::Communication(communication::Control::Window)) => {
                self.social_ui.comm.strip.cancel_drag();
                return Command::None;
            }
            Some(Action::PurchaseConfirm) => return self.accept(),
            Some(Action::PurchaseCancel) => {
                self.purchase = None;
                return Command::None;
            }
            Some(Action::PurchaseAmount) => {
                if let Some(p) = &mut self.purchase {
                    p.select_all = true;
                }
                return Command::None;
            }
            Some(Action::PurchaseMore(n)) => {
                if let Some(p) = &self.purchase {
                    let maximum = self.purchase_maximum(p);
                    let amount = if n == 0 { maximum } else { n };
                    if let Some(p) = &mut self.purchase {
                        p.text = amount.to_string();
                        p.select_all = true;
                    }
                }
                return Command::None;
            }
            _ => {}
        }
        if matches!(
            pressed,
            Some(Action::ChatInputFocus | Action::RecipientFocus)
        ) {
            self.social_ui.chat_cursor.finish_pointer();
            self.social_ui.recipient_cursor.finish_pointer();
            return Command::None;
        }
        if matches!(
            pressed,
            Some(Action::Music | Action::Sound | Action::ChatSlider | Action::FpsLimit)
        ) {
            return Command::None;
        }
        if pressed != self.hover {
            return Command::None;
        }
        match pressed {
            Some(Action::Entry(Entry::Mall)) => return Command::OpenMall,
            Some(Action::Entry(Entry::Help)) => return self.show_help(20),
            Some(Action::Entry(Entry::ItemLock)) => return self.toggle_item_lock(),
            Some(Action::LockSlot) => self.social_ui.lock_item = None,
            Some(Action::LockSubmit) => self.social_ui.lock_confirm = self.lock_item().cloned(),
            Some(Action::LockClose) => self.panel = None,
            Some(Action::Entry(Entry::Mentor)) => {
                if self.panel == Some(Panel::MentorRewards) {
                    self.toggle_panel(Panel::MentorRewards);
                    return Command::None;
                }
                return self.open_rewards(false);
            }
            Some(Action::ShopHelp) => return self.panel_help(),
            Some(Action::DeleteCharacter) => return self.open_prompt(prompt::Kind::Delete),
            Some(Action::Furniture) => self.panel = Some(Panel::Furniture),
            Some(Action::LayFurniture) => {
                self.inventory = true;
                return self.show_help(35);
            }
            Some(Action::RemoveFurniture) => {
                self.panel = None;
                self.social_ui.removing_furniture = true;
                return Command::Notice(
                    "Select furniture to delete. Right-click to cancel.".into(),
                );
            }
            Some(Action::Silver) => return self.open_prompt(prompt::Kind::Silver),
            Some(Action::Credit) => return self.open_prompt(prompt::Kind::Credit),
            Some(Action::PromptInput) => {
                self.social_ui.active_input = Some(social_panels::SocialTextField::Prompt)
            }
            Some(Action::InventoryHelp) => return self.show_help(13),
            Some(
                action @ (Action::CraftMainSlot
                | Action::CraftMatSlot
                | Action::CraftGridSlot(_)
                | Action::CraftComposeSlot(_)),
            ) => {
                if let Some(panel) = self.panel {
                    self.craft_ui.click_slot(panel, action);
                }
            }
            Some(Action::CraftPreview) if matches!(self.panel, Some(Panel::Embed(_))) => {
                return self.submit_embed(true);
            }
            Some(Action::CraftSubmit) if matches!(self.panel, Some(Panel::Embed(_))) => {
                return self.submit_embed(false);
            }
            Some(Action::CraftPreview) if self.panel == Some(Panel::CraftItems) => {
                if self.craft_ui.fuse_items.is_empty() {
                    return Command::Notice("Place items in the furnace first.".into());
                }
                self.craft_ui.fuse_preview = !self.craft_ui.fuse_preview;
            }
            Some(Action::CraftSubmit) => {
                return self.submit_craft();
            }
            Some(Action::ShopRepair) => self.repair = !self.repair,
            Some(Action::PkModeToggle) => self.pk_menu_open = !self.pk_menu_open,
            Some(Action::SetPkMode(mode)) => {
                self.pk_menu_open = false;
                return Command::SetPkMode(mode);
            }
            Some(Action::Actions) => self.actions_open = !self.actions_open,
            Some(Action::CloseActions) => self.actions_open = false,
            Some(Action::Social(action)) => return Command::Social(action),
            Some(Action::Hotbar(_)) => {}
            Some(Action::Experience) => self.exp_visible = !self.exp_visible,
            Some(Action::Skills) => {
                if self.panel == Some(Panel::Skills) {
                    self.panel = None;
                } else {
                    self.panel = Some(Panel::Skills);
                    // Class default the first time; afterwards the tab keeps its own choice.
                    if !self.skills_defaulted
                        && let Some(s) = &self.status
                    {
                        let category = default_skill_category(Some(s.character.profession));
                        self.skills.choose(category);
                        self.skills_defaulted = true;
                    }
                }
            }
            Some(Action::Proficiencies) => self.panel = Some(Panel::Proficiencies),
            Some(Action::Proficiency(id)) => self.selected_proficiency = Some(id),
            // The footer slot only toggles the physical/magic trays; the XP row keeps its own state.
            Some(Action::SkillTray) => self.skills_open = !self.skills_open,
            Some(Action::SkillCategory(category)) => {
                if self.panel == Some(Panel::Proficiencies) {
                    self.weapons.choose(category)
                } else {
                    self.skills.choose(category)
                }
            }
            Some(Action::TrayPage(category)) => {
                self.tray_pages[usize::from(category)] =
                    self.tray_pages[usize::from(category)].wrapping_add(1)
            }
            Some(Action::SelectSkill(id)) => {
                // Every known skill can be inspected; only a usable one is also activated.
                let known = self
                    .status
                    .as_ref()
                    .is_some_and(|s| s.skills.iter().any(|s| s.identity == id));
                let selectable = self
                    .status
                    .as_ref()
                    .is_some_and(|s| self.skill_selectable_for(s, id));
                let (view, activate) = skill_click(known, selectable);
                if view {
                    self.viewed_skill = Some(id);
                }
                if activate && let Some(command) = self.activate_skill(id) {
                    return command;
                }
            }
            Some(Action::TraySkill(id))
                if self
                    .status
                    .as_ref()
                    .is_some_and(|s| self.skill_selectable_for(s, id)) =>
            {
                if let Some(command) = self.activate_skill(id) {
                    return command;
                }
            }
            Some(Action::TraySkill(id)) => sandbox_net::trace::line(format_args!(
                "skill tray click ignored id={id} selectable={} enabled={}",
                self.status
                    .as_ref()
                    .is_some_and(|s| self.skill_selectable_for(s, id)),
                self.skill_enabled(id)
            )),
            Some(Action::SkillPage(next)) => {
                if self.panel == Some(Panel::Proficiencies) {
                    let count = self.proficiency_group().len();
                    self.weapons.turn(next, count)
                } else {
                    let count = self.skill_group(self.skills.category).len();
                    self.skills.turn(next, count)
                }
            }
            Some(Action::Shortcuts) => self.panel = Some(Panel::Shortcuts),
            Some(Action::Binding(index)) => self.binding_edit = Some(usize::from(index)),
            Some(Action::ResetBindings) => {
                self.preferences.bindings = *b"ICEOR";
                self.binding_edit = None;
            }
            Some(Action::ClearChat) => {
                self.chat_after = self
                    .status
                    .as_ref()
                    .and_then(|s| s.messages.last())
                    .map_or(0, |m| m.id)
            }
            Some(Action::WalkRunToggle) => {
                self.running = !self.running;
                return Command::WalkRun;
            }
            Some(Action::MinimapToggle) => {
                self.minimap_visible = !self.minimap_visible;
                return Command::ToggleMinimap(self.minimap_visible);
            }
            Some(Action::InspectEquipment) => {
                self.set_inspect_mode(!self.inspect_mode);
                return Command::ToggleInspect(self.inspect_mode);
            }
            Some(Action::ScreenMoveToggle) => {
                self.screen_move = !self.screen_move;
                return Command::ToggleScreenMove(self.screen_move);
            }
            Some(Action::CheckBroadcast) => {
                self.broadcasts_open = !self.broadcasts_open;
                return self.broadcast_query();
            }

            Some(Action::PathFinding) => {
                self.path_open = !self.path_open;
                self.path_category = None;
            }
            Some(Action::PathCategory(index)) => {
                let categories = self.map_destinations.categories_for_map(self.current_map);
                if let Some(cat) = categories.get(index) {
                    let kids = self.map_destinations.children(cat.id);
                    if kids.is_empty()
                        && let Some(pos) = cat.position
                    {
                        let target = AutoPathTarget {
                            pos,
                            npc_id: cat.npc_id,
                            radius: cat.radius,
                            title: cat.title.clone(),
                        };
                        self.path_open = false;
                        self.path_category = None;
                        return Command::AutoPath(target);
                    }
                    self.path_category = Some(index);
                }
            }
            Some(Action::PathSub(index)) => {
                if let Some(cat_idx) = self.path_category {
                    let categories = self.map_destinations.categories_for_map(self.current_map);
                    if let Some(cat) = categories.get(cat_idx) {
                        let kids = self.map_destinations.children(cat.id);
                        if let Some(dest) = kids.get(index)
                            && let Some(pos) = dest.position
                        {
                            let target = AutoPathTarget {
                                pos,
                                npc_id: dest.npc_id,
                                radius: dest.radius,
                                title: dest.title.clone(),
                            };
                            self.path_open = false;
                            self.path_category = None;
                            return Command::AutoPath(target);
                        }
                    }
                }
            }
            Some(Action::InspectHelp) => return self.show_help(4),
            Some(Action::InspectPowerHelp) => return self.show_help(48),
            Some(Action::InspectPower) => {
                self.social_ui.power_target = if self.inspection_power_rect().is_some() {
                    None
                } else {
                    self.inspection().map(|p| p.target)
                };
            }
            Some(Action::CloseInspect) => {
                return Command::CloseInspect;
            }
            Some(Action::BankAmount) => self.bank_focus = true,
            Some(Action::DepositMoney | Action::WithdrawMoney) => {
                self.bank_focus = false;
                if let Some(Panel::Warehouse(npc)) = self.panel {
                    if let Ok(amount) = self.bank_amount.parse::<u32>()
                        && amount > 0
                    {
                        return Command::Bank {
                            npc,
                            amount,
                            withdraw: pressed == Some(Action::WithdrawMoney),
                        };
                    }
                    return Command::Notice("Enter a positive silver amount.".into());
                }
            }
            Some(Action::Stored(id)) => self.selected_stored = Some(id),
            Some(Action::CancelDrop) => self.drop_confirmation = None,
            Some(Action::ConfirmDrop) => {
                if let Some((identity, revision)) = self.drop_confirmation.take() {
                    return Command::Drop { revision, identity };
                }
            }
            Some(Action::Inventory) => {
                self.inventory = !self.inventory;
                self.selected_item = None;
                if self.inventory {
                    self.path_open = false;
                    self.path_category = None;
                }
            }
            Some(Action::CloseInventory) => {
                self.inventory = false;
                self.selected_item = None;
            }
            Some(Action::Offer(id)) => self.selected_offer = Some(id),
            Some(Action::ShopPrevious) => self.shop_page = self.shop_page.saturating_sub(1),
            Some(Action::ShopNext) => {
                let count = match self.panel {
                    Some(Panel::Shop(id)) => {
                        self.catalog.shops.get(&id).map_or(0, |s| s.items.len())
                    }
                    Some(Panel::Warehouse(id)) => self
                        .status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .filter(|w| w.npc == id)
                        .map_or(0, |w| w.items.len()),
                    _ => 0,
                };
                self.shop_page = (self.shop_page + 1).min(count.saturating_sub(1) / 20);
            }
            Some(Action::Equipment) => self.panel = Some(Panel::Equipment),
            Some(Action::Item(id)) => {
                if self.repair
                    && let Some(Panel::Shop(npc)) = self.panel
                    && let Some(s) = &self.status
                {
                    return self.shop_repair(npc, id, s.revision, false);
                }
                let now = std::time::Instant::now();
                let double = self.last_item_click.is_some_and(|(old, time)| {
                    old == id && now.duration_since(time) < std::time::Duration::from_millis(400)
                });
                self.last_item_click = Some((id, now));
                self.selected_item = None;
                if double {
                    self.last_item_click = None;
                    return self.item_command(id, None);
                }
            }
            Some(Action::Allocate(index)) => {
                if self.available_points() == 0 {
                    return Command::None;
                }
                if let Some(s) = &self.status {
                    if s.attributes.get(&11).copied().unwrap_or(0) == 0 {
                        return Command::None;
                    }
                    let mut points = [0; 4];
                    points[usize::from(index)] = 1;
                    return Command::Allocate {
                        revision: s.revision,
                        points,
                    };
                }
            }
            Some(Action::Status) => {
                self.panel = if self.panel == Some(Panel::Status) {
                    None
                } else {
                    Some(Panel::Status)
                };
            }
            Some(Action::Settings) => {
                self.panel = if self.panel == Some(Panel::Settings) {
                    None
                } else {
                    Some(Panel::Settings)
                };
            }
            Some(Action::Close | Action::CloseTop) => {
                self.panel = None;
                self.repair = false;
                self.bank_focus = false;
            }
            Some(Action::Base) => self.details = false,
            Some(Action::RoleTab) => {
                self.details = false;
                self.panel = Some(Panel::Status);
            }
            Some(Action::Details) => self.details = true,
            Some(Action::Name) => self.preferences.show_names = !self.preferences.show_names,
            Some(Action::Counter) => self.preferences.counter = !self.preferences.counter,
            Some(Action::Vsync) => self.preferences.frames.vsync = !self.preferences.frames.vsync,
            Some(Action::Unlimited) => {
                self.preferences.frames.unlimited = !self.preferences.frames.unlimited
            }
            Some(Action::MusicSwitch) => {
                self.preferences.music_enabled = !self.preferences.music_enabled
            }
            Some(Action::Exit) => return Command::Exit,
            Some(Action::Window800) => return Command::Resize([800, 600]),
            Some(Action::Window1024) => return Command::Resize([1024, 768]),
            Some(Action::Fullscreen | Action::FullscreenAlt) => return Command::Fullscreen,
            Some(Action::FullShadow) => self.preferences.full_shadow = true,
            Some(Action::SimpleShadow) => self.preferences.full_shadow = false,
            Some(Action::Help) => return self.panel_help(),
            Some(Action::BattlePower | Action::CloseBattlePower) => {
                self.battle_power = pressed == Some(Action::BattlePower) && !self.battle_power;
                self.power_page = None;
            }
            Some(Action::PowerDetails(page)) => self.power_page = Some(page),
            Some(Action::ClosePowerDetails) => self.power_page = None,
            Some(Action::PowerDetailsHelp) => return self.show_help(49),
            Some(Action::BattleHelp) => return self.show_help(48),
            Some(Action::RestoreAppearance(form)) => return Command::RestoreAppearance(form),
            Some(Action::Revive) => return Command::Revive { here: false },
            Some(Action::ReviveHere) => return Command::Revive { here: true },
            Some(other) => {
                let cmd = self.handle_social_action(other);
                if !matches!(cmd, Command::None) {
                    return cmd;
                }
            }
            _ => {}
        }
        Command::None
    }
}
