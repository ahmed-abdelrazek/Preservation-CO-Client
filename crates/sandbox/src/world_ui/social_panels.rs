use super::*;
use crate::enums::world_ui::TargetPick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialTextField {
    Chat,
    Recipient,
    Whisper,
    Board,
    Blacklist,
    GuildDonate,
    GuildBulletin,
    TradeSilver,
    TradeEmoney,
    BoothHawk,
    BoothPrice,
}

#[derive(Clone, Debug)]
pub struct SocialUiState {
    pub friend_tab: u8,
    pub selected_friend: Option<u32>,
    pub friend_info_open: bool,
    pub team_options_open: bool,
    pub guild_members_open: bool,
    pub guild_donate_input: String,
    pub guild_bulletin_input: String,
    pub trade_silver_input: String,
    pub trade_emoney_input: String,
    pub(super) comm: communication::Communication,
    pub whisper_input: String,
    pub whisper_minimized: bool,
    pub blacklist_open: bool,
    pub blacklist_input: String,
    pub booth_hawk_input: String,
    pub booth_price_item: Option<u32>,
    pub booth_price_input: String,
    pub booth_price_emoney: bool,
    pub chat_channel: u16,
    pub highlighted_row: Option<usize>,
    pub channels_open: bool,
    pub recipients_open: bool,
    pub saved_names: Vec<String>,
    pub confirming_broadcast: bool,
    pub deleting_name: Option<String>,
    pub face_page: Option<u8>,
    pub face_tick: u64,
    pub chat_recipient: String,
    pub chat_input: String,
    pub chat_log_open: bool,
    pub active_input: Option<SocialTextField>,
    pub target_pick: Option<TargetPick>,
}

impl Default for SocialUiState {
    fn default() -> Self {
        Self {
            friend_tab: 0,
            selected_friend: None,
            friend_info_open: false,
            team_options_open: false,
            guild_members_open: false,
            guild_donate_input: String::new(),
            guild_bulletin_input: String::new(),
            trade_silver_input: String::new(),
            trade_emoney_input: String::new(),
            comm: Default::default(),
            whisper_input: String::new(),
            whisper_minimized: false,
            blacklist_open: false,
            blacklist_input: String::new(),
            booth_hawk_input: String::new(),
            booth_price_item: None,
            booth_price_input: String::new(),
            booth_price_emoney: false,
            chat_channel: 2000,
            highlighted_row: None,
            channels_open: false,
            recipients_open: false,
            saved_names: Vec::new(),
            confirming_broadcast: false,
            deleting_name: None,
            face_page: None,
            face_tick: 0,
            chat_recipient: String::new(),
            chat_input: String::new(),
            chat_log_open: false,
            active_input: None,
            target_pick: None,
        }
    }
}

pub fn chat_channel_label(channel: u16) -> &'static str {
    match channel {
        2000 => "Talk",
        2001 => "Whisper",
        2003 => "Team",
        2004 => "Guild",
        2009 => "Friend",
        2014 => "Service",
        2500 => "Broadcast",
        _ => "Talk",
    }
}

pub(super) const PANEL_BACKGROUND: [u8; 4] = [18, 22, 30, 228];
pub(super) const PANEL_BORDER: [u8; 4] = [176, 142, 74, 255];
pub(super) const BUTTON_BACKGROUND: [u8; 4] = [38, 46, 62, 240];
pub(super) const INPUT_BACKGROUND: [u8; 4] = [10, 12, 18, 245];

pub(super) fn fill_rect(image: &mut RgbaImage, rect: [f32; 4], rgba: [u8; 4]) {
    let x0 = rect[0].round().max(0.0) as u32;
    let y0 = rect[1].round().max(0.0) as u32;
    let x1 = (rect[0] + rect[2]).round().min(image.width() as f32) as u32;
    let y1 = (rect[1] + rect[3]).round().min(image.height() as f32) as u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let dst = image.get_pixel_mut(x, y);
            let a = f32::from(rgba[3]) / 255.0;
            let inv = 1.0 - a;
            dst.0[0] = (f32::from(dst.0[0]) * inv + f32::from(rgba[0]) * a).round() as u8;
            dst.0[1] = (f32::from(dst.0[1]) * inv + f32::from(rgba[1]) * a).round() as u8;
            dst.0[2] = (f32::from(dst.0[2]) * inv + f32::from(rgba[2]) * a).round() as u8;
            dst.0[3] = dst.0[3].max(rgba[3]);
        }
    }
}

pub(super) fn draw_panel_box(
    image: &mut RgbaImage,
    rect: [f32; 4],
    border: [u8; 4],
    fill: [u8; 4],
) {
    fill_rect(image, rect, fill);
    let [x, y, w, h] = rect;
    fill_rect(image, [x, y, w, 1.5], border);
    fill_rect(image, [x, y + h - 1.5, w, 1.5], border);
    fill_rect(image, [x, y, 1.5, h], border);
    fill_rect(image, [x + w - 1.5, y, 1.5, h], border);
}

