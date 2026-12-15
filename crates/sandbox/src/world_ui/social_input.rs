use super::{social_panels::SocialTextField, *};
use crate::enums::world_ui::TargetPick;

impl View {
    pub(super) fn toggle_panel(&mut self, panel: Panel) {
        self.panel = if self.panel == Some(panel) {
            None
        } else {
            Some(panel)
        };
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn handle_social_action(&mut self, action: Action) -> Command {
        let keep_chat = self.social_ui.active_input == Some(SocialTextField::Chat);
        self.social_ui.active_input = None;
        match action {
            Action::Friends => {
                self.toggle_panel(Panel::Friends);
                Command::None
            }
            Action::Guild => {
                self.toggle_panel(Panel::Guild);
                Command::None
            }
            Action::Team => {
                self.toggle_panel(Panel::Team);
                Command::None
            }
            Action::Trade => {
                if self.status.as_ref().is_some_and(|s| s.trade.open) {
                    self.toggle_panel(Panel::Trade);
                    Command::None
                } else {
                    self.social_ui.target_pick = Some(TargetPick::Trade);
                    Command::StartTargetPick(TargetPick::Trade)
                }
            }
            Action::Communication(c) => self.communication_action(c),
            Action::Messages => {
                self.toggle_panel(Panel::Messages);
                self.social_ui.comm.editing = false;
                self.board_query()
            }
            Action::ChatLog => {
                self.social_ui.comm.settings = !self.social_ui.comm.settings;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::Faces => {
                let open = self.social_ui.face_page.is_none();
                self.close_pk_menu();
                self.social_ui.face_page = open.then_some(0);
                self.social_ui.active_input = Some(SocialTextField::Chat);
                Command::None
            }
            Action::FacePage(next) => {
                self.social_ui.face_page = Some(u8::from(next));
                self.social_ui.active_input = Some(SocialTextField::Chat);
                Command::None
            }
            Action::FaceHelp => self.show_help(40),
            Action::Face(id) if id < 62 => {
                if self.social_ui.chat_input.chars().count() <= 117 {
                    self.social_ui.chat_input.push_str(&format!("#{id:02}"));
                }
                self.social_ui.active_input = Some(SocialTextField::Chat);
                Command::None
            }
            Action::ChatChannel => {
                self.social_ui.face_page = None;
                self.social_ui.channels_open = !self.social_ui.channels_open;
                self.social_ui.recipients_open = false;
                self.pk_menu_open = false;
                Command::None
            }
            Action::PickChannel(ch)
                if self.social_ui.channels_open
                    && super::composer::CHANNELS.iter().any(|c| c.0 == ch) =>
            {
                self.social_ui.chat_channel = ch;
                self.social_ui.channels_open = false;
                self.social_ui.active_input =
                    Some(if ch == 2001 && self.social_ui.chat_recipient.is_empty() {
                        SocialTextField::Recipient
                    } else {
                        SocialTextField::Chat
                    });
                Command::None
            }
            Action::ChatRecipients => {
                self.social_ui.face_page = None;
                self.social_ui.recipients_open = !self.social_ui.recipients_open;
                self.social_ui.channels_open = false;
                Command::None
            }
            Action::PickRecipient(i) if self.social_ui.recipients_open => {
                if let Some(name) = self.social_ui.saved_names.get(i) {
                    self.social_ui.chat_recipient = name.clone();
                    self.social_ui.active_input = Some(SocialTextField::Chat);
                }
                self.social_ui.recipients_open = false;
                Command::None
            }
            Action::SaveRecipient => {
                let name = self.social_ui.chat_recipient.trim().to_owned();
                if self.saved_index().is_some() {
                    self.social_ui.deleting_name = Some(name);
                    return Command::None;
                } else if !name.is_empty() {
                    if self.social_ui.saved_names.len() >= 20 {
                        return Command::Notice("The name list is full.".into());
                    }
                    self.social_ui.saved_names.push(name);
                }
                if let Err(error) = self.save_names() {
                    return Command::Notice(format!("Could not save chat names: {error}"));
                }
                Command::None
            }
            Action::RecipientFocus | Action::ChatInputFocus => {
                self.close_pk_menu();
                self.social_ui.active_input = Some(if action == Action::RecipientFocus {
                    SocialTextField::Recipient
                } else {
                    SocialTextField::Chat
                });
                Command::None
            }
            Action::BroadcastAccept if self.social_ui.deleting_name.is_some() => {
                let name = self.social_ui.deleting_name.take().unwrap();
                if self.social_ui.chat_recipient.trim() == name
                    && let Some(i) = self.saved_index()
                {
                    self.social_ui.saved_names.remove(i);
                    self.social_ui.chat_recipient.clear();
                    if let Err(e) = self.save_names() {
                        return Command::Notice(format!("Could not save chat names: {e}"));
                    }
                }
                Command::None
            }
            Action::BroadcastCancel => {
                self.social_ui.deleting_name = None;
                self.social_ui.confirming_broadcast = false;
                Command::None
            }
            Action::SendChat | Action::BroadcastAccept => {
                let ui = &mut self.social_ui;
                let text = ui.chat_input.trim().to_owned();
                if text.is_empty() {
                    return Command::None;
                }
                if ui.chat_channel == 2001 && ui.chat_recipient.trim().is_empty() {
                    ui.active_input = Some(SocialTextField::Recipient);
                    return Command::None;
                }
                if ui.chat_channel == 2500 && !ui.confirming_broadcast {
                    ui.confirming_broadcast = true;
                    return Command::None;
                }
                ui.confirming_broadcast = false;
                if keep_chat {
                    ui.active_input = Some(SocialTextField::Chat);
                }
                ui.chat_input.clear();
                Command::SendChat {
                    channel: ui.chat_channel,
                    recipient: ui.chat_recipient.trim().to_owned(),
                    message: text,
                }
            }
            other => self.community_action(other),
        }
    }

    pub fn handle_social_text(&mut self, text: &str) -> bool {
        let Some(field) = self.social_ui.active_input else {
            return false;
        };
        let (target, digits_only, limit) = match field {
            SocialTextField::Recipient => (&mut self.social_ui.chat_recipient, false, 15),
            SocialTextField::Chat => (&mut self.social_ui.chat_input, false, 120),
            SocialTextField::Whisper => (&mut self.social_ui.whisper_input, false, 120),
            SocialTextField::Board => (&mut self.social_ui.comm.draft, false, 120),
            SocialTextField::Blacklist => (&mut self.social_ui.blacklist_input, false, 15),
            SocialTextField::GuildDonate => (&mut self.social_ui.guild_donate_input, true, 10),
            SocialTextField::GuildBulletin => {
                (&mut self.social_ui.guild_bulletin_input, false, 120)
            }
            SocialTextField::TradeSilver => (&mut self.social_ui.trade_silver_input, true, 10),
            SocialTextField::TradeEmoney => (&mut self.social_ui.trade_emoney_input, true, 10),
            SocialTextField::BoothHawk => (&mut self.social_ui.booth_hawk_input, false, 64),
            SocialTextField::BoothPrice => (&mut self.social_ui.booth_price_input, true, 10),
        };
        for ch in text.chars() {
            if ch.is_control() {
                continue;
            }
            if digits_only && !ch.is_ascii_digit() {
                continue;
            }
            if target.chars().count() < limit {
                target.push(ch);
            }
        }
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn handle_social_backspace(&mut self) -> bool {
        let Some(field) = self.social_ui.active_input else {
            return false;
        };
        let target = match field {
            SocialTextField::Recipient => &mut self.social_ui.chat_recipient,
            SocialTextField::Chat => &mut self.social_ui.chat_input,
            SocialTextField::Whisper => &mut self.social_ui.whisper_input,
            SocialTextField::Board => &mut self.social_ui.comm.draft,
            SocialTextField::Blacklist => &mut self.social_ui.blacklist_input,
            SocialTextField::GuildDonate => &mut self.social_ui.guild_donate_input,
            SocialTextField::GuildBulletin => &mut self.social_ui.guild_bulletin_input,
            SocialTextField::TradeSilver => &mut self.social_ui.trade_silver_input,
            SocialTextField::TradeEmoney => &mut self.social_ui.trade_emoney_input,
            SocialTextField::BoothHawk => &mut self.social_ui.booth_hawk_input,
            SocialTextField::BoothPrice => &mut self.social_ui.booth_price_input,
        };
        if !target.is_empty() {
            if matches!(field, SocialTextField::Chat | SocialTextField::Whisper)
                && target
                    .get(target.len().saturating_sub(3)..)
                    .is_some_and(|s| super::chat_text::face(s).is_some())
            {
                target.truncate(target.len() - 3);
            } else {
                crate::unicode_text::pop(target);
            }
            self.revision = self.revision.wrapping_add(1);
        }
        true
    }

    pub fn handle_social_enter(&mut self) -> Command {
        let Some(field) = self.social_ui.active_input else {
            self.social_ui.active_input = Some(SocialTextField::Chat);
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        };
        let cmd = match field {
            SocialTextField::Recipient => self.handle_social_action(Action::ChatInputFocus),
            SocialTextField::Chat => self.handle_social_action(Action::SendChat),
            SocialTextField::Whisper => self.handle_social_action(Action::WhisperSend),
            SocialTextField::Board => self.communication_action(communication::Control::Publish),
            SocialTextField::Blacklist => self.handle_social_action(Action::BlacklistAdd),
            SocialTextField::GuildDonate => self.handle_social_action(Action::GuildDonateSubmit),
            SocialTextField::GuildBulletin => self.handle_social_action(Action::GuildBulletinSave),
            SocialTextField::TradeSilver => {
                let amount = self
                    .social_ui
                    .trade_silver_input
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(0);
                Command::TradeAction {
                    action: 7,
                    param: amount,
                }
            }
            SocialTextField::TradeEmoney => {
                let amount = self
                    .social_ui
                    .trade_emoney_input
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(0);
                Command::TradeAction {
                    action: 13,
                    param: amount,
                }
            }
            SocialTextField::BoothHawk => self.handle_social_action(Action::BoothHawkSubmit),
            SocialTextField::BoothPrice => self.handle_social_action(Action::BoothPriceConfirm),
        };
        if !matches!(
            field,
            SocialTextField::Recipient | SocialTextField::Chat | SocialTextField::Whisper
        ) {
            self.social_ui.active_input = None;
        }
        self.revision = self.revision.wrapping_add(1);
        cmd
    }

    pub fn handle_social_escape(&mut self) -> bool {
        if self.social_ui.deleting_name.take().is_some()
            || self.social_ui.confirming_broadcast
            || self.social_ui.face_page.is_some()
            || self.social_ui.channels_open
            || self.social_ui.recipients_open
        {
            self.social_ui.confirming_broadcast = false;
            self.close_pk_menu();
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.close_communication() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.social_ui.active_input.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.social_ui.target_pick.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.social_ui.booth_price_item.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        false
    }
}
