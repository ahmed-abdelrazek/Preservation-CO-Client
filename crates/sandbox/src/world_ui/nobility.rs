use super::{social_panels::SocialTextField, trade_panel::Buttons, *};
use sandbox_net::nobility::{MINIMUM, RANKS, Request};

impl View {
    pub(super) fn rank_art(rank: u32, female: bool) -> Option<&'static str> {
        Some(match rank {
            12 if female => "Infanta",
            12 => "Infante",
            9 => "Father",
            7 => "Marquis",
            5 => "Uncle",
            3 => "Nobility",
            1 => "Guard",
            _ => return None,
        })
    }

    pub(super) fn equip_rank_art(rank: u32, female: bool) -> &'static str {
        Self::rank_art(rank, female).unwrap_or("White")
    }

    pub(super) fn draw_noble_equipment(&self, image: &mut RgbaImage, rank: u32, female: bool) {
        let name = Self::equip_rank_art(rank, female);
        self.art(image, &format!("nob_{name}64"), 0, 45, 145);
        self.art(image, &format!("nob_{name}Font64"), 0, 92, 124);
    }

    pub(super) fn draw_noble_badge(
        &self,
        image: &mut RgbaImage,
        rank: u32,
        female: bool,
        x: i64,
        y: i64,
    ) {
        let Some(name) = Self::rank_art(rank, female) else {
            return;
        };
        self.art(image, &format!("nob_{name}64"), 0, x, y);
    }
    pub(super) fn draw_small_rank(
        &self,
        image: &mut RgbaImage,
        rank: u32,
        female: bool,
        x: i64,
        y: i64,
    ) {
        let Some(key) = Self::rank_art(rank, female) else {
            return;
        };
        if let Some(im) = self
            .art
            .get(&format!("nob_{key}32"))
            .and_then(|a| a.first())
        {
            let small = image::imageops::resize(im, 24, 24, image::imageops::FilterType::Lanczos3);
            image::imageops::overlay(image, &small, x, y);
        }
        self.art(image, &format!("nob_{key}Font32"), 0, x + 25, y - 4);
    }
    pub(super) fn contribution_rect(&self) -> [f32; 4] {
        [
            (self.width.saturating_sub(448) / 2) as f32,
            (self.height.saturating_sub(510) / 2) as f32,
            448.,
            510.,
        ]
    }
    pub(super) fn contribution_buttons(&self) -> Buttons {
        let [x, y, ..] = self.contribution_rect();
        let mut b = vec![(Action::MarketBackground, self.contribution_rect(), "")];
        let female = self
            .status
            .as_ref()
            .is_some_and(|s| matches!(s.character.lookface % 10000, 2001 | 2002));
        for (id, k) in [
            (1621, "checont_help"),
            (1692, "checont_close"),
            (1607, "checont_closeBtn"),
            (1602, ""),
            (1603, "checont_contribute"),
            (
                1604,
                if female {
                    "checont_infanta"
                } else {
                    "checont_infante"
                },
            ),
            (1605, "checont_shirefather"),
            (1606, "checont_shiremarquis"),
            (1575, "checont_shireuncle"),
            (1574, "checont_shirechev"),
            (1573, "checont_shireguard"),
            (1531, "checont_leftarrow"),
            (1532, "checont_rightarrow"),
        ] {
            if let Some(s) = &self.status {
                let r = &s.social.contribution;
                if id == 1531 && r.page == 0 || id == 1532 && r.page + 1 >= r.pages {
                    continue;
                }
            }
            let mut rect = self.rect(&format!("309-{id}"));
            rect[0] += x;
            rect[1] += y;
            if id == 1602 {
                rect[2] = 105.;
            }
            b.push((Action::Contribution(id), rect, k));
        }
        b
    }
    pub(super) fn contribution_action(&mut self, id: u16) -> Command {
        self.revision = self.revision.wrapping_add(1);
        let Some(s) = &self.status else {
            return Command::None;
        };
        let r = &s.social.contribution;
        match id {
            1621 => return self.show_help(54),
            1692 | 1607 => self.panel = None,
            1531 if r.page > 0 => return Command::Peerage(Request::Page(r.page - 1)),
            1532 if r.page + 1 < r.pages => return Command::Peerage(Request::Page(r.page + 1)),
            1602 => self.social_ui.active_input = Some(SocialTextField::Donation),
            1603 => {
                let Ok(n) = self.social_ui.donation.parse::<u32>() else {
                    return Command::Notice("Enter a donation in silver.".into());
                };
                if n < MINIMUM {
                    return Command::Notice("You need to donate at least 3,000,000 silver.".into());
                }
                self.social_ui.confirming_donation = Some(n);
            }
            _ => {
                if let Some(i) = [1604, 1605, 1606, 1575, 1574, 1573]
                    .iter()
                    .position(|&v| v == id)
                {
                    let rank = RANKS[i];
                    if s.nobility.as_ref().is_some_and(|p| p.bonus >= rank) {
                        return Command::Notice("You already hold this rank or higher.".into());
                    }
                    return Command::Peerage(Request::Minimum(rank));
                }
            }
        }
        Command::None
    }
    pub(super) fn draw_contribution(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else { return };
        let [x, y, ..] = self.contribution_rect();
        self.art(image, "checont_exploitbead", 0, x as i64, y as i64);
        let r = &s.social.contribution;
        let label = |image: &mut RgbaImage, t: &str, dx, dy| {
            self.market_label(image, t, x + dx, y + dy, [255; 3])
        };
        for (i, row) in r.rows.iter().take(10).enumerate() {
            let dy = 80. + 24. * i as f32;
            label(image, &(row.index.saturating_add(1)).to_string(), 78., dy);
            self.draw_small_rank(
                image,
                row.rank,
                row.gender == 2,
                x as i64 + 120,
                (y + dy - 3.) as i64,
            );
            label(image, &row.name, 193., dy);
            let amount = crate::currency::text(row.total);
            label(image, &amount, 390. - amount.len() as f32 * 6., dy);
        }
        label(
            image,
            &format!("{}/{}", r.page + 1, r.pages.max(1)),
            210.,
            350.,
        );
        let mut amount = crate::currency::text(&self.social_ui.donation);
        if self.social_ui.active_input == Some(SocialTextField::Donation) {
            amount.push('|');
        }
        label(image, &amount, 102., 379.);
        if let Some(n) = r.minimum {
            label(image, &crate::currency::text(n), 55., 424.);
        }
        self.market_art(image, self.contribution_buttons());
    }
}
