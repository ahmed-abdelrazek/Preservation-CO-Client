use super::*;
impl State {
    pub fn storage_begin(&mut self, npc: u32, sash_slots: Option<usize>) {
        self.warehouse = Some(crate::warehouse::Warehouse {
            npc,
            sash_slots,
            ..Default::default()
        });
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn storage_clear(&mut self) {
        self.clear_inspected_equipment();
        if !self.ground.is_empty() {
            self.ground.clear();
            self.drops.clear();
            self.revision = self.revision.wrapping_add(1);
        }
        if self.weather.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        if self.trade.open {
            self.trade.clear();
            self.revision = self.revision.wrapping_add(1);
        }
        if self.booth.open {
            self.booth.clear();
            self.pk_mode = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if self.pending_prompt.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        if self.warehouse.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn storage(&mut self, bytes: &[u8]) -> Result<()> {
        if let Some(w) = &mut self.warehouse
            && w.receive(bytes)?
        {
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub(crate) fn expire_listings(&mut self, now: std::time::Instant) -> Result<()> {
        let before = self.booth.pending.len();
        self.booth
            .pending
            .retain(|_, sent| now.saturating_duration_since(*sent).as_secs() < 8);
        if self.booth.pending.len() != before {
            self.push_system_notice_at(
                "No shop confirmation received. Check the item and price.".into(),
                now,
            )?;
        }
        Ok(())
    }
    /// Only server acknowledgements change ownership or equipment positions.
    pub fn item_action(&mut self, action: crate::items::Action) -> Result<()> {
        if self.booth.open
            && (action.kind == 3 && self.booth.own_booth
                || matches!(action.kind, 23 | 24) && action.parameter == self.booth.booth_id)
        {
            self.booth.pending.remove(&action.identity);
            self.booth.items.retain(|i| i.item_id != action.identity);
            self.revision = self.revision.wrapping_add(1);
        }
        match action.kind {
            22 | 29 if self.booth.own_booth && self.booth.open && action.parameter > 0 => {
                if let Some(i) = self.items.get(&action.identity)
                    && i.slot == 0
                {
                    self.booth.upsert_item(crate::booth::BoothItem::listing(
                        i,
                        self.booth.booth_id,
                        action.parameter,
                        action.kind == 29,
                    ));
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            9 => {
                if let Some(w) = &mut self.warehouse
                    && w.npc == action.identity
                {
                    w.balance = Some(action.parameter);
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            3 => {
                if let Some(item) = self.items.remove(&action.identity) {
                    self.unlocking.remove(&action.identity);
                    self.revision = self.revision.wrapping_add(1);
                    if [1, 3, 4, 5, 9].contains(&item.slot) {
                        self.appearance_revision = self.appearance_revision.wrapping_add(1);
                    }
                }
            }
            5 | 6 => {
                // Both acknowledgements name an equipment slot in the parameter;
                // kind 6 looks the item up by it, so slot 0 would match any
                // unequipped bag item.
                let named = u8::try_from(action.parameter)?;
                if !(1..=9).contains(&named) {
                    return Err("Invalid acknowledged equipment slot".into());
                }
                let slot = if action.kind == 6 { 0 } else { named };
                let item = if action.kind == 6 {
                    self.items
                        .values()
                        .find(|i| u32::from(i.slot) == action.parameter)
                        .cloned()
                } else {
                    self.items.get(&action.identity).cloned()
                };
                if let Some(mut item) = item {
                    item.slot = slot;
                    item.raw[18] = slot;
                    item.mode = 3;
                    item.raw[16] = 3;
                    self.item(item)?;
                }
            }
            17 | 25 => {
                if action.parameter > u16::MAX as u32 {
                    return Err("Invalid durability update".into());
                }
                let item = if action.kind == 17 {
                    self.items
                        .values_mut()
                        .find(|i| u32::from(i.slot) == action.identity && i.slot != 0)
                } else {
                    self.items.get_mut(&action.identity)
                };
                if let Some(item) = item
                    && packet::word(&item.raw, 12)? != action.parameter as u16
                {
                    item.raw[12..14].copy_from_slice(&(action.parameter as u16).to_le_bytes());
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            18 => {
                if let Some(id) = self
                    .items
                    .values()
                    .find(|i| u32::from(i.slot) == action.parameter && i.slot != 0)
                    .map(|i| i.identity)
                {
                    self.items.remove(&id);
                    self.unlocking.remove(&id);
                    self.revision = self.revision.wrapping_add(1);
                    self.appearance_revision = self.appearance_revision.wrapping_add(1);
                }
            }
            26 => self.push_cue(ServiceCue::Fireworks),
            28 if self.items.contains_key(&action.identity) => {
                self.push_cue(ServiceCue::Enchanted);
            }
            _ => {}
        }
        Ok(())
    }
    fn push_cue(&mut self, cue: ServiceCue) {
        if self.cues.len() >= super::CUE_CAPACITY {
            self.cues.pop_front();
        }
        self.cue_sequence += 1;
        self.cues
            .push_back((self.cue_sequence, std::time::Instant::now(), cue));
    }
}
