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
        // Keep the exported shop backdrop stable across randomized HashMap seeds.
        let (npc, offer) = self
            .catalog
            .shops
            .iter()
            .filter(|(_, s)| s.currency == 0 && !s.items.is_empty())
            .min_by_key(|(id, _)| **id)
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
            sash_slots: None,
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
        let mut sash = warehouse.clone();
        warehouse.warehouse.as_mut().unwrap().items.clear();
        self.update(warehouse);
        if self.drag.is_some() || !matches!(self.release_at(false), Command::None) {
            return Err("Removed warehouse item survived a drag".into());
        }
        let mut bag_item = owned.clone();
        bag_item.identity = 0x7fff_0002;
        bag_item.kind = 1100006;
        sash.items.push(bag_item.clone());
        let w = sash.warehouse.as_mut().unwrap();
        w.npc = bag_item.identity;
        w.sash_slots = Some(6);
        self.panel = None;
        self.update(sash);
        if !matches!(
            self.item_command(bag_item.identity, None),
            Command::Warehouse { action: 0, .. }
        ) {
            return Err("Sash query unavailable".into());
        }
        self.warehouse(bag_item.identity);
        if self.service().is_some()
            || !matches!(
                drag(self, Action::Item(owned.identity), [35., 121.], viewport)?,
                Command::Warehouse { action: 1, .. }
            )
        {
            return Err("Sash deposit unavailable".into());
        }
        self.render(character)
            .0
            .save(directory.join("synthetic-sash.png"))?;
        if !matches!(
            drag(self, Action::Stored(0x7fff_0001), bag_target, viewport)?,
            Command::Warehouse { action: 2, .. }
        ) {
            return Err("Sash withdrawal unavailable".into());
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
            ("friends", Action::Friends),
            ("chat-emotes", Action::Faces),
        ] {
            let point = center(self, action)?;
            self.pointer(point, viewport);
            self.render(character);
            if self.render_cache.foreground.is_some() {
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
}
