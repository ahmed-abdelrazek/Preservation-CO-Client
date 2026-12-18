use super::{mentor::Control::*, trade_panel::Buttons, *};
use sandbox_net::state::mentor::Request;
pub(super) const BOUNDS: [f32; 4] = [10., 170., 235., 320.];
const HEAD: [u8; 3] = [210, 115, 25];
const GOLD: [u8; 3] = [234, 205, 140];
const KINDS: [&str; 3] = ["EXP", "Blessing Time", "+1 Stone"];
pub(super) fn amount(i: usize, n: u64) -> String {
    match i {
        0 => format!("{}.{:02} EXP Ball", n / 600, n % 600 / 6),
        1 if n == 1 => "1 hour".into(),
        1 => format!("{n} hours"),
        _ => format!("{}.{:02}", n / 100, n % 100),
    }
}
impl View {
    pub(super) fn open_rewards(&mut self, today: bool) -> Command {
        self.panel = Some(Panel::MentorRewards);
        self.social_ui.guide = super::mentor::Ui {
            today,
            ..Default::default()
        };
        self.revision = self.revision.wrapping_add(1);
        Command::Guide(Request::Rewards(today))
    }
    fn contributions(&self) -> Vec<(&str, [u64; 3])> {
        let Some(s) = &self.status else { return vec![] };
        if self.social_ui.guide.today {
            s.social
                .guide
                .today
                .iter()
                .map(|(name, v)| (name.as_str(), *v))
                .collect()
        } else {
            s.social
                .mentors
                .iter()
                .filter(|p| !p.is_mentor)
                .map(|p| (p.name.as_str(), p.contribution))
                .collect()
        }
    }
    pub(super) fn ranking(&self) -> Vec<(&str, u64)> {
        let i = self.social_ui.guide.rank.unwrap_or(0) as usize;
        let mut rows = self
            .contributions()
            .into_iter()
            .filter(|r| r.1[i] > 0)
            .map(|(n, v)| (n, v[i]))
            .collect::<Vec<_>>();
        rows.sort_by_key(|r| std::cmp::Reverse(r.1));
        rows
    }
    pub(super) fn reward_buttons(&self) -> Buttons {
        let ui = &self.social_ui.guide;
        let mut b = vec![
            (Action::MarketBackground, BOUNDS, ""),
            (
                Action::Guide(CloseRewards),
                [215., 179., 16., 16.],
                "Button5",
            ),
            (
                Action::Guide(Rewards(false)),
                [if ui.today { 40. } else { 15. }, 458., 62., 21.],
                "btn-wlq",
            ),
            (
                Action::Guide(Rewards(true)),
                [if ui.today { 130. } else { 77. }, 458., 80., 21.],
                "btn-bc-online",
            ),
        ];
        if !ui.today {
            b.push((Action::Guide(Rank(0)), [156., 458., 80., 21.], "btn-tudigx"));
        }
        for i in 0..3 {
            b.push((
                Action::Guide(if ui.today { Rank(i) } else { Claim(i) }),
                [186., 240. + 40. * f32::from(i), 35., 20.],
                if ui.today { "btn-view" } else { "btn-lq" },
            ));
        }
        if ui.rank.is_some() {
            b.extend([
                (Action::MarketBackground, [245., 170., 305., 420.], ""),
                (Action::Guide(CloseRank), [525., 178., 15., 15.], "Button5"),
                (
                    Action::Guide(CloseRank),
                    [365., 560., 62., 20.],
                    "Public_CloseBtn",
                ),
                (
                    Action::Guide(Page(false)),
                    [330., 537., 24., 20.],
                    "Public_LeftBtn",
                ),
                (
                    Action::Guide(Page(true)),
                    [438., 537., 24., 20.],
                    "Public_RightBtn",
                ),
            ]);
            b.push((Action::Guide(ToggleRanking), [292., 199., 201., 20.], ""));
            b.push((
                Action::Guide(ToggleRanking),
                [505., 199., 16., 16.],
                "Button174",
            ));
            if ui.choosing_rank {
                for i in 0..3 {
                    b.push((
                        Action::Guide(Rank(i)),
                        [292., 219. + 20. * f32::from(i), 201., 20.],
                        "",
                    ));
                }
            }
        }
        b
    }
    pub(super) fn draw_rewards(&self, img: &mut RgbaImage) {
        let ui = &self.social_ui.guide;
        let today = ui.today;
        self.art(
            img,
            if today { "dssy-zxgx" } else { "dssy-lqgxBG" },
            0,
            10,
            170,
        );
        let txt = |s: &str, x, y, c| (s.to_owned(), x, y, c);
        let rows = self.contributions();
        let totals = if today {
            rows.iter().fold([0u64; 3], |acc, (_, v)| {
                std::array::from_fn(|i| acc[i].saturating_add(v[i]))
            })
        } else {
            self.status
                .as_ref()
                .and_then(|s| s.social.guide.rewards)
                .unwrap_or_default()
        };
        let mut labels = vec![
            txt(
                if today {
                    "Contributions from Apps/Stus:"
                } else {
                    "Claim the following contributions:"
                },
                31.,
                200.,
                HEAD,
            ),
            txt(
                if today {
                    "---Current Apprentice Rankings---"
                } else {
                    "---Apprentice Rankings in History---"
                },
                30.,
                340.,
                HEAD,
            ),
        ];
        for (i, kind) in KINDS.iter().enumerate() {
            labels.push(txt(&format!("{kind}:"), 31., [223., 283., 322.][i], GOLD));
            let value = amount(i, totals[i]);
            let value = if i == 0 {
                format!("EXP = {value}")
            } else {
                value
            };
            labels.push(txt(
                &value,
                176. - crate::labels::width_at(&self.font, &value, 12.),
                242. + 40. * i as f32,
                [255; 3],
            ));
            let best = rows
                .iter()
                .filter(|r| r.1[i] > 0)
                .max_by_key(|r| r.1[i])
                .map_or("None", |r| r.0);
            labels.push(txt(&format!("{kind}:"), 31., 359. + 31. * i as f32, GOLD));
            labels.push(txt(best, 41., 374. + 31. * i as f32, [82, 255, 61]));
        }
        if let Some(index) = ui.rank {
            self.art(
                img,
                if today { "dssy-zxgxphBG" } else { "dssy-tdgx" },
                0,
                245,
                170,
            );
            let titles = if today {
                ["btn-sj-online", "btn-zf-online", "btn-cls-online"]
            } else {
                ["btn-sj-his", "btn-zf-his", "btn-cls-his"]
            };
            self.art(img, titles[index as usize], 0, 303, 201);
            let ranking = self.ranking();
            let pages = ranking.len().div_ceil(15);
            let page = ui.page.min(pages.saturating_sub(1));
            labels.push(txt(
                &format!("{}/{}", (page + 1).min(pages), pages),
                390.,
                538.,
                [255; 3],
            ));
            if ranking.is_empty() {
                labels.push(txt(
                    "No contribution from apprentices or students.",
                    260.,
                    222.,
                    [255; 3],
                ));
            }
            for (i, (name, v)) in ranking.iter().enumerate().skip(page * 15).take(15) {
                let y = 231. + 20. * (i % 15) as f32;
                labels.push(txt(&(i + 1).to_string(), 265., y, GOLD));
                labels.push(txt(name, 290., y, [255; 3]));
                labels.push(txt(&amount(index as usize, *v), 410., y, [255; 3]));
            }
        }
        for (s, x, y, c) in labels {
            self.market_label(img, &s, x, y, c);
        }
        if ui.rank.is_some() && ui.choosing_rank {
            social_panels::draw_panel_box(
                img,
                [292., 219., 201., 60.],
                [144, 128, 94, 255],
                [21, 43, 61, 255],
            );
            for (i, title) in KINDS.iter().enumerate() {
                self.market_label(img, title, 301., 221. + 20. * i as f32, GOLD);
            }
        }
        self.market_art(img, self.reward_buttons());
        self.art(
            img,
            if today { "btn-bc-online" } else { "btn-wlq" },
            1,
            if today { 130 } else { 15 },
            458,
        );
    }
}
