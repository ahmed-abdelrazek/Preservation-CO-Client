use super::*;
// Snapshot-only exports. No session and no inventory mutations.
impl View {
    fn export_booth_slots(&mut self, img: &mut RgbaImage) -> Result<()> {
        self.prepare_slots(&RgbaImage::new(1024, 768));
        for (r, item) in self.booth_slots() {
            let slot = self
                .slot_frames
                .iter()
                .find(|s| s.rect[0] + 2. == r[0] && s.rect[1] + 2. == r[1])
                .ok_or("Missing booth slot")?;
            if booth_quality_effect(item.kind).is_none() && slot.frames.len() != 1 {
                return Err("Unexpected booth item animation".into());
            }
            if booth_quality_effect(item.kind).is_some()
                && (slot.frames.len() != 8 || slot.frames.iter().all(|f| *f == slot.frames[0]))
            {
                return Err("Booth quality light did not animate".into());
            }
            image::imageops::overlay(
                img,
                &slot.frames[0],
                slot.rect[0] as i64,
                slot.rect[1] as i64,
            );
        }
        Ok(())
    }
    fn click_market_control(&mut self, action: Action) -> Result<Command> {
        let viewport = [self.width as f32, self.height as f32];
        let (_, rect, _) = self
            .buttons()
            .into_iter()
            .find(|b| b.0 == action)
            .ok_or_else(|| format!("Missing {action:?}"))?;
        let [x, y, w, h] = placed_rect(self.panel, self.inventory, self.width, action, rect);
        let point = [x + w / 2., y + h / 2.];
        if !self.contains(point, viewport) {
            return Err(format!("World would intercept {action:?}").into());
        }
        self.press(point, viewport);
        if self.hover != Some(action) {
            return Err(format!("Hit test {action:?} got {:?}", self.hover).into());
        }
        Ok(self.release_at(false))
    }
    fn check_booth_controls(&mut self) -> Result<()> {
        let inventory = self.inventory;
        let click = Self::click_market_control;
        if self.market_escape().is_some() || !self.close() || self.panel == Some(Panel::Booth) {
            return Err("Escape must hide the shop".into());
        }
        self.reopen_booth(9002);
        if self.panel == Some(Panel::Booth) {
            return Err("Wrong mat reopened shop".into());
        }
        self.reopen_booth(9001);
        if !matches!(click(self, Action::BoothHide)?, Command::None) || self.panel.is_some() {
            return Err("Shop close left vending mode".into());
        }
        self.reopen_booth(9001);
        click(self, Action::BoothHawk)?;
        click(self, Action::BoothHawkFocus)?;
        if !self.chat_text_hover() {
            return Err("Hawk cursor".into());
        }
        self.handle_social_text("visit");
        if !matches!(
            click(self, Action::BoothAgree)?,
            Command::SendChat { channel: 2104, message, .. } if message == "visit"
        ) {
            return Err("Hawk did not send".into());
        }
        for cp in [false, true] {
            self.social_ui.booth_price_item = Some(78);
            click(self, Action::BoothPriceMode(cp))?;
            self.handle_social_text("0");
            if !matches!(click(self, Action::BoothAgree)?, Command::Notice(_))
                || !self.market_modal()
            {
                return Err("Zero price accepted".into());
            }
            click(self, Action::BoothPriceMode(!cp))?;
            self.handle_social_text("678");
            click(self, Action::BoothPriceMode(cp))?;
            if !self.social_ui.booth_price_input.is_empty() {
                return Err("Changing currency kept the previous amount".into());
            }
            self.handle_social_text("12345");
            click(self, Action::BoothPriceMode(cp))?;
            let currency = if cp { 29 } else { 22 };
            if !matches!(
                click(self, Action::BoothAgree)?,
                Command::BoothItemAction {
                    action,
                    identity: 78,
                    parameter: 12345
                } if action == currency
            ) {
                return Err("Listing action mismatch".into());
            }
        }
        self.inventory = inventory;
        self.confirm_booth(16);
        if !self.close() || self.market_modal() {
            return Err("Cancelling setup must dismiss the question".into());
        }
        self.confirm_booth(16);
        if !matches!(click(self, Action::BoothOpen)?, Command::BoothOpen(16)) {
            return Err("Missing shop flag selection".into());
        }
        Ok(())
    }
    pub(super) fn export_market(
        &mut self,
        dir: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let Some(mut s) = self.status.clone() else {
            return Ok(());
        };
        let original = self.status.clone();
        let original_panel = self.panel;
        let original_ui = std::mem::take(&mut self.social_ui);
        self.check_lock_and_team(dir)?;
        let peer = 777;
        let name = String::from("Visitor");
        s.social.partners.insert(
            peer,
            sandbox_net::friends::TradePartner {
                identity: peer,
                name: name.clone(),
                online: true,
                minutes_left: 3978,
                lookface: 10421003,
            },
        );
        s.trade.partner_id = peer;
        s.trade.open = true;
        s.trade.partner_name = name.clone();
        s.trade.partner_silver = 1_000_000;
        s.trade.level = 122;
        s.trade.partner_rank = 12;
        s.trade.partner_look = 1003;
        s.trade.partner_accepted = true;
        s.booth.open = true;
        s.booth.booth_id = 9001;
        let mut inspected = sandbox_net::state::InspectedEquipment {
            target: peer,
            target_name: name,
            items: vec![],
        };
        for (j, i) in s.items.iter().take(12).enumerate() {
            if i.slot != 0 && i.slot <= 9 {
                let mut reply = i.clone();
                reply.identity = peer;
                reply.mode = 4;
                inspected.items.push(reply);
            }
            s.trade.partner_items.push(i.clone());
            s.booth.items.push(sandbox_net::booth::BoothItem::listing(
                i,
                9001,
                1000 + j as u32,
                j % 2 == 0,
            ));
        }
        let gear = sandbox_net::battle_power::equipment(&inspected.items);
        s.social.whisper_profiles.insert(
            "visitor".into(),
            sandbox_net::friends::WhisperProfile {
                identity: peer,
                level: 122,
                battle_power: 122 + gear.total(),
                guild: String::new(),
                secondary: String::new(),
                spouse: String::new(),
                rank: 0,
                gender: 0,
            },
        );
        self.social_ui.power_target = Some(peer);
        s.inspected_equipment = Some(inspected);
        self.status = Some(s);
        self.panel = Some(Panel::Contribution);
        let ranks = &mut self.status.as_mut().unwrap().social.contribution;
        ranks.pages = 1;
        ranks.rows.push(sandbox_net::nobility::Entry {
            id: peer,
            name: "Visitor".into(),
            gender: 1,
            rank: 12,
            total: 3_000_000,
            ..Default::default()
        });
        let mut img = RgbaImage::new(self.width, self.height);
        self.draw_contribution(&mut img);
        img.save(dir.join("synthetic-nobility.png"))?;
        for (a, r, _) in self.contribution_buttons() {
            if placed_rect(self.panel, false, 1366, a, r) != r || r[2] <= 0. || r[3] <= 0. {
                return Err(format!("Misplaced donation control {a:?}").into());
            }
        }
        let cursor = self.cursor;
        let hover = self.hover;
        for id in [1602, 1603] {
            let action = Action::Contribution(id);
            let (_, [x, y, w, h], _) = self
                .contribution_buttons()
                .into_iter()
                .find(|b| b.0 == action)
                .ok_or("Missing contribution control")?;
            self.press([x + w / 2., y + h / 2.], [1366., 768.]);
            if self.hover != Some(action) {
                return Err(format!("Donation hit test {id} got {:?}", self.hover).into());
            }
            self.release();
            if id == 1602 {
                self.handle_social_text("3000000");
            }
        }
        self.cursor = cursor;
        self.hover = hover;
        if self.social_ui.confirming_donation != Some(3000000) {
            return Err("Donation input did not reach confirmation".into());
        }
        self.cancel_market_dialog();
        self.social_ui.donation.clear();
        self.status.as_mut().unwrap().board = sandbox_net::communication::Board {
            channel: 2201,
            index: 0,
            rows: vec![(
                "Visitor".into(),
                "Selling items in the market".into(),
                "12/15".into(),
            )],
        };
        self.panel = Some(Panel::Messages);
        let mut img = RgbaImage::new(self.width, self.height);
        self.draw_communication(&mut img);
        img.save(dir.join("synthetic-board-list.png"))?;
        self.panel = Some(Panel::Trade);
        let viewport = [self.width as f32, self.height as f32];
        for action in [Action::TradeSilverFocus, Action::TradeEmoneyFocus] {
            let (_, [x, y, w, h], _) = self
                .market_buttons()
                .into_iter()
                .find(|b| b.0 == action)
                .ok_or("Missing currency field")?;
            let point = [x + w / 2., y + h / 2.];
            self.press(point, viewport);
            if self.hover != Some(action) || !self.chat_text_hover() || self.hand_cursor() {
                return Err(
                    format!("Trade currency cursor for {action:?} hit {:?}", self.hover).into(),
                );
            }
            self.release();
            self.handle_social_text("500");
            let funds = self.click_market_control(Action::TradeConfirm)?;
            if !matches!(
                (action, funds),
                (Action::TradeSilverFocus, Command::ConfirmFunds(500, 0))
                    | (Action::TradeEmoneyFocus, Command::ConfirmFunds(0, 500))
            ) {
                return Err("Trade confirmation used the wrong amount or currency".into());
            }
            let mut confirmed = self.status.clone().unwrap();
            if action == Action::TradeSilverFocus {
                confirmed.trade.own_silver = 500;
            } else {
                confirmed.trade.own_emoney = 500;
            }
            self.sync_market(&confirmed);
            let previous = self.status.replace(confirmed);
            self.pointer(point, viewport);
            if self.social_ui.active_input.is_some() || self.chat_text_hover() || self.hand_cursor()
            {
                return Err("Confirmed trade currency still editable".into());
            }
            self.status = previous;
        }
        self.cursor = cursor;
        self.hover = hover;
        let mut img = RgbaImage::new(self.width, 555);
        self.draw_trade_panel(&mut img);
        for (a, r, _) in self.market_buttons() {
            if r[2] <= 0. || r[3] <= 0. {
                return Err(format!("Empty trade control {a:?}").into());
            }
        }
        self.draw_inspection(&mut img);
        self.prepare_slots(&RgbaImage::new(1024, 768));
        for slot in &self.slot_frames {
            let x = slot.rect[0] as i64
                + if slot.rect[0] >= 754. {
                    i64::from(self.width - 1024)
                } else {
                    0
                };
            image::imageops::overlay(&mut img, &slot.frames[0], x, slot.rect[1] as i64);
        }
        img.save(dir.join("synthetic-trade-inspection.png"))?;
        let saved = (self.broadcasts_open, self.battle_power, self.gpu_pointer);
        self.broadcasts_open = true;
        self.battle_power = true;
        self.pointer([320., 180.], viewport);
        if !matches!(self.hover, Some(Action::Communication(_))) {
            return Err(
                format!("Broadcast lost pointer over battle power {:?}", self.hover).into(),
            );
        }
        self.battle_power = false;
        self.revision = self.revision.wrapping_add(1);
        let layer = self
            .gpu_layers(character)
            .communication
            .ok_or("Missing broadcast overlay")?;
        if !layer.pixels().any(|p| p[3] != 0) {
            return Err("Empty broadcast overlay".into());
        }
        layer.save(dir.join("synthetic-communication-overlay.png"))?;
        self.broadcasts_open = false;
        self.revision = self.revision.wrapping_add(1);
        if self.gpu_layers(character).communication.is_some() {
            return Err("Broadcast overlay survived close".into());
        }
        (self.broadcasts_open, self.battle_power, self.gpu_pointer) = saved;
        self.cursor = cursor;
        self.hover = hover;
        self.revision = self.revision.wrapping_add(1);
        self.panel = Some(Panel::Booth);
        let mut img = RgbaImage::new(self.width, 768);
        self.draw_booth_panel(&mut img);
        self.export_booth_slots(&mut img)?;
        img.save(dir.join("synthetic-booth-buyer.png"))?;
        let s = self.status.as_mut().unwrap();
        s.booth.own_booth = true;
        let mut img = RgbaImage::new(self.width, self.height);
        self.draw_skill_controls(&mut img);
        self.draw_booth_panel(&mut img);
        self.export_booth_slots(&mut img)?;
        self.social_ui.booth_price_item = Some(1);
        self.draw_market_dialog(&mut img);
        img.save(dir.join("synthetic-booth.png"))?;
        self.social_ui.booth_price_item = None;
        self.check_booth_controls()?;
        let mut locked = self.status.as_ref().unwrap().items[0].clone();
        locked.identity = u32::MAX;
        locked.kind = 480339;
        locked.slot = 0;
        locked.raw[38] = 1;
        if !self
            .catalog
            .tooltip(&locked, None)
            .iter()
            .any(|l| l.text == "This equipment is locked." && l.color == [255, 0, 0])
        {
            return Err("Missing lock tooltip".into());
        }
        locked.raw[38] = 3;
        self.status
            .as_mut()
            .unwrap()
            .unlocking
            .insert(locked.identity, 20261220);
        let lines = self.catalog.tooltip(&locked, self.status.as_ref());
        if !lines.iter().any(|l| l.text == "unlocked on 2026,12,20")
            || !lines.iter().any(|l| l.text == "your trade partners.")
        {
            return Err("Missing unlock date or partner restriction".into());
        }
        self.status
            .as_mut()
            .unwrap()
            .unlocking
            .remove(&locked.identity);
        self.status.as_mut().unwrap().items.push(locked);
        self.price_item(u32::MAX);
        if !self.social_ui.locked_listing || self.social_ui.booth_price_item.is_some() {
            return Err("Locked item reached price entry".into());
        }
        let mut warning = RgbaImage::new(self.width, self.height);
        self.draw_market_dialog(&mut warning);
        warning.save(dir.join("synthetic-booth-lock.png"))?;
        self.market_agree();
        self.status.as_mut().unwrap().items.pop();
        self.panel = None;
        let viewport = [self.width as f32, self.height as f32];
        let exit = [viewport[0] - 25., viewport[1] - 148.];
        if !self.contains(exit, viewport) {
            return Err("Missing leave booth button".into());
        }
        self.press(exit, viewport);
        if !matches!(self.release(), Command::BoothClose) {
            return Err("Leave booth button did not close the shop".into());
        }
        self.status.as_mut().unwrap().booth.own_booth = false;
        self.cursor = cursor;
        self.hover = hover;
        self.panel = Some(Panel::Friends);
        for (tab, enemy, label) in [(0, false, "friends"), (2, true, "enemies")] {
            let list = &mut self.status.as_mut().unwrap().social;
            list.guild_names.insert(1, "NewGuild".into());
            let entries = if enemy {
                &mut list.enemies
            } else {
                &mut list.friends
            };
            for (id, name, online) in [(peer, "Visitor", true), (peer + 1, "Away", false)] {
                entries.insert(
                    id,
                    sandbox_net::friends::FriendEntry {
                        identity: id,
                        name: name.into(),
                        online,
                        lookface: 10421003,
                        rank: Some(12),
                        gender: 1,
                    },
                );
            }
            list.whisper_profiles.clear();
            list.info_cache.insert(
                peer,
                sandbox_net::friends::FriendInfo {
                    identity: peer,
                    lookface: 10421003,
                    level: 122,
                    profession: 15,
                    pk_points: 0,
                    guild_id: 1,
                    guild_rank: 100,
                    mate: "None".into(),
                    is_enemy: enemy,
                },
            );
            self.social_ui.friend_tab = tab;
            if !matches!(self.handle_social_action(Action::FriendRow(peer)),Command::QueryFriendInfo(id,kind) if id==peer && kind==enemy)
            {
                return Err("Incorrect profile selection".into());
            }
            let mut img = RgbaImage::new(470, 460);
            self.draw_friends_panel(&mut img);
            img.save(dir.join(format!("synthetic-{label}.png")))?;
        }
        self.social_ui.friend_tab = 3;
        self.social_ui.friend_info_open = false;
        self.social_ui.selected_friend = None;
        if !matches!(self.click_market_control(Action::PartnerTimer(peer))?,
            Command::TradeBuddyAction {identity, action: 7, ..} if identity == peer)
            || !self.social_ui.friend_info_open
            || self.social_ui.selected_friend != Some(peer)
        {
            return Err("Partner timer did not query the selected player".into());
        }
        let mut img = RgbaImage::new(475, 460);
        self.draw_partner_panel(&mut img);
        img.save(dir.join("synthetic-partner.png"))?;
        self.status.as_mut().unwrap().social.partners_loaded = false;
        let state = self.status.as_mut().unwrap();
        let item = state
            .items
            .iter_mut()
            .find(|i| i.kind == 480339 && i.slot == 0);
        let item = if let Some(i) = item {
            i
        } else {
            state.items.first_mut().ok_or("Missing preview item")?
        };
        if quality_effect(item.kind, 0).is_none() {
            item.kind = 480339;
        }
        item.raw[38] = 3;
        let item_id = item.identity;
        state.unlocking.insert(item_id, 20261220);
        let mut login = state.clone();
        login.social.partners_loaded = true;
        self.sync_market(&login);
        self.status = Some(login.clone());
        if self.social_ui.trial_page != Some(0) {
            return Err("Missing login review".into());
        }
        if !matches!(
            self.click_market_control(Action::BoothAgree)?,
            Command::Notice(_)
        ) {
            return Err("Accepted unreviewed rows".into());
        }
        self.click_market_control(Action::TrialCheck(true, peer))?;
        if !matches!(
            self.click_market_control(Action::BoothAgree)?,
            Command::Notice(_)
        ) {
            return Err("Accepted an unchecked unlock".into());
        }
        let mut img = RgbaImage::new(self.width, 768);
        self.prepare_slots(&img);
        let slot = self
            .slot_frames
            .iter()
            .find(|s| s.modal)
            .ok_or("Missing unlocking slot")?;
        if slot.frames.len() != 8 || slot.frames.iter().all(|f| *f == slot.frames[0]) {
            return Err("No unlocking quality animation".into());
        }
        self.draw_market_dialog(&mut img);
        img.save(dir.join("synthetic-trial.png"))?;
        let r = slot.rect;
        self.pointer([r[0] + 19., r[1] + 19.], viewport);
        if self.hover != Some(Action::UnlockItem(item_id)) {
            return Err("Wrong unlocking hover target".into());
        }
        let (tip, rect) = self
            .hover_tooltip(character)
            .ok_or("Missing unlocking tooltip")?;
        let [tx, ty] = self.tooltip_origin([tip.width(), tip.height()], rect);
        image::imageops::overlay(&mut img, &tip, i64::from(tx), i64::from(ty));
        img.save(dir.join("synthetic-trial-hover.png"))?;
        self.hover = hover;
        self.cursor = cursor;
        self.handle_social_action(Action::CancelUnlock(item_id));
        self.cancel_market_dialog();
        self.click_market_control(Action::TrialCheck(false, item_id))?;
        if !matches!(
            self.click_market_control(Action::BoothAgree)?,
            Command::None
        ) || self.social_ui.trial_page.is_some()
        {
            return Err("Could not finish trial review".into());
        }
        login.unlocking.clear();
        self.sync_market(&login);
        self.status = Some(login.clone());
        login.unlocking.insert(item_id, 20261221);
        self.sync_market(&login);
        if self.social_ui.trial_page.is_some() {
            return Err("In-session unlock reopened the login reminder".into());
        }
        let inspecting = self.inspect_mode;
        for expected in [!inspecting, inspecting] {
            if !matches!(self.click_market_control(Action::InspectEquipment)?, Command::ToggleInspect(enabled) if enabled == expected)
                || self.inspect_mode != expected
            {
                return Err("Inspection button did not toggle target selection".into());
            }
        }
        self.cursor = cursor;
        self.hover = hover;
        self.social_ui = original_ui;
        self.status = original;
        self.panel = original_panel;
        Ok(())
    }
}
