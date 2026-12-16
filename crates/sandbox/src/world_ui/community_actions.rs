use super::*;
use crate::enums::world_ui::TargetPick;
impl View {
    pub(super) fn community_action(&mut self, action: Action) -> Command {
        match action {
            Action::Guide(control) => self.guide_action(control),
            Action::FriendTab(tab) => {
                self.social_ui.friend_tab = tab;
                self.social_ui.contact_page = 0;
                self.social_ui.selected_friend = None;
                self.social_ui.friend_info_open = false;
                self.revision = self.revision.wrapping_add(1);
                if tab == 1 {
                    self.social_ui.guide = Default::default();
                    Command::Guide(sandbox_net::state::mentor::Request::List)
                } else {
                    Command::None
                }
            }
            Action::TrialCheck(partner, id) => {
                let ui = &mut self.social_ui;
                if ui.trial_page.is_some() && !ui.checked_trials.remove(&(partner, id)) {
                    ui.checked_trials.insert((partner, id));
                }
                Command::None
            }
            Action::CancelUnlock(id) => {
                self.social_ui.cancel_unlock = self
                    .status
                    .as_ref()
                    .and_then(|s| s.unlocking.get(&id).map(|date| (id, *date)));
                Command::None
            }
            Action::UnlockPage(delta) => {
                let n = self.status.as_ref().map_or(0, |s| s.unlocking.len());
                self.social_ui.unlock_page = self
                    .social_ui
                    .unlock_page
                    .saturating_add_signed(isize::from(delta))
                    .min(n.saturating_sub(1) / 9);
                Command::None
            }
            Action::TrialPage(delta) => {
                if let Some(page) = self.social_ui.trial_page {
                    let count = self.trials().len();
                    self.social_ui.trial_page = Some(
                        page.saturating_add_signed(isize::from(delta))
                            .min(count.saturating_sub(1) / 9),
                    );
                }
                Command::None
            }
            Action::PartnerTimer(id) | Action::FriendRow(id) if self.social_ui.friend_tab == 3 => {
                self.social_ui.friend_info_open = true;
                self.social_ui.selected_friend = Some(id);
                self.revision = self.revision.wrapping_add(1);
                Command::TradeBuddyAction {
                    identity: id,
                    action: 7,
                    name: String::new(),
                }
            }
            Action::ContactPage(next) => {
                let current = self.contact_page();
                self.social_ui.contact_page = if next {
                    current + 1
                } else {
                    current.saturating_sub(1)
                };
                self.social_ui.selected_friend = None;
                self.social_ui.friend_info_open = false;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::FriendRow(id) => {
                if self.social_ui.friend_tab == 1 {
                    return self.community_action(Action::FriendWhisper(id));
                }
                if self.contact(id).is_none() {
                    return Command::None;
                }
                self.social_ui.selected_friend = Some(id);
                self.social_ui.friend_info_open = true;
                self.revision = self.revision.wrapping_add(1);
                Command::QueryFriendInfo(id, self.social_ui.friend_tab == 2)
            }
            Action::CheckContact(id) => {
                if let Some(p) = self.selected_contact().filter(|p| p.identity == id) {
                    if !p.online {
                        return Command::Notice(format!("{} is offline.", p.name));
                    }
                    Command::InspectPeer(id, p.name.clone())
                } else {
                    Command::None
                }
            }
            Action::CloseFriendInfo => {
                self.social_ui.friend_info_open = false;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::FriendWhisper(id) => {
                if let Some(status) = &self.status {
                    let name = status
                        .social
                        .friends
                        .get(&id)
                        .map(|f| f.name.clone())
                        .or_else(|| status.social.enemies.get(&id).map(|v| v.name.clone()))
                        .or_else(|| {
                            status
                                .social
                                .mentors
                                .iter()
                                .find(|m| m.identity == id)
                                .map(|m| m.name.clone())
                        })
                        .or_else(|| status.social.partners.get(&id).map(|p| p.name.clone()))
                        .or_else(|| {
                            status
                                .team
                                .members
                                .iter()
                                .find(|m| m.identity == id)
                                .map(|m| m.name.clone())
                        });
                    if let Some(name) = name {
                        self.social_ui.chat_channel = 2001;
                        self.social_ui.chat_recipient = name.clone();
                        self.open_whisper(&name);
                        self.revision = self.revision.wrapping_add(1);
                        return Command::MarkWhisperRead(name);
                    }
                }
                Command::None
            }
            Action::FriendAdd => {
                let pick = if self.social_ui.friend_tab == 3 {
                    TargetPick::AddPartner
                } else {
                    TargetPick::AddFriend
                };
                self.social_ui.target_pick = Some(pick);
                self.revision = self.revision.wrapping_add(1);
                Command::StartTargetPick(pick)
            }
            Action::FriendDelete(id) | Action::PartnerDelete(id) => {
                if id == 0 {
                    return Command::None;
                }
                if self.social_ui.friend_tab == 3 || self.social_ui.trial_page.is_some() {
                    self.social_ui.removing_partner = Some(id);
                    Command::None
                } else {
                    if let Some(p) = self.selected_contact().filter(|p| p.identity == id) {
                        self.social_ui.removing_contact =
                            Some((id, self.social_ui.friend_tab == 2, p.name.clone()));
                        self.revision = self.revision.wrapping_add(1);
                    }
                    Command::None
                }
            }
            Action::TeamSelect(id) => {
                self.social_ui.team_selection = Some(id);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::TeamWhisper(id) => {
                if let Some(name) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.team.members.iter().find(|m| m.identity == id))
                    .map(|m| m.name.clone())
                {
                    self.open_whisper(&name);
                }
                Command::None
            }
            Action::TeamAuto => match self.status.as_ref() {
                Some(s) if s.team.is_leader(s.character.identity) => {
                    Command::TeamAuto(true, !s.team.auto_invite)
                }
                Some(s) if !s.team.in_team() => Command::TeamAuto(false, !s.team.auto_join),
                _ => Command::None,
            },
            Action::TeamFollow => {
                self.social_ui.last_follow = None;
                self.social_ui.team_follow = if self.social_ui.team_follow.is_some() {
                    None
                } else {
                    self.status
                        .as_ref()
                        .and_then(|s| s.team.leader_id.filter(|id| *id != s.character.identity))
                };
                Command::TeamFollow
            }
            Action::TeamCreate => Command::TeamAction {
                action: 0,
                player_id: 0,
            },
            Action::TeamJoin => {
                self.social_ui.target_pick = Some(TargetPick::TeamJoin);
                self.revision = self.revision.wrapping_add(1);
                Command::StartTargetPick(TargetPick::TeamJoin)
            }
            Action::TeamInvite => {
                self.social_ui.target_pick = Some(TargetPick::TeamInvite);
                self.revision = self.revision.wrapping_add(1);
                Command::StartTargetPick(TargetPick::TeamInvite)
            }
            Action::TeamLeave => Command::TeamAction {
                action: 2,
                player_id: 0,
            },
            Action::TeamDismiss => Command::TeamAction {
                action: 6,
                player_id: 0,
            },
            Action::TeamKick(id) => Command::TeamAction {
                action: 7,
                player_id: id,
            },
            Action::TeamOptionsToggle => {
                self.social_ui.team_options_open = !self.social_ui.team_options_open;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::TeamForbidJoin => {
                let forbid = self.status.as_ref().is_some_and(|s| s.team.forbid_join);
                Command::TeamAction {
                    action: if forbid { 9 } else { 8 },
                    player_id: 0,
                }
            }
            Action::TeamCloseMoney => {
                let closed = self.status.as_ref().is_some_and(|s| s.team.close_money);
                Command::TeamAction {
                    action: if closed { 11 } else { 10 },
                    player_id: 0,
                }
            }
            Action::TeamCloseItem => {
                let closed = self.status.as_ref().is_some_and(|s| s.team.close_item);
                Command::TeamAction {
                    action: if closed { 13 } else { 12 },
                    player_id: 0,
                }
            }
            Action::GuildDonateFocus
            | Action::GuildDirector
            | Action::GuildInvite
            | Action::GuildBulletinFocus
            | Action::GuildBulletinSave
            | Action::GuildMembersToggle
            | Action::GuildJoin
            | Action::GuildLeave
            | Action::GuildStatus
            | Action::GuildRead
            | Action::GuildEdit
            | Action::GuildAllies
            | Action::GuildEnemies
            | Action::GuildPage(_)
            | Action::GuildRow(_)
            | Action::GuildKick => self.guild_action(action),
            other => self.trade_and_message_action(other),
        }
    }
}
