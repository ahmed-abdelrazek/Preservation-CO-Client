use super::*;
impl View {
    pub fn equipment_frames(&self) -> Option<(&[SlotFrames], u64)> {
        self.has_item_slots()
            .then_some((&self.slot_frames, self.slot_revision))
    }
    pub(super) fn has_item_slots(&self) -> bool {
        self.social_ui.trial_page.is_some()
            || self.inventory
            || matches!(
                self.panel,
                Some(Panel::Equipment | Panel::Trade | Panel::Booth | Panel::Warehouse(_))
            )
            || self.inspection().is_some()
    }
    pub(super) fn prepare_slots(&mut self, background: &RgbaImage) {
        let mut key = format!(
            "{:?}:{}:{:?}:{:?}:{:?}",
            self.panel == Some(Panel::Equipment),
            self.inventory,
            self.selected_item.map(|i| i.0),
            self.bag.0,
            self.status
                .iter()
                .flat_map(|s| &s.items)
                .map(|i| (i.identity, i.kind, i.color, i.slot))
                .collect::<Vec<_>>()
        );

        let items = self.status.as_ref().map_or(&[][..], |s| s.items.as_slice());
        let mut controls = Vec::new();
        if self.panel == Some(Panel::Equipment) {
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
                if slot == 5
                    && self.status.as_ref().is_some_and(|s| {
                        !crate::item_catalog::offhand_visible(s.character.profession, &s.items)
                    })
                {
                    continue;
                }
                let r = self.rect(&format!("135-{key}"));
                controls.push((
                    slot,
                    [r[0] + 40.0, r[1] + 120.0, r[2], r[3]],
                    items.iter().find(|i| i.slot == slot),
                ));
            }
        }
        if self.inventory {
            for (i, identity) in self.bag.0.iter().enumerate() {
                controls.push((
                    0,
                    [
                        782.0 + (i % 5) as f32 * 43.0,
                        28.0 + (i / 5) as f32 * 43.0,
                        40.0,
                        40.0,
                    ],
                    identity.and_then(|id| items.iter().find(|item| item.identity == id)),
                ));
            }
        }
        let local_count = controls.len();
        let warehouse_slots: Vec<([f32; 4], sandbox_net::packet::ItemInfo)> =
            if let Some(Panel::Warehouse(id)) = self.panel
                && let Some(w) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .filter(|w| w.npc == id)
            {
                let sash = self.sash_rows(id);
                w.items
                    .iter()
                    .skip(self.shop_page * 20)
                    .take(sash.map_or(20, |rows| rows * 3))
                    .enumerate()
                    .map(|(i, item)| {
                        let rect = if sash.is_some() {
                            [
                                16. + (i % 3) as f32 * 42.,
                                103. + (i / 3) as f32 * 42.,
                                40.,
                                40.,
                            ]
                        } else {
                            [
                                20.0 + (i % 5) as f32 * 43.0,
                                233.0 + (i / 5) as f32 * 43.0,
                                40.0,
                                40.0,
                            ]
                        };
                        (rect, item.preview())
                    })
                    .collect()
            } else {
                Vec::new()
            };
        controls.extend(
            warehouse_slots
                .iter()
                .map(|(rect, item)| (0, *rect, Some(item))),
        );
        let booth = self.booth_slots();
        let booth_indices = controls.len()..controls.len() + booth.len();
        if !booth.is_empty() {
            key.push_str(&format!("/booth/{booth_indices:?}"));
        }
        controls.extend(booth.iter().map(|(rect, item)| (0, *rect, Some(item))));
        if self.panel == Some(Panel::Trade) {
            for (action, rect, _) in self.market_buttons() {
                if let Action::TradeItem(own, id) = action {
                    controls.push((0, rect, self.trade_item(own, id)));
                }
            }
        }
        if let Some(panel) = self.inspection() {
            for (action, mut rect, _) in self.inspect_controls() {
                if let Action::InspectedItem(slot) = action {
                    rect[0] -= (self.width - 1024) as f32;
                    controls.push((slot, rect, panel.items.iter().find(|i| i.slot == slot)));
                }
            }
        }
        let modal_start = controls.len();
        if let Some(page) = self.social_ui.trial_page {
            key.push_str("/trial");
            for (action, rect, _) in self.trial_buttons(page) {
                if let Action::UnlockItem(id) = action {
                    controls.push((0, rect, items.iter().find(|i| i.identity == id)));
                }
            }
        }
        for (slot, r, item) in &controls[local_count..] {
            key.push_str(&format!(
                "/{slot}/{r:?}/{:?}",
                item.map(|i| (i.kind, i.color))
            ));
        }
        if self.slot_key == key {
            return;
        }
        let mut slots = Vec::new();
        for (index, (slot, rect, item)) in controls.into_iter().enumerate() {
            let effect = item.and_then(|i| {
                if booth_indices.contains(&index) {
                    booth_quality_effect(i.kind)
                } else {
                    quality_effect(i.kind, slot)
                }
            });
            let mut frames = Vec::new();
            for frame in 0..if effect.is_some() { 8 } else { 1 } {
                let mut image = if index >= local_count {
                    RgbaImage::new(rect[2] as u32 + 4, rect[3] as u32 + 4)
                } else {
                    image::imageops::crop_imm(
                        background,
                        rect[0] as u32 - 2,
                        rect[1] as u32 - 2,
                        rect[2] as u32 + 4,
                        rect[3] as u32 + 4,
                    )
                    .to_image()
                };
                if let Some(effect) = effect {
                    // 0x465658 draws the 64x64 source to the item control extent,
                    // before the icon, preserving the authored colors and alpha.
                    let source = &self.art[effect][frame];
                    let crop = image::imageops::crop_imm(
                        source,
                        0,
                        0,
                        64.min(source.width()),
                        64.min(source.height()),
                    );
                    let light = image::imageops::resize(
                        &*crop,
                        rect[2] as u32,
                        rect[3] as u32,
                        image::imageops::FilterType::Triangle,
                    );
                    image::imageops::overlay(&mut image, &light, 2, 2);
                }
                if let Some(item) = item {
                    let local = [2.0, 2.0, rect[2], rect[3]];
                    self.item_icon(&mut image, item.kind, item.color, local);
                    if index < local_count
                        && self.selected_item.is_some_and(|i| i.0 == item.identity)
                    {
                        selection_border(&mut image, local);
                    }
                }
                frames.push(image);
            }
            slots.push(SlotFrames {
                modal: index >= modal_start,
                rect: [rect[0] - 2.0, rect[1] - 2.0, rect[2] + 4.0, rect[3] + 4.0],
                frames,
            });
        }
        self.slot_frames = slots;
        self.slot_key = key;
        self.slot_revision = self.slot_revision.wrapping_add(1);
    }
}