impl View {
    pub(super) fn social_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let mut b = Vec::new();

        self.composer_buttons(&mut b);

        // Incoming request prompt at top-center.
        if self
            .status
            .as_ref()
            .is_some_and(|s| s.pending_prompt.is_some())
        {
            let px = (self.width as f32 - 320.0) * 0.5;
            b.push((Action::PromptAccept, [px + 70.0, 56.0, 76.0, 22.0], ""));
            b.push((Action::PromptDecline, [px + 174.0, 56.0, 76.0, 22.0], ""));
        }

        // Target-pick cancel button at top-center.
        if self.social_ui.target_pick.is_some() {
            let px = (self.width as f32 - 340.0) * 0.5;
            b.push((Action::TargetPickCancel, [px + 256.0, 12.0, 74.0, 20.0], ""));
        }

        // Right-edge teammate strip when in a team.
        if let Some(status) = &self.status
            && status.team.in_team()
        {
            let rx = (self.width as f32 - 148.0).max(0.0);
            for (i, member) in status.team.members.iter().take(5).enumerate() {
                let ry = 195.0 + i as f32 * 44.0;
                b.push((
                    Action::FriendWhisper(member.identity),
                    [rx, ry, 138.0, 38.0],
                    "",
                ));
            }
        }

        match self.panel {
            Some(Panel::Friends) => {
                let x = 280.0;
                let y = 120.0;
                b.push((Action::Close, [x + 254.0, y + 6.0, 20.0, 20.0], ""));
                b.push((Action::Help, [x + 180., y + 6., 60., 20.], ""));
                for tab in 0..4_u8 {
                    b.push((
                        Action::FriendTab(tab),
                        [x + 12.0 + f32::from(tab) * 64.0, y + 32.0, 60.0, 22.0],
                        "",
                    ));
                }
                if let Some(status) = &self.status {
                    let row_ids: Vec<u32> = match self.social_ui.friend_tab {
                        0 => status.social.friends.keys().copied().take(8).collect(),
                        1 => status
                            .social
                            .mentors
                            .iter()
                            .map(|m| m.identity)
                            .take(8)
                            .collect(),
                        2 => status.social.enemies.keys().copied().take(8).collect(),
                        _ => status.social.partners.keys().copied().take(8).collect(),
                    };
                    for (i, id) in row_ids.into_iter().enumerate() {
                        b.push((
                            Action::FriendRow(id),
                            [x + 14.0, y + 62.0 + i as f32 * 24.0, 252.0, 22.0],
                            "",
                        ));
                    }
                }
                let sel = self.social_ui.selected_friend.unwrap_or(0);
                b.push((Action::FriendAdd, [x + 12.0, y + 268.0, 58.0, 22.0], ""));
                b.push((
                    Action::FriendInfo(sel),
                    [x + 76.0, y + 268.0, 58.0, 22.0],
                    "",
                ));
                b.push((
                    Action::FriendWhisper(sel),
                    [x + 140.0, y + 268.0, 62.0, 22.0],
                    "",
                ));
                b.push((
                    Action::FriendDelete(sel),
                    [x + 208.0, y + 268.0, 58.0, 22.0],
                    "",
                ));
                if self.social_ui.friend_info_open {
                    b.push((
                        Action::CloseFriendInfo,
                        [x + 286.0 + 188.0, y + 6.0, 20.0, 20.0],
                        "",
                    ));
                }
            }
            Some(Panel::Team) => {
                let x = 300.0;
                let y = 140.0;
                b.push((Action::Close, [x + 234.0, y + 6.0, 20.0, 20.0], ""));
                b.push((Action::Help, [x + 160., y + 6., 60., 20.], ""));
                b.push((Action::TeamCreate, [x + 14.0, y + 38.0, 70.0, 22.0], ""));
                b.push((Action::TeamJoin, [x + 92.0, y + 38.0, 70.0, 22.0], ""));
                b.push((Action::TeamInvite, [x + 170.0, y + 38.0, 70.0, 22.0], ""));
                b.push((Action::TeamLeave, [x + 14.0, y + 68.0, 70.0, 22.0], ""));
                b.push((Action::TeamDismiss, [x + 92.0, y + 68.0, 70.0, 22.0], ""));
                b.push((
                    Action::TeamOptionsToggle,
                    [x + 170.0, y + 68.0, 70.0, 22.0],
                    "",
                ));
                if let Some(status) = &self.status {
                    for (i, m) in status.team.members.iter().take(5).enumerate() {
                        b.push((
                            Action::TeamKick(m.identity),
                            [x + 190.0, y + 104.0 + i as f32 * 24.0, 50.0, 20.0],
                            "",
                        ));
                    }
                }
                if self.social_ui.team_options_open {
                    b.push((
                        Action::TeamForbidJoin,
                        [x + 150.0, y + 92.0, 104.0, 22.0],
                        "",
                    ));
                    b.push((
                        Action::TeamCloseMoney,
                        [x + 150.0, y + 116.0, 104.0, 22.0],
                        "",
                    ));
                    b.push((
                        Action::TeamCloseItem,
                        [x + 150.0, y + 140.0, 104.0, 22.0],
                        "",
                    ));
                }
            }
            Some(Panel::Guild) => {
                let x = 260.0;
                let y = 110.0;
                b.push((Action::Close, [x + 334.0, y + 6.0, 20.0, 20.0], ""));
                b.push((Action::Help, [x + 260., y + 6., 60., 20.], ""));
                b.push((
                    Action::GuildDonateFocus,
                    [x + 16.0, y + 166.0, 130.0, 22.0],
                    "",
                ));
                b.push((
                    Action::GuildDonateSubmit,
                    [x + 154.0, y + 166.0, 72.0, 22.0],
                    "",
                ));
                b.push((
                    Action::GuildBulletinFocus,
                    [x + 16.0, y + 220.0, 260.0, 24.0],
                    "",
                ));
                b.push((
                    Action::GuildBulletinSave,
                    [x + 282.0, y + 220.0, 62.0, 24.0],
                    "",
                ));
                b.push((
                    Action::GuildMembersToggle,
                    [x + 16.0, y + 262.0, 96.0, 24.0],
                    "",
                ));
                b.push((Action::GuildJoin, [x + 124.0, y + 262.0, 96.0, 24.0], ""));
                b.push((Action::GuildLeave, [x + 232.0, y + 262.0, 96.0, 24.0], ""));
            }
            Some(Panel::Trade) => {
                let x = 250.0;
                let y = 100.0;
                b.push((Action::Help, [x + 250., y + 6., 60., 20.], ""));
                b.push((Action::Close, [x + 324.0, y + 6.0, 20.0, 20.0], ""));
                b.push((
                    Action::TradeSilverFocus,
                    [x + 76.0, y + 258.0, 110.0, 22.0],
                    "",
                ));
                b.push((
                    Action::TradeEmoneyFocus,
                    [x + 216.0, y + 258.0, 110.0, 22.0],
                    "",
                ));
                b.push((Action::TradeAccept, [x + 74.0, y + 292.0, 86.0, 24.0], ""));
                b.push((Action::TradeClose, [x + 194.0, y + 292.0, 86.0, 24.0], ""));
            }

            Some(Panel::Booth) => {
                let x = 250.0;
                let y = 100.0;
                b.push((Action::Close, [x + 314.0, y + 6.0, 20.0, 20.0], ""));
                b.push((Action::Help, [x + 240., y + 6., 60., 20.], ""));
                let own = self.status.as_ref().is_some_and(|s| s.booth.own_booth);
                if let Some(status) = &self.status {
                    for (i, item) in status.booth.items.iter().take(18).enumerate() {
                        let col = (i % 6) as f32;
                        let row = (i / 6) as f32;
                        let rect = [x + 16.0 + col * 52.0, y + 42.0 + row * 52.0, 46.0, 46.0];
                        b.push((
                            if own {
                                Action::BoothRemove(item.item_id)
                            } else {
                                Action::BoothBuy(item.item_id)
                            },
                            rect,
                            "",
                        ));
                    }
                }
                if own {
                    b.push((
                        Action::BoothHawkFocus,
                        [x + 16.0, y + 214.0, 210.0, 22.0],
                        "",
                    ));
                    b.push((
                        Action::BoothHawkSubmit,
                        [x + 232.0, y + 214.0, 56.0, 22.0],
                        "",
                    ));
                    b.push((Action::BoothClose, [x + 124.0, y + 246.0, 90.0, 24.0], ""));
                } else {
                    b.push((Action::BoothOpen, [x + 124.0, y + 246.0, 96.0, 24.0], ""));
                }
                if self.social_ui.booth_price_item.is_some() {
                    let mx = x + 60.0;
                    let my = y + 86.0;
                    b.push((
                        Action::BoothPriceFocus,
                        [mx + 16.0, my + 34.0, 188.0, 22.0],
                        "",
                    ));
                    b.push((
                        Action::BoothPriceMode(false),
                        [mx + 16.0, my + 62.0, 88.0, 20.0],
                        "",
                    ));
                    b.push((
                        Action::BoothPriceMode(true),
                        [mx + 116.0, my + 62.0, 88.0, 20.0],
                        "",
                    ));
                    b.push((
                        Action::BoothPriceConfirm,
                        [mx + 16.0, my + 90.0, 88.0, 22.0],
                        "",
                    ));
                    b.push((
                        Action::BoothPriceCancel,
                        [mx + 116.0, my + 90.0, 88.0, 22.0],
                        "",
                    ));
                }
            }
            _ => {}
        }

        b
    }
}
