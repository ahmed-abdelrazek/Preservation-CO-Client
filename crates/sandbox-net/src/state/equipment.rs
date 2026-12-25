use super::*;
impl State {
    // Conquer 0x4d8cfe transfers the offer lists on success. The server can
    // also send owned updates, which take precedence over the preview data.
    pub(super) fn settle_trade_items(&mut self) {
        for id in &self.trade.own_items {
            if self.items.get(id).is_some_and(|item| item.slot == 0) {
                self.items.remove(id);
                self.unlocking.remove(id);
            }
        }
        let space = 40_usize.saturating_sub(self.items.values().filter(|i| i.slot == 0).count());
        let mut remaining = space.min(512_usize.saturating_sub(self.items.len()));
        for mut item in std::mem::take(&mut self.trade.partner_items) {
            if remaining == 0 {
                break;
            }
            if item.slot != 0
                || self.items.contains_key(&item.identity)
                || self.trade.own_items.contains(&item.identity)
            {
                continue;
            }
            // Promote the server's 44-byte offer to an owned bag record.
            item.mode = 1;
            item.raw[16] = 1;
            self.store_owned_item(item);
            remaining -= 1;
        }
    }
    // On map 700 the native reward add is followed by a longer mode-3
    // notification. Its extra fields do not follow the inventory layout.
    // Keep the original 44-byte record, including its dye and unknown bytes.
    pub(crate) fn lottery_duplicate(&self, b: &[u8]) -> bool {
        b.len() == 48
            && packet::sized(b, 1008, 48).is_ok()
            && b[16..20] == [3, 0, 0, 0]
            && packet::dword(b, 4)
                .ok()
                .and_then(|id| self.items.get(&id))
                .is_some_and(|i| i.slot == 0 && i.mode == 1 && i.raw[4..16] == b[4..16])
    }

    // Conquer 0x4b0942 fills the incoming pack from the smallest partial
    // pack already in the bag. Only MsgServer changes quantities and IDs.
    fn arrow_merge(&self, id: u32, clock: u32) -> Option<Vec<u8>> {
        let incoming = self.items.get(&id)?;
        if !(1_050_000..1_060_000).contains(&incoming.kind)
            || self.trade.open
            || self.booth.own_booth
        {
            return None;
        }
        let partial = |item: &packet::ItemInfo| {
            let amount = u16::from_le_bytes([item.raw[12], item.raw[13]]);
            let limit = u16::from_le_bytes([item.raw[14], item.raw[15]]);
            (item.slot == 0 && !item.suspicious() && !item.locked() && (1..limit).contains(&amount))
                .then_some((amount, limit))
        };
        let (_, limit) = partial(incoming)?;
        let mut count = 0;
        let mut smallest = None;
        for other in self.items.values().filter(|i| i.slot == 0) {
            count += 1;
            if count > 40 {
                return None;
            }
            if other.identity != id
                && other.kind == incoming.kind
                && let Some((amount, other_limit)) = partial(other)
                && other_limit == limit
                && smallest.is_none_or(|(n, _)| amount < n)
            {
                smallest = Some((amount, other.identity));
            }
        }
        Some(
            crate::items::Action {
                identity: id,
                parameter: smallest?.1,
                kind: 8,
                timestamp: clock ^ self.character.as_ref()?.identity,
            }
            .encode(),
        )
    }

    pub(crate) fn receive_equipment_action(
        &mut self,
        action: crate::items::Action,
        clock: u32,
    ) -> Result<Option<Vec<u8>>> {
        // Both replacement and unequip can return slot five to the bag.
        let previous = if matches!(action.kind, 5 | 6) && action.parameter == 5 {
            self.items
                .values()
                .find(|i| i.slot == 5)
                .map(|i| i.identity)
        } else {
            None
        };
        self.item_action(action)?;
        Ok(previous.and_then(|id| self.arrow_merge(id, clock)))
    }

    pub(crate) fn receive_owned_item(
        &mut self,
        item: packet::ItemInfo,
        clock: u32,
    ) -> Result<Option<Vec<u8>>> {
        let id = item.identity;
        let added = item.mode == 1 && item.slot == 0 && !self.items.contains_key(&id);
        // Ask once for a pending lock. Its 1008 has flags but no deadline.
        let query =
            matches!(item.mode, 1 | 3) && item.unlocking() && !self.unlocking.contains_key(&id);
        self.item(item)?;
        if added && !query {
            return Ok(self.arrow_merge(id, clock));
        }
        Ok(query.then(|| {
            let mut request = vec![0; 16];
            request[..4].copy_from_slice(&[16, 0, 0, 8]);
            request[4..8].copy_from_slice(&id.to_le_bytes());
            request[8] = 2;
            request
        }))
    }

