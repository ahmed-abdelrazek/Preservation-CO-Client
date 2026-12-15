use super::*;
impl State {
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
        if let Some(existing) = panel
            .items
            .iter_mut()
            .find(|old| old.identity == item.identity)
        {
            if existing.raw == item.raw {
                return;
            }
            *existing = item;
        } else if panel.items.len() < 32 {
            panel.items.push(item);
        } else {
            return;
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
