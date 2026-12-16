use super::*;
impl View {
    pub fn close(&mut self) -> bool {
        if self.handle_social_escape() {
            return true;
        }
        if self.purchase.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        self.repair = false;
        if self.carrying() {
            self.cancel_pointer();
            return true;
        }
        self.drag = None;
        self.last_item_click = None;
        self.binding_edit = None;
        if self.pk_menu_open {
            self.pk_menu_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.actions_open {
            self.actions_open = false;
            self.pk_menu_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.skills_open {
            self.skills_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.battle_power {
            self.battle_power = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.broadcasts_open {
            self.broadcasts_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.path_open {
            self.path_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.cancel_inspect() {
            return true;
        }
        if self.drop_confirmation.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        let was = self.panel.take().is_some() | self.inventory;
        self.inventory = false;
        self.selected_item = None;
        if was {
            self.pressed = None;
            self.revision = self.revision.wrapping_add(1);
        }
        was
    }
    pub fn shortcut(&mut self, key: u8) -> Option<Command> {
        if !key.is_ascii_uppercase() {
            return None;
        }
        if let Some(index) = self.binding_edit.take() {
            let previous = self.preferences.bindings[index];
            if let Some(other) = self.preferences.bindings.iter().position(|b| *b == key) {
                self.preferences.bindings[other] = previous;
            }
            self.preferences.bindings[index] = key;
            self.revision = self.revision.wrapping_add(1);
            return Some(Command::None);
        }
        let index = self.preferences.bindings.iter().position(|b| *b == key)?;
        if index == 4 {
            return Some(Command::WalkRun);
        }
        self.revision = self.revision.wrapping_add(1);
        match index {
            0 => {
                self.inventory = !self.inventory;
                if self.inventory {
                    self.path_open = false;
                    self.path_category = None;
                }
            }
            1 => {
                self.panel = if self.panel == Some(Panel::Status) {
                    None
                } else {
                    Some(Panel::Status)
                }
            }
            2 => {
                self.panel = if self.panel == Some(Panel::Equipment) {
                    None
                } else {
                    Some(Panel::Equipment)
                }
            }
            3 => {
                self.panel = if self.panel == Some(Panel::Settings) {
                    None
                } else {
                    Some(Panel::Settings)
                }
            }
            _ => {}
        }
        Some(Command::None)
    }
    pub fn modal(&self) -> bool {
        self.market_modal()
            || self.drop_confirmation.is_some()
            || self.purchase.is_some()
            || self.social_ui.confirming_broadcast
            || self.social_ui.deleting_name.is_some()
    }
    pub fn accept(&mut self) -> Command {
        if self.market_modal() {
            return self.handle_social_action(Action::BoothAgree);
        }
        if self.social_ui.confirming_broadcast || self.social_ui.deleting_name.is_some() {
            self.revision = self.revision.wrapping_add(1);
            return self.handle_social_action(Action::BroadcastAccept);
        }
        if self.social_ui.active_input.is_some() {
            return self.handle_social_enter();
        }
        if let Some(p) = &self.purchase {
            let Some(quantity) = p.amount().filter(|n| *n <= self.purchase_maximum(p)) else {
                return Command::Notice(
                    "Please enter an amount within your CP and inventory limit.".into(),
                );
            };
            self.revision = self.revision.wrapping_add(1);
            if !p.confirm {
                if let Some(p) = &mut self.purchase {
                    p.confirm = true;
                }
                return Command::None;
            }
            let p = self.purchase.take().expect("Validated purchase");
            return self
                .status
                .as_ref()
                .map_or(Command::None, |s| Command::Purchase {
                    revision: s.revision,
                    npc: p.npc,
                    item: p.item,
                    quantity,
                });
        }
        if let Some((identity, revision)) = self.drop_confirmation.take() {
            self.revision = self.revision.wrapping_add(1);
            Command::Drop { revision, identity }
        } else {
            Command::None
        }
    }
    pub fn shop(&mut self, id: u32, assets: &mut Assets) -> bool {
        self.repair = false;
        let Some(shop) = self.catalog.shops.get(&id) else {
            return false;
        };
        let items = shop.items.clone();
        self.catalog.prepare(assets, items);
        self.panel = Some(Panel::Shop(id));
        self.inventory = true;
        self.path_open = false;
        self.path_category = None;
        self.shop_page = 0;
        self.selected_offer = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
        true
    }
    pub(super) fn repair_cursor_active(repair: bool, panel: Option<Panel>) -> bool {
        repair && matches!(panel, Some(Panel::Shop(_)))
    }

    pub fn repair_cursor(&self) -> bool {
        Self::repair_cursor_active(self.repair, self.panel)
    }
    pub(super) fn storage_size(&self, id: u32) -> (f32, f32) {
        self.sash_rows(id)
            .map_or((270., 438.), |rows| (164., 98. + 42. * (rows - 1) as f32))
    }
    pub(super) fn sash_rows(&self, id: u32) -> Option<usize> {
        let item = self
            .status
            .as_ref()?
            .items
            .iter()
            .find(|i| i.identity == id && i.slot == 0)?;
        sandbox_net::warehouse::sash_capacity(item.kind).map(|n| n / 3)
    }
    pub fn service(&self) -> Option<u32> {
        if self.panel == Some(Panel::Shop(sandbox_net::items::MALL_ID))
            || matches!(self.panel,Some(Panel::Warehouse(id)) if self.sash_rows(id).is_some())
        {
            return None;
        }
        if let Some(Panel::Shop(id) | Panel::Warehouse(id) | Panel::Embed(id)) = self.panel {
            Some(id)
        } else {
            None
        }
    }
    pub fn open_embed(&mut self, npc: u32) {
        self.open_improve();
        self.panel = Some(Panel::Embed(npc));
    }
    pub fn open_improve(&mut self) {
        self.repair = false;
        self.craft_ui.clear_slots();
        self.panel = Some(Panel::Improve);
        self.inventory = true;
        self.path_open = false;
        self.path_category = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn open_enchant(&mut self) {
        self.repair = false;
        self.craft_ui.clear_slots();
        self.panel = Some(Panel::Enchant);
        self.inventory = true;
        self.path_open = false;
        self.path_category = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn open_craft_items(&mut self, npc: u32) {
        self.repair = false;
        self.craft_ui.clear_slots();
        self.craft_ui.fuse_npc = npc;
        self.panel = Some(Panel::CraftItems);
        self.inventory = true;
        self.path_open = false;
        self.path_category = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn open_compose(&mut self) {
        self.repair = false;
        self.craft_ui.clear_slots();
        self.panel = Some(Panel::Compose);
        self.inventory = true;
        self.path_open = false;
        self.path_category = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub(super) fn submit_craft(&mut self) -> Command {
        let Some(s) = &self.status else {
            return Command::None;
        };
        match self.panel {
            Some(Panel::Improve) => {
                let (Some(equip), Some(material)) =
                    (self.craft_ui.improve_main, self.craft_ui.improve_mat)
                else {
                    return Command::Notice(
                        "Place equipment and a DragonBall or Meteor first.".into(),
                    );
                };
                let Some(equip_item) = s.items.iter().find(|i| i.identity == equip && i.slot == 0)
                else {
                    return Command::Notice("Equipment is no longer in inventory.".into());
                };
                if super::crafting::needs_repair(equip_item) {
                    return Command::Notice(super::crafting::IMPROVE_REPAIR_NOTICE.into());
                }
                let Some(mat) = s
                    .items
                    .iter()
                    .find(|i| i.identity == material && i.slot == 0)
                else {
                    return Command::Notice("Material is no longer in inventory.".into());
                };
                let Some(uplevel) = sandbox_net::items::improvement_level(mat.kind) else {
                    return Command::Notice("Select a DragonBall or Meteor again.".into());
                };
                self.craft_ui.improve_mat = None;
                Command::Improve {
                    equip,
                    material,
                    uplevel,
                }
            }
            Some(Panel::Enchant) => {
                let (Some(equip), Some(gem)) =
                    (self.craft_ui.enchant_main, self.craft_ui.enchant_gem)
                else {
                    return Command::Notice("Place equipment and a Gem first.".into());
                };
                self.craft_ui.enchant_gem = None;
                Command::Enchant { equip, gem }
            }
            Some(Panel::CraftItems) => {
                if self.craft_ui.fuse_items.is_empty() {
                    return Command::Notice("Place items in the furnace first.".into());
                }
                let items = std::mem::take(&mut self.craft_ui.fuse_items);
                self.craft_ui.fuse_preview = false;
                Command::Fuse {
                    npc: self.craft_ui.fuse_npc,
                    items,
                }
            }
            Some(Panel::Compose) => {
                let Some(main) = self.craft_ui.compose_slots[0] else {
                    return Command::Notice("Place the main equipment first.".into());
                };
                let (Some(minor1), Some(minor2)) = (
                    self.craft_ui.compose_slots[1],
                    self.craft_ui.compose_slots[2],
                ) else {
                    return Command::Notice("Place 2 minor items or +stones to compose.".into());
                };
                let main_item = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == main));
                let main_plus = main_item.and_then(|i| i.raw.get(28).copied()).unwrap_or(0);
                let is_weapon = main_item.is_some_and(|i| super::crafting::is_weapon(i.kind));
                let mut items = vec![main, minor1, minor2];
                if main_plus > 4 {
                    let gems: Vec<u32> = self.craft_ui.compose_slots[3..=4]
                        .iter()
                        .flatten()
                        .copied()
                        .collect();
                    if is_weapon && gems.len() < 2 {
                        return Command::Notice(
                            "Composing a +5 or higher weapon requires 2 gems.".into(),
                        );
                    }
                    if !is_weapon && gems.is_empty() {
                        return Command::Notice(
                            "Composing +5 or higher equipment requires at least 1 gem.".into(),
                        );
                    }
                    items.extend(gems);
                }
                let Some(status) = &self.status else {
                    return Command::None;
                };
                if let Err(reason) =
                    sandbox_net::items::composition::validate(&status.items, &items)
                {
                    return Command::Notice(reason.into());
                }
                for slot in &mut self.craft_ui.compose_slots[1..] {
                    *slot = None;
                }
                Command::Compose { items }
            }
            _ => Command::None,
        }
    }
    pub fn warehouse(&mut self, id: u32) {
        self.bank_amount.clear();
        self.bank_focus = false;
        self.panel = Some(Panel::Warehouse(id));
        self.inventory = true;
        self.path_open = false;
        self.path_category = None;
        self.shop_page = 0;
        self.selected_stored = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn editing(&self) -> bool {
        self.purchase.as_ref().is_some_and(|p| !p.confirm)
            || self.bank_focus && matches!(self.panel, Some(Panel::Warehouse(_)))
            || self.social_ui.active_input.is_some()
    }
    pub fn bank_text(&mut self, text: &str, backspace: bool) {
        if self.social_ui.active_input.is_some() {
            if backspace {
                self.handle_social_backspace();
            } else {
                self.handle_social_text(text);
            }
            return;
        }
        if let Some(p) = &mut self.purchase {
            p.edit(text, backspace);
            self.revision = self.revision.wrapping_add(1);
            return;
        }
        if backspace {
            self.bank_amount.pop();
        } else if text.bytes().all(|c| c.is_ascii_digit())
            && self.bank_amount.len() + text.len() <= 10
        {
            self.bank_amount.push_str(text);
        }
        self.revision = self.revision.wrapping_add(1);
    }
}
