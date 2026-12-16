use super::{trade_panel::Buttons, *};
use sandbox_net::friends::FriendEntry;
const PAGE: usize = 17;
impl View {
    pub(super) fn contact(&self, id: u32) -> Option<&FriendEntry> {
        let list = &self.status.as_ref()?.social;
        match self.social_ui.friend_tab {
            0 => list.friends.get(&id),
            2 => list.enemies.get(&id),
            _ => None,
        }
    }
    pub(super) fn selected_contact(&self) -> Option<&FriendEntry> {
        if !self.social_ui.friend_info_open {
            return None;
        }
        self.contact(self.social_ui.selected_friend?)
    }
    fn contacts(&self) -> Vec<(u32, &str, bool)> {
        let Some(s) = &self.status else { return vec![] };
        let list = &s.social;

        let entries = if self.social_ui.friend_tab == 2 {
            &list.enemies
        } else {
            &list.friends
        };
        entries
            .values()
            .map(|p| (p.identity, p.name.as_str(), p.online))
            .collect()
    }
    pub(super) fn contact_page(&self) -> usize {
        self.social_ui
            .contact_page
            .min(self.contacts().len().saturating_sub(1) / PAGE)
    }
    pub(super) fn contact_buttons(&self) -> Buttons {
        let tab = self.social_ui.friend_tab;
        let mut b = vec![
            (Action::MarketBackground, [0., 65., 205., 374.], ""),
            (Action::Close, [175., 75., 16., 15.], "Button5"),
            (Action::Help, [155., 75., 14., 15.], "Public_HelpSignBtn"),
            (Action::FriendTab(3), [140., 405., 42., 21.], "Btn-Business"),
        ];
        if tab == 0 {
            b.push((Action::FriendAdd, [70., 373., 63., 21.], "Button170"));
            b.push((Action::FriendTab(1), [20., 405., 42., 21.], "btn-teacher"));
        } else {
            b.push((Action::FriendTab(0), [20., 405., 42., 21.], "btn-friend"));
        }
        if tab == 2 {
            b.push((Action::FriendTab(1), [80., 405., 42., 21.], "btn-teacher"));
        } else {
            b.push((Action::FriendTab(2), [80., 405., 42., 21.], "btn-Enemy"));
        }
        let rows = self.contacts();
        let page = self.contact_page();
        if page > 0 {
            b.push((
                Action::ContactPage(false),
                [173., 105., 18., 18.],
                "Button173",
            ));
        }
        if (page + 1) * PAGE < rows.len() {
            b.push((
                Action::ContactPage(true),
                [173., 336., 18., 18.],
                "Button174",
            ));
        }
        for (i, (id, _, _)) in rows.into_iter().skip(page * PAGE).take(PAGE).enumerate() {
            b.push((
                Action::FriendRow(id),
                [22., 105. + 14. * i as f32, 150., 14.],
                "",
            ));
        }
        if let Some(p) = self.selected_contact() {
            b.extend([
                (Action::MarketBackground, [201., 54., 148., 324.], ""),
                (Action::CloseFriendInfo, [320., 76., 16., 16.], "Button5"),
                (Action::FriendWhisper(p.identity), [239., 94., 60., 60.], ""),
                (
                    Action::FriendDelete(p.identity),
                    [237., 318., 63., 21.],
                    "Button250",
                ),
                (
                    Action::CheckContact(p.identity),
                    [237., 346., 63., 21.],
                    "hotkeysee",
                ),
            ]);
        }
        b
    }
    pub(super) fn draw_friends_panel(&self, image: &mut RgbaImage) {
        let enemy = self.social_ui.friend_tab == 2;
        self.art(image, "GeneralBG", 0, 0, 65);
        {
            self.art(
                image,
                if enemy { "DialogEnemy" } else { "DialogFriend" },
                0,
                70,
                75,
            );
        }
        for (i, (id, name, online)) in self
            .contacts()
            .into_iter()
            .skip(self.contact_page() * PAGE)
            .take(PAGE)
            .enumerate()
        {
            let y = 105. + 14. * i as f32;
            if self.social_ui.selected_friend == Some(id) {
                social_panels::fill_rect(image, [22., y, 150., 14.], [0, 0, 104, 255]);
            }
            self.market_label(
                image,
                name,
                22.,
                y,
                if online { [255; 3] } else { [255, 40, 40] },
            );
        }
        if let Some(p) = self.selected_contact() {
            self.draw_contact(image, p, enemy);
        }
        self.market_art(image, self.contact_buttons());
    }
    fn draw_contact(&self, image: &mut RgbaImage, p: &FriendEntry, enemy: bool) {
        let Some(s) = &self.status else { return };
        self.art(
            image,
            if enemy { "Dialog47" } else { "Dialog25" },
            0,
            201,
            54,
        );
        let profile = s
            .social
            .whisper_profiles
            .get(&p.name.to_ascii_lowercase())
            .filter(|v| v.identity == p.identity);
        let info = s
            .social
            .info_cache
            .get(&p.identity)
            .filter(|i| i.is_enemy == enemy);
        let label =
            |image: &mut RgbaImage, t: &str, x, y| self.market_label(image, t, x, y, [255; 3]);
        label(image, &p.name, 224., 171.);
        if let Some(t) = s.social.partners.get(&p.identity) {
            self.art(image, Self::partner_icon(t), 0, 299, 96);
        }
        let rank = profile
            .map(|v| (v.rank as u32, v.gender as u32))
            .or_else(|| p.rank.map(|r| (r, p.gender)));
        if let Some((rank, gender)) = rank {
            let title = match rank {
                1 => "Guard",
                3 => "Nobility",
                5 => "Uncle",
                7 => "Marquis",
                9 => "Father",
                12 if gender == 1 => "Infante",
                12 => "Infanta",
                _ => "White",
            };
            self.art(image, &format!("nob_{title}32"), 0, 299, 125);
        }
        if !p.online {
            return;
        }
        self.draw_private_portrait(image, info.map_or(p.lookface, |i| i.lookface), 239, 94);
        if let Some(i) = info {
            label(image, &i.mate, 224., 190.);
            label(image, &i.level.to_string(), 274., 209.);
            label(
                image,
                self.professions
                    .get(&i.profession)
                    .map_or("", String::as_str),
                259.,
                231.,
            );
            label(image, &i.pk_points.to_string(), 283., 254.);
            if i.guild_id != 0 {
                if let Some(name) = s
                    .social
                    .guild_names
                    .get(&i.guild_id)
                    .map(String::as_str)
                    .or_else(|| profile.map(|v| v.guild.as_str()).filter(|n| !n.is_empty()))
                    .or_else(|| {
                        s.guild
                            .as_ref()
                            .filter(|g| g.identity == i.guild_id)
                            .and_then(|g| g.name.as_deref())
                    })
                {
                    label(image, name, 224., 269.);
                }
                label(
                    image,
                    &sandbox_net::guild::Guild::rank_name(i.guild_rank),
                    224.,
                    290.,
                );
            }
        }
    }
}
