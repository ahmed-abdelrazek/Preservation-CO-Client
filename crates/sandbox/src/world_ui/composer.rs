use super::{
    social_panels::{SocialTextField, fill_rect},
    *,
};

pub(super) const CHANNELS: [(u16, &str); 7] = [
    (2000, "Button50"),
    (2001, "Button51"),
    (2003, "Button52"),
    (2004, "Button53"),
    (2009, "Button54"),
    (2014, "Button55"),
    (2500, "ad_channel"),
];

impl View {
    pub fn chat_editing(&self) -> bool {
        matches!(
            self.social_ui.active_input,
            Some(
                SocialTextField::Recipient
                    | SocialTextField::Chat
                    | SocialTextField::Whisper
                    | SocialTextField::Board
                    | SocialTextField::Blacklist
            )
        )
    }
    pub fn chat_text_hover(&self) -> bool {
        if let Some(action @ (Action::TradeSilverFocus | Action::TradeEmoneyFocus)) = self.hover {
            return self.trade_amount_editable(action);
        }
        matches!(
            self.hover,
            Some(
                Action::RecipientFocus
                    | Action::BankAmount
                    | Action::PurchaseAmount
                    | Action::GuildBulletinFocus
                    | Action::Contribution(1602)
                    | Action::PromptInput
                    | Action::BoothHawkFocus
                    | Action::BoothPriceMode(_)
                    | Action::ChatInputFocus
                    | Action::Communication(
                        communication::Control::Input | communication::Control::BlockName
                    )
            )
        ) || (self.social_ui.comm.editing
            && self.hover == Some(Action::Communication(communication::Control::Compose)))
    }
    pub fn attack_target(&self, actor: &sandbox_net::actors::Actor) -> bool {
        let spawn = &actor.spawn;
        if spawn.flags & 0x20 != 0 || actor.is_ghost() {
            return false;
        }
        if !spawn.human() {
            return actor.creature_attack_permitted(self.pk_mode());
        }
        match self.pk_mode() {
            0 => true,
            2 => self
                .status
                .as_ref()
                .is_some_and(|s| !s.team.members.iter().any(|m| m.identity == spawn.identity)),
            3 => spawn.flags & 0xc001 != 0,
            _ => false,
        }
    }
    pub(super) fn channel_art(&self) -> &'static str {
        CHANNELS
            .iter()
            .find(|(ch, _)| *ch == self.social_ui.chat_channel)
            .map_or("Button50", |x| x.1)
    }
    fn names_path(&self, id: u32) -> std::path::PathBuf {
        self.prefs_path
            .with_extension(format!("recipients-{id}.json"))
    }
    pub(super) fn load_names(&mut self, id: u32) {
        let path = self.names_path(id);
        if std::fs::metadata(&path).is_ok_and(|m| m.len() <= 4096)
            && let Ok(bytes) = std::fs::read(path)
            && let Ok(names) = serde_json::from_slice::<Vec<String>>(&bytes)
            && names.len() <= 20
            && names.iter().all(|n| {
                !n.is_empty() && n.chars().count() <= 15 && !n.chars().any(char::is_control)
            })
        {
            self.social_ui.saved_names = names;
        }
    }
    pub(super) fn save_names(&self) -> Result<()> {
        if let Some(s) = &self.status {
            std::fs::write(
                self.names_path(s.character.identity),
                serde_json::to_vec(&self.social_ui.saved_names)?,
            )?;
        }
        Ok(())
    }
    pub(super) fn saved_index(&self) -> Option<usize> {
        self.social_ui
            .saved_names
            .iter()
            .position(|s| s.eq_ignore_ascii_case(self.social_ui.chat_recipient.trim()))
    }
    pub(super) fn recipient_art(&self) -> &'static str {
        if self.social_ui.chat_recipient.trim().is_empty() {
            "Button57"
        } else if self.saved_index().is_some() {
            "Button59"
        } else {
            "Button58"
        }
    }
    pub(super) fn composer_contains(&self, p: [f32; 2]) -> bool {
        let dy = (self.height - 768) as f32;
        self.social_ui.channels_open && inside(p, [254., 502. + dy, 48., 195.])
            || self.social_ui.recipients_open && inside(p, [114., 400. + dy, 108., 297.])
            || self.social_ui.face_page.is_some() && inside(p, [576., 580. + dy, 226., 116.])
    }
    pub(super) fn composer_buttons(&self, b: &mut Vec<(Action, [f32; 4], &'static str)>) {
        let dy = (self.height - 768) as f32;
        if let Some(page) = self.social_ui.face_page {
            for i in 0..32u8 {
                let id = page * 32 + i;
                if id < 62 {
                    b.push((
                        Action::Face(id),
                        [
                            580. + 28. * f32::from(i % 8),
                            584. + dy + 20. * f32::from(i / 8),
                            20.,
                            20.,
                        ],
                        "",
                    ))
                }
            }
            for (i, action) in [
                Action::FaceHelp,
                Action::FacePage(false),
                Action::FacePage(true),
                Action::Faces,
            ]
            .into_iter()
            .enumerate()
            {
                b.push((action, [594. + i as f32 * 48., 666. + dy, 46., 25.], ""));
            }
        }
        if self.social_ui.channels_open {
            for (i, (ch, art)) in CHANNELS.into_iter().enumerate() {
                b.push((
                    Action::PickChannel(ch),
                    [254., 502. + dy + 28. * i as f32, 48., 20.],
                    art,
                ));
            }
        }
        if self.social_ui.recipients_open {
            for i in 0..self.social_ui.saved_names.len() {
                b.push((
                    Action::PickRecipient(i),
                    [114., 403. + dy + 14. * i as f32, 108., 14.],
                    "",
                ));
            }
        }
    }
    pub(super) fn broadcast_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let y = 374. + (self.height - 768) as f32 / 2.;
        vec![
            (Action::BroadcastAccept, [462., y, 45., 22.], "Button150"),
            (Action::BroadcastCancel, [552., y, 45., 22.], "Button151"),
        ]
    }
    pub(super) fn footer_field_rect(&self, field: SocialTextField) -> Option<[f32; 4]> {
        let dx = ((self.width - 1024) / 2) as f32;
        let dy = (self.height - 768) as f32;
        match field {
            SocialTextField::Recipient => Some([122. + dx, 699. + dy, 90., 21.]),
            SocialTextField::Chat => Some([316. + dx, 699. + dy, 323., 21.]),
            _ => None,
        }
    }
    pub(super) fn draw_composer(&self, image: &mut RgbaImage) {
        let ui = &self.social_ui;
        let dx = ((self.width - 1024) / 2) as f32;
        let dy = (self.height - 768) as f32;
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let write = |image: &mut RgbaImage, s: &str, x: f32, y: f32, c| {
            crate::labels::write_chat(image, &font, s, [x + dx, y], 12., c)
        };
        for (field, text) in [
            (SocialTextField::Recipient, &ui.chat_recipient),
            (SocialTextField::Chat, &ui.chat_input),
        ] {
            if let Some(rect) = self.footer_field_rect(field) {
                self.draw_field(image, field, text, rect, &font);
            }
        }
        if ui.face_page.is_some() {
            fill_rect(image, [576. + dx, 580. + dy, 226., 116.], [0, 0, 0, 150]);
            let mut buttons = Vec::new();
            self.composer_buttons(&mut buttons);
            for (action, r, _) in buttons {
                if let Action::Face(id) = action {
                    self.draw_face(image, id, r[0] + dx, r[1]);
                    continue;
                }
                let title = match action {
                    Action::FaceHelp => "Help",
                    Action::FacePage(false) => "Last",
                    Action::FacePage(true) => "Next",
                    Action::Faces => "Close",
                    _ => continue,
                };
                write(image, title, r[0] + 4., r[1] + 4., [255, 220, 150]);
            }
        }
        if ui.recipients_open {
            fill_rect(image, [114. + dx, 400. + dy, 108., 297.], [0, 0, 0, 150]);
            for (i, name) in ui.saved_names.iter().enumerate() {
                write(
                    image,
                    name,
                    116.,
                    403. + dy + i as f32 * 14.,
                    if self.hover == Some(Action::PickRecipient(i)) {
                        [255; 3]
                    } else {
                        [255, 255, 0]
                    },
                );
            }
        }
    }
    pub(super) fn draw_broadcast_confirmation(&self, image: &mut RgbaImage) {
        let ui = &self.social_ui;
        let dx = ((self.width - 1024) / 2) as f32;
        let y = 295. + ((self.height - 768) / 2) as f32;
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let write = |image: &mut RgbaImage, s: &str, x: f32, y: f32, c| {
            crate::labels::write_chat(image, &font, s, [x + dx, y], 12., c)
        };
        self.art(image, "Dialog15", 0, 379 + dx as i64, y as i64);
        if ui.deleting_name.is_some() {
            write(image, "Delete?", 390., y + 13., [255, 255, 0]);
        } else {
            write(
                image,
                "Are you sure you want to broadcast it?",
                390.,
                y + 10.,
                [255; 3],
            );
            for (i, line) in ui
                .chat_input
                .chars()
                .take(80)
                .collect::<Vec<_>>()
                .chunks(40)
                .enumerate()
            {
                write(
                    image,
                    &line.iter().collect::<String>(),
                    390.,
                    y + 26. + 14. * i as f32,
                    [255, 255, 0],
                );
            }
            write(image, "(Cost 5 CPs)", 520., y + 59., [255; 3]);
        }
        for (action, r, art) in self.broadcast_buttons() {
            self.art(
                image,
                art,
                usize::from(self.pressed == Some(action)),
                (r[0] + dx) as i64,
                r[1] as i64,
            );
        }
    }
}