    pub fn equip_lock_update(&mut self, b: &[u8]) -> Result<()> {
        packet::sized(b, 2048, 16)?;
        let id = packet::dword(b, 4)?;
        if id == 0 {
            return Ok(());
        }
        // A delayed lookup must not restore a pending unlock after cancellation.
        if b[8] == 2 && !self.unlocking.contains_key(&id) {
            return Ok(());
        }
        let date = packet::dword(b, 12)?;
        let mut changed = match b[8] {
            // Login action 3 reports a completed unlock. Action 4 ends the scan.
            0 | 3 => self.unlocking.remove(&id).is_some(),
            1 | 2 if b[9] & 2 != 0 && self.items.contains_key(&id) => {
                self.unlocking.insert(id, date) != Some(date)
            }
            _ => false,
        };
        if matches!(b[8], 0..=3)
            && let Some(item) = self.items.get_mut(&id)
        {
            let flags = if b[8] == 3 { 0 } else { b[9] & 3 };
            changed |= item.raw[38] & 3 != flags;
            item.raw[38] = (item.raw[38] & !3) | flags;
        }
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn begin_inspect_equipment(&mut self, target: u32, target_name: String) {
        self.inspected_equipment = Some(InspectedEquipment {
            target,
            target_name,
            items: Vec::new(),
        });
        self.revision = self.revision.wrapping_add(1);
    }
    pub(crate) fn refresh_inspection(&mut self, target: u32) -> bool {
        let Some(panel) = self
            .inspected_equipment
            .as_mut()
            .filter(|p| p.target == target)
        else {
            return false;
        };
        // MsgServer 0x460ab4 only sends occupied slots. Removing the last
        // item produces no mode-4 reply at all.
        if !panel.items.is_empty() {
            panel.items.clear();
            self.revision = self.revision.wrapping_add(1);
        }
        true
    }
    pub fn inspected_item(&mut self, item: packet::ItemInfo) {
        if item.mode != 4 || item.identity == 0 || item.kind == 0 {
            return;
        }
        let Some(panel) = &mut self.inspected_equipment else {
            return;
        };
        // Mode 4 replaces the item identity with the inspected player's ID.
        if item.identity != panel.target || !(1..=9).contains(&item.slot) {
            return;
        }
        if let Some(existing) = panel.items.iter_mut().find(|old| old.slot == item.slot) {
            if existing.raw == item.raw {
                return;
            }
            *existing = item;
        } else {
            panel.items.push(item);
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn clear_inspected_equipment(&mut self) {
        if self.inspected_equipment.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn item(&mut self, item: packet::ItemInfo) -> Result<()> {
        if ![1, 3].contains(&item.mode) {
            return Ok(());
        }
        if item.identity == 0
            || item.kind == 0
            || self.items.len() >= 512 && !self.items.contains_key(&item.identity)
        {
            return Err("Invalid or excessive local inventory".into());
        }
        if self
            .items
            .get(&item.identity)
            .is_some_and(|old| old.raw == item.raw)
        {
            return Ok(());
        }
        let visible = |slot: u8| [1, 3, 4, 5, 9].contains(&slot);
        let appearance = self
            .items
            .get(&item.identity)
            .map_or(visible(item.slot), |old| {
                (visible(old.slot) || visible(item.slot))
                    && (old.kind, old.slot, old.color) != (item.kind, item.slot, item.color)
            });
        if item.slot != 0 {
            for old in self
                .items
                .values_mut()
                .filter(|old| old.identity != item.identity && old.slot == item.slot)
            {
                old.slot = 0;
                old.raw[18] = 0;
            }
        }
        self.store_owned_item(item);
        self.revision = self.revision.wrapping_add(1);
        if appearance {
            self.appearance_revision = self.appearance_revision.wrapping_add(1);
        }
        Ok(())
    }

    fn store_owned_item(&mut self, item: packet::ItemInfo) {
        // Item attribute 0x13 is a bitmask at wire 38. Bit 1 marks pending unlock.
        if item.unlocking() {
            self.unlocking.entry(item.identity).or_default();
        } else {
            self.unlocking.remove(&item.identity);
        }
        self.items.insert(item.identity, item);
    }
    pub fn set_weather(&mut self, weather: packet::Weather) {
        if !weather.valid() {
            return;
        }
        self.weather = (weather.weather_type > 1 && weather.intensity > 0).then_some(weather);
        self.weather_packets = self.weather_packets.wrapping_add(1);
        self.revision = self.revision.wrapping_add(1);
    }
}
