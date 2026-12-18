use super::{
    social_panels::SocialTextField,
    trade_panel::{Buttons, amount},
    *,
};
pub(super) const BOUNDS: [f32; 4] = [0., 70., 449., 262.];
impl View {
    pub(crate) fn vending(&self) -> bool {
        self.status.as_ref().is_some_and(|s| s.booth.own_booth)
    }
    pub(crate) fn reopen_booth(&mut self, id: u32) {
        if self.vending()
            && self.status.as_ref().is_some_and(|s| s.booth.booth_id == id)
            && !self.modal()
        {
            self.panel = Some(Panel::Booth);
            self.inventory = true;
            self.battle_power = false;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(super) fn booth_buttons(&self) -> Buttons {
        let Some(s) = &self.status else { return vec![] };
        let booth = &s.booth;
        let own = booth.own_booth;
        let rect = |id| self.market_rect(&format!("{}-{id}", if own { 233 } else { 234 }), 70.);
        let mut b = vec![
            (Action::MarketBackground, BOUNDS, ""),
            (
                if own {
                    Action::BoothHide
                } else {
                    Action::BoothClose
                },
                rect(if own { 1286 } else { 1605 }),
                "Button5",
            ),
            (
                if own {
                    Action::BoothHide
                } else {
                    Action::BoothClose
                },
                rect(if own { 1287 } else { 1606 }),
                "Button3",
            ),
            (Action::Help, rect(1667), "Button4"),
            (
                Action::BoothScroll(-1),
                rect(if own { 1288 } else { 1603 }),
                "Button173",
            ),
            (
                Action::BoothScroll(1),
                rect(if own { 1289 } else { 1604 }),
                "Button174",
            ),
        ];
        if own {
            b.push((Action::BoothHawk, rect(1291), "Button343"));
        }
        for (i, item) in booth
            .items
            .iter()
            .skip(self.social_ui.booth_page * 6)
            .take(6)
            .enumerate()
        {
            b.push((
                Action::BoothListing(item.item_id),
                rect(if own { 1304 + i } else { 1607 + i }),
                "",
            ));
            b.push(if own {
                (
                    Action::BoothRemove(item.item_id),
                    rect([1558, 1560, 1119, 1121, 1123, 1125][i]),
                    "Button341",
                )
            } else {
                (Action::BoothBuy(item.item_id), rect(1597 + i), "Button350")
            });
        }
        b
    }
    pub(super) fn booth_slots(&self) -> Vec<([f32; 4], sandbox_net::packet::ItemInfo)> {
        if self.panel != Some(Panel::Booth) {
            return Vec::new();
        }
        let Some(s) = &self.status else {
            return Vec::new();
        };
        self.booth_buttons()
            .into_iter()
            .filter_map(|(action, rect, _)| {
                let Action::BoothListing(id) = action else {
                    return None;
                };
                let item = s.booth.items.iter().find(|item| item.item_id == id)?;
                Some((rect, item.preview()))
            })
            .collect()
    }
    pub(super) fn draw_booth_panel(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else { return };
        self.art(image, "Dialog34", 0, 0, 70);
        self.market_art(image, self.booth_buttons());
        for (i, item) in s
            .booth
            .items
            .iter()
            .skip(self.social_ui.booth_page * 6)
            .take(6)
            .enumerate()
        {
            let [x, y, ..] = self.market_rect(&format!("233-{}", 1310 + i), 70.);
            self.market_label(image, &amount(item.price), x, y + 1., [255; 3]);
            self.currency_icon(image, item.is_emoney(), x - 46., y - 2.);
        }
    }
    pub(super) fn currency_icon(&self, image: &mut RgbaImage, cp: bool, x: f32, y: f32) {
        if let Some(bg) = self.art.get("Dialog14").and_then(|v| v.first()) {
            let crop = image::imageops::crop_imm(bg, 171, if cp { 101 } else { 77 }, 40, 19);
            image::imageops::overlay(image, &*crop, x as i64, y as i64);
        }
    }
    pub(super) fn price_item(&mut self, id: u32) -> Command {
        if !self.status.as_ref().is_some_and(|s| {
            s.booth.own_booth
                && s.booth.open
                && !s.booth.items.iter().any(|i| i.item_id == id)
                && s.items.iter().any(|i| i.identity == id && i.slot == 0)
        }) {
            return Command::None;
        }
        if self
            .status
            .as_ref()
            .is_some_and(|s| s.items.iter().any(|i| i.identity == id && i.locked()))
        {
            self.social_ui.locked_listing = true;
            self.social_ui.active_input = None;
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        self.social_ui.booth_price_item = Some(id);
        self.social_ui.booth_price_emoney = false;
        self.social_ui.booth_price_input.clear();
        self.social_ui.active_input = Some(SocialTextField::BoothPrice);
        self.revision = self.revision.wrapping_add(1);
        Command::None
    }
    pub(super) fn sync_market(&mut self, s: &sandbox_net::state::Snapshot) {
        let old = self.status.as_ref();
        let trading = old.is_some_and(|o| o.trade.open);
        let vending = old.is_some_and(|o| o.booth.open);
        if old.is_some_and(|o| o.pending_prompt != s.pending_prompt)
            && matches!(
                self.pressed,
                Some(Action::PromptAccept | Action::PromptDecline)
            )
        {
            self.pressed = None;
        }
        if old.is_some_and(|o| o.trade != s.trade)
            && matches!(
                self.pressed,
                Some(Action::TradeAccept | Action::TradeConfirm)
            )
        {
            self.pressed = None;
        }
        let ui = &mut self.social_ui;
        // Only the initial 2046/8 list completion can open the login review.
        let login_review = s.social.partners_loaded
            && old.is_none_or(|o| {
                o.character.identity != s.character.identity || !o.social.partners_loaded
            });
        if login_review
            && (!s.unlocking.is_empty() || s.social.partners.values().any(|p| p.minutes_left > 0))
            && ui.trial_page.is_none()
        {
            ui.trial_page = Some(0);
            ui.unlock_page = 0;
            ui.checked_trials.clear();
        }
        if trading != s.trade.open || old.is_some_and(|o| o.trade.partner_id != s.trade.partner_id)
        {
            ui.rows = [0; 2];
            ui.trade_silver_input.clear();
            ui.trade_emoney_input.clear();
            if s.trade.open {
                self.panel = Some(Panel::Trade);
                self.inventory = true;
                self.battle_power = false;
            } else if self.panel == Some(Panel::Trade) {
                self.panel = None;
            }
            ui.active_input = None;
        }
        for (field, amount, input) in [
            (
                SocialTextField::TradeSilver,
                s.trade.own_silver,
                &mut ui.trade_silver_input,
            ),
            (
                SocialTextField::TradeEmoney,
                s.trade.own_emoney,
                &mut ui.trade_emoney_input,
            ),
        ] {
            if amount != 0 || s.trade.own_accepted {
                input.clear();
                if ui.active_input == Some(field) {
                    ui.active_input = None;
                }
            }
        }
        if s.booth.own_booth
            && let Some(old) = old
            && old.booth.booth_id == s.booth.booth_id
            && old.booth.items != s.booth.items
        {
            let last = s.booth.items.len().saturating_sub(1) / 6;
            ui.booth_page = if old.booth.items.len() < s.booth.items.len() {
                last
            } else {
                ui.booth_page.min(last)
            };
        }
        if vending != s.booth.open || old.is_some_and(|o| o.booth.booth_id != s.booth.booth_id) {
            ui.opening_booth = None;
            ui.locked_listing = false;
            ui.booth_page = 0;
            ui.buying = None;
            ui.hawking = false;
            ui.booth_price_item = None;
            ui.booth_hawk_input.clear();
            ui.active_input = None;
            if s.booth.open {
                self.panel = Some(Panel::Booth);
                self.inventory = true;
                self.battle_power = false;
            } else if self.panel == Some(Panel::Booth) {
                self.panel = None;
            }
        }
        if ui.power_target != s.inspected_equipment.as_ref().map(|p| p.target) {
            ui.power_target = None;
        }
        if s.inspected_equipment.is_some() && old.is_none_or(|o| o.inspected_equipment.is_none()) {
            self.inventory = false;
            ui.whisper_minimized = ui.comm.peer.is_some();
        }
        if ui
            .buying
            .as_ref()
            .is_some_and(|i| !s.booth.items.contains(i))
        {
            ui.buying = None;
        }
        if let Some(page) = ui.trial_page {
            let n = s
                .social
                .partners
                .values()
                .filter(|p| p.minutes_left > 0)
                .count();
            ui.checked_trials.retain(|(partner, id)| {
                if *partner {
                    s.social
                        .partners
                        .get(id)
                        .is_some_and(|p| p.minutes_left > 0)
                } else {
                    s.unlocking.contains_key(id)
                }
            });
            ui.unlock_page = ui.unlock_page.min(s.unlocking.len().saturating_sub(1) / 9);
            ui.trial_page =
                (n > 0 || !s.unlocking.is_empty()).then_some(page.min(n.saturating_sub(1) / 9));
            if ui
                .cancel_unlock
                .is_some_and(|(id, date)| s.unlocking.get(&id) != Some(&date))
            {
                ui.cancel_unlock = None;
            }
            if ui.removing_partner.is_some_and(|id| {
                s.social
                    .partners
                    .get(&id)
                    .is_none_or(|p| p.minutes_left == 0)
            }) {
                ui.removing_partner = None;
            }
        }
        if ui.friend_tab == 3
            && ui
                .selected_friend
                .is_some_and(|id| !s.social.partners.contains_key(&id))
        {
            ui.selected_friend = None;
            ui.friend_info_open = false;
        }
        ui.booth_page = ui.booth_page.min(s.booth.items.len().saturating_sub(1) / 6);
        for (row, count) in ui
            .rows
            .iter_mut()
            .zip([s.trade.partner_items.len(), s.trade.own_items.len()])
        {
            *row = (*row).min(count.div_ceil(3).saturating_sub(2));
        }
    }
}
