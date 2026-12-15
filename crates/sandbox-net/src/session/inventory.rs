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
    pub fn repair_request(&self, revision: u64, npc: u32, identity: u32) -> Result<()> {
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
        let bytes = crate::items::repair(item)?;
        self.transaction(bytes)
    }
    pub fn take_open_dialog(&self) -> Option<crate::state::OpenDialog> {
        self.state
            .lock()
            .ok()
            .and_then(|mut s| s.take_open_dialog())
    }
    pub fn improve_item(&self, equip: u32, material: u32, uplevel: bool) -> Result<()> {
        self.require_alive()?;
        let bytes = if uplevel {
            crate::items::upgrade_level(equip, material)
        } else {
            crate::items::improve_quality(equip, material)
        };
        self.transaction(bytes)
    }
    pub fn enchant_item(&self, equip: u32, gem: u32) -> Result<()> {
        self.require_alive()?;
        self.transaction(crate::items::enchant(equip, gem))
    }
    pub fn fuse_items(&self, npc: u32, items: &[u32]) -> Result<()> {
        self.require_alive()?;
        let bytes = crate::items::fuse_items(npc, items)?;
        self.transaction(bytes)
    }
    pub fn compose_items(&self, items: &[u32]) -> Result<()> {
        self.require_alive()?;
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
        self.transaction(
            crate::items::Action {
                identity: npc,
                parameter: amount,
                kind: if withdraw { 11 } else { 10 },
                timestamp: 0,
            }
            .encode(),
        )?;
        self.queue(
            crate::items::Action {
                identity: npc,
                parameter: 0,
                kind: 9,
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn warehouse_request(
        &self,
        npc: u32,
        action: u8,
        item: u32,
        revision: Option<u64>,
    ) -> Result<()> {
        self.require_alive()?;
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
        self.transaction(crate::warehouse::request(npc, action, item)?)?;
        if action == 0 {
            state.storage_begin(npc);
            self.queue(
                crate::items::Action {
                    identity: npc,
                    parameter: 0,
                    kind: 9,
                    timestamp: 0,
                }
                .encode(),
            )?;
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
