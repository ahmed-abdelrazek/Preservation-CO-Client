use super::*;
pub(super) const BOUNDS: [f32; 4] = [0., 65., 335., 296.];
pub(super) type Buttons = Vec<(Action, [f32; 4], &'static str)>;
pub(super) fn amount(value: u32) -> String {
    if value == 0 {
        String::new()
    } else {
        crate::currency::text(value)
    }
}
impl View {
    pub(super) fn market_contains(&self, p: [f32; 2]) -> bool {
        match self.panel {
            Some(Panel::Guild) => self.guild_buttons().iter().any(|(_, r, _)| inside(p, *r)),
            Some(Panel::Furniture) => inside(p, self.furniture_rect()),
            Some(Panel::ItemLock) => inside(p, self.lock_rect()),
            Some(Panel::MentorRewards) => {
                self.reward_buttons().iter().any(|(_, r, _)| inside(p, *r))
            }
            Some(Panel::Friends) if self.social_ui.friend_tab == 1 => {
                self.guide_buttons().iter().any(|(_, r, _)| inside(p, *r))
            }
            Some(Panel::Team) => self.team_buttons().iter().any(|(_, r, _)| inside(p, *r)),
            Some(Panel::Contribution) => inside(p, self.contribution_rect()),
            Some(Panel::Trade) => inside(p, BOUNDS),
            Some(Panel::Booth) => inside(p, booth_panel::BOUNDS),
            Some(Panel::Friends) if self.social_ui.friend_tab == 3 => {
                inside(p, [0., 65., 205., 374.])
                    || self.social_ui.friend_info_open && inside(p, [240., 65., 190., 345.])
            }
            Some(Panel::Friends) => {
                inside(p, [0., 65., 205., 374.])
                    || self.selected_contact().is_some() && inside(p, [201., 54., 148., 324.])
            }
            _ => false,
        }
    }
    pub(super) fn market_rect(&self, key: &str, y: f32) -> [f32; 4] {
        let mut r = self.rect(key);
        r[1] += y;
        r
    }
    pub(super) fn market_label(
        &self,
        image: &mut RgbaImage,
        text: &str,
        x: f32,
        y: f32,
        color: [u8; 3],
    ) {
        crate::labels::write_sized(image, &self.font, text, [x, y], 12., color);
    }
    pub(super) fn market_art(&self, image: &mut RgbaImage, buttons: Buttons) {
        for (a, r, k) in buttons {
            if !k.is_empty() {
                self.art(
                    image,
                    k,
                    usize::from(self.pressed == Some(a)),
                    r[0] as i64,
                    r[1] as i64,
                );
                if a == Action::TradeConfirm {
                    // Keep the frame and replace the baked-in OK label with the funds action.
                    let (x, y) = (r[0] as u32, r[1] as u32);
                    if x + 62 <= image.width() && y + 20 <= image.height() {
                        for row in y + 4..y + 17 {
                            let fill = *image.get_pixel(x + 10, row);
                            for col in x + 8..x + 54 {
                                image.put_pixel(col, row, fill);
                            }
                        }
                        self.market_label(image, "Confirm", r[0] + 8., r[1] + 3., [255, 223, 170]);
                    }
                }
            }
        }
    }
    pub(super) fn market_buttons(&self) -> Buttons {
        if self.panel == Some(Panel::Booth) {
            return self.booth_buttons();
        }
        let Some(s) = &self.status else { return vec![] };
        let t = &s.trade;
        let mut b = vec![(Action::MarketBackground, BOUNDS, "")];
        for (a, id, k) in [
            (Action::TradeClose, 1138, "Button5"),
            (Action::TradeClose, 1571, "Button3"),
            (Action::Help, 1667, "Button4"),
            (Action::TradeAccept, 1139, "Button8"),
            (Action::TradeConfirm, 1145, "Button555"),
            (Action::TradeScroll(false, -1), 1385, "Button173"),
            (Action::TradeScroll(false, 1), 1386, "Button174"),
            (Action::TradeScroll(true, -1), 1387, "Button173"),
            (Action::TradeScroll(true, 1), 1572, "Button174"),
            (Action::TradeSilverFocus, 1570, ""),
            (Action::TradeEmoneyFocus, 1573, ""),
        ] {
            b.push((a, self.market_rect(&format!("137-{id}"), 65.), k));
        }
        for own in [false, true] {
            let first = self.social_ui.rows[usize::from(own)] * 3;
            let [x, y, ..] = self.market_rect(if own { "137-1141" } else { "137-1140" }, 65.);
            for i in 0..6 {
                let id = if own {
                    t.own_items.get(first + i).copied()
                } else {
                    t.partner_items.get(first + i).map(|i| i.identity)
                };
                if let Some(id) = id {
                    b.push((
                        Action::TradeItem(own, id),
                        [x + (i % 3) as f32 * 43., y + (i / 3) as f32 * 43., 40., 40.],
                        "",
                    ));
                }
            }
        }
        b
    }
    pub(super) fn trade_item(&self, own: bool, id: u32) -> Option<&sandbox_net::packet::ItemInfo> {
        let s = self.status.as_ref()?;
        (if own {
            &s.items
        } else {
            &s.trade.partner_items
        })
        .iter()
        .find(|i| i.identity == id)
    }
    pub(super) fn draw_trade_panel(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else { return };
        let t = &s.trade;
        self.art(image, "Dialog14", 0, 0, 65);
        let b = self.market_buttons();

        self.market_art(image, b);
        self.market_label(image, &t.partner_name, 20., 93., [255; 3]);
        if t.level > 0 {
            self.market_label(
                image,
                &format!("Lvl:{}", t.level),
                156.,
                93.,
                [255, 255, 80],
            );
        }
        if let Some(p) = s.social.partners.get(&t.partner_id) {
            self.art(image, Self::partner_icon(p), 0, 230, 89);
        }
        self.draw_small_rank(
            image,
            t.partner_rank,
            matches!(t.partner_look % 10000, 2001 | 2002),
            228,
            114,
        );
        if t.partner_accepted {
            self.art(image, "Button8", 0, 186, 189);
        }
        for (id, n, input) in [
            (1142, t.partner_silver, ""),
            (1150, t.partner_emoney, ""),
            (
                1570,
                t.own_silver,
                self.social_ui.trade_silver_input.as_str(),
            ),
            (
                1573,
                t.own_emoney,
                self.social_ui.trade_emoney_input.as_str(),
            ),
        ] {
            let [x, y, ..] = self.market_rect(&format!("137-{id}"), 65.);
            let mut value = if n == 0 && !input.is_empty() {
                input
                    .parse()
                    .map(amount)
                    .unwrap_or_else(|_| input.to_owned())
            } else {
                amount(n)
            };
            if matches!(
                (id, self.social_ui.active_input),
                (1570, Some(social_panels::SocialTextField::TradeSilver))
                    | (1573, Some(social_panels::SocialTextField::TradeEmoney))
            ) {
                value.push('|');
            }
            self.market_label(
                image,
                &value,
                x + 3.,
                y + 2.,
                if n > 0 { [255, 240, 130] } else { [255; 3] },
            );
        }
        if t.own_accepted {
            self.market_label(image, "OK", 270., 302., [100, 255, 100]);
        }
    }
}
