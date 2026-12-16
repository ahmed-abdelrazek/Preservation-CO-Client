use super::*;
impl Session {
    pub fn shop_request(&self, revision: u64, npc: u32, item: u32, sell: bool) -> Result<()> {
        self.require_alive()?;
        self.shop_quantity(revision, npc, item, sell, 1)
    }
    pub fn purchase(&self, revision: u64, npc: u32, item: u32, quantity: u32) -> Result<()> {
        self.require_alive()?;
        self.shop_quantity(revision, npc, item, false, quantity)
    }
    pub(super) fn shop_quantity(
        &self,
        revision: u64,
        npc: u32,
        item: u32,
        sell: bool,
        quantity: u32,
    ) -> Result<()> {
        if !(1..=40).contains(&quantity) {
            return Err("Invalid purchase quantity".into());
        }
        if npc == crate::items::MALL_ID && sell {
            return Err("The Shopping Mall does not buy items".into());
        }
        if npc != crate::items::MALL_ID {
            let movement = self.movement().ok_or("World is not ready")?;
            let entities = self.npcs(None).ok_or("NPC is unavailable")?;
            let target = entities
                .npcs
                .iter()
                .find(|n| n.identity == npc && n.kind == 1)
                .ok_or("Shop is no longer nearby")?;
            if movement.location.x.abs_diff(target.x) > 18
                || movement.location.y.abs_diff(target.y) > 18
            {
                return Err("Move closer to the shop".into());
            }
        }
        let snapshot = self.status(None).ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Character changed; review the purchase or sale again".into());
        }
        if sell
            && snapshot
                .items
                .iter()
                .any(|i| i.identity == item && i.suspicious())
        {
            return Err("Suspicious items cannot be sold.".into());
        }
        if sell
            && !snapshot
                .items
                .iter()
                .any(|i| i.identity == item && i.slot == 0)
        {
            return Err("Sale item is no longer in inventory".into());
        }
        if !sell && snapshot.items.iter().filter(|i| i.slot == 0).count() + quantity as usize > 40 {
            return Err("Inventory is full".into());
        }
        if !sell {
            return self.transaction(crate::items::buy(npc, item, quantity)?);
        }
        self.transaction(
            crate::items::Action {
                identity: npc,
                parameter: item,
                kind: if sell { 2 } else { 1 },
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn repair_request(
        &self,
        revision: u64,
        npc: u32,
        identity: u32,
        meteors: bool,
    ) -> Result<()> {
        self.require_alive()?;
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC is unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 1)
            .ok_or("Shop is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the shop".into());
        }
        let snapshot = self.status(None).ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Inventory changed; select the item again".into());
        }
        let item = snapshot
            .items
            .iter()
            .find(|i| i.identity == identity)
            .ok_or("Item is no longer owned")?;
        if item.broken_equipment() != meteors
            || (meteors && !crate::items::has_repair_meteors(&snapshot.items))
        {
            return Err("Repair cost changed. Select the item again.".into());
        }
        let bytes = crate::items::repair(item)?;
        self.transaction(bytes)
    }
    pub fn take_open_dialog(&self) -> Option<crate::state::OpenDialog> {
        self.state
            .lock()
            .ok()
            .and_then(|mut s| s.take_open_dialog())
    }
    fn crafting_inputs(&self, ids: &[u32], improve: bool) -> Result<Vec<crate::packet::ItemInfo>> {
        self.require_alive()?;
        let s = self.status(None).ok_or("Character is not ready")?;
        if s.trade.open || s.booth.own_booth {
            return Err("Finish trading before crafting.".into());
        }
        for (index, id) in ids.iter().enumerate() {
            let item = s
                .items
                .iter()
                .find(|i| i.slot == 0 && i.identity == *id)
                .filter(|_| *id != 0 && !ids[..index].contains(id))
                .ok_or("Select distinct items in your inventory.")?;
            if item.suspicious() {
                return Err("Suspicious items cannot be used for crafting.".into());
            }
            if improve
                && index == 0
                && packet::word(&item.raw, 12)? / 100 < packet::word(&item.raw, 14)? / 100
            {
                return Err("The item needs to be repaired before upgrading.".into());
            }
        }
        Ok(s.items)
    }
    pub fn gem_artisan(&self, npc: u32) -> Result<()> {
        let m = self.movement().ok_or("World is not ready")?;
        if !self.npcs(None).is_some_and(|s| {
            s.npcs.iter().any(|n| {
                n.identity == npc
                    && n.kind == 7
                    && n.x.abs_diff(m.location.x) <= 18
                    && n.y.abs_diff(m.location.y) <= 18
            })
        }) {
            return Err("Move closer to the gem artisan.".into());
        }
        Ok(())
    }
    pub fn socket(&self, npc: u32, requests: &[crate::items::Socket]) -> Result<()> {
        self.gem_artisan(npc)?;
        self.require_alive()?;
        let s = self.status(None).ok_or("Character is not ready")?;
        if s.trade.open || s.booth.own_booth {
            return Err("Finish trading before socketing gems.".into());
        }
        let packets = crate::items::Socket::batch(requests, s.character.identity, &s.items)?;
        self.transactions(packets)
    }
    pub fn improve_item(&self, equip: u32, material: u32, uplevel: bool) -> Result<()> {
        let bag = self.crafting_inputs(&[equip, material], true)?;
        let kind = |id| bag.iter().find(|i| i.identity == id).map(|i| i.kind);
        if kind(material).and_then(crate::items::improvement_level) != Some(uplevel) {
            return Err("Select the correct DragonBall or Meteor again.".into());
        }
        if uplevel && !kind(equip).is_some_and(crate::items::composition::enchantable) {
            return Err("Choose equipment eligible for a level upgrade.".into());
        }
        // Both Improve actions require a type-6 NPC (MsgServer 0x42cbe2).
        let pos = self.movement().ok_or("World is not ready")?.location;
        if !self.npcs(None).is_some_and(|world| {
            world
                .npcs
                .iter()
                .any(|n| n.kind == 6 && n.x.abs_diff(pos.x).max(n.y.abs_diff(pos.y)) <= 20)
        }) {
            return Err("Move closer to the equipment upgrade NPC.".into());
        }
        let bytes = if uplevel {
            crate::items::upgrade_level(equip, material)
        } else {
            crate::items::improve_quality(equip, material)
        };
        self.transaction(bytes)
    }
    pub fn enchant_item(&self, equip: u32, gem: u32) -> Result<()> {
        let bag = self.crafting_inputs(&[equip, gem], false)?;
        if !bag
            .iter()
            .any(|i| i.identity == equip && crate::items::composition::enchantable(i.kind))
        {
            return Err("Choose equipment to enchant.".into());
        }
        if !bag
            .iter()
            .any(|i| i.identity == gem && crate::items::is_gem(i.kind))
        {
            return Err("Choose a gem to enchant equipment.".into());
        }
        self.transaction(crate::items::enchant(equip, gem))
    }
    pub fn fuse_items(&self, npc: u32, items: &[u32]) -> Result<()> {
        self.crafting_inputs(items, false)?;
        let bytes = crate::items::fuse_items(npc, items)?;
        self.transaction(bytes)
    }
    pub fn compose_items(&self, items: &[u32]) -> Result<()> {
        let bag = self.crafting_inputs(items, false)?;
        crate::items::composition::validate(&bag, items)?;
        let bytes = crate::items::compose_items(items)?;
        self.transaction(bytes)
    }
    pub fn warehouse_money(&self, npc: u32, amount: u32, withdraw: bool) -> Result<()> {
        self.require_alive()?;
        if amount == 0 {
            return Err("Enter a positive silver amount".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 3)
            .ok_or("Warehouse is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the warehouse".into());
        }
        let snapshot = self.status(None).ok_or("Character not ready")?;
        let warehouse = snapshot
            .warehouse
            .as_ref()
            .filter(|w| w.npc == npc && w.ready)
            .ok_or("Wait for warehouse contents")?;
        let available = if withdraw {
            u64::from(warehouse.balance.ok_or("Wait for warehouse savings")?)
        } else {
            snapshot.attributes.get(&4).copied().unwrap_or(0)
        };
        if u64::from(amount) > available {
            return Err("Not enough silver for this amount".into());
        }
        if !withdraw
            && warehouse
                .balance
                .is_none_or(|balance| balance.checked_add(amount).is_none())
            || withdraw
                && snapshot
                    .attributes
                    .get(&4)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(u64::from(amount))
                    > u32::MAX as u64
        {
            return Err("Silver balance would exceed its native limit".into());
        }
        self.transactions(vec![
            crate::items::Action {
                identity: npc,
                parameter: amount,
                kind: if withdraw { 11 } else { 10 },
                timestamp: 0,
            }
            .encode(),
            crate::warehouse::balance_request(npc),
        ])
    }
    pub fn warehouse_request(
        &self,
        npc: u32,
        action: u8,
        item: u32,
        revision: Option<u64>,
    ) -> Result<()> {
        self.require_alive()?;
        let sash_slots = self.status(None).and_then(|s| {
            s.items
                .iter()
                .find(|i| i.identity == npc && i.slot == 0)
                .and_then(|i| crate::warehouse::sash_capacity(i.kind))
        });
        if sash_slots.is_none() {
            let movement = self.movement().ok_or("World is not ready")?;
            let entities = self.npcs(None).ok_or("NPC unavailable")?;
            let target = entities
                .npcs
                .iter()
                .find(|n| n.identity == npc && n.kind == 3)
                .ok_or("Warehouse is no longer nearby")?;
            if movement.location.x.abs_diff(target.x) > 18
                || movement.location.y.abs_diff(target.y) > 18
            {
                return Err("Move closer to the warehouse".into());
            }
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character not ready")?;
        if revision.is_some_and(|r| r != snapshot.revision) {
            return Err("Inventory changed; select the item again".into());
        }
        if action == 1
            && !snapshot
                .items
                .iter()
                .any(|i| i.identity == item && i.slot == 0)
        {
            return Err("Select an inventory item to store".into());
        }
        if action == 2 {
            if snapshot.items.iter().filter(|i| i.slot == 0).count() >= 40 {
                return Err("Inventory is full".into());
            }
            if !snapshot.warehouse.as_ref().is_some_and(|w| {
                w.npc == npc && w.ready && w.items.iter().any(|i| i.identity == item)
            }) {
                return Err("Stored item is no longer available".into());
            }
        }
        if let Some(capacity) = sash_slots {
            if snapshot.trade.open
                || snapshot.booth.own_booth
                || !snapshot.items.iter().any(|i| {
                    i.slot == 0
                        && i.identity == npc
                        && crate::warehouse::sash_capacity(i.kind) == sash_slots
                })
            {
                return Err("Sash unavailable".into());
            }
            if action != 0 {
                let w = snapshot
                    .warehouse
                    .as_ref()
                    .filter(|w| w.npc == npc && w.ready && w.sash_slots == sash_slots)
                    .ok_or("Open the sash first")?;
                if action == 1 {
                    if w.items.len() >= capacity {
                        return Err("Sash is full".into());
                    }
                    if snapshot.items.iter().any(|i| {
                        i.identity == item && crate::warehouse::sash_capacity(i.kind).is_some()
                    }) {
                        return Err("A sash cannot contain another sash".into());
                    }
                }
            }
            self.transaction(crate::warehouse::sash_request(npc, action, item)?)?;
            if action == 0 {
                state.storage_begin(npc, sash_slots);
            }
            return Ok(());
        }
        let request = crate::warehouse::request(npc, action, item)?;
        if action == 0 {
            self.transactions(vec![request, crate::warehouse::balance_request(npc)])?;
            state.storage_begin(npc, None);
        } else {
            self.transaction(request)?;
        }
        Ok(())
    }
    pub fn pickup(&self, id: u32) -> Result<()> {
        self.require_alive()?;
        let m = self.movement().ok_or("World is not ready")?;
        let s = self.status(None).ok_or("Character is not ready")?;
        if s.items.iter().filter(|i| i.slot == 0).count() >= 40 {
            return Err("Inventory is full".into());
        }
        let item = s
            .ground
            .iter()
            .find(|i| i.identity == id)
            .ok_or("Item is no longer on the ground")?;
        if m.step.is_some() || [m.location.x, m.location.y] != [item.x, item.y] {
            return Err("Walk onto the item to pick it up".into());
        }
        self.stop();
        self.transaction(item.pickup())
    }
    pub fn remove_furniture(&self, id: u32) -> Result<()> {
        self.require_alive()?;
        let world = self.npcs(None).ok_or("NPCs are not ready")?;
        let npc = world
            .npcs
            .iter()
            .find(|p| p.identity == id && matches!(p.kind, 25 | 26) && p.sort & 0x20 != 0)
            .ok_or("Select placed furniture.")?;
        let m = self.movement().ok_or("World not ready")?;
        if npc.x.abs_diff(m.location.x) > 18 || npc.y.abs_diff(m.location.y) > 18 {
            return Err("Move closer to the furniture.".into());
        }
        let mut bytes = vec![16, 0, 239, 7, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0];
        bytes[4..8].copy_from_slice(&id.to_le_bytes());
        self.transaction(bytes)
    }
    pub fn drop_silver(&self, revision: u64, amount: u32, position: u32) -> Result<()> {
        self.require_alive()?;
        let s = self.status(None).ok_or("Character is not ready")?;
        if s.revision != revision || s.trade.open || s.booth.own_booth {
            return Err("Review your balance before dropping silver.".into());
        }
        let m = self.movement().ok_or("World not ready")?;
        let b = crate::items::silver_drop(
            amount,
            s.attributes.get(&4).copied().unwrap_or(0),
            position,
            [m.location.x, m.location.y],
        )?;
        self.transaction(b)
    }
    pub fn item_request(
        &self,
        revision: u64,
        identity: u32,
        kind: u16,
        parameter: u32,
    ) -> Result<()> {
        self.require_alive()?;
        let snapshot = self.status(None).ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Inventory changed; select the item again".into());
        }
        let item = snapshot
            .items
            .iter()
            .find(|i| i.identity == identity)
            .ok_or("Item is no longer owned")?;
        match kind {
            3 | 4 if item.suspicious() => {
                return Err("Suspicious items cannot be used, equipped or discarded.".into());
            }
            4 if item.slot == 0 && parameter <= 9 => {}
            6 if item.slot != 0 && parameter == u32::from(item.slot) => {
                crate::items::check_unequip(item, &snapshot.items)?;
            }
            3 if item.slot == 0 => {
                let movement = self.movement().ok_or("World not ready")?;
                let x = (parameter >> 16) as u16;
                let y = parameter as u16;
                if x.abs_diff(movement.location.x) > 1 || y.abs_diff(movement.location.y) > 1 {
                    return Err("Drop location changed".into());
                }
            }
            _ => return Err("Invalid item operation for the current slot".into()),
        }
        self.transaction(
            crate::items::Action {
                identity,
                parameter,
                kind,
                timestamp: 0,
            }
            .encode(),
        )
    }
}
