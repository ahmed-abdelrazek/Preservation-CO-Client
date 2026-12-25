use super::*;
impl View {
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
        fn check_drop(view: &mut View, index: u8, viewport: [f32; 2]) -> Result<()> {
            let slot = index as usize;
            let binding = view.hotbar.slots[slot].ok_or("Missing test binding")?;
            let selected = view.selected_skill;
            drag(view, Action::Hotbar(index), Action::Actions, viewport)?;
            if view.hotbar.slots[slot] != Some(binding) {
                return Err("UI drop removed a shortcut".into());
            }
            let p = point(view, Action::Hotbar(index))?;
            view.pointer(p, viewport);
            view.press(p, viewport);
            view.pointer([viewport[0] * 0.5, viewport[1] * 0.5], viewport);
            if !view.dragging_footer_binding()
                || !matches!(view.release_at(true), Command::None)
                || view.hotbar.slots[slot].is_some()
                || view.selected_skill != selected
            {
                return Err("Floor drop did not clear only the shortcut".into());
            }
            Ok(())
        }
        let selected = self.selected_skill;
        let mut fixture = original.clone();
        fixture.skills = vec![sandbox_net::combat::Skill {
            identity: 1000,
            level: 0,
            experience: 0,
            raw: [0; 12],
        }];
        self.status = Some(fixture);
        self.selected_skill = Some(1000);
        drag(self, Action::SkillTray, Action::Hotbar(9), viewport)?;
        self.selected_skill = None;
        if !matches!(self.activate_hotbar(9), Command::None) || self.selected_skill != Some(1000) {
            return Err("Skill shortcut did not select without casting".into());
        }
        check_drop(self, 9, viewport)?;
        self.hotbar.slots[9] = Some(crate::hotbar::Binding::Skill(u16::MAX));
        if !matches!(self.activate_hotbar(9), Command::None) || self.selected_skill != Some(1000) {
            return Err("Unavailable shortcut replaced the selection".into());
        }
        self.hotbar.slots[9] = None;
        // Dropping the selected spell on the scene cancels targeting.
        let p = point(self, Action::SkillTray)?;
        self.pointer(p, viewport);
        self.press(p, viewport);
        self.pointer([viewport[0] * 0.5, viewport[1] * 0.5], viewport);
        if !self.dragging_footer_skill()
            || !matches!(self.release_at(true), Command::None)
            || self.selected_skill.is_some()
            || self.pointer_captured()
        {
            return Err("Dropping the aimed skill did not cancel cleanly".into());
        }
        self.selected_skill = selected;
        self.status = Some(original.clone());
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
        // Bindings resolve by type. Only the two controlled stacks should
        // participate in the use, fallback and exhaustion checks below.
        fixture.items.retain(|item| item.kind != 1000000);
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
        self.take_refusal();
        for (index, expected_notice) in [(1, "Your HP is full."), (2, "Your MP is full.")] {
            let p = point(self, Action::Hotbar(index as u8))?;
            if !matches!(self.activate_hotbar(index), Command::Notice(ref msg) if msg == expected_notice)
                || self.activation == previous_effect
                || !self.take_refusal()
                || !matches!(self.right_click(p, viewport), Command::Notice(ref msg) if msg == expected_notice)
                || !self.take_refusal()
            {
                return Err(
                    "Full HP/mana potion must animate, refuse with error cue, and send no item request".into(),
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
        check_drop(self, 0, viewport)?;
        check_drop(self, 1, viewport)?;
        self.hotbar.slots[1] = Some(crate::hotbar::Binding::Consumable(1000000));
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
                &serde_json::json!({"socketsOpened":false,"livePlayerChanged":false,"syntheticConsumables":true,"allTenActionButtons":true,"dragActionsToAllTenSlots":true,"heldDragCapture":true,"keyboardAndRightClickDispatch":true,"shortcutNormalCursor":true,"actionPanelPointingHand":true,"shortcutSwap":true,"consumableUsesCurrentOwnedIdentity":true,"exhaustedConsumableSendsNothing":true,"fullHealthAndManaRefuseSoundAndItemUseAnim":true,"originalItemUseFrames":9,"itemUseFrameMilliseconds":50,"escapeClosesActions":true}),
            )?,
        )?;
        Ok(())
    }
}
