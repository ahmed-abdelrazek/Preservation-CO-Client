use super::{social_panels::SocialTextField, trade_panel::Buttons, *};
use crate::enums::world_ui::TargetPick;
use sandbox_net::guild::Guild;
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Status,
    Bulletin,
    Edit,
    Members,
    Allies,
    Enemies,
}
const Y: f32 = 65.;
const PAGE: usize = 10;
const RELATIONS: usize = 5;
fn relations(g: &Guild, tab: Tab) -> &[String] {
    match tab {
        Tab::Allies => &g.allies,
        Tab::Enemies => &g.enemies,
        _ => &[],
    }
}
impl View {
    pub(super) fn sync_guild_view(&mut self, guild: Option<&Guild>) {
        let old = self.guild();
        if old.map(|g| g.identity) != guild.map(|g| g.identity)
            || (self.social_ui.guild_view == Tab::Edit && guild.is_none_or(|g| g.rank < 90))
        {
            if self.panel == Some(Panel::Guild) {
                self.change_guild_tab(Tab::Status);
            } else {
                self.social_ui.guild_view = Tab::Status;
                self.social_ui.guild_selected = None;
                self.social_ui.guild_history.clear();
                self.social_ui.guild_page = 0;
            }
            return;
        }
        let Some(g) = guild else {
            return;
        };
        let u = &mut self.social_ui;
        if matches!(u.guild_view, Tab::Allies | Tab::Enemies) {
            u.guild_page = u
                .guild_page
                .min(relations(g, u.guild_view).len().saturating_sub(1) / RELATIONS);
        } else if u.guild_view == Tab::Members {
            u.guild_page = u.guild_page.min(g.members.len().saturating_sub(1) / PAGE);
            if u.guild_selected
                .as_ref()
                .is_some_and(|name| !g.members.iter().any(|m| &m.name == name))
            {
                u.guild_selected = None;
            }
        }
    }
    fn guild(&self) -> Option<&Guild> {
        self.status.as_ref()?.guild.as_ref()
    }
    pub(super) fn change_guild_tab(&mut self, tab: Tab) {
        let u = &mut self.social_ui;
        u.guild_view = tab;
        u.guild_page = 0;
        u.guild_history.clear();
        u.guild_selected = None;

        u.guild_bulletin_input.clear();
        u.active_input = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub(super) fn guild_buttons(&self) -> Buttons {
        use Action::*;
        let mut b = vec![
            (MarketBackground, [0., Y, 246., 390.], ""),
            (CloseTop, [210., Y + 23., 14., 13.], "Button5"),
            (Close, [144., Y + 350., 63., 21.], "Button3"),
            (Help, [56., Y + 350., 63., 21.], "Button4"),
            (GuildStatus, [23., Y + 266., 63., 21.], "Button83"),
            (GuildRead, [90., Y + 266., 63., 21.], "Button84"),
            (GuildDonateFocus, [157., Y + 266., 63., 21.], "Button80"),
            (GuildAllies, [46., Y + 293., 63., 21.], "Button85"),
            (GuildEnemies, [134., Y + 293., 63., 21.], "Button86"),
        ];
        b.push((GuildDirector, [149., Y + 22., 58., 19.], ""));
        let rank = self.guild().map_or(0, |g| g.rank);
        let officer = rank >= 90;
        if rank > 0 {
            b.push((
                if officer {
                    GuildMembersToggle
                } else {
                    GuildLeave
                },
                [46., Y + 320., 63., 21.],
                if officer { "Button87" } else { "Button81" },
            ));
        }
        b.push((
            if rank == 0 {
                GuildJoin
            } else if officer {
                GuildEdit
            } else {
                GuildMembersToggle
            },
            [134., Y + 320., 63., 21.],
            if rank == 0 {
                "Button82"
            } else if officer {
                "Button88"
            } else {
                "Button89"
            },
        ));
        let u = &self.social_ui;
        if rank >= 90 && u.guild_view == Tab::Members {
            b.push((GuildInvite, [26., Y + 23., 46., 19.], ""));
        }
        match u.guild_view {
            Tab::Edit => {
                b.push((GuildBulletinFocus, [34., Y + 60., 168., 150.], ""));
                b.push((GuildBulletinSave, [64., Y + 222., 37., 21.], "Button0"));
                b.push((GuildRead, [138., Y + 222., 37., 21.], "Button7"));
            }
            Tab::Members => {
                for i in 0..self.guild().map_or(0, |g| {
                    g.members
                        .len()
                        .saturating_sub(u.guild_page * PAGE)
                        .min(PAGE)
                }) {
                    b.push((GuildRow(i), [29., Y + 71. + 15. * i as f32, 190., 15.], ""));
                }
                b.push((GuildPage(false), [52., Y + 227., 26., 18.], "Button382"));
                b.push((GuildPage(true), [169., Y + 227., 26., 18.], "Button383"));
                if (90..100).contains(&rank) {
                    b.push((GuildLeave, [92., Y + 223., 62., 21.], "Button81"));
                }
                if rank == 100 {
                    b.push((GuildKick, [92., Y + 223., 62., 21.], "Button810"));
                }
            }
            Tab::Allies | Tab::Enemies
                if self
                    .guild()
                    .is_some_and(|g| relations(g, u.guild_view).len() > RELATIONS) =>
            {
                b.push((GuildPage(false), [52., Y + 227., 26., 18.], "Button382"));
                b.push((GuildPage(true), [169., Y + 227., 26., 18.], "Button383"));
            }
            _ => {}
        }
        b
    }
    pub(super) fn draw_guild_panel(&self, img: &mut RgbaImage) {
        let u = &self.social_ui;
        let g = self.guild();
        self.art(img, "Dialog8", 0, 0, Y as i64);
        let label =
            |img: &mut RgbaImage, t: &str, x, y| self.market_label(img, t, x, Y + y, [255; 3]);
        match u.guild_view {
            Tab::Status => {
                self.art(img, "Dialog28", 0, 20, Y as i64 + 48);
                let fields = [
                    g.map_or("None".into(), Guild::position),
                    g.map_or(String::new(), |g| g.donation.to_string()),
                    g.and_then(|g| g.name.clone())
                        .unwrap_or_else(|| "None".into()),
                    g.map_or(String::new(), |g| g.leader.clone()),
                    g.map_or(0, |g| g.fund).to_string(),
                    g.map_or(0, |g| g.members_count).to_string(),
                ];
                for (v, y) in fields.iter().zip([69., 97., 127., 152., 181., 208.]) {
                    label(img, v, 122., y)
                }
            }
            Tab::Bulletin | Tab::Edit => {
                let mut content = g.map_or("", |g| g.bulletin.as_str()).to_owned();
                if u.guild_view == Tab::Edit {
                    self.art(img, "Image80", 0, 34, Y as i64 + 57);
                    content = u.guild_bulletin_input.clone();
                    content.push('|');
                } else if content.is_empty() {
                    content = "No guild bulletin.".into()
                }
                let mut line = String::new();
                let mut y = 62.;
                for ch in content.chars().chain(['\n']) {
                    if ch == '\n' || crate::labels::width_at(&self.font, &line, 12.) >= 158. {
                        label(img, &line, 36., y);
                        line.clear();
                        y += 15.;
                        if y >= 211. {
                            break;
                        }
                    }
                    if ch != '\n' {
                        line.push(ch)
                    }
                }
            }
            Tab::Members => {
                if g.is_some_and(|g| g.rank >= 90) {
                    let color = if self.hover == Some(Action::GuildInvite) {
                        [255; 3]
                    } else {
                        [255, 215, 123]
                    };
                    self.market_label(img, "Invite", 29., Y + 25., color);
                }
                self.art(img, "Image81", 0, 20, Y as i64 + 48);
                if let Some(g) = g {
                    for (i, m) in g
                        .members
                        .iter()
                        .skip(u.guild_page * PAGE)
                        .take(PAGE)
                        .enumerate()
                    {
                        let y = Y + 71. + i as f32 * 15.;
                        if u.guild_selected.as_ref() == Some(&m.name) {
                            social_panels::fill_rect(img, [29., y, 190., 15.], [7, 17, 90, 230])
                        }
                        let c = if m.online { [255; 3] } else { [235, 75, 65] };
                        self.market_label(img, &m.name, 31., y, c);
                        self.market_label(img, &m.level.to_string(), 162., y, c);
                    }
                }
            }
            Tab::Allies | Tab::Enemies => {
                if let Some(g) = g {
                    let list = relations(g, u.guild_view);
                    if list.len() > RELATIONS {
                        label(
                            img,
                            &format!("{}/{}", u.guild_page + 1, list.len().div_ceil(RELATIONS)),
                            100.,
                            228.,
                        );
                    }
                    for (i, name) in list
                        .iter()
                        .skip(u.guild_page * RELATIONS)
                        .take(RELATIONS)
                        .enumerate()
                    {
                        label(img, name, 32., 66. + 36. * i as f32)
                    }
                }
            }
        }
        let color = if self.hover == Some(Action::GuildDirector) {
            [255; 3]
        } else {
            [255, 215, 123]
        };
        self.market_label(img, "Director", 153., Y + 25., color);
        self.market_art(img, self.guild_buttons());
    }
    pub(super) fn guild_action(&mut self, a: Action) -> Command {
        use Action::*;
        self.revision = self.revision.wrapping_add(1);
        if a == GuildDirector {
            return Command::GuildDirector;
        }
        let Some(g) = self.guild() else {
            if a == GuildJoin {
                self.social_ui.target_pick = Some(TargetPick::GuildJoin);
                return Command::StartTargetPick(TargetPick::GuildJoin);
            }
            return Command::Notice("You are not in a guild.".into());
        };
        let id = g.identity;
        if g.rank < 90
            && matches!(
                a,
                GuildEdit | GuildBulletinFocus | GuildBulletinSave | GuildInvite
            )
        {
            return Command::Notice("Guild officer permission required.".into());
        }
        match a {
            GuildStatus => self.change_guild_tab(Tab::Status),
            GuildRead => self.change_guild_tab(Tab::Bulletin),
            GuildEdit => {
                self.change_guild_tab(Tab::Edit);
                self.social_ui.active_input = Some(SocialTextField::GuildBulletin);
            }
            GuildBulletinFocus => {
                self.social_ui.active_input = Some(SocialTextField::GuildBulletin)
            }
            GuildBulletinSave => {
                let text = self.social_ui.guild_bulletin_input.trim().to_owned();
                if text.is_empty() {
                    return Command::Notice("Enter a guild announcement.".into());
                }
                self.change_guild_tab(Tab::Bulletin);
                return Command::SendChat {
                    channel: 2111,
                    recipient: "大家".into(),
                    message: text,
                };
            }
            GuildInvite => {
                self.social_ui.target_pick = Some(TargetPick::GuildInvite);
                return Command::StartTargetPick(TargetPick::GuildInvite);
            }
            GuildDonateFocus => return self.open_prompt(prompt::Kind::Donation(id)),
            GuildAllies => self.change_guild_tab(Tab::Allies),
            GuildEnemies => self.change_guild_tab(Tab::Enemies),
            GuildLeave => {
                if g.donation < 20000 {
                    return Command::Notice(
                        "You can't quit the Guild without donating 20000 silver.".into(),
                    );
                }
                return self.open_prompt(prompt::Kind::LeaveGuild(id));
            }
            GuildMembersToggle => {
                self.change_guild_tab(Tab::Members);
                return Command::GuildList(u32::MAX);
            }
            GuildPage(next) if matches!(self.social_ui.guild_view, Tab::Allies | Tab::Enemies) => {
                let last = relations(g, self.social_ui.guild_view)
                    .len()
                    .saturating_sub(1)
                    / RELATIONS;
                let page = &mut self.social_ui.guild_page;
                *page = if next {
                    (*page + 1).min(last)
                } else {
                    page.saturating_sub(1)
                };
            }
            GuildPage(next) => {
                let (len, cursor) = (g.members.len(), g.cursor);
                let u = &mut self.social_ui;
                u.guild_selected = None;
                if next && (u.guild_page + 1) * PAGE < len {
                    u.guild_page += 1
                } else if next
                    && cursor != u32::MAX
                    && cursor != 0
                    && !u.guild_history.contains(&cursor)
                    && u.guild_history.len() < 128
                {
                    u.guild_page = 0;
                    u.guild_history.push(cursor);
                    return Command::GuildList(cursor);
                } else if !next && u.guild_page > 0 {
                    u.guild_page -= 1
                } else if !next && u.guild_history.pop().is_some() {
                    u.guild_page = 0;
                    return Command::GuildList(*u.guild_history.last().unwrap_or(&u32::MAX));
                }
            }
            GuildRow(i) => {
                self.social_ui.guild_selected = g
                    .members
                    .get(self.social_ui.guild_page * PAGE + i)
                    .filter(|m| Some(&m.name) != self.social_ui.guild_selected.as_ref())
                    .map(|m| m.name.clone());
                if let Some(name) = self.social_ui.guild_selected.clone() {
                    return Command::GuildLookup(name);
                }
            }
            GuildKick => {
                if g.rank != 100 || g.fund < 100_000 {
                    return Command::Notice("Only the leader can remove members. Guild funds must reach 100,000 silver.".into());
                }
                let Some(name) = self.social_ui.guild_selected.as_ref() else {
                    return Command::Notice("Select a guild member first.".into());
                };
                if *name == g.leader {
                    return Command::Notice("You cannot remove the guild leader.".into());
                }
                return self.open_prompt(prompt::Kind::Kick(id));
            }
            _ => {}
        }
        Command::None
    }
}
