use super::*;
impl View {
    pub fn pointer(&mut self, cursor: [f32; 2], viewport: [f32; 2]) {
        let mut p = Self::point(cursor, viewport);
        p[0] += (logical_width(viewport).saturating_sub(1024)) as f32 * 0.5;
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
            } else if !self.gpu_pointer && matches!(self.hover, Some(Action::Item(_))) {
                self.revision = self.revision.wrapping_add(1);
            }
        }
        let hover = self
            .buttons()
            .into_iter()
            .rev()
            .find(|(a, r, _)| {
                if self.battle_power
                    && self.drop_confirmation.is_none()
                    && inside(p, [262.0, 95.0, 257.0, 408.0])
                    && !matches!(a, Action::CloseBattlePower | Action::BattleHelp)
                {
                    return false;
                }
                let r = placed_rect(self.panel, self.inventory, logical_width(viewport), *a, *r);
                inside(p, r)
                    && (*a != Action::Xp
                        || self.art["Progress42"][0]
                            .get_pixel((p[0] - r[0]) as u32, (p[1] - r[1]) as u32)[3]
                            > 16)
            })
            .map(|b| b.0);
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
        if let Some(action @ (Action::Music | Action::Sound)) = self.pressed {
            self.volume_at(
                action,
                p[0] - (logical_width(viewport).saturating_sub(1024)) as f32 * 0.5,
            );
        } else if self.pressed == Some(Action::ChatSlider) {
            self.chat_slider_at(p[1]);
        }
    }
    pub(super) fn volume_at(&mut self, action: Action, x: f32) {
        let origin = if action == Action::Music {
            407.0
        } else {
            563.0
        };
        let value = ((x - origin) / 92.0).clamp(0.0, 1.0);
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
        let source = match self.pressed {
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
        if let Some(action @ (Action::Music | Action::Sound)) = self.pressed {
            self.volume_at(action, Self::point(cursor, viewport)[0]);
        } else if self.pressed == Some(Action::ChatSlider) {
            self.chat_slider_at(Self::point(cursor, viewport)[1]);
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn cancel_pointer(&mut self) {
        if self.drag.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        if self.pressed.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn hovered(&self) -> bool {
        self.hover.is_some_and(|a| {
            !matches!(
                a,
                Action::Health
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
        self.hovered() && !self.hover.is_some_and(keeps_normal_cursor)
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
                Some(crate::hotbar::Binding::Consumable(_))
            );
        }
        if matches!(
            action,
            Action::Health
                | Action::Mana
                | Action::Xp
                | Action::Stamina
                | Action::Experience
                | Action::WalkRunToggle
                | Action::MinimapToggle
                | Action::InspectEquipment
                | Action::ScreenMoveToggle
                | Action::ChatSlider
                | Action::CheckBroadcast
                | Action::PathCategory(_)
                | Action::PathSub(_)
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
            if let Action::Hotbar(index) = action {
                return self.activate_hotbar(usize::from(index));
            }
            if let Action::Social(action) = action {
                return Command::Social(action);
            }
            if let Action::Offer(kind) = action {
                return self.offer_command(kind);
            }
            // A shop never turns inventory use into a sale. Selling is an
            // explicit drop into the shop; warehouse right-click still stores.
            if let Action::Item(id) = action
                && matches!(self.panel, Some(Panel::Shop(_)))
            {
                return self.item_command(id, None);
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
    pub(super) fn drag_valid(&self, source: &DragSource) -> bool {
        if let DragSource::Shortcut { from, binding } = source {
            return from.map_or(self.actions_open, |index| {
                self.hotbar.slots.get(index) == Some(&Some(*binding))
            });
        }
        let Some(s) = &self.status else {
            return false;
        };
        match source {
            DragSource::Shortcut { .. } => unreachable!(),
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
        let Some(item) = s.items.iter().find(|i| i.identity == id) else {
            return Command::None;
        };
        if item.slot == 0 && crate::item_catalog::slot(item.kind) == 0 {
            let recovery = self.catalog.recovery(item.kind);
            let capacity = self.display_capacities();
            if recovery
                .iter()
                .enumerate()
                .filter(|(_, n)| **n > 0)
                .any(|(i, _)| {
                    s.attributes
                        .get(&[0, 2][i])
                        .zip(capacity[i])
                        .is_some_and(|(current, maximum)| *current >= maximum)
                })
            {
                return Command::None;
            }
        }
        let result = if item.slot != 0 {
            sandbox_net::items::check_unequip(item, &s.items)
                .map(|()| u32::from(item.slot))
                .map_err(|e| e.to_string())
        } else {
            crate::item_catalog::equip_slot(item.kind, s.character.profession, &s.items, target)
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
        if self
            .drag
            .as_ref()
            .is_some_and(|d| !d.active && !matches!(d.source, DragSource::Shortcut { .. }))
        {
            if let Some(drag) = &mut self.drag {
                drag.active = true;
                drag.latched = true;
            }
            self.pressed = None;
            self.last_item_click = None;
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        let drag = self.drag.take();
        if let Some(drag) = drag
            && drag.active
        {
            self.pressed = None;
            self.last_item_click = None;
            self.revision = self.revision.wrapping_add(1);
            if let DragSource::Shortcut { from, binding } = drag.source {
                if !self.drag_valid(&DragSource::Shortcut { from, binding }) {
                    return Command::None;
                }
                return self
                    .hotbar
                    .drop_binding(from, binding, self.hotbar_target())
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
                DragSource::Shortcut { .. } => unreachable!(),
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
            if item.slot == 0
                && inside(self.cursor, [0.0, 65.0, 270.0, 438.0])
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
            if floor && item.slot == 0 {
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
    pub fn release(&mut self) -> Command {
        let pressed = self.pressed.take();
        self.revision = self.revision.wrapping_add(1);
        match pressed {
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
            Some(Action::Music | Action::Sound | Action::ChatSlider)
        ) {
            return Command::None;
        }
        if pressed != self.hover {
            return Command::None;
        }
        match pressed {
            Some(Action::Entry(Entry::Mall))=>return Command::OpenMall,
            Some(Action::Entry(entry))=>return Command::Notice(match entry {Entry::Help=>"Use the Action panel for poses. Drag actions or usable items onto F1–F10; press the key or right-click a shortcut to activate it.".into(),_=>format!("{} is not available yet.",entry.name())}),
            Some(Action::ShopHelp)=>return Command::Notice("Right-click an item to buy or sell it. You can also drag items between the shop and your inventory.".into()),
            Some(Action::ShopRepair)=>self.repair = !self.repair,
            Some(Action::Actions)=>self.actions_open = !self.actions_open,
            Some(Action::CloseActions)=>self.actions_open=false,
            Some(Action::Social(action))=>return Command::Social(action),
            Some(Action::Hotbar(_))=>{},
            Some(Action::Skills)=>{
                if self.panel==Some(Panel::Skills) {
                    self.panel=None;
                } else {
                    self.panel=Some(Panel::Skills);
                    // Class default the first time; afterwards the tab keeps its own choice.
                    if !self.skills_defaulted && let Some(s)=&self.status {
                        let category=default_skill_category(Some(s.character.profession));
                        self.skills.choose(category);
                        self.skills_defaulted=true;
                    }
                }
            },
            Some(Action::Proficiencies)=>self.panel=Some(Panel::Proficiencies),
            Some(Action::Proficiency(id))=>self.selected_proficiency=Some(id),
            // The footer slot only toggles the physical/magic trays; the XP row keeps its own state.
            Some(Action::SkillTray) => self.skills_open = !self.skills_open,
            Some(Action::SkillCategory(category))=>{if self.panel==Some(Panel::Proficiencies){self.weapons.choose(category)}else{self.skills.choose(category)}},
            Some(Action::TrayPage(category))=>self.tray_pages[usize::from(category)]=self.tray_pages[usize::from(category)].wrapping_add(1),
            Some(Action::SelectSkill(id))=>{
                // Every known skill can be inspected; only a usable one is also activated.
                let known=self.status.as_ref().is_some_and(|s|s.skills.iter().any(|s|s.identity==id));
                let selectable=self.status.as_ref().is_some_and(|s|self.skill_selectable_for(s,id));
                let (view,activate)=skill_click(known,selectable);
                if view { self.viewed_skill=Some(id); }
                if activate && let Some(command)=self.activate_skill(id) { return command; }
            },
            Some(Action::TraySkill(id)) if self.status.as_ref().is_some_and(|s|self.skill_selectable_for(s,id))=>{
                if let Some(command)=self.activate_skill(id) { return command; }
            },
            Some(Action::TraySkill(id)) => sandbox_net::trace::line(format_args!(
                "skill tray click ignored id={id} selectable={} enabled={}",
                self.status.as_ref().is_some_and(|s| self.skill_selectable_for(s, id)),
                self.skill_enabled(id)
            )),
            Some(Action::SkillPage(next))=>{if self.panel==Some(Panel::Proficiencies){let count=self.proficiency_group().len();self.weapons.turn(next,count)}else{let count=self.skill_group(self.skills.category).len();self.skills.turn(next,count)}},
            Some(Action::Shortcuts)=>self.panel=Some(Panel::Shortcuts),
            Some(Action::Binding(index))=>self.binding_edit=Some(usize::from(index)),
            Some(Action::ResetBindings)=>{self.preferences.bindings = *b"ICEOR";self.binding_edit=None;},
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
                self.inspect_mode = !self.inspect_mode;
                return Command::ToggleInspect(self.inspect_mode);
            }
            Some(Action::ScreenMoveToggle) => {
                self.screen_move = !self.screen_move;
                return Command::ToggleScreenMove(self.screen_move);
            }
            Some(Action::CheckBroadcast) => {
                self.broadcasts_open = !self.broadcasts_open;
            }
            Some(Action::CloseBroadcast) => {
                self.broadcasts_open = false;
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
            Some(Action::CloseInspect) => {
                return Command::CloseInspect;
            }
            Some(Action::BankAmount)=>self.bank_focus=true,
            Some(Action::DepositMoney|Action::WithdrawMoney)=>{
                self.bank_focus=false;
                if let Some(Panel::Warehouse(npc))=self.panel {
                    if let Ok(amount)=self.bank_amount.parse::<u32>() && amount>0 {return Command::Bank {npc,amount,withdraw:pressed==Some(Action::WithdrawMoney)};}
                    return Command::Notice("Enter a positive silver amount.".into());
                }
            },
            Some(Action::Stored(id))=>self.selected_stored=Some(id),
            Some(Action::CancelDrop)=>self.drop_confirmation=None,
            Some(Action::ConfirmDrop)=>{if let Some((identity,revision))=self.drop_confirmation.take() {return Command::Drop {revision,identity};}},
            Some(Action::Inventory)=>{self.inventory = !self.inventory;self.selected_item=None;},
            Some(Action::Offer(id))=>self.selected_offer=Some(id),
            Some(Action::ShopPrevious)=>self.shop_page=self.shop_page.saturating_sub(1),
            Some(Action::ShopNext)=>{let count=match self.panel {Some(Panel::Shop(id))=>self.catalog.shops.get(&id).map_or(0,|s|s.items.len()),Some(Panel::Warehouse(id))=>self.status.as_ref().and_then(|s|s.warehouse.as_ref()).filter(|w|w.npc==id).map_or(0,|w|w.items.len()),_=>0};self.shop_page=(self.shop_page+1).min(count.saturating_sub(1)/20);},
            Some(Action::Equipment)=>self.panel=Some(Panel::Equipment),
            Some(Action::Item(id))=> {
                if self.repair && let Some(Panel::Shop(npc))=self.panel && let Some(s)=&self.status {
                    return Command::Repair {revision:s.revision,npc,item:id};
                }
                let now=std::time::Instant::now();
                let double=self.last_item_click.is_some_and(|(old,time)|old==id && now.duration_since(time)<std::time::Duration::from_millis(400));
                self.last_item_click=Some((id,now));
                self.selected_item=None;
                if double {
                    self.last_item_click=None;
                    return self.item_command(id,None);
                }
            },
            Some(Action::Allocate(index))=>{
                if self.available_points()==0 {return Command::Notice("No unreserved attribute points.".into());}
                if let Some(s)=&self.status {
                    if s.attributes.get(&11).copied().unwrap_or(0)==0 {return Command::Notice("No free attribute points.".into());}
                    let mut points=[0;4];points[usize::from(index)]=1;
                    return Command::Allocate {revision:s.revision,points};
                }
            },
            Some(Action::Status)=>{self.panel=if self.panel==Some(Panel::Status){None}else{Some(Panel::Status)};},
            Some(Action::Settings)=>{self.panel=if self.panel==Some(Panel::Settings){None}else{Some(Panel::Settings)};},
            Some(Action::Close|Action::CloseTop)=>{self.panel=None;self.repair=false;self.bank_focus=false;},
            Some(Action::Base)=>self.details=false,Some(Action::RoleTab)=>{self.details=false;self.panel=Some(Panel::Status);},Some(Action::Details)=>self.details=true,
            Some(Action::Name)=>self.preferences.show_names = !self.preferences.show_names,
            Some(Action::Counter) => self.preferences.counter = !self.preferences.counter,
            Some(Action::Exit)=>return Command::Exit,
            Some(Action::Window800)=>return Command::Resize([800,600]),Some(Action::Window1024)=>return Command::Resize([1024,768]),Some(Action::Fullscreen|Action::FullscreenAlt)=>return Command::Fullscreen,
            Some(Action::FullShadow)=>return Command::Notice("Full shadows are not available yet.".into()),
            Some(Action::Help)=>{
                return Command::Notice(help_notice(self.panel).into());
            },
            Some(Action::BattlePower)=>self.battle_power = !self.battle_power,
            Some(Action::CloseBattlePower)=>self.battle_power=false,
            Some(Action::BattleHelp)=>return Command::Notice("Battle power combines your level, rebirths, equipment quality, sockets, Super gems, upgrades and supported bonuses.".into()),
            Some(Action::Unavailable(name))=>return Command::Notice(format!("{name} is not available yet.")),
            _=>{}
        }
        Command::None
    }
    pub fn close(&mut self) -> bool {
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
        if self.actions_open {
            self.actions_open = false;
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
        if self.inspect_mode {
            self.inspect_mode = false;
            self.revision = self.revision.wrapping_add(1);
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
            0 => self.inventory = !self.inventory,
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
        self.drop_confirmation.is_some() || self.purchase.is_some()
    }
    pub fn accept(&mut self) -> Command {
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
        self.shop_page = 0;
        self.selected_offer = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
        true
    }
    pub fn repair_cursor(&self) -> bool {
        self.repair
            && matches!(self.panel, Some(Panel::Shop(_)))
            && matches!(self.hover, Some(Action::Item(_)))
    }
    pub fn service(&self) -> Option<u32> {
        if self.panel == Some(Panel::Shop(sandbox_net::items::MALL_ID)) {
            return None;
        }
        if let Some(Panel::Shop(id) | Panel::Warehouse(id)) = self.panel {
            Some(id)
        } else {
            None
        }
    }
    pub fn warehouse(&mut self, id: u32) {
        self.bank_amount.clear();
        self.bank_focus = false;
        self.panel = Some(Panel::Warehouse(id));
        self.inventory = true;
        self.shop_page = 0;
        self.selected_stored = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn editing(&self) -> bool {
        self.purchase.as_ref().is_some_and(|p| !p.confirm)
            || self.bank_focus && matches!(self.panel, Some(Panel::Warehouse(_)))
    }
    pub fn bank_text(&mut self, text: &str, backspace: bool) {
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
    pub fn update(&mut self, status: sandbox_net::state::Snapshot) {
        if self
            .selected_skill
            .is_some_and(|id| !self.skill_selectable_for(&status, id))
        {
            self.selected_skill = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if self
            .selected_proficiency
            .is_some_and(|id| !status.proficiencies.iter().any(|p| p.identity == id))
        {
            self.selected_proficiency = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if self
            .viewed_skill
            .is_some_and(|id| !status.skills.iter().any(|s| s.identity == id))
        {
            self.viewed_skill = None;
            self.revision = self.revision.wrapping_add(1);
        }
        let xp = |s: &sandbox_net::state::Snapshot| {
            s.attributes.get(&26).is_some_and(|flags| flags & 16 != 0)
        };
        if !xp(&status) || self.status.as_ref().is_none_or(|old| !xp(old)) {
            self.xp_dismissed = false;
        }
        if self
            .status
            .as_ref()
            .is_some_and(|old| old.character.identity != status.character.identity)
        {
            self.purchase = None;
        }
        self.bag.sync(
            status
                .items
                .iter()
                .filter(|i| i.slot == 0)
                .map(|i| i.identity),
        );
        if self.drag.as_ref().is_some_and(|d| match &d.source {
            DragSource::Owned(item) => !status
                .items
                .iter()
                .any(|i| i.identity == item.identity && i.raw == item.raw),
            DragSource::Stored { npc, item } => !status.warehouse.as_ref().is_some_and(|w| {
                w.npc == *npc
                    && w.items
                        .iter()
                        .any(|i| i.identity == item.identity && i.raw == item.raw)
            }),
            _ => !self.drag_valid(&d.source),
        }) {
            self.drag = None;
            self.pressed = None;
        }
        if self
            .allocation
            .as_ref()
            .is_some_and(|a| a.acknowledged(status.attributes.get(&11).copied()))
        {
            self.allocation = None;
            self.revision = self.revision.wrapping_add(1);
        }
        for choice in [&mut self.selected_item, &mut self.drop_confirmation] {
            if let Some((id, _)) = *choice {
                let unchanged = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == id))
                    .zip(status.items.iter().find(|i| i.identity == id))
                    .is_some_and(|(a, b)| a.raw == b.raw);
                *choice = unchanged.then_some((id, status.revision));
            }
        }
        let changed = self.status.as_ref().is_none_or(|old| {
            if old
                .items
                .iter()
                .filter(|i| [4, 5].contains(&i.slot))
                .map(|i| (i.identity, i.kind, i.slot))
                .ne(status
                    .items
                    .iter()
                    .filter(|i| [4, 5].contains(&i.slot))
                    .map(|i| (i.identity, i.kind, i.slot)))
            {
                return true;
            }
            if old.skills != status.skills
                || old.proficiencies != status.proficiencies
                || old.xp_started != status.xp_started
                || old.xp_active_started != status.xp_active_started
                || old.attributes.get(&26) != status.attributes.get(&26)
            {
                return true;
            }
            if self
                .hotbar
                .slots
                .iter()
                .any(|b| matches!(b, Some(crate::hotbar::Binding::Consumable(_))))
                && old
                    .items
                    .iter()
                    .map(|i| (&i.identity, &i.kind, &i.slot, &i.raw))
                    .ne(status
                        .items
                        .iter()
                        .map(|i| (&i.identity, &i.kind, &i.slot, &i.raw)))
            {
                return true;
            }
            if old.messages != status.messages
                || old.system_notices != status.system_notices
                || old.broadcasts != status.broadcasts
                || old.inspected_equipment != status.inspected_equipment
                || old.status_icons != status.status_icons
                || old.nobility != status.nobility
                || old.online_training_points != status.online_training_points
            {
                return true;
            }
            if old.revision != status.revision && (self.inventory || self.panel.is_some()) {
                return true;
            }
            if (self.panel == Some(Panel::Status) || self.battle_power)
                && sandbox_net::battle_power::calculate(old)
                    != sandbox_net::battle_power::calculate(&status)
            {
                return true;
            }
            if self.vitals.maxima(old) != self.vitals.maxima(&status) {
                return true;
            }
            let keys: &[u32] = if self.panel == Some(Panel::Status) {
                &[0, 1, 2, 3, 5, 6, 7, 9, 11, 13, 14, 15, 16, 17, 28]
            } else {
                &[0, 1, 2, 3, 5, 9, 13, 28]
            };
            keys.iter()
                .any(|key| old.attributes.get(key) != status.attributes.get(key))
                || self.panel == Some(Panel::Status)
                    && (old.character.name != status.character.name
                        || old.character.mate != status.character.mate)
        });
        self.status = Some(status);
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn clear(&mut self) {
        self.xp_dismissed = false;
        self.skills_open = false;
        self.broadcasts_open = false;
        self.path_open = false;
        self.inspect_mode = false;
        self.screen_move = false;
        self.running = true;
        self.minimap_visible = true;
        self.chat_lines = 5;
        self.tray_pages = [0; 3];
        self.selected_skill = None;
        self.selected_proficiency = None;
        self.viewed_skill = None;
        self.skills = Browse {
            category: 2,
            page: 0,
        };
        self.skills_defaulted = false;
        self.weapons = Browse::default();
        self.hotbar = crate::hotbar::Bar::default();
        self.actions_open = false;
        self.bag = crate::inventory_slots::Slots::default();
        self.last_item_click = None;
        self.battle_power = false;
        self.chat_after = 0;
        self.bank_focus = false;
        self.binding_edit = None;
        self.allocation = None;
        self.drop_confirmation = None;
        self.status = None;
        self.close();
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn allocation_sent(&mut self, points: [u8; 4]) {
        if let Some(pending) = &mut self.allocation {
            pending.reserve(points);
            self.revision = self.revision.wrapping_add(1);
            return;
        }
        if let Some(s) = &self.status {
            let expected = [16, 17, 15, 14, 11].map(|k| s.attributes.get(&k).copied().unwrap_or(0));
            let mut allocation = Allocation { expected };
            allocation.reserve(points);
            self.allocation = Some(allocation);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn save(&self) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(
            &serde_json::json!({"bindings":self.preferences.bindings,"music":self.preferences.music,"sound":self.preferences.sound,"show_names":self.preferences.show_names,"counter":self.preferences.counter}),
        )?;
        std::fs::write(&self.prefs_path, bytes)?;
        Ok(())
    }
}
