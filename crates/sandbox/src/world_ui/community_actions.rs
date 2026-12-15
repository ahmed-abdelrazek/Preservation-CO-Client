use super::{social_panels::SocialTextField, *};
use crate::enums::world_ui::TargetPick;
impl View {
    pub(super) fn community_action(&mut self, action: Action) -> Command {
        match action {
            Action::FriendTab(tab) => {
                self.social_ui.friend_tab = tab;
                self.social_ui.selected_friend = None;
                self.social_ui.friend_info_open = false;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::FriendRow(id) => {
                self.social_ui.selected_friend = Some(id);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::FriendInfo(id) => {
                if id == 0 {
                    return Command::None;
                }
                self.social_ui.selected_friend = Some(id);
                self.social_ui.friend_info_open = true;
                self.revision = self.revision.wrapping_add(1);
                Command::QueryFriendInfo(id)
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
            Action::FriendDelete(id) => {
                if id == 0 {
                    return Command::None;
                }
                if self.social_ui.friend_tab == 3 {
                    Command::TradeBuddyAction {
                        identity: id,
                        action: 4,
                        name: String::new(),
                    }
                } else {
                    let action = if self.social_ui.friend_tab == 2 {
                        18
                    } else {
                        14
                    };
                    Command::FriendAction {
                        identity: id,
                        action,
                        name: String::new(),
                    }
                }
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
            Action::GuildDonateFocus => {
                self.social_ui.active_input = Some(SocialTextField::GuildDonate);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::GuildDonateSubmit => {
                let amount = self
                    .social_ui
                    .guild_donate_input
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(0);
                if amount == 0 {
                    return Command::None;
                }
                self.social_ui.guild_donate_input.clear();
                self.revision = self.revision.wrapping_add(1);
                Command::GuildAction {
                    action: 11,
                    param: amount,
                    name: None,
                }
            }
            Action::GuildBulletinFocus => {
                self.social_ui.active_input = Some(SocialTextField::GuildBulletin);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::GuildBulletinSave => {
                let text = self.social_ui.guild_bulletin_input.trim().to_owned();
                if text.is_empty() {
                    return Command::None;
                }
                self.revision = self.revision.wrapping_add(1);
                Command::SendChat {
                    channel: 2105,
                    recipient: "ALLUSERS".into(),
                    message: text,
                }
            }
            Action::GuildMembersToggle => {
                self.social_ui.guild_members_open = !self.social_ui.guild_members_open;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::GuildJoin => Command::GuildAction {
                action: 1,
                param: 0,
                name: None,
            },
            Action::GuildLeave => Command::GuildAction {
                action: 3,
                param: 0,
                name: None,
            },
            other => self.trade_and_message_action(other),
        }
    }
}
