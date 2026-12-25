use super::{social_panels::SocialTextField, *};
use crate::enums::world_ui::TargetPick;

#[cfg(unix)]
#[derive(PartialEq, Eq)]
pub(crate) struct EditTarget(SocialTextField, String, super::text_edit::EditCursor);

impl View {
    #[cfg(unix)]
    pub(crate) fn edit_target(&self) -> Option<EditTarget> {
        let ui = &self.social_ui;
        let field = ui.active_input?;
        let (text, cursor) = match field {
            SocialTextField::Chat => (&ui.chat_input, ui.chat_cursor),
            SocialTextField::Recipient => (&ui.chat_recipient, ui.recipient_cursor),
            _ => return None,
        };
        Some(EditTarget(field, text.clone(), cursor))
    }

    pub(crate) fn finish_cut(&mut self, copied: bool) {
        if copied {
            self.handle_edit_cut();
        }
    }

    pub(super) fn toggle_panel(&mut self, panel: Panel) {
        self.panel = if self.panel == Some(panel) {
            None
        } else {
            Some(panel)
        };
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn channel_shortcut(&mut self, index: usize) -> bool {
        let Some(&(channel, _)) = super::composer::CHANNELS.get(index) else {
            return false;
        };
        if self.editing()
            && !matches!(
                self.social_ui.active_input,
                Some(SocialTextField::Chat | SocialTextField::Recipient)
            )
        {
            return false;
        }
        self.social_ui.channels_open = true;
        self.social_ui.face_page = None;
        self.social_ui.recipients_open = false;
        self.pk_menu_open = false;
        self.handle_social_action(Action::PickChannel(channel));
        self.revision = self.revision.wrapping_add(1);
        true
    }
    pub(super) fn handle_social_action(&mut self, action: Action) -> Command {
        let keep_chat = self.social_ui.active_input == Some(SocialTextField::Chat);
        self.social_ui.active_input = None;
        match action {
            Action::StatusIcon(36..=43) => {
                self.toggle_panel(Panel::Contribution);
                self.social_ui.donation.clear();
                if self.panel.is_some() {
                    return Command::Peerage(sandbox_net::nobility::Request::Page(0));
                }
                Command::None
            }
            Action::Contribution(id) if self.panel == Some(Panel::Contribution) => {
                self.contribution_action(id)
            }
            Action::Friends => {
                self.toggle_panel(Panel::Friends);
                if self.panel.is_some() {
                    self.social_ui.friend_tab = 0;
                    self.social_ui.contact_page = 0;
                    self.social_ui.selected_friend = None;
                    self.social_ui.friend_info_open = false;
                }
                Command::None
            }
            Action::Guild => {
                self.toggle_panel(Panel::Guild);
                self.change_guild_tab(guild_panel::Tab::Status);
                if self.panel.is_some() && self.status.as_ref().is_some_and(|s| s.guild.is_some()) {
                    return Command::GuildAction {
                        action: 12,
                        param: 0,
                        name: None,
                    };
                }
                Command::None
            }
            Action::Team => {
                self.social_ui.team_selection = None;
                self.social_ui.team_options_open = false;
                self.toggle_panel(Panel::Team);
                Command::None
            }
            Action::Trade => {
                if self.status.as_ref().is_some_and(|s| s.trade.open) {
                    self.handle_social_action(Action::TradeClose)
                } else {
                    self.set_inspect_mode(false);
                    self.repair = false;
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
                self.social_ui.chat_cursor.insert(
                    &mut self.social_ui.chat_input,
                    &format!("#{id:02}"),
                    true,
                    false,
                    120,
                );
                self.social_ui.active_input = Some(SocialTextField::Chat);
                self.sync_footer_field_scroll(SocialTextField::Chat);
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
                    self.social_ui
                        .recipient_cursor
                        .move_to_end(&self.social_ui.chat_recipient);
                    self.social_ui.active_input = Some(SocialTextField::Chat);
                    self.sync_footer_field_scroll(SocialTextField::Recipient);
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
            Action::BroadcastCancel => {
                self.social_ui.deleting_name = None;
                self.social_ui.confirming_broadcast = false;
                Command::None
            }
            Action::SendChat | Action::BroadcastAccept => {
                if action == Action::BroadcastAccept
                    && let Some(name) = self.social_ui.deleting_name.take()
                {
                    if self.social_ui.chat_recipient.trim() == name
                        && let Some(i) = self.saved_index()
                    {
                        self.social_ui.saved_names.remove(i);
                        self.social_ui.chat_recipient.clear();
                        self.social_ui
                            .recipient_cursor
                            .move_to_end(&self.social_ui.chat_recipient);
                        self.social_ui.recipient_scroll = 0.0;
                        if let Err(e) = self.save_names() {
                            return Command::Notice(format!("Could not save chat names: {e}"));
                        }
                    }
                    return Command::None;
                }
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
                ui.chat_cursor.move_to_end(&ui.chat_input);
                ui.chat_scroll = 0.0;
                ui.chat_sent_history.retain(|entry| entry != &text);
                ui.chat_sent_history.insert(0, text.clone());
                ui.chat_sent_history.truncate(20);
                ui.chat_history_index = 0;
                Command::SendChat {
                    channel: ui.chat_channel,
                    recipient: ui.chat_recipient.trim().to_owned(),
                    message: text,
                }
            }
            other => self.community_action(other),
        }
    }

    pub fn handle_social_history(&mut self, down: bool) -> bool {
        if self.social_ui.active_input != Some(SocialTextField::Chat) {
            return false;
        }
        let ui = &mut self.social_ui;
        let len = ui.chat_sent_history.len();
        if len == 0 {
            return true;
        }
        if down {
            if ui.chat_history_index < len {
                if ui.chat_history_index == 0 && ui.chat_input == ui.chat_sent_history[0] && len > 1
                {
                    ui.chat_history_index = 1;
                }
                ui.chat_input = ui.chat_sent_history[ui.chat_history_index].clone();
                if ui.chat_history_index + 1 < len {
                    ui.chat_history_index += 1;
                }
                ui.chat_cursor.move_to_end(&ui.chat_input);
                self.sync_footer_field_scroll(SocialTextField::Chat);
                self.revision = self.revision.wrapping_add(1);
            }
        } else if ui.chat_history_index > 0 && ui.chat_history_index - 1 < len {
            ui.chat_history_index -= 1;
            ui.chat_input = ui.chat_sent_history[ui.chat_history_index].clone();
            ui.chat_cursor.move_to_end(&ui.chat_input);
            self.sync_footer_field_scroll(SocialTextField::Chat);
            self.revision = self.revision.wrapping_add(1);
        }
        true
    }

    pub fn handle_social_text(&mut self, text: &str) -> bool {
        let Some(field) = self.social_ui.active_input else {
            return false;
        };
        if matches!(field, SocialTextField::Chat | SocialTextField::Recipient) {
            let changed = match field {
                SocialTextField::Chat => self.social_ui.chat_cursor.insert(
                    &mut self.social_ui.chat_input,
                    text,
                    true,
                    false,
                    120,
                ),
                SocialTextField::Recipient => self.social_ui.recipient_cursor.insert(
                    &mut self.social_ui.chat_recipient,
                    text,
                    false,
                    false,
                    15,
                ),
                _ => false,
            };
            if changed {
                self.sync_footer_field_scroll(field);
                self.revision = self.revision.wrapping_add(1);
            }
            return true;
        }
        let (target, digits_only, limit) = match field {
            SocialTextField::Prompt => (&mut self.social_ui.digits.0, true, 10),
            SocialTextField::Recipient | SocialTextField::Chat => unreachable!(),
            SocialTextField::Whisper => (&mut self.social_ui.whisper_input, false, 120),
            SocialTextField::Board => (&mut self.social_ui.comm.draft, false, 120),
            SocialTextField::Blacklist => (&mut self.social_ui.blacklist_input, false, 15),
            SocialTextField::GuildBulletin => {
                (&mut self.social_ui.guild_bulletin_input, false, 120)
            }
            SocialTextField::TradeSilver => (&mut self.social_ui.trade_silver_input, true, 10),
            SocialTextField::TradeEmoney => (&mut self.social_ui.trade_emoney_input, true, 10),
            SocialTextField::BoothHawk => (&mut self.social_ui.booth_hawk_input, false, 64),
            SocialTextField::Donation => (&mut self.social_ui.donation, true, 10),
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
        if matches!(field, SocialTextField::Chat | SocialTextField::Recipient) {
            let changed = match field {
                SocialTextField::Chat => self
                    .social_ui
                    .chat_cursor
                    .backspace(&mut self.social_ui.chat_input, true),
                SocialTextField::Recipient => self
                    .social_ui
                    .recipient_cursor
                    .backspace(&mut self.social_ui.chat_recipient, false),
                _ => false,
            };
            if changed {
                self.sync_footer_field_scroll(field);
                self.revision = self.revision.wrapping_add(1);
            }
            return true;
        }
        let target = match field {
            SocialTextField::Prompt => &mut self.social_ui.digits.0,
            SocialTextField::Recipient | SocialTextField::Chat => unreachable!(),
            SocialTextField::Whisper => &mut self.social_ui.whisper_input,
            SocialTextField::Board => &mut self.social_ui.comm.draft,
            SocialTextField::Blacklist => &mut self.social_ui.blacklist_input,
            SocialTextField::GuildBulletin => &mut self.social_ui.guild_bulletin_input,
            SocialTextField::TradeSilver => &mut self.social_ui.trade_silver_input,
            SocialTextField::TradeEmoney => &mut self.social_ui.trade_emoney_input,
            SocialTextField::BoothHawk => &mut self.social_ui.booth_hawk_input,
            SocialTextField::Donation => &mut self.social_ui.donation,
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
            SocialTextField::Prompt => return self.market_agree(),
            SocialTextField::Recipient => self.handle_social_action(Action::ChatInputFocus),
            SocialTextField::Chat => self.handle_social_action(Action::SendChat),
            SocialTextField::Whisper => self.handle_social_action(Action::WhisperSend),
            SocialTextField::Board => self.communication_action(communication::Control::Publish),
            SocialTextField::Blacklist => self.handle_social_action(Action::BlacklistAdd),
            SocialTextField::GuildBulletin => self.handle_social_action(Action::GuildBulletinSave),
            SocialTextField::TradeSilver | SocialTextField::TradeEmoney => {
                self.handle_social_action(Action::TradeConfirm)
            }
            SocialTextField::BoothHawk => self.handle_social_action(Action::BoothHawkSubmit),
            SocialTextField::Donation => self.handle_social_action(Action::Contribution(1603)),
            SocialTextField::BoothPrice => self.handle_social_action(Action::BoothPriceConfirm),
        };
        if !matches!(
            field,
            SocialTextField::Recipient
                | SocialTextField::Chat
                | SocialTextField::Whisper
                | SocialTextField::BoothHawk
                | SocialTextField::BoothPrice
        ) {
            self.social_ui.active_input = None;
        }
        self.revision = self.revision.wrapping_add(1);
        cmd
    }

    pub fn handle_social_escape(&mut self) -> bool {
        if self.market_modal() {
            self.cancel_market_dialog();
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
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
        if self.panel == Some(Panel::Friends)
            && self.social_ui.friend_info_open
            && self.social_ui.comm.help.is_none()
            && self.social_ui.active_input.is_none()
        {
            self.social_ui.friend_info_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.close_communication() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.social_ui.active_input.take().is_some() {
            self.social_ui.chat_cursor.clear_selection();
            self.social_ui.recipient_cursor.clear_selection();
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

    pub(super) fn sync_footer_field_scroll(&mut self, field: SocialTextField) {
        let Some(rect) = self.footer_field_rect(field) else {
            return;
        };
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        match field {
            SocialTextField::Chat => {
                let (positions, total) =
                    super::chat_text::field_positions(&font, &self.social_ui.chat_input, true);
                let caret = super::text_edit::snap_boundary(
                    &self.social_ui.chat_input,
                    self.social_ui.chat_cursor.caret,
                    true,
                );
                let caret_x = positions
                    .iter()
                    .find(|(i, _)| *i == caret)
                    .map_or(total, |p| p.1);
                self.social_ui.chat_scroll = super::chat_text::field_scroll_left(
                    &self.social_ui.chat_input,
                    rect[2],
                    total,
                    caret_x,
                    self.social_ui.chat_scroll,
                );
            }
            SocialTextField::Recipient => {
                let (positions, total) =
                    super::chat_text::field_positions(&font, &self.social_ui.chat_recipient, false);
                let caret = super::text_edit::snap_boundary(
                    &self.social_ui.chat_recipient,
                    self.social_ui.recipient_cursor.caret,
                    false,
                );
                let caret_x = positions
                    .iter()
                    .find(|(i, _)| *i == caret)
                    .map_or(total, |p| p.1);
                self.social_ui.recipient_scroll = super::chat_text::field_scroll_left(
                    &self.social_ui.chat_recipient,
                    rect[2],
                    total,
                    caret_x,
                    self.social_ui.recipient_scroll,
                );
            }
            _ => {}
        }
    }

    pub(super) fn footer_field_hit(&mut self, field: SocialTextField, cursor_x: f32, drag: bool) {
        let Some(rect) = self.footer_field_rect(field) else {
            return;
        };
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let local_x = cursor_x - rect[0];
        let changed = match field {
            SocialTextField::Chat => {
                let prev = self.social_ui.chat_cursor;
                let idx = super::chat_text::hit_index_at(
                    &font,
                    &self.social_ui.chat_input,
                    rect[2],
                    self.social_ui.chat_cursor.caret,
                    self.social_ui.chat_scroll,
                    local_x,
                    true,
                );
                self.social_ui.chat_cursor.set_from_pointer(
                    &self.social_ui.chat_input,
                    idx,
                    drag,
                    true,
                );
                self.social_ui.chat_cursor != prev
            }
            SocialTextField::Recipient => {
                let prev = self.social_ui.recipient_cursor;
                let idx = super::chat_text::hit_index_at(
                    &font,
                    &self.social_ui.chat_recipient,
                    rect[2],
                    self.social_ui.recipient_cursor.caret,
                    self.social_ui.recipient_scroll,
                    local_x,
                    false,
                );
                self.social_ui.recipient_cursor.set_from_pointer(
                    &self.social_ui.chat_recipient,
                    idx,
                    drag,
                    false,
                );
                self.social_ui.recipient_cursor != prev
            }
            _ => false,
        };
        if changed {
            self.sync_footer_field_scroll(field);
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn handle_edit_move(&mut self, dir: super::text_edit::MoveDir, extend: bool) -> bool {
        let Some(field) = self.social_ui.active_input else {
            return false;
        };
        match field {
            SocialTextField::Chat => {
                self.social_ui.chat_cursor.move_cursor(
                    &self.social_ui.chat_input,
                    dir,
                    extend,
                    true,
                );
                self.sync_footer_field_scroll(field);
                self.revision = self.revision.wrapping_add(1);
                true
            }
            SocialTextField::Recipient => {
                self.social_ui.recipient_cursor.move_cursor(
                    &self.social_ui.chat_recipient,
                    dir,
                    extend,
                    false,
                );
                self.sync_footer_field_scroll(field);
                self.revision = self.revision.wrapping_add(1);
                true
            }
            _ => false,
        }
    }

    pub fn handle_edit_delete(&mut self) -> bool {
        let Some(field) = self.social_ui.active_input else {
            return false;
        };
        let changed = match field {
            SocialTextField::Chat => self
                .social_ui
                .chat_cursor
                .delete(&mut self.social_ui.chat_input, true),
            SocialTextField::Recipient => self
                .social_ui
                .recipient_cursor
                .delete(&mut self.social_ui.chat_recipient, false),
            _ => return false,
        };
        if changed {
            self.sync_footer_field_scroll(field);
            self.revision = self.revision.wrapping_add(1);
        }
        true
    }

    pub fn handle_edit_select_all(&mut self) -> bool {
        let Some(field) = self.social_ui.active_input else {
            return false;
        };
        match field {
            SocialTextField::Chat => {
                self.social_ui
                    .chat_cursor
                    .select_all(&self.social_ui.chat_input);
                self.sync_footer_field_scroll(field);
                self.revision = self.revision.wrapping_add(1);
                true
            }
            SocialTextField::Recipient => {
                self.social_ui
                    .recipient_cursor
                    .select_all(&self.social_ui.chat_recipient);
                self.sync_footer_field_scroll(field);
                self.revision = self.revision.wrapping_add(1);
                true
            }
            _ => false,
        }
    }

    pub fn handle_edit_copy(&self) -> Option<String> {
        match self.social_ui.active_input? {
            SocialTextField::Chat => self
                .social_ui
                .chat_cursor
                .selected_text(&self.social_ui.chat_input, true)
                .map(str::to_owned),
            SocialTextField::Recipient => self
                .social_ui
                .recipient_cursor
                .selected_text(&self.social_ui.chat_recipient, false)
                .map(str::to_owned),
            _ => None,
        }
    }

    pub fn handle_edit_cut(&mut self) -> Option<String> {
        let field = self.social_ui.active_input?;
        let cut = match field {
            SocialTextField::Chat => self
                .social_ui
                .chat_cursor
                .cut(&mut self.social_ui.chat_input, true),
            SocialTextField::Recipient => self
                .social_ui
                .recipient_cursor
                .cut(&mut self.social_ui.chat_recipient, false),
            _ => None,
        };
        if cut.is_some() {
            self.sync_footer_field_scroll(field);
            self.revision = self.revision.wrapping_add(1);
        }
        cut
    }

    pub fn handle_edit_paste(&mut self, text: &str) -> bool {
        let Some(field) = self.social_ui.active_input else {
            return false;
        };
        match field {
            SocialTextField::Chat | SocialTextField::Recipient => self.handle_social_text(text),
            _ => false,
        }
    }
}
