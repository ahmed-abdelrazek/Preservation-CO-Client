use super::*;
use crate::enums::world_ui::TargetPick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialTextField {
    Chat,
    Recipient,
    Whisper,
    Board,
    Blacklist,
    GuildBulletin,
    TradeSilver,
    TradeEmoney,
    BoothHawk,
    Donation,
    BoothPrice,
    Prompt,
}

#[derive(Clone, Debug)]
pub struct SocialUiState {
    pub(super) prompt: Option<prompt::Kind>,
    pub(super) digits: prompt::Digits,
    pub removing_furniture: bool,
    pub lock_item: Option<u32>,
    pub lock_confirm: Option<sandbox_net::packet::ItemInfo>,
    pub donation: String,
    pub(super) guide: super::mentor::Ui,
    pub promotion: Option<sandbox_net::communication::Promotion>,
    pub confirming_donation: Option<u32>,
    pub removing_post: Option<(u16, u16, String)>,
    pub friend_tab: u8,
    pub contact_page: usize,
    pub removing_contact: Option<(u32, bool, String)>,
    pub selected_friend: Option<u32>,
    pub friend_info_open: bool,
    pub team_options_open: bool,
    pub team_selection: Option<u32>,
    pub team_follow: Option<u32>,
    pub last_follow: Option<std::time::Instant>,
    pub team_hover: Option<(u32, std::time::Instant)>,
    pub magnifier: usize,
    pub team_queries: Vec<(u32, std::time::Instant)>,
    pub nearby_team: [Option<(u32, u32)>; 4],
    pub(super) guild_view: super::guild_panel::Tab,
    pub guild_selected: Option<String>,
    pub guild_page: usize,
    pub guild_history: Vec<u32>,
    pub guild_bulletin_input: String,
    pub trial_page: Option<usize>,
    pub unlock_page: usize,
    pub checked_trials: std::collections::BTreeSet<(bool, u32)>,
    pub cancel_unlock: Option<(u32, u32)>,
    pub power_target: Option<u32>,
    pub rows: [usize; 2],
    pub booth_page: usize,
    pub buying: Option<sandbox_net::booth::BoothItem>,
    pub opening_booth: Option<u32>,
    pub hawking: bool,
    pub removing_partner: Option<u32>,
    pub trade_silver_input: String,
    pub trade_emoney_input: String,
    pub(super) comm: communication::Communication,
    pub whisper_input: String,
    pub whisper_minimized: bool,
    pub blacklist_open: bool,
    pub blacklist_input: String,
    pub booth_hawk_input: String,
    pub locked_listing: bool,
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
    pub chat_cursor: super::text_edit::EditCursor,
    pub recipient_cursor: super::text_edit::EditCursor,
    pub chat_scroll: f32,
    pub recipient_scroll: f32,
    pub chat_sent_history: Vec<String>,
    pub chat_history_index: usize,
    pub chat_log_open: bool,
    pub active_input: Option<SocialTextField>,
    pub target_pick: Option<TargetPick>,
}

impl Default for SocialUiState {
    fn default() -> Self {
        Self {
            donation: String::new(),
            prompt: None,
            digits: Default::default(),
            removing_furniture: false,
            lock_item: None,
            lock_confirm: None,
            guide: Default::default(),
            promotion: None,
            confirming_donation: None,
            removing_post: None,
            friend_tab: 0,
            contact_page: 0,
            removing_contact: None,
            selected_friend: None,
            friend_info_open: false,
            team_options_open: false,
            team_selection: None,
            team_follow: None,
            last_follow: None,
            team_hover: None,
            magnifier: 0,
            team_queries: Vec::new(),
            nearby_team: [None; 4],
            guild_view: Default::default(),
            guild_page: 0,
            guild_selected: None,
            guild_history: vec![],
            guild_bulletin_input: String::new(),
            trial_page: None,
            unlock_page: 0,
            checked_trials: Default::default(),
            cancel_unlock: None,
            power_target: None,
            rows: [0; 2],
            booth_page: 0,
            buying: None,
            opening_booth: None,
            hawking: false,
            removing_partner: None,
            trade_silver_input: String::new(),
            trade_emoney_input: String::new(),
            comm: Default::default(),
            whisper_input: String::new(),
            whisper_minimized: false,
            blacklist_open: false,
            blacklist_input: String::new(),
            booth_hawk_input: String::new(),
            locked_listing: false,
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
            chat_cursor: Default::default(),
            recipient_cursor: Default::default(),
            chat_scroll: 0.0,
            recipient_scroll: 0.0,
            chat_sent_history: Vec::new(),
            chat_history_index: 0,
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

        // Target-pick cancel button at top-center.
        if self.social_ui.target_pick == Some(TargetPick::AddPartner) {
            let px = (self.width as f32 - 340.0) * 0.5;
            b.push((Action::TargetPickCancel, [px + 256.0, 12.0, 74.0, 20.0], ""));
        }

        b.extend(self.team_strip_buttons());

        match self.panel {
            Some(Panel::Furniture) => b.extend(
                self.furniture_buttons()
                    .into_iter()
                    .map(|(a, r, _)| (a, r, "")),
            ),
            Some(Panel::MentorRewards) => b.extend(
                self.reward_buttons()
                    .into_iter()
                    .map(|(a, r, _)| (a, r, "")),
            ),
            Some(Panel::Friends) if self.social_ui.friend_tab == 1 => {
                b.extend(self.guide_buttons().into_iter().map(|(a, r, _)| (a, r, "")))
            }
            Some(Panel::Contribution) => b.extend(
                self.contribution_buttons()
                    .into_iter()
                    .map(|(a, r, _)| (a, r, "")),
            ),
            Some(Panel::Friends) if self.social_ui.friend_tab == 3 => b.extend(
                self.partner_buttons()
                    .into_iter()
                    .map(|(a, r, _)| (a, r, "")),
            ),
            Some(Panel::Friends) => b.extend(
                self.contact_buttons()
                    .into_iter()
                    .map(|(a, r, _)| (a, r, "")),
            ),
            Some(Panel::Team) => {
                b.extend(self.team_buttons().into_iter().map(|(a, r, _)| (a, r, "")))
            }
            Some(Panel::Guild) => {
                b.extend(self.guild_buttons().into_iter().map(|(a, r, _)| (a, r, "")))
            }
            Some(Panel::ItemLock) => {
                b.extend(self.lock_buttons().into_iter().map(|(a, r, _)| (a, r, "")))
            }
            Some(Panel::Trade | Panel::Booth) => b.extend(
                self.market_buttons()
                    .into_iter()
                    .map(|(a, r, _)| (a, r, "")),
            ),
            _ => {}
        }

        if self
            .status
            .as_ref()
            .is_some_and(|s| s.pending_prompt.is_some())
        {
            b.extend(
                self.invite_buttons()
                    .into_iter()
                    .map(|(a, r, _)| (a, r, "")),
            );
        }
        b
    }
}
