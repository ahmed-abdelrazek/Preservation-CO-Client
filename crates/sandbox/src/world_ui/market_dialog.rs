use super::{trade_panel::Buttons, *};
impl View {
    pub fn confirm_booth(&mut self, flag: u32) {
        self.social_ui.active_input = None;
        self.social_ui.opening_booth = Some(flag);
        self.revision = self.revision.wrapping_add(1);
    }
    pub(super) fn market_modal(&self) -> bool {
        let u = &self.social_ui;
        u.prompt.is_some()
            || u.lock_confirm.is_some()
            || u.removing_post.is_some()
            || u.promotion.is_some()
            || u.guide.confirm.is_some()
            || u.removing_contact.is_some()
            || u.confirming_donation.is_some()
            || u.locked_listing
            || u.opening_booth.is_some()
            || u.trial_page.is_some()
            || u.removing_partner.is_some()
            || u.buying.is_some()
            || u.booth_price_item.is_some()
            || u.hawking
    }
    pub(super) fn cancel_market_dialog(&mut self) {
        let u = &mut self.social_ui;
        if u.cancel_unlock.take().is_some()
            || u.removing_partner.take().is_some()
            || u.trial_page.is_some()
        {
            return;
        }
        u.prompt = None;
        u.digits.0.clear();
        u.lock_confirm = None;
        u.removing_post = None;
        u.promotion = None;
        u.guide.confirm = None;
        u.removing_contact = None;
        u.confirming_donation = None;
        u.locked_listing = false;
        u.opening_booth = None;

        u.hawking = false;
        u.buying = None;
        u.booth_price_item = None;
        u.booth_price_input.clear();
        u.active_input = None;
    }
    pub(super) fn market_agree(&mut self) -> Command {
        if let Some(kind) = self.social_ui.prompt {
            return self.accept_prompt(kind);
        }
        let u = &mut self.social_ui;
        if let Some(item) = u.lock_confirm.take() {
            self.revision = self.revision.wrapping_add(1);
            if self.panel == Some(Panel::ItemLock) && self.lock_item() == Some(&item) {
                return Command::ChangeLock(item);
            }
            return Command::Notice("The equipment has changed.".into());
        }
        if std::mem::take(&mut u.locked_listing) {
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        if let Some((request, _)) = u.guide.confirm.take() {
            self.revision = self.revision.wrapping_add(1);
            return Command::Guide(request);
        }
        if let Some(p) = u.promotion.take() {
            return Command::Promote(p);
        }
        if let Some((channel, index, name)) = u.removing_post.take() {
            if !self.status.as_ref().is_some_and(|s| {
                s.board.channel == channel
                    && s.board.index == index
                    && s.character.name == name
                    && s.board.rows.iter().any(|r| r.0 == name)
            }) {
                return Command::Notice("The board changed. Select your message again.".into());
            }
            return Command::Board {
                channel,
                index,
                action: 1,
                name,
            };
        }
        if let Some((id, enemy, name)) = u.removing_contact.take() {
            u.selected_friend = None;
            u.friend_info_open = false;
            return Command::FriendAction {
                identity: id,
                action: if enemy { 18 } else { 14 },
                name,
            };
        }
        if let Some(n) = u.confirming_donation.take() {
            u.donation.clear();
            return Command::Peerage(sandbox_net::nobility::Request::Donate(n));
        }
        if u.opening_booth.is_some() {
            return self.handle_social_action(Action::BoothOpen);
        }
        if let Some(identity) = u.removing_partner.take() {
            if let Some(p) = self
                .status
                .as_ref()
                .and_then(|s| s.social.partners.get(&identity))
            {
                return Command::TradeBuddyAction {
                    identity,
                    action: 4,
                    name: p.name.clone(),
                };
            }
            return Command::None;
        }
        if let Some((id, date)) = u.cancel_unlock.take() {
            return Command::CancelUnlock(id, date);
        }
        if u.trial_page.is_some() {
            if let Some(s) = &self.status
                && (s
                    .unlocking
                    .keys()
                    .any(|id| !u.checked_trials.contains(&(false, *id)))
                    || s.social.partners.values().any(|p| {
                        p.minutes_left > 0 && !u.checked_trials.contains(&(true, p.identity))
                    }))
            {
                return Command::Notice(
                    "Check or cancel every pending item and trial trade partner.".into(),
                );
            }
            u.trial_page = None;
            u.checked_trials.clear();
            return Command::None;
        }
        if let Some(i) = u.buying.take() {
            return Command::BuyListing(i);
        }
        if u.hawking {
            return self.handle_social_action(Action::BoothHawkSubmit);
        }
        self.handle_social_action(Action::BoothPriceConfirm)
    }
    fn market_origin(&self) -> [f32; 2] {
        [
            (self.width as f32 - 290.) * 0.5,
            (self.height as f32 - 110.) * 0.5,
        ]
    }
    pub(super) fn market_dialog_buttons(&self) -> Buttons {
        let u = &self.social_ui;
        if let Some(page) = u.trial_page
            && u.removing_partner.is_none()
            && u.cancel_unlock.is_none()
        {
            return self.trial_buttons(page);
        }
        let [x, y] = self.market_origin();
        let mut b = vec![
            (
                if u.opening_booth.is_some() {
                    Action::BoothOpen
                } else {
                    Action::BoothAgree
                },
                [x + 149., y + 72., 39., 22.],
                "Button150",
            ),
            (
                Action::BoothPriceCancel,
                [x + 219., y + 72., 39., 22.],
                "Button151",
            ),
        ];
        if u.prompt.is_some_and(prompt::Kind::input) {
            b.push((Action::PromptInput, [x + 12., y + 40., 262., 21.], ""));
        } else if u.booth_price_item.is_some() {
            for cp in [false, true] {
                b.push((
                    Action::BoothPriceMode(cp),
                    [x + if cp { 188. } else { 57. }, y + 41., 87., 21.],
                    "",
                ));
            }
        } else if u.hawking {
            b.push((Action::BoothHawkFocus, [x + 10., y + 40., 266., 21.], ""));
        }
        b
    }
    pub(super) fn draw_market_dialog(&self, image: &mut RgbaImage) {
        let u = &self.social_ui;
        if let Some(page) = u.trial_page {
            self.draw_trials(image, page);
            if !self.gpu_pointer {
                for slot in self.slot_frames.iter().filter(|s| s.modal) {
                    image::imageops::overlay(
                        image,
                        &slot.frames[0],
                        slot.rect[0] as i64,
                        slot.rect[1] as i64,
                    );
                }
            }
            if u.removing_partner.is_none() && u.cancel_unlock.is_none() {
                return;
            }
        }
        let [x, y] = self.market_origin();
        if u.lock_confirm.is_some() {
            super::social_panels::fill_rect(image, [x + 5., y + 5., 280., 100.], [16, 34, 45, 245]);
        }
        self.art(image, "Dialog15", 0, x as i64, y as i64);
        if let Some(item) = &u.lock_confirm {
            self.draw_lock_question(image, item, x, y);
            self.market_art(image, self.market_dialog_buttons());
            return;
        }
        if let Some(kind) = u.prompt {
            self.draw_prompt(image, kind, x, y);
            self.market_art(image, self.market_dialog_buttons());
            return;
        }
        let text = if u.locked_listing {
            let (first, second) = sandbox_net::booth::LOCK_WARNING.split_once(". ").unwrap();
            self.market_label(image, second, x + 10., y + 34., [255, 255, 40]);
            format!("{first}.")
        } else if let Some((_, text)) = &u.guide.confirm {
            text.clone()
        } else if let Some(p) = u.promotion {
            self.market_label(
                image,
                &format!("Move your message to position {}?", p.target()),
                x + 10.,
                y + 40.,
                [255; 3],
            );
            format!("Pay {} CPs for an urgent broadcast?", p.cost())
        } else if u.removing_post.is_some() {
            "Delete your message from this board?".into()
        } else if let Some((_, enemy, name)) = &u.removing_contact {
            let kind = if *enemy { "enemy" } else { "friend" };
            format!("Remove {name} from your {kind} list?")
        } else if let Some(n) = u.confirming_donation {
            self.market_label(
                image,
                &format!(
                    "If silver is short, you pay {} CPs.",
                    crate::currency::text(n / 50_000)
                ),
                x + 10.,
                y + 40.,
                [255; 3],
            );
            format!("Donate {} silver?", crate::currency::text(n))
        } else if u.opening_booth.is_some() {
            String::from("Set up a shop here?")
        } else if let Some((id, _)) = u.cancel_unlock {
            let name = self
                .status
                .as_ref()
                .and_then(|s| s.items.iter().find(|i| i.identity == id))
                .map(|i| self.catalog.name(i.kind).to_string())
                .unwrap_or_default();
            format!("Keep {name} locked?")
        } else if let Some(id) = u.removing_partner {
            let name = self
                .status
                .as_ref()
                .and_then(|s| s.social.partners.get(&id))
                .map_or("", |p| p.name.as_str());
            format!("Remove {name} as a trade partner?")
        } else if let Some(i) = &u.buying {
            let price = crate::currency::text(i.price);
            let currency = if i.is_emoney() { "CPs" } else { "silver" };
            self.market_label(
                image,
                &format!("{price} {currency}"),
                x + 12.,
                y + 42.,
                [255; 3],
            );
            format!("Buy {}?", self.catalog.name(i.item_type))
        } else if u.hawking {
            "Hawk".into()
        } else {
            "Only silver and CPs can be set as the price!".into()
        };
        self.market_label(image, &text, x + 10., y + 15., [255, 255, 40]);
        let buttons = self.market_dialog_buttons();
        for &(action, r, _) in &buttons {
            let value = match action {
                Action::BoothPriceMode(cp) => {
                    self.currency_icon(image, cp, r[0] - 44., r[1]);
                    if cp == u.booth_price_emoney {
                        format!("{}|", crate::currency::text(&u.booth_price_input))
                    } else {
                        String::new()
                    }
                }
                Action::BoothHawkFocus => u
                    .booth_hawk_input
                    .chars()
                    .rev()
                    .take(33)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .chain(std::iter::once('|'))
                    .collect(),
                _ => continue,
            };
            if u.hawking {
                social_panels::draw_panel_box(image, r, [33, 62, 79, 255], [7, 25, 36, 255]);
            } else {
                self.art(image, "Edit150", 0, r[0] as i64, r[1] as i64);
            }
            self.market_label(image, &value, r[0] + 3., r[1] + 3., [255; 3]);
        }
        self.market_art(image, buttons);
    }
    pub fn market_escape(&self) -> Option<Command> {
        if self.modal()
            || self.social_ui.comm.help.is_some()
            || self.social_ui.active_input.is_some()
            || self.carrying()
        {
            return None;
        }
        match self.panel {
            Some(Panel::Trade) => Some(Command::TradeAction {
                action: 2,
                param: 0,
            }),
            Some(Panel::Booth) if !self.vending() => Some(Command::BoothClose),
            _ => None,
        }
    }
}
