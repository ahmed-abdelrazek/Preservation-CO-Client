use super::*;
impl View {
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
            .find(|i| (1..=8).contains(&crate::item_catalog::slot(i.kind)))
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
        self.repair = true;
        let mut broken = original.clone();
        broken.items.retain(|i| i.kind != 1_088_001);
        raw[12..14].fill(0);
        broken
            .items
            .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        broken.revision = broken.revision.wrapping_add(2);
        self.update(broken.clone());
        if !matches!(
            self.shop_repair(3, 0x7ffd0001, broken.revision, false),
            Command::Notice(_)
        ) {
            return Err("Broken item allowed without five meteors".into());
        }
        self.catalog.prepare(assets, [1_088_001]);
        raw[8..12].copy_from_slice(&1_088_001u32.to_le_bytes());
        for id in 1..=5u32 {
            raw[4..8].copy_from_slice(&(0x7ffd0100 + id).to_le_bytes());
            broken
                .items
                .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        }
        broken.revision = broken.revision.wrapping_add(1);
        self.update(broken.clone());
        if !matches!(
            self.shop_repair(3, 0x7ffd0001, broken.revision, false),
            Command::None
        ) {
            return Err("Broken item bypassed confirmation".into());
        }
        let prompt = self.social_ui.prompt.ok_or("Missing repair prompt")?;
        self.render(character)
            .0
            .save(directory.join("repair-meteors.png"))?;
        if !matches!(
            self.accept_prompt(prompt),
            Command::Repair {
                meteors: true,
                item: 0x7ffd0001,
                ..
            }
        ) {
            return Err("Broken repair confirmation failed".into());
        }
        self.repair = false;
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
}
