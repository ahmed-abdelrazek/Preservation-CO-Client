use super::*;
impl State {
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

    // Ask once on receipt of an owned pending item. Its 1008 has flags but no deadline.
    pub(crate) fn receive_owned_item(&mut self, item: packet::ItemInfo) -> Result<Option<Vec<u8>>> {
        let id = item.identity;
        let query =
            matches!(item.mode, 1 | 3) && item.unlocking() && !self.unlocking.contains_key(&id);
        self.item(item)?;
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
        // Item attribute 0x13 is a bitmask at wire 38. Bit 1 marks pending unlock.
        if item.unlocking() {
            self.unlocking.entry(item.identity).or_default();
        } else {
            self.unlocking.remove(&item.identity);
        }
        self.items.insert(item.identity, item);
        self.revision = self.revision.wrapping_add(1);
        if appearance {
            self.appearance_revision = self.appearance_revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn set_weather(&mut self, weather: packet::Weather) {
        self.weather = (weather.weather_type > 1 && weather.intensity > 0).then_some(weather);
        self.revision = self.revision.wrapping_add(1);
    }
}
