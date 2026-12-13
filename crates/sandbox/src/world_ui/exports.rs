use super::*;
impl View {
    pub fn export_input_checks(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Input check needs a recorded character")?;
        let original_bag = self.bag.clone();
        // Exercise a silent legacy server without opening a socket or editing
        // the recorded snapshot's authoritative attributes.
        let mut allocation_fixture = original.clone();
        allocation_fixture.attributes.insert(11, 23);
        self.update(allocation_fixture.clone());
        self.allocation_sent([1, 0, 0, 0]);
        if self.available_points() != 22 || self.status.as_ref().unwrap().attributes[&11] != 23 {
            return Err("Allocation did not reserve only the submitted point".into());
        }
        self.allocation_sent([0, 1, 0, 0]);
        if self.available_points() != 21 {
            return Err("Repeated allocation lost its reservation".into());
        }
        allocation_fixture.attributes.insert(11, 21);
        self.update(allocation_fixture);
        if self.allocation.is_some() {
            return Err("Free-point acknowledgement did not settle allocation".into());
        }
        self.update(original.clone());
        self.bag = original_bag.clone();
        if !original
            .items
            .iter()
            .any(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 0)
            || !original
                .items
                .iter()
                .any(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 4)
            || !original.items.iter().any(|i| i.slot == 4)
            || !original.items.iter().any(|i| i.slot == 5)
        {
            std::fs::write(directory.join("item-input-checks.json"),br#"{"schema":1,"applicable":false,"reason":"Fixture needs a usable item, spare weapon and both weapon slots"}"#)?;
            return Ok(());
        }
        self.panel = Some(Panel::Equipment);
        self.inventory = true;
        self.hover = None;
        self.pressed = None;
        self.drop_confirmation = None;
        self.revision = self.revision.wrapping_add(1);
        let viewport = [self.width as f32, self.height as f32];
        let point = |view: &Self, id| -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == Action::Item(id))
                .ok_or("Recorded input item has no control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, Action::Item(id), r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        };
        let usable = original
            .items
            .iter()
            .find(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 0)
            .ok_or("Input fixture lacks usable inventory item")?
            .clone();
        let use_point = point(self, usable.identity)?;
        self.pointer(use_point, viewport);
        self.press(use_point, viewport);
        if !matches!(self.release_at(false), Command::None) || self.selected_item.is_some() {
            return Err("An ordinary left-click selected or used the inventory item".into());
        }
        if !self.carrying() || self.hovered() {
            return Err("Inventory click did not lift the item with a normal cursor".into());
        }
        self.last_item_click = None;
        // Moving a bag item swaps cells locally and never sends an item action.
        let source_cell = self
            .bag
            .0
            .iter()
            .position(|id| *id == Some(usable.identity))
            .unwrap();
        let target_cell = (source_cell + 1) % 40;
        let previous_target = self.bag.0[target_cell];
        let target = [
            self.width as f32 - 242.0 + (target_cell % 5) as f32 * 43.0 + 20.0,
            28.0 + (target_cell / 5) as f32 * 43.0 + 20.0,
        ];
        self.press(use_point, viewport);
        self.pointer(target, viewport);
        if !matches!(self.release_at(false), Command::None)
            || self.bag.0[target_cell] != Some(usable.identity)
            || self.bag.0[source_cell] != previous_target
        {
            return Err("Bag-to-bag drag did not swap the presentation cells".into());
        }
        self.bag = original_bag.clone();
        if !matches!(self.right_click(use_point,viewport),Command::Item{identity,kind:4,parameter:0,..} if identity==usable.identity)
        {
            return Err("Right-click did not dispatch native use".into());
        }
        let weapon = original
            .items
            .iter()
            .find(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 4)
            .ok_or("Input fixture lacks inventory weapon")?
            .clone();
        let start = point(self, weapon.identity)?;
        self.pointer(start, viewport);
        self.press(start, viewport);
        let r = self.rect("135-1677");
        let target = [40.0 + r[0] + r[2] * 0.5, 120.0 + r[1] + r[3] * 0.5];
        self.pointer(target, viewport);
        if !matches!(self.release_at(false),Command::Item{identity,kind:4,parameter:4,..} if identity==weapon.identity)
        {
            return Err("Dragging to main hand did not dispatch native equip".into());
        }
        self.pointer(start, viewport);
        self.press(start, viewport);
        let floor = [600.0, 420.0];
        self.pointer(floor, viewport);
        self.render(character)
            .0
            .save(directory.join("synthetic-item-drag.png"))?;
        if !matches!(self.release_at(true), Command::None)
            || self.drop_confirmation.map(|c| c.0) != Some(weapon.identity)
        {
            return Err("Floor drag did not request drop confirmation".into());
        }
        self.render(character)
            .0
            .save(directory.join("synthetic-drag-drop-confirmation.png"))?;
        self.drop_confirmation = None;
        let main = original
            .items
            .iter()
            .find(|i| i.slot == 4)
            .ok_or("Input fixture lacks main hand")?;
        let main_point = point(self, main.identity)?;
        if original.items.iter().any(|i| i.slot == 5)
            && !matches!(self.right_click(main_point, viewport), Command::Notice(_))
        {
            return Err("Main-hand unequip ignored occupied off hand".into());
        }
        self.pointer(start, viewport);
        self.press(start, viewport);
        self.pointer(floor, viewport);
        let mut changed = original.clone();
        changed.items.retain(|i| i.identity != weapon.identity);
        changed.revision = changed.revision.wrapping_add(1);
        self.update(changed);
        if self.drag.is_some() || !matches!(self.release_at(true), Command::None) {
            return Err("A stale drag survived an item removal".into());
        }
        self.status = Some(original);
        self.bag = original_bag;
        self.panel = None;
        self.inventory = false;
        self.hover = None;
        self.pressed = None;
        self.drag = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("item-input-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"schema":1,"source":"recorded-native-snapshot","socketsOpened":false,"livePlayerChanged":false,"rightClickUse":true,"dragEquip":true,"dragDropConfirmation":true,"unequipOrder":true,"staleDragCancelled":true,"leftClickDoesNotSelect":true,"bagDragSwaps":true,"repeatedAllocationReservation":true,"partialAttributeAcknowledgement":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_interaction_checks(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Interaction checks need a recorded snapshot")?;
        let bag = self.bag.clone();
        let viewport = [self.width as f32, self.height as f32];
        fn center(view: &View, action: Action) -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == action)
                .ok_or("Missing interaction control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, action, r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        }
        fn drag(
            view: &mut View,
            source: Action,
            target: [f32; 2],
            viewport: [f32; 2],
        ) -> Result<Command> {
            let from = center(view, source)?;
            view.pointer(from, viewport);
            view.press(from, viewport);
            view.pointer(target, viewport);
            Ok(view.release_at(false))
        }
        self.panel = Some(Panel::Status);
        self.details = false;
        self.inventory = false;
        let mut attributes = original.clone();
        attributes.attributes.insert(11, 23);
        let strength = attributes.attributes.get(&16).copied().unwrap_or(0);
        self.update(attributes);
        for spent in 0..23 {
            self.pressed = Some(Action::Allocate(0));
            self.hover = self.pressed;
            if !matches!(
                self.release(),
                Command::Allocate {
                    points: [1, 0, 0, 0],
                    ..
                }
            ) {
                return Err("Allocation blocked despite available points".into());
            }
            self.allocation_sent([1, 0, 0, 0]);
            if self.value(11) != (22 - spent).to_string()
                || self.value(16) != (strength + spent + 1).to_string()
                || self.status.as_ref().unwrap().attributes[&11] != 23
            {
                return Err("Allocation prediction changed confirmed data or lost a click".into());
            }
        }
        if self
            .content_buttons()
            .iter()
            .any(|(a, _, _)| matches!(a, Action::Allocate(_)))
        {
            return Err("Allocation controls exceeded the free-point budget".into());
        }
        self.allocation = None;
        self.update(original.clone());
        let owned = original
            .items
            .iter()
            .find(|i| i.slot == 0)
            .ok_or("Interaction fixture needs an inventory item")?
            .clone();
        let (npc, offer) = self
            .catalog
            .shops
            .iter()
            .find(|(_, s)| s.currency == 0 && !s.items.is_empty())
            .map(|(id, s)| (*id, s.items[0]))
            .ok_or("No native silver shop")?;
        self.panel = Some(Panel::Shop(npc));
        self.inventory = true;
        let point = center(self, Action::Offer(offer))?;
        if !matches!(self.right_click(point,viewport),Command::Shop{sell:false,item,..} if item==offer)
        {
            return Err("Shop right-click did not buy".into());
        }
        let point = center(self, Action::Item(owned.identity))?;
        if matches!(
            self.right_click(point, viewport),
            Command::Shop { sell: true, .. }
        ) {
            return Err("Shop right-click sold an inventory item".into());
        }
        self.render(character)
            .0
            .save(directory.join("inventory-sale-tooltip.png"))?;
        let bag_target = [self.width as f32 - 200.0, 220.0];
        if !matches!(
            drag(self, Action::Offer(offer), bag_target, viewport)?,
            Command::Shop { sell: false, .. }
        ) {
            return Err("Shop-to-bag drag did not buy".into());
        }
        if !matches!(
            drag(self, Action::Item(owned.identity), [80.0, 270.0], viewport)?,
            Command::Shop { sell: true, .. }
        ) {
            return Err("Bag-to-shop drag did not sell".into());
        }
        let mut warehouse = original.clone();
        let mut raw = vec![0; 24];
        raw[..4].copy_from_slice(&0x7fff_0001_u32.to_le_bytes());
        raw[4..8].copy_from_slice(&owned.kind.to_le_bytes());
        raw[23] = 3;
        warehouse.warehouse = Some(sandbox_net::warehouse::Warehouse {
            npc: 8,
            balance: Some(0),
            items: vec![sandbox_net::warehouse::Item {
                identity: 0x7fff_0001,
                kind: owned.kind,
                raw,
            }],
            ready: true,
            raw: Vec::new(),
        });
        self.update(warehouse.clone());
        self.panel = Some(Panel::Warehouse(8));
        let point = center(self, Action::Item(owned.identity))?;
        if !matches!(
            self.right_click(point, viewport),
            Command::Warehouse { action: 1, .. }
        ) {
            return Err("Warehouse right-click did not store".into());
        }
        let point = center(self, Action::Stored(0x7fff_0001))?;
        if !matches!(
            self.right_click(point, viewport),
            Command::Warehouse { action: 2, .. }
        ) {
            return Err("Warehouse right-click did not withdraw".into());
        }
        if !matches!(
            drag(self, Action::Item(owned.identity), [80.0, 270.0], viewport)?,
            Command::Warehouse { action: 1, .. }
        ) {
            return Err("Bag-to-warehouse drag did not store".into());
        }
        if !matches!(
            drag(self, Action::Stored(0x7fff_0001), bag_target, viewport)?,
            Command::Warehouse { action: 2, .. }
        ) {
            return Err("Warehouse-to-bag drag did not withdraw".into());
        }
        self.pointer(point, viewport);
        self.press(point, viewport);
        self.pointer(bag_target, viewport);
        warehouse.warehouse.as_mut().unwrap().items.clear();
        self.update(warehouse);
        if self.drag.is_some() || !matches!(self.release_at(false), Command::None) {
            return Err("Removed warehouse item survived a drag".into());
        }
        self.update(original);
        self.bag = bag;
        self.panel = None;
        self.inventory = false;
        self.drag = None;
        self.hover = None;
        self.pressed = None;
        for (name, action) in [
            ("status", Action::Status),
            ("items", Action::Inventory),
            ("friends", Action::Unavailable("Friends")),
            ("chat-emotes", Action::Unavailable("Chat emoticons")),
        ] {
            let point = center(self, action)?;
            self.pointer(point, viewport);
            self.render(character);
            if self.foreground.is_some() {
                return Err("A bottom-panel button still shows a tooltip".into());
            }
            self.render(character)
                .0
                .save(directory.join(format!("hud-{name}-hover.png")))?;
        }
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("interaction-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"livePlayerChanged":false,"syntheticWarehouse":true,"syntheticAllocation":true,"all23PointsWithoutWaiting":true,"shopRightClickAndDrag":true,"warehouseRightClickAndDrag":true,"staleWarehouseDragCancelled":true,"footerButtonTooltipsDisabled":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_hotbar_checks(
        &mut self,
        assets: &mut Assets,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Shortcut check needs a recorded character")?;
        let bar = self.hotbar.clone();
        let bag = self.bag.clone();
        self.hotbar = crate::hotbar::Bar::default();
        self.panel = None;
        self.inventory = true;
        self.actions_open = false;
        let viewport = [self.width as f32, self.height as f32];
        fn point(view: &View, action: Action) -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == action)
                .ok_or("Missing shortcut test control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, action, r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        }
        fn drag(
            view: &mut View,
            source: Action,
            target: Action,
            viewport: [f32; 2],
        ) -> Result<Command> {
            let from = point(view, source)?;
            let to = point(view, target)?;
            view.pointer(from, viewport);
            view.press(from, viewport);
            if !view.pointer_captured() {
                return Err("Held shortcut drag lost mouse capture".into());
            }
            view.pointer(to, viewport);
            Ok(view.release_at(false))
        }
        let open = point(self, Action::Actions)?;
        self.pointer(open, viewport);
        self.press(open, viewport);
        self.release_at(false);
        if !self.actions_open {
            return Err("Action button did not open the native panel".into());
        }
        for (index, action) in sandbox_net::social::Social::ALL.into_iter().enumerate() {
            let p = point(self, Action::Social(action))?;
            self.pointer(p, viewport);
            if !self.hovered() {
                return Err("Action panel button lost its pointing-hand cursor".into());
            }
            self.press(p, viewport);
            if !matches!(self.release_at(false),Command::Social(a) if a==action) {
                return Err("Action panel click did not perform its action".into());
            }
            if !matches!(
                drag(
                    self,
                    Action::Social(action),
                    Action::Hotbar(index as u8),
                    viewport
                )?,
                Command::None
            ) {
                return Err("Binding a social action sent a gameplay command".into());
            }
            if !matches!(self.activate_hotbar(index),Command::Social(a) if a==action) {
                return Err("Function-key binding resolved the wrong social action".into());
            }
            let p = point(self, Action::Hotbar(index as u8))?;
            self.pointer(p, viewport);
            if self.hovered() {
                return Err("Shortcut cell changed the normal cursor".into());
            }
            if !matches!(self.right_click(p,viewport),Command::Social(a) if a==action) {
                return Err("Right-click shortcut did not perform its action".into());
            }
        }
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("actions-and-hotbar.png"))?;
        if !matches!(
            drag(self, Action::Hotbar(0), Action::Hotbar(9), viewport)?,
            Command::None
        ) || self.hotbar.slots[0]
            != Some(crate::hotbar::Binding::Social(
                sandbox_net::social::Social::Sit,
            ))
        {
            return Err("Shortcut swapping failed".into());
        }
        let mut fixture = original.clone();
        fixture.attributes.insert(0, 1);
        fixture.revision = fixture.revision.wrapping_add(1);
        for id in [0x7ffe0001_u32, 0x7ffe0002] {
            let mut raw = [0; 44];
            raw[..2].copy_from_slice(&44_u16.to_le_bytes());
            raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
            raw[4..8].copy_from_slice(&id.to_le_bytes());
            raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
            raw[12] = 1;
            raw[14] = 1;
            raw[16] = 1;
            fixture
                .items
                .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        }
        self.update(fixture.clone());
        self.catalog.prepare(assets, [1000000]);
        if !matches!(
            drag(self, Action::Item(0x7ffe0001), Action::Hotbar(1), viewport)?,
            Command::None
        ) {
            return Err("Binding a consumable sent an item transaction".into());
        }
        if !matches!(
            self.activate_hotbar(1),
            Command::Item {
                identity: 0x7ffe0001,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Consumable shortcut did not use an owned inventory identity".into());
        }
        let p = point(self, Action::Hotbar(1))?;
        if !matches!(
            self.right_click(p, viewport),
            Command::Item {
                identity: 0x7ffe0001,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Consumable shortcut right-click did not dispatch use".into());
        }
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("synthetic-consumable-hotbar.png"))?;
        let base = self.render(character).0.clone();
        for frame in 0..9 {
            let r = self.activation_rect(1, frame);
            let mut image = base.clone();
            image::imageops::overlay(
                &mut image,
                &self.art["ItemUse"][frame],
                r[0].round() as i64,
                r[1].round() as i64,
            );
            image.save(directory.join(format!("hotbar-use-{frame}.png")))?;
        }
        let mana = self
            .catalog
            .items
            .keys()
            .copied()
            .filter(|kind| {
                let recovery = self.catalog.recovery(*kind);
                recovery[1] > 0 && recovery[0] == 0
            })
            .min()
            .ok_or("Missing native mana item metadata")?;
        let mut full = fixture.clone();
        full.attributes
            .extend([(0, 100), (1, 100), (2, 10), (3, 10)]);
        let mut raw = full
            .items
            .iter()
            .find(|i| i.identity == 0x7ffe0001)
            .unwrap()
            .raw;
        raw[4..8].copy_from_slice(&0x7ffe0003_u32.to_le_bytes());
        raw[8..12].copy_from_slice(&mana.to_le_bytes());
        full.items
            .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        full.revision = full.revision.wrapping_add(100);
        self.update(full);
        self.hotbar.slots[2] = Some(crate::hotbar::Binding::Consumable(mana));
        let previous_effect = self.activation;
        for index in [1, 2] {
            let p = point(self, Action::Hotbar(index as u8))?;
            if !matches!(self.activate_hotbar(index), Command::None)
                || !matches!(self.right_click(p, viewport), Command::None)
                || self.activation != previous_effect
            {
                return Err(
                    "Full HP/mana potion must send no command, notice or new effect".into(),
                );
            }
        }
        self.update(fixture.clone());
        fixture.items.retain(|i| i.identity != 0x7ffe0001);
        fixture.revision = fixture.revision.wrapping_add(1);
        self.update(fixture.clone());
        if !matches!(
            self.activate_hotbar(1),
            Command::Item {
                identity: 0x7ffe0002,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Shortcut retained the consumed identity".into());
        }
        fixture.items.retain(|i| i.identity != 0x7ffe0002);
        fixture.revision = fixture.revision.wrapping_add(1);
        self.update(fixture);
        if !matches!(self.activate_hotbar(1), Command::None) {
            return Err("An exhausted consumable shortcut sent an item request".into());
        }
        if !self.close() || self.actions_open {
            return Err("Escape did not close the action panel".into());
        }
        self.update(original);
        self.hotbar = bar;
        self.bag = bag;
        self.panel = None;
        self.inventory = false;
        self.drag = None;
        self.hover = None;
        self.pressed = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("hotbar-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"livePlayerChanged":false,"syntheticConsumables":true,"allTenActionButtons":true,"dragActionsToAllTenSlots":true,"heldDragCapture":true,"keyboardAndRightClickDispatch":true,"shortcutNormalCursor":true,"actionPanelPointingHand":true,"shortcutSwap":true,"consumableUsesCurrentOwnedIdentity":true,"exhaustedConsumableSendsNothing":true,"fullHealthAndManaSilent":true,"originalItemUseFrames":9,"itemUseFrameMilliseconds":50,"escapeClosesActions":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_shop_checks(
        &mut self,
        assets: &mut Assets,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Shop check needs a recorded snapshot")?;
        fn point(view: &View, action: Action) -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == action)
                .ok_or("Missing native shop control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, action, r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        }
        fn click(view: &mut View, action: Action) -> Result<Command> {
            let p = point(view, action)?;
            let v = [view.width as f32, view.height as f32];
            view.pointer(p, v);
            view.press(p, v);
            Ok(view.release_at(false))
        }
        self.panel = Some(Panel::Shop(3));
        self.inventory = true;
        self.repair = false;
        for entry in Entry::ALL {
            let p = point(self, Action::Entry(entry))?;
            self.pointer(p, [self.width as f32, self.height as f32]);
            if self.hover != Some(Action::Entry(entry)) || !self.hovered() {
                return Err("Above-chat entry has wrong placement or cursor".into());
            }
        }
        for (action, art) in [
            (Action::ShopPrevious, "Button203"),
            (Action::ShopNext, "Button204"),
            (Action::Close, "Button121"),
            (Action::ShopHelp, "Button444"),
            (Action::ShopRepair, "Button110"),
        ] {
            if !self
                .buttons()
                .iter()
                .any(|(a, _, key)| *a == action && *key == art)
            {
                return Err("Shop uses non-native control artwork".into());
            }
        }
        let offer = self
            .catalog
            .shops
            .get(&3)
            .and_then(|s| s.items.first())
            .copied()
            .ok_or("Shop offers missing")?;
        self.pointer(
            point(self, Action::Offer(offer))?,
            [self.width as f32, self.height as f32],
        );
        if !self.item_hovered() || self.hovered() {
            return Err("Shop offer must retain the normal cursor".into());
        }
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("shop-native-controls.png"))?;
        let mut fixture = original.clone();
        let mut raw = original
            .items
            .iter()
            .find(|i| crate::item_catalog::slot(i.kind) > 0)
            .ok_or("Missing equipment sample")?
            .raw;
        raw[4..8].copy_from_slice(&0x7ffd0001_u32.to_le_bytes());
        raw[12..14].copy_from_slice(&50_u16.to_le_bytes());
        raw[14..16].copy_from_slice(&100_u16.to_le_bytes());
        raw[18] = 0;
        fixture
            .items
            .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        fixture.revision = fixture.revision.wrapping_add(1);
        self.update(fixture);
        click(self, Action::ShopRepair)?;
        let p = point(self, Action::Item(0x7ffd0001))?;
        self.pointer(p, [self.width as f32, self.height as f32]);
        if !self.repair_cursor()
            || !matches!(
                click(self, Action::Item(0x7ffd0001))?,
                Command::Repair {
                    npc: 3,
                    item: 0x7ffd0001,
                    ..
                }
            )
        {
            return Err("Repair mode/cursor/dispatch failed".into());
        }
        if !matches!(
            self.right_click(p, [self.width as f32, self.height as f32]),
            Command::None
        ) || self.repair
        {
            return Err("Right-click did not cancel repair without using an item".into());
        }
        click(self, Action::Close)?;
        if self.panel.is_some() {
            return Err("Shop footer Close failed".into());
        }
        if let Some(id) = self
            .catalog
            .shops
            .iter()
            .find(|(_, s)| s.currency != 0)
            .map(|(id, _)| *id)
        {
            self.panel = Some(Panel::Shop(id));
            if self
                .buttons()
                .iter()
                .any(|(a, _, _)| *a == Action::ShopRepair)
            {
                return Err("CP shop exposes silver repair".into());
            }
        }
        let mut potion_fixture = original.clone();
        potion_fixture.attributes.insert(0, 1);
        potion_fixture.revision = potion_fixture.revision.wrapping_add(100);
        let mut potion_raw = original.items[0].raw;
        potion_raw[4..8].copy_from_slice(&0x7ffc0001_u32.to_le_bytes());
        potion_raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
        potion_raw[12..14].copy_from_slice(&1_u16.to_le_bytes());
        potion_raw[14..16].copy_from_slice(&1_u16.to_le_bytes());
        potion_raw[18] = 0;
        potion_fixture
            .items
            .push(sandbox_net::packet::ItemInfo::decode(&potion_raw)?);
        self.update(potion_fixture);
        self.panel = Some(Panel::Shop(3));
        self.catalog.prepare(assets, [1000000]);
        let potion_point = point(self, Action::Item(0x7ffc0001))?;
        if !matches!(
            self.right_click(potion_point, [self.width as f32, self.height as f32]),
            Command::Item {
                identity: 0x7ffc0001,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Vanilla use with a shop open became a sale or failed to use".into());
        }
        self.update(original.clone());
        if !matches!(click(self, Action::Entry(Entry::Mall))?, Command::OpenMall) {
            return Err("Mall entry did not dispatch".into());
        }
        if !self.shop(sandbox_net::items::MALL_ID, assets) {
            return Err("Mall catalog could not open".into());
        }
        let mall = self
            .catalog
            .shops
            .get(&sandbox_net::items::MALL_ID)
            .ok_or("Missing native Mall catalog")?;
        if mall.currency != 1 || mall.items.is_empty() || self.service().is_some() {
            return Err("Mall must use global CP catalog without a nearby NPC".into());
        }
        let offers: Vec<_> = mall.items.iter().filter_map(|id| self.catalog.items.get(id).map(|i| serde_json::json!({"type":id,"name":i.name,"cpPrice":i.cp_price,"formattedPrice":crate::currency::text(i.cp_price)}))).collect();
        let first = mall.items[0];
        let p = point(self, Action::Offer(first))?;
        self.pointer(p, [self.width as f32, self.height as f32]);
        self.render(character)
            .0
            .save(directory.join("shopping-mall.png"))?;
        if !self.item_hovered()
            || self.hovered()
            || !matches!(
                self.right_click(p, [self.width as f32, self.height as f32]),
                Command::None
            )
            || self.purchase.is_none()
        {
            return Err("Mall offer did not open its quantity dialog with a normal cursor".into());
        }
        self.render(character)
            .0
            .save(directory.join("mall-quantity.png"))?;
        let maximum = self.purchase_maximum(self.purchase.as_ref().unwrap());
        self.purchase.as_mut().unwrap().text = (maximum + 1).to_string();
        if !matches!(self.accept(), Command::Notice(_)) {
            return Err("Over-limit Mall quantity was accepted".into());
        }
        self.purchase.as_mut().unwrap().text = maximum.to_string();
        if !matches!(self.accept(), Command::None) || !self.purchase.as_ref().unwrap().confirm {
            return Err("Mall cost confirmation was skipped".into());
        }
        self.render(character)
            .0
            .save(directory.join("mall-confirmation.png"))?;
        if !matches!(self.accept(),Command::Purchase{npc:sandbox_net::items::MALL_ID,item,quantity,..} if item==first && quantity==maximum)
        {
            return Err("Mall confirmation dispatched the wrong quantity".into());
        }
        std::fs::write(
            directory.join("mall-catalog-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"nativeShopId":sandbox_net::items::MALL_ID,"currency":"CP","offers":offers,"buyDispatch":true,"twoStepConfirmation":true,"maximumQuantity":maximum,"rejectsOverLimit":true,"itemCursor":"normal","livePurchaseVerified":false}),
            )?,
        )?;
        self.update(original);
        self.panel = None;
        self.inventory = false;
        self.repair = false;
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("shop-followup-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"livePlayerChanged":false,"syntheticDamagedItem":true,"syntheticVanilla":true,"vanillaUsesNotSellsWithShopOpen":true,"fourAboveChatEntries":true,"nativePagingHelpCloseRepairArt":true,"shopOfferNormalCursor":true,"repairHammerCursor":true,"repairDispatch":true,"rightClickCancelsRepair":true,"cpShopHasNoSilverRepair":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_unicode(
        &mut self,
        character: &Character,
        directory: &std::path::Path,
    ) -> Result<()> {
        let old = self.status.clone();
        let Some(status) = self.status.as_mut() else {
            return Err("Unicode UI check needs a recorded snapshot".into());
        };
        status.messages = vec![sandbox_net::state::ChatMessage {
            id: 1,
            channel: 2000,
            color: 0xffffff,
            sender: "Hero".into(),
            recipient: String::new(),
            text: "مرحباً بالعالم 👋🏽 — Conquer 5065 — أهلاً يا أحمد 🇪🇬".into(),
        }];
        let item = status
            .items
            .iter()
            .find(|i| i.slot == 0)
            .cloned()
            .ok_or("Unicode tooltip check needs an inventory item")?;
        let info = self
            .catalog
            .items
            .get_mut(&item.kind)
            .ok_or("Missing tooltip metadata")?;
        let name = std::mem::replace(&mut info.name, "سيف خارق ⚔️ — العربية".into());
        self.inventory = true;
        self.panel = None;
        self.hover = Some(Action::Item(item.identity));
        self.cursor = [900., 200.];
        self.revision = self.revision.wrapping_add(1);
        let result = self
            .render(character)
            .0
            .save(directory.join("unicode-chat-tooltip.png"));
        self.catalog
            .items
            .get_mut(&item.kind)
            .expect("retained metadata")
            .name = name;
        self.status = old;
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        result?;
        Ok(())
    }

    pub fn export(&mut self, directory: &std::path::Path, character: &Character) -> Result<()> {
        std::fs::create_dir(directory)?;
        let original = self.panel;
        let inventory = self.inventory;
        let battle_power = self.battle_power;
        let details = self.details;
        let hover = self.hover.take();
        for (name, panel, detail) in [
            ("hud", None, false),
            ("status", Some(Panel::Status), false),
            ("details", Some(Panel::Status), true),
            ("settings", Some(Panel::Settings), false),
            ("shortcuts", Some(Panel::Shortcuts), false),
            ("equipment", Some(Panel::Equipment), false),
            ("battle-power", Some(Panel::Status), false),
            ("shop-layout", Some(Panel::Shop(3)), false),
            (
                "synthetic-empty-warehouse-layout",
                Some(Panel::Warehouse(8)),
                false,
            ),
        ] {
            self.panel = panel;
            self.battle_power = name == "battle-power";
            self.details = detail;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("{name}.png")))?;
            if name == "equipment" {
                for frame in 0..8 {
                    let mut image = self.render(character).0.clone();
                    for slot in &self.slot_frames {
                        image::imageops::overlay(
                            &mut image,
                            &slot.frames[frame % slot.frames.len()],
                            slot.rect[0] as i64,
                            slot.rect[1] as i64,
                        );
                    }
                    if let Some(portrait) = &self.portrait {
                        image::imageops::overlay(
                            &mut image,
                            portrait,
                            crate::paperdoll::ORIGIN[0],
                            crate::paperdoll::ORIGIN[1],
                        );
                    }
                    image.save(directory.join(format!("equipment-quality-{frame}.png")))?;
                }
            }
        }
        if let Some(id) = self
            .status
            .as_ref()
            .and_then(|s| s.items.iter().find(|i| i.slot == 4).map(|i| i.identity))
        {
            self.panel = Some(Panel::Equipment);
            self.hover = Some(Action::Item(id));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("equipment-tooltip.png"))?;
            self.hover = None;
        }
        self.panel = None;
        self.inventory = true;
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("inventory.png"))?;
        if let Some((id, revision)) = self.status.as_ref().and_then(|s| {
            s.items
                .iter()
                .find(|i| i.slot == 0)
                .map(|i| (i.identity, s.revision))
        }) {
            self.hover = Some(Action::Item(id));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("item-tooltip.png"))?;
            self.hover = None;
            self.drop_confirmation = Some((id, revision));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-drop-confirmation.png"))?;
            self.drop_confirmation = None;
        }
        self.inventory = false;
        for (name, action) in [
            ("health-tooltip", Action::Health),
            ("xp-tooltip", Action::Xp),
            ("stamina-tooltip", Action::Stamina),
            ("experience-tooltip", Action::Experience),
            (
                "right-gauge-tooltip",
                if self.display_capacities()[1] == Some(0) {
                    Action::Health
                } else {
                    Action::Mana
                },
            ),
        ] {
            self.hover = Some(action);
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("{name}.png")))?;
        }
        // Explicitly synthetic visual fixture: exercise positive mana and a
        // partial fill without changing the live snapshot or sending packets.
        let status = self.status.clone();
        // Exercise the real cache-update path, rather than only repainting
        // synthetic artwork directly: counters must update with panels closed.
        for key in [5, 9, 28] {
            if let Some(mut sample) = status.clone() {
                self.status = status.clone();
                self.panel = None;
                self.inventory = false;
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                let before = self.render(character).1;
                let value = sample
                    .attributes
                    .get(&key)
                    .copied()
                    .unwrap_or(0)
                    .wrapping_add(1);
                sample.attributes.insert(key, value);
                sample.revision = sample.revision.wrapping_add(1);
                self.update(sample);
                if self.render(character).1 == before {
                    return Err("A server gauge update did not invalidate the HUD".into());
                }
            }
        }
        if let Some(fixture) = status.clone() {
            let mut chat = fixture.clone();
            chat.messages = vec![
                sandbox_net::state::ChatMessage {
                    id: 1,
                    channel: 2005,
                    color: 0xffff00,
                    sender: String::new(),
                    recipient: String::new(),
                    text: "Synthetic chat layout: an earlier line.".into(),
                },
                sandbox_net::state::ChatMessage {
                    id: 2,
                    channel: 2005,
                    color: 0xffff00,
                    sender: String::new(),
                    recipient: String::new(),
                    text: "Synthetic chat layout: newest line above the HUD.".into(),
                },
            ];
            self.status = Some(chat);
            self.hover = None;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-layout.png"))?;
            if let Some(maximum) = self
                .experience
                .maximum(fixture.character.level)
                .filter(|m| *m > 0)
            {
                let mut exp = fixture.clone();
                exp.attributes.insert(5, maximum / 2);
                self.status = Some(exp);
                self.hover = Some(Action::Experience);
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join("synthetic-experience-half.png"))?;
            }
            for (name, xp, stamina) in [
                ("synthetic-xp-stamina-half", 50, 50),
                ("synthetic-xp-stamina-full", 100, 100),
                ("synthetic-blessed-stamina", 75, 150),
            ] {
                let mut sample = fixture.clone();
                sample.attributes.extend([(28, xp), (9, stamina)]);
                self.status = Some(sample);
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("{name}.png")))?;
            }
            for (name, mana, max_mana, action) in [
                ("synthetic-mana-tooltip", 25, 100, Action::Mana),
                ("synthetic-no-mana-tooltip", 0, 0, Action::Health),
            ] {
                let mut fixture = fixture.clone();
                fixture
                    .attributes
                    .extend([(0, 50), (1, 100), (2, mana), (3, max_mana)]);
                self.status = Some(fixture);
                self.hover = Some(action);
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("{name}.png")))?;
            }
        }
        self.status = status;
        self.hover = hover;
        self.panel = original;
        self.inventory = inventory;
        self.battle_power = battle_power;
        self.details = details;
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
}
