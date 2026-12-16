use super::{trade_panel::Buttons, *};
use sandbox_net::friends::TradePartner;
impl View {
    pub(super) fn partner_icon(p: &TradePartner) -> &'static str {
        if !p.online {
            "businesskaocha3"
        } else if p.minutes_left > 0 {
            "businesskaocha1"
        } else {
            "businesskaocha2"
        }
    }
    pub(super) fn partner_buttons(&self) -> Buttons {
        let mut b = vec![
            (Action::MarketBackground, [0., 65., 205., 374.], ""),
            (Action::Close, [175., 77., 15., 14.], "Button5"),
            (
                Action::FriendAdd,
                [30., 375., 88., 20.],
                "Btn-AddBusinesser",
            ),
            (Action::Help, [131., 375., 44., 20.], "Button4"),
            (Action::FriendTab(0), [20., 406., 42., 21.], "btn-friend"),
            (Action::FriendTab(2), [80., 406., 42., 21.], "btn-Enemy"),
            (Action::FriendTab(1), [140., 406., 42., 21.], "btn-teacher"),
        ];
        if let Some(s) = &self.status {
            for (i, p) in s.social.partners.values().enumerate() {
                let y = 107. + i as f32 * 13.;
                b.push((Action::FriendRow(p.identity), [19., y, 166., 13.], ""));
                b.push((Action::PartnerTimer(p.identity), [139., y, 23., 13.], ""));
            }
            if self.social_ui.friend_info_open
                && let Some(id) = self.social_ui.selected_friend
                && s.social.partners.contains_key(&id)
            {
                b.extend([
                    (Action::MarketBackground, [240., 65., 190., 345.], ""),
                    (Action::CloseFriendInfo, [400., 77., 15., 14.], "Button5"),
                    (
                        Action::PartnerDelete(id),
                        [300., 375., 62., 20.],
                        "Button250",
                    ),
                ]);
            }
        }
        b
    }
    pub(super) fn draw_partner_panel(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else {
            return;
        };
        self.art(image, "GeneralBG", 0, 0, 65);
        self.art(image, "Dialogbusiness-shuxing", 0, 50, 74);
        for (i, p) in s.social.partners.values().enumerate() {
            let y = 107. + i as f32 * 13.;
            if self.social_ui.selected_friend == Some(p.identity) {
                social_panels::fill_rect(image, [19., y, 166., 13.], [0, 0, 101, 255]);
                if self.social_ui.friend_info_open {
                    self.art(image, "GeneralShuxingBG1", 0, 240, 65);
                    self.art(image, "Dialogbusiness-shuxing", 0, 277, 74);
                    self.draw_private_portrait(image, self.partner_face(p), 301, 94);
                    self.market_label(image, &p.name, 262., 171., [255; 3]);
                    if let Some(info) = s.social.info_cache.get(&p.identity) {
                        for (j, v) in [
                            info.level.to_string(),
                            info.profession.to_string(),
                            info.pk_points.to_string(),
                        ]
                        .iter()
                        .enumerate()
                        {
                            self.market_label(image, v, 332., 207. + 22. * j as f32, [255; 3]);
                        }
                    }
                }
            }
            self.market_label(
                image,
                &p.name,
                20.,
                y,
                if p.online { [255; 3] } else { [160; 3] },
            );
            if let Some(icon) = self
                .art
                .get(Self::partner_icon(p))
                .and_then(|frames| frames.first())
            {
                let small =
                    image::imageops::resize(icon, 18, 18, image::imageops::FilterType::Lanczos3);
                image::imageops::overlay(image, &small, 139, y as i64 - 2);
            }
        }
        self.market_art(image, self.partner_buttons());
    }
    pub(super) fn trials(&self) -> Vec<&TradePartner> {
        self.status
            .iter()
            .flat_map(|s| s.social.partners.values())
            .filter(|p| p.minutes_left > 0)
            .collect()
    }
    fn partner_face(&self, p: &TradePartner) -> u32 {
        if p.lookface >= 10000 {
            p.lookface
        } else {
            self.peer_look(&p.name)
        }
    }
    fn trial_origin(&self) -> [f32; 2] {
        [
            (self.width as f32 - 418.) * 0.5,
            (self.height as f32 - 492.) * 0.5,
        ]
    }
    pub(super) fn trial_buttons(&self, page: usize) -> Buttons {
        let [x, y] = self.trial_origin();
        let mut b = vec![
            (
                Action::BoothAgree,
                [x + 176., y + 448., 62., 20.],
                "Button8",
            ),
            (
                Action::TrialPage(-1),
                [x + 259., y + 426., 26., 20.],
                "Public_LeftBtn",
            ),
            (
                Action::TrialPage(1),
                [x + 320., y + 426., 26., 20.],
                "Public_RightBtn",
            ),
        ];
        b.push((
            Action::UnlockPage(-1),
            [x + 78., y + 426., 26., 20.],
            "Public_LeftBtn",
        ));
        b.push((
            Action::UnlockPage(1),
            [x + 139., y + 426., 26., 20.],
            "Public_RightBtn",
        ));
        if let Some(s) = &self.status {
            for (i, &id) in s
                .unlocking
                .keys()
                .skip(self.social_ui.unlock_page * 9)
                .take(9)
                .enumerate()
            {
                let row = y + i as f32 * 38.;
                b.push((Action::UnlockItem(id), [x + 40., row + 80., 34., 34.], ""));
                b.push((
                    Action::TrialCheck(false, id),
                    [x + 24., row + 91., 15., 15.],
                    "",
                ));
                b.push((
                    Action::CancelUnlock(id),
                    [x + 167., row + 86., 39., 22.],
                    "Button151",
                ));
            }
        }
        for (i, p) in self.trials().into_iter().skip(page * 9).take(9).enumerate() {
            b.push((
                Action::TrialCheck(true, p.identity),
                [x + 210., y + 91. + i as f32 * 38., 15., 15.],
                "",
            ));
            b.push((
                Action::PartnerDelete(p.identity),
                [x + 353., y + 87. + i as f32 * 38., 39., 22.],
                "Button151",
            ));
        }
        b
    }
    pub(super) fn draw_trials(&self, image: &mut RgbaImage, page: usize) {
        let [x, y] = self.trial_origin();
        self.art(image, "RegisterBG", 0, x as i64, y as i64);
        for (text, dx, dy, color) in [
            ("Confirmation", 178., 19., [90, 192, 210]),
            ("Unlocking Item", 69., 51., [38, 5, 99]),
            ("Trial Trade Partner", 242., 51., [38, 5, 99]),
        ] {
            crate::labels::write_sized(image, &self.font, text, [x + dx, y + dy], 14., color);
        }
        let buttons = self.trial_buttons(page);
        for (a, r, _) in &buttons {
            if let Action::TrialCheck(partner, id) = *a {
                let checked = self.social_ui.checked_trials.contains(&(partner, id));
                self.art(image, "Collude", 0, r[0] as i64, r[1] as i64);
                if checked {
                    self.art(image, "Collude", 1, r[0] as i64, r[1] as i64);
                }
                if !partner
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|it| it.identity == id))
                {
                    self.art(image, "ItemBG", 0, x as i64 + 39, r[1] as i64 - 12);

                    let name = self
                        .catalog
                        .name(item.kind)
                        .chars()
                        .take(13)
                        .collect::<String>();
                    self.market_label(image, &name, x + 78., r[1] - 2., [95, 0, 0]);
                }
            }
        }
        for (i, p) in self.trials().into_iter().skip(page * 9).take(9).enumerate() {
            self.art(
                image,
                "HeadBG",
                0,
                x as i64 + 224,
                y as i64 + 78 + i as i64 * 38,
            );
            let look = self.partner_face(p);
            if look >= 10000 {
                self.art(
                    image,
                    &format!("Face{}_bmp", (look / 10000) % 1000),
                    1,
                    x as i64 + 226,
                    y as i64 + 80 + i as i64 * 38,
                );
            }
            self.market_label(
                image,
                &p.name,
                x + 265.,
                y + 89. + i as f32 * 38.,
                [95, 0, 0],
            );
        }
        self.market_art(image, buttons);
    }
}
