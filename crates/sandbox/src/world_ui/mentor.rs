use super::{trade_panel::Buttons, *};
use crate::enums::world_ui::TargetPick;
use Control::*;
use sandbox_net::{friends::MentorEntry, state::mentor::Request};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    CloseRewards,
    Ask,
    Recruit,
    Select(u32),
    Students(u32),
    Dismiss,
    Leave,
    Inspect(u32),
    CloseCard,
    Rewards(bool),
    Claim(u8),
    Rank(u8),
    CloseRank,
    ToggleRanking,
    Page(bool),
    Student(u32),
}

#[derive(Clone, Debug, Default)]
pub(super) struct Ui {
    pub selected: Option<u32>,
    pub students: Option<u32>,
    pub today: bool,
    pub rank: Option<u8>,
    pub choosing_rank: bool,
    pub page: usize,
    pub confirm: Option<(Request, String)>,
}

impl View {
    fn guide_rows(&self) -> &[MentorEntry] {
        self.status
            .as_ref()
            .map_or(&[], |s| s.social.mentors.as_slice())
    }
    fn master(&self) -> Option<&MentorEntry> {
        self.guide_rows().iter().find(|r| r.is_mentor)
    }
    fn guide_card(&self) -> Option<&MentorEntry> {
        let id = self.social_ui.guide.selected?;
        self.guide_rows().iter().find(|r| r.identity == id)
    }
    fn pupils(&self) -> impl Iterator<Item = &MentorEntry> {
        self.guide_rows().iter().filter(|r| !r.is_mentor)
    }
    pub(super) fn guide_buttons(&self) -> Buttons {
        let mut b = vec![
            (Action::MarketBackground, [0., 65., 205., 374.], ""),
            (Action::Close, [175., 75., 14., 13.], "Button5"),
            (Action::FriendTab(0), [20., 402., 42., 21.], "btn-friend"),
            (Action::FriendTab(2), [80., 402., 42., 21.], "btn-Enemy"),
            (Action::FriendTab(3), [140., 402., 42., 21.], "Btn-Business"),
            (
                Action::Guide(Rewards(false)),
                [15., 375., 42., 21.],
                "btn-contribute",
            ),
            (Action::Guide(Recruit), [104., 375., 42., 21.], "btn-shoutu"),
            (
                Action::Guide(Dismiss),
                [149., 375., 42., 21.],
                "btn-dismiss",
            ),
        ];
        if let Some(m) = self.master() {
            b.push((Action::Guide(Leave), [59., 375., 42., 21.], "btn-pangshi"));
            b.push((Action::Guide(Select(m.identity)), [24., 101., 49., 43.], ""));
        } else {
            b.push((Action::Guide(Ask), [59., 375., 42., 21.], "btn-master"));
        }
        for (i, m) in self
            .pupils()
            .skip(self.social_ui.guide.page * 10)
            .take(10)
            .enumerate()
        {
            let y = 163. + 21. * i as f32;
            b.push((Action::Guide(Select(m.identity)), [18., y, 112., 21.], ""));
            b.push((
                Action::Guide(Students(m.identity)),
                [130., y, 60., 20.],
                "btn-viewtushun",
            ));
        }
        if self.pupils().count() > 10 {
            for (next, y, k) in [(false, 163., "Button173"), (true, 356., "Button174")] {
                b.push((Action::Guide(Page(next)), [113., y, 16., 16.], k));
            }
        }
        if let Some(p) = self.guide_card() {
            b.push((Action::MarketBackground, [210., 65., 190., 343.], ""));
            b.push((Action::Guide(CloseCard), [368., 72., 16., 16.], "Button5"));
            let (cmd, art) = if p.is_mentor {
                (Leave, "btn-bigpangshi")
            } else {
                (Dismiss, "btn-bigdismiss")
            };
            b.push((Action::Guide(cmd), [235., 373., 63., 20.], art));
            b.push((
                Action::Guide(Inspect(p.identity)),
                [310., 373., 63., 20.],
                "hotkeysee",
            ));
            b.push((Action::FriendWhisper(p.identity), [272., 92., 64., 64.], ""));
        }
        if let Some(id) = self.social_ui.guide.students {
            b.push((Action::MarketBackground, [210., 65., 144., 286.], ""));
            b.push((Action::Guide(CloseCard), [330., 74., 16., 16.], "Button5"));
            if let Some(s) = &self.status {
                for (i, (_, p)) in s
                    .social
                    .guide
                    .students
                    .iter()
                    .filter(|v| v.0 == id)
                    .take(10)
                    .enumerate()
                {
                    b.push((
                        Action::Guide(Student(p.identity)),
                        [228., 116. + 21. * i as f32, 109., 20.],
                        "",
                    ));
                }
            }
        }
        b
    }
    pub(super) fn draw_guide(&self, img: &mut RgbaImage) {
        let ui = &self.social_ui.guide;
        self.art(img, "Dialogteacher", 0, 0, 65);
        let label = |img: &mut RgbaImage, t: &str, x, y| self.market_label(img, t, x, y, [255; 3]);
        if let Some(m) = self.master() {
            self.art(
                img,
                &format!("Face{}_bmp", communication::portrait(m.lookface)),
                1,
                34,
                107,
            );
            label(img, &m.name, 76., 100.);
            label(img, "Shared Battle", 76., 118.);
            let shared = self
                .status
                .as_ref()
                .and_then(|s| s.social.mentor_power)
                .map_or(m.shared, |p| p.1);
            label(img, &format!("Power: {shared}"), 76., 132.);
        } else {
            for (i, line) in ["You can share battle", "power from your", "mentor."]
                .iter()
                .enumerate()
            {
                label(img, line, 76., 100. + 14. * i as f32);
            }
        }
        for (i, m) in self.pupils().skip(ui.page * 10).take(10).enumerate() {
            let y = 163. + 21. * i as f32;
            if ui.selected == Some(m.identity) || ui.students == Some(m.identity) {
                social_panels::fill_rect(img, [18., y, 112., 21.], [0, 0, 105, 255]);
            }
            self.market_label(
                img,
                &m.name,
                18.,
                y + 2.,
                if m.online { [255; 3] } else { [255, 40, 40] },
            );
        }
        if let Some(p) = self.guide_card() {
            self.art(img, "DialogStateBg", 0, 210, 65);
            self.art(
                img,
                if p.is_mentor {
                    "DialogTeaState"
                } else {
                    "DialogPreState"
                },
                0,
                265,
                72,
            );
            self.draw_private_portrait(img, p.lookface, 272, 92);
            label(img, &p.name, 234., 165.);
            label(img, &p.spouse, 234., 186.);
            label(img, &p.level.to_string(), 281., 207.);
            label(
                img,
                self.professions
                    .get(&p.profession)
                    .map_or("", String::as_str),
                281.,
                228.,
            );
            label(img, &p.pk.to_string(), 300., 250.);
            if p.date > 0 {
                label(img, &format!("Enrolled: {}", p.date), 234., 269.);
            }
            if p.is_mentor {
                label(img, &format!("Shared power: {}", p.shared), 234., 292.);
            } else {
                for (i, t) in ["EXP", "Blessing", "+1 Stone"].iter().enumerate() {
                    label(
                        img,
                        &format!(
                            "{t}: {}",
                            super::mentor_rewards::amount(i, p.contribution[i])
                        ),
                        234.,
                        309. + 17. * i as f32,
                    );
                }
            }
        }
        if let Some(id) = ui.students
            && let Some(s) = &self.status
        {
            self.art(img, "DialogPre", 0, 210, 65);
            if let Some(p) = self.pupils().find(|m| m.identity == id) {
                label(img, &p.name, 267., 91.);
            }
            for (i, (_, p)) in s
                .social
                .guide
                .students
                .iter()
                .filter(|v| v.0 == id)
                .take(10)
                .enumerate()
            {
                label(img, &p.name, 228., 116. + 21. * i as f32);
            }
        }
        self.market_art(img, self.guide_buttons());
    }
    pub(super) fn guide_action(&mut self, c: Control) -> Command {
        self.revision = self.revision.wrapping_add(1);
        match c {
            CloseRewards => self.panel = None,
            Rewards(today) => return self.open_rewards(today),
            Ask | Recruit => {
                let pick = if c == Ask {
                    TargetPick::Mentor
                } else {
                    TargetPick::Apprentice
                };
                self.social_ui.target_pick = Some(pick);
                return Command::StartTargetPick(pick);
            }
            Select(id) | Students(id) => {
                self.social_ui.guide.selected = (c == Select(id)).then_some(id);
                self.social_ui.guide.students = (c == Students(id)).then_some(id);
                if c == Students(id) {
                    return Command::Guide(Request::Students(id));
                }
            }
            CloseCard => {
                self.social_ui.guide.selected = None;
                self.social_ui.guide.students = None;
            }
            Leave | Dismiss => {
                let m = if c == Leave {
                    self.master()
                } else {
                    self.guide_card().filter(|p| !p.is_mentor)
                };
                let Some(p) = m else {
                    return Command::Notice("Select an apprentice first.".into());
                };
                self.social_ui.guide.confirm = Some(if p.is_mentor {
                    (
                        Request::Leave(p.identity),
                        format!("Leave your mentor {}?", p.name),
                    )
                } else {
                    (
                        Request::Expel(p.identity),
                        format!("Dismiss {} as your apprentice?", p.name),
                    )
                });
            }
            Inspect(id) | Student(id) => {
                let row = if c == Student(id) {
                    self.status.as_ref().and_then(|s| {
                        s.social
                            .guide
                            .students
                            .iter()
                            .find(|r| r.1.identity == id)
                            .map(|r| &r.1)
                    })
                } else {
                    self.guide_card()
                };
                if let Some(p) = row.filter(|r| r.identity == id) {
                    if !p.online {
                        return Command::Notice(format!("{} is offline.", p.name));
                    }
                    return Command::InspectPeer(id, p.name.clone());
                }
            }
            Page(next) => {
                let count = if self.panel == Some(Panel::MentorRewards) {
                    self.ranking().len().div_ceil(15)
                } else {
                    self.pupils().count().div_ceil(10)
                };
                let ui = &mut self.social_ui.guide;
                ui.page = if next {
                    (ui.page + 1).min(count.saturating_sub(1))
                } else {
                    ui.page.saturating_sub(1)
                };
                ui.selected = None;
                ui.students = None;
            }
            ToggleRanking => self.social_ui.guide.choosing_rank ^= true,
            Rank(i) => {
                if i > 2 {
                    return Command::None;
                }
                self.social_ui.guide.choosing_rank = false;
                self.social_ui.guide.rank = Some(i);
                self.social_ui.guide.page = 0;
            }
            CloseRank => {
                self.social_ui.guide.rank = None;
                self.social_ui.guide.choosing_rank = false;
            }
            Claim(i) => {
                let Some(t) = ["EXP", "Blessing", "one +1 Stone"].get(i as usize) else {
                    return Command::None;
                };
                let Some(balance) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.social.guide.rewards)
                    .map(|v| v[i as usize])
                    .filter(|&n| n >= if i == 2 { 100 } else { 1 })
                else {
                    return Command::Notice(format!(
                        "There is not enough contribution to claim {t}."
                    ));
                };
                let reward = match i {
                    0 => super::mentor_rewards::amount(0, balance),
                    1 => format!("{} of Blessing", super::mentor_rewards::amount(1, balance)),
                    _ => t.to_string(),
                };
                self.social_ui.guide.confirm = Some((
                    Request::Claim(i),
                    format!("Claim {reward} from your apprentices?"),
                ));
            }
        }
        Command::None
    }
}
