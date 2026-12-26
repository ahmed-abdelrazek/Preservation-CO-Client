use super::*;
impl View {
    pub(super) fn purchase_maximum(&self, p: &crate::purchase::Purchase) -> u32 {
        let Some(s) = &self.status else {
            return 0;
        };
        let Some(item) = self.catalog.items.get(&p.item) else {
            return 0;
        };
        if self
            .catalog
            .shops
            .get(&p.npc)
            .is_none_or(|shop| shop.currency != 1 || !shop.items.contains(&p.item))
        {
            return 0;
        }
        crate::purchase::maximum(
            s.attributes.get(&30).copied().unwrap_or(0),
            item.cp_price,
            s.items.iter().filter(|i| i.slot == 0).count(),
        )
    }
    pub(super) fn offer_command(&mut self, kind: u32) -> Command {
        if let Some(Panel::Shop(npc)) = self.panel
            && self
                .catalog
                .shops
                .get(&npc)
                .is_some_and(|s| s.currency == 1)
        {
            let p = crate::purchase::Purchase::new(npc, kind);
            if self.purchase_maximum(&p) == 0 {
                return Command::Notice("Not enough CPs or free inventory space.".into());
            }
            self.purchase = Some(p);
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        self.service_command(Action::Offer(kind))
            .unwrap_or(Command::None)
    }
    pub(super) fn service_command(&self, action: Action) -> Option<Command> {
        let s = self.status.as_ref()?;
        match (self.panel, action) {
            (Some(Panel::Shop(npc)), Action::Offer(kind)) => {
                let shop = self.catalog.shops.get(&npc)?;
                Some(if shop.currency > 1 || !shop.items.contains(&kind) {
                    Command::Notice("This offer is unavailable.".into())
                } else {
                    Command::Shop {
                        revision: s.revision,
                        npc,
                        item: kind,
                        sell: false,
                    }
                })
            }
            (Some(Panel::Shop(npc)), Action::Item(id))
                if s.items.iter().any(|i| i.identity == id && i.slot == 0) =>
            {
                if self.catalog.shops.get(&npc).is_none_or(|s| s.currency != 0) {
                    return Some(Command::Notice("This shop does not buy items.".into()));
                }
                Some(Command::Shop {
                    revision: s.revision,
                    npc,
                    item: id,
                    sell: true,
                })
            }
            (Some(Panel::Trade), Action::Item(id))
                if s.items.iter().any(|i| i.identity == id && i.slot == 0) =>
            {
                Some(Command::TradeAction {
                    action: 6,
                    param: id,
                })
            }
            (Some(Panel::Warehouse(npc)), Action::Item(id))
                if s.items.iter().any(|i| i.identity == id && i.slot == 0) =>
            {
                Some(Command::Warehouse {
                    revision: s.revision,
                    npc,
                    item: id,
                    action: 1,
                })
            }
            (Some(Panel::Warehouse(npc)), Action::Stored(id))
                if s.warehouse
                    .as_ref()
                    .is_some_and(|w| w.npc == npc && w.items.iter().any(|i| i.identity == id)) =>
            {
                Some(Command::Warehouse {
                    revision: s.revision,
                    npc,
                    item: id,
                    action: 2,
                })
            }
            _ => None,
        }
    }
    pub fn dragging_footer_binding(&self) -> bool {
        self.dragging_footer_skill()
            || self.drag.as_ref().is_some_and(|d| {
                d.active && matches!(d.source, DragSource::Shortcut { from: Some(_), .. })
            })
    }
    pub fn dragging_footer_skill(&self) -> bool {
        self.drag
            .as_ref()
            .is_some_and(|d| d.active && matches!(d.source, DragSource::FooterSkill(_)))
    }

    pub(super) fn drag_valid(&self, source: &DragSource) -> bool {
        if let DragSource::FooterSkill(id) = source {
            return self.selected_skill == Some(*id);
        }
        if let DragSource::Shortcut { from, binding } = source {
            if let (None, crate::hotbar::Binding::Skill(id)) = (from, binding) {
                return self.footer_eligible(*id);
            }
            return from.map_or(self.actions_open, |index| {
                self.hotbar.slots.get(index) == Some(&Some(*binding))
            });
        }
        let Some(s) = &self.status else {
            return false;
        };
        match source {
            DragSource::Shortcut { .. } | DragSource::FooterSkill(_) => unreachable!(),
            DragSource::Owned(item) => s
                .items
                .iter()
                .any(|i| i.identity == item.identity && i.raw == item.raw),
            DragSource::Offer { npc, kind } => {
                self.panel == Some(Panel::Shop(*npc))
                    && self
                        .catalog
                        .shops
                        .get(npc)
                        .is_some_and(|shop| shop.items.contains(kind))
            }
            DragSource::Stored { npc, item } => {
                self.panel == Some(Panel::Warehouse(*npc))
                    && s.warehouse.as_ref().is_some_and(|w| {
                        w.npc == *npc
                            && w.items
                                .iter()
                                .any(|i| i.identity == item.identity && i.raw == item.raw)
                    })
            }
        }
    }
    pub(super) fn item_command(&self, id: u32, target: Option<u8>) -> Command {
        let Some(s) = &self.status else {
            return Command::None;
        };
        if s.is_ghost() || s.attributes.get(&26).is_some_and(|flags| flags & 0x20 != 0) {
            return Command::None;
        }
        let Some(item) = s.items.iter().find(|i| i.identity == id) else {
            return Command::None;
        };
        if target.is_none() && self.sash_rows(id).is_some() {
            return Command::Warehouse {
                revision: s.revision,
                npc: id,
                item: 0,
                action: 0,
            };
        }
        if item.slot == 0 && crate::item_catalog::slot(item.kind) == 0 {
            let recovery = self.catalog.recovery(item.kind);
            let capacity = self.display_capacities();
            let full_notice = if recovery[0] > 0 {
                s.attributes
                    .get(&0)
                    .zip(capacity[0])
                    .is_some_and(|(current, maximum)| *current >= maximum)
                    .then_some("Your HP is full.")
            } else if recovery[1] > 0 {
                s.attributes
                    .get(&2)
                    .zip(capacity[1])
                    .is_some_and(|(current, maximum)| *current >= maximum)
                    .then_some("Your MP is full.")
            } else {
                None
            };
            if let Some(notice) = full_notice {
                self.refused.set(true);
                return Command::Notice(notice.into());
            }
        }
        let result = if item.slot != 0 {
            sandbox_net::items::check_unequip(item, &s.items)
                .map(|()| u32::from(item.slot))
                .map_err(|e| e.to_string())
        } else {
            self.catalog
                .check_equip(item, s, target)
                .map_err(|e| e.to_string())
        };
        match result {
            Ok(parameter) => Command::Item {
                revision: s.revision,
                identity: id,
                kind: if item.slot == 0 { 4 } else { 6 },
                parameter,
            },
            Err(error) => Command::Notice(error),
        }
    }
    pub fn release_at(&mut self, floor: bool) -> Command {
        if self.drag.as_ref().is_some_and(|d| {
            !d.active
                && !matches!(
                    d.source,
                    DragSource::Shortcut { .. } | DragSource::FooterSkill(_)
                )
        }) {
            let mut clicked_equipped = None;
            if let Some(drag) = &mut self.drag {
                drag.active = true;
                drag.latched = true;
                if let DragSource::Owned(item) = &drag.source
                    && item.slot != 0
                    && self.hover == Some(Action::Item(item.identity))
                {
                    clicked_equipped = Some((item.identity, std::time::Instant::now()));
                }
            }
            self.pressed = None;
            self.last_item_click = clicked_equipped;
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        // A second click can navigate to the receiving panel. Keep the
        // original item snapshot for the eventual validated drop.
        if self.drag.as_ref().is_some_and(|d| {
            d.latched
                && matches!(&d.source, DragSource::Owned(item) if item.slot == 0)
                && self.drag_valid(&d.source)
        }) && self.pressed == self.hover
            && matches!(
                self.hover,
                Some(
                    Action::Status
                        | Action::Inventory
                        | Action::Friends
                        | Action::PkModeToggle
                        | Action::SetPkMode(_)
                        | Action::Guild
                        | Action::Actions
                        | Action::Trade
                        | Action::Team
                        | Action::Settings
                        | Action::Messages
                        | Action::SkillTray
                        | Action::WalkRunToggle
                        | Action::MinimapToggle
                        | Action::InspectEquipment
                        | Action::ScreenMoveToggle
                        | Action::RoleTab
                        | Action::Equipment
                        | Action::Proficiencies
                        | Action::Skills
                        | Action::BattlePower
                )
            )
        {
            return self.release();
        }
        let drag = self.drag.take();
        if let Some(drag) = drag
            && drag.active
        {
            self.pressed = None;
            if let DragSource::FooterSkill(id) = drag.source {
                self.revision = self.revision.wrapping_add(1);
                if let Some(index) = self.hotbar_target()
                    && self.selected_skill == Some(id)
                    && self.footer_eligible(id)
                {
                    return self
                        .hotbar
                        .drop_binding(None, crate::hotbar::Binding::Skill(id), Some(index))
                        .err()
                        .map_or(Command::None, |e| Command::Notice(e.to_string()));
                }
                if floor && self.selected_skill == Some(id) {
                    self.selected_skill = None;
                }
                return Command::None;
            }
            let double_unequip = super::input::double_click_equipped_target(
                &drag.source,
                self.hover,
                self.last_item_click,
                std::time::Instant::now(),
            );
            self.last_item_click = None;
            self.revision = self.revision.wrapping_add(1);
            if let Some(id) = double_unequip {
                return self.item_command(id, None);
            }
            if let DragSource::Shortcut { from, binding } = drag.source {
                if !self.drag_valid(&DragSource::Shortcut { from, binding }) {
                    return Command::None;
                }
                let target = self.hotbar_target();
                if target.is_none() && !floor {
                    return Command::None;
                }
                return self
                    .hotbar
                    .drop_binding(from, binding, target)
                    .err()
                    .map_or(Command::None, |e| Command::Notice(e.to_string()));
            }
            let Some(s) = &self.status else {
                return Command::None;
            };
            if !self.drag_valid(&drag.source) {
                return Command::None;
            }
            let bag_target = self.inventory
                && inside(self.cursor, [self.width as f32 - 270.0, 0.0, 270.0, 502.0]);
            let item = match drag.source {
                DragSource::Shortcut { .. } | DragSource::FooterSkill(_) => unreachable!(),
                DragSource::Offer { kind, .. } => {
                    return if bag_target {
                        self.offer_command(kind)
                    } else {
                        Command::None
                    };
                }
                DragSource::Stored { item, .. } => {
                    return if bag_target {
                        self.service_command(Action::Stored(item.identity))
                            .unwrap_or(Command::None)
                    } else {
                        Command::None
                    };
                }
                DragSource::Owned(item) => item,
            };
            if item.slot == 0
                && let Some(target) = self.hotbar_target()
            {
                if crate::item_catalog::slot(item.kind) != 0 {
                    return Command::Notice(
                        "Only usable inventory items can be bound here.".into(),
                    );
                }
                return self
                    .hotbar
                    .drop_binding(
                        None,
                        crate::hotbar::Binding::Consumable(item.kind),
                        Some(target),
                    )
                    .err()
                    .map_or(Command::None, |e| Command::Notice(e.to_string()));
            }
            if self.panel == Some(Panel::ItemLock) && self.market_contains(self.cursor) {
                return self.select_lock_item(item.identity);
            }
            if item.slot == 0
                && self.market_contains(self.cursor)
                && self.panel == Some(Panel::Booth)
            {
                return self.price_item(item.identity);
            }
            if item.slot == 0
                && if self.panel == Some(Panel::Trade) {
                    self.market_contains(self.cursor)
                } else {
                    let bounds = match self.panel {
                        Some(Panel::Warehouse(id)) => {
                            [0., 65., self.storage_size(id).0, self.storage_size(id).1]
                        }
                        _ => [0., 65., 270., 438.],
                    };
                    inside(self.cursor, bounds)
                }
                && let Some(command) = self.service_command(Action::Item(item.identity))
            {
                return command;
            }
            if item.slot == 0
                && self.inventory
                && let Some(cell) = crate::inventory_slots::Slots::cell(self.cursor, self.width)
            {
                self.bag.move_to(item.identity, cell);
                return Command::None;
            }
            if item.slot != 0
                && self.inventory
                && self.cursor[0] >= self.width as f32 - 270.0
                && self.cursor[1] < 502.0
            {
                return self.item_command(item.identity, None);
            }
            if self.panel == Some(Panel::Equipment) && item.slot == 0 {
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
                    let r = self.rect(&format!("135-{key}"));
                    if inside(self.cursor, [r[0] + 40.0, r[1] + 120.0, r[2], r[3]]) {
                        if slot == 5
                            && !crate::item_catalog::offhand_visible(
                                s.character.profession,
                                &s.items,
                            )
                        {
                            return Command::None;
                        }
                        return self.item_command(item.identity, Some(slot));
                    }
                }
            }
            if let Some(panel) = self.panel
                && matches!(
                    panel,
                    Panel::Embed(_)
                        | Panel::Improve
                        | Panel::Enchant
                        | Panel::CraftItems
                        | Panel::Compose
                )
                && let Some(target) = self.hover
                && matches!(
                    target,
                    Action::CraftMainSlot
                        | Action::CraftMatSlot
                        | Action::CraftGridSlot(_)
                        | Action::CraftComposeSlot(_)
                )
            {
                match self.craft_ui.assign_drop(panel, target, &item, &s.items) {
                    Ok(true) => self.revision = self.revision.wrapping_add(1),
                    Ok(false) => {}
                    Err(msg) => return Command::Notice(msg.into()),
                }
                return Command::None;
            }
            if floor && item.slot == 0 {
                if let Some(msg) = self.catalog.drop_blocked_notice(&item) {
                    return Command::Notice(msg.into());
                }
                if !self.catalog.confirm_drop(&item) {
                    return Command::Drop {
                        revision: s.revision,
                        identity: item.identity,
                    };
                }
                self.drop_confirmation = Some((item.identity, s.revision));
            }
            return Command::None;
        }
        self.release()
    }
}
