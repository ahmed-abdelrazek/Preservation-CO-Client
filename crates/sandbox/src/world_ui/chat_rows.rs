use super::*;
impl View {
    pub fn address_player(&mut self, name: String) {
        self.social_ui.chat_recipient = name;
        self.social_ui
            .recipient_cursor
            .move_to_end(&self.social_ui.chat_recipient);
        self.sync_footer_field_scroll(super::social_panels::SocialTextField::Recipient);
        self.handle_social_action(Action::ChatInputFocus);
        self.revision = self.revision.wrapping_add(1);
    }
    pub(super) fn chat_sender(&self, row: usize) -> Option<&str> {
        let s = self.status.as_ref()?;
        // The index just past the regular rows belongs to the separate broadcast line.
        let m = if row == self.chat_lines {
            s.broadcasts.last()?
        } else {
            s.messages
                .iter()
                .rev()
                .filter(|m| self.visible_message(m))
                .take(self.chat_lines)
                .nth(row)?
        };
        (!m.sender.is_empty()
            && !m.sender.eq_ignore_ascii_case("SYSTEM")
            && !m.sender.eq_ignore_ascii_case(&s.character.name))
        .then_some(m.sender.as_str())
    }
    fn chat_occlusion(&self) -> Option<[f32; 4]> {
        if self.panel == Some(Panel::Settings) {
            self.panel_bounds(self.width, self.height)
        } else {
            None
        }
    }
    pub fn chat_row_click(&mut self, pressed: bool) -> bool {
        if self
            .chat_occlusion()
            .is_some_and(|r| inside(self.cursor, r))
        {
            return false;
        }
        let Some(row) = self.social_ui.highlighted_row else {
            return false;
        };
        if pressed && let Some(sender) = self.chat_sender(row) {
            self.address_player(sender.to_owned());
        }
        true
    }
    pub(super) fn broadcast_row_y(&self) -> f32 {
        self.chat_slider_knob_rect()[1] - 16.
    }
    pub fn highlight_chat(&mut self, alt: bool) {
        let row = if alt
            && !self.modal()
            && !self
                .chat_occlusion()
                .is_some_and(|r| inside(self.cursor, r))
            && !matches!(self.hover, Some(Action::Communication(_)))
            && self.cursor[0] >= 0.
            && self.cursor[0] < self.width as f32
        {
            let y = self.broadcast_row_y();
            if (y..y + 14.).contains(&self.cursor[1]) {
                Some(self.chat_lines)
            } else {
                let offset = self.chat_bottom_y() + 14. - self.cursor[1];
                (offset > 0. && offset <= self.chat_lines as f32 * 14.)
                    .then(|| (offset / 14.).ceil() as usize - 1)
            }
        } else {
            None
        };
        let row = row.filter(|&index| self.chat_sender(index).is_some());
        if self.social_ui.highlighted_row != row {
            self.social_ui.highlighted_row = row;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(super) fn draw_chat(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else {
            return;
        };
        // Chat uses the full viewport after the centered HUD has been placed.
        // Preserve the settings pixels, including their original alpha.
        let covered = self.chat_occlusion().map(|[x, y, w, h]| {
            let (x, y) = (x as u32, y as u32);
            let panel = image::imageops::crop_imm(image, x, y, w as u32, h as u32).to_image();
            (x, y, panel)
        });
        let messages: Vec<_> = s
            .messages
            .iter()
            .filter(|m| self.visible_message(m))
            .rev()
            .take(self.chat_lines)
            .collect();
        let count = messages.len();
        let knob = self.chat_slider_knob_rect();
        let ceiling = knob[1] + knob[3];
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        // 0x4c77fa uses a 300px right inset and a five-pixel row gap.
        for (index, row) in s.social.score_rows.iter().enumerate() {
            let pos = [
                (image.width() as f32 - 300.).max(0.),
                22. + index as f32 * 17.,
            ];
            crate::labels::write_chat(image, &font, row, pos, 12., [255, 255, 0]);
        }
        if let Some(msg) = s.broadcasts.last() {
            let y = self.broadcast_row_y();
            if self.social_ui.highlighted_row == Some(self.chat_lines) {
                border_rgba(
                    image,
                    [0., y, self.width as f32, 14.],
                    image::Rgba([40, 90, 255, 255]),
                );
            }
            self.chat_line(
                image,
                &font,
                &format!("{}: {}", msg.sender, msg.text),
                [46., y],
                [255, 255, 0],
            );
        }
        let bottom = self.chat_bottom_y();
        for (i, msg) in messages.into_iter().rev().enumerate() {
            let row = count - 1 - i;
            let y = bottom - row as f32 * 14.0;
            if self.social_ui.highlighted_row == Some(row) {
                border_rgba(
                    image,
                    [0., y, self.width as f32, 14.],
                    image::Rgba([40, 90, 255, 255]),
                );
                self.chat_line(
                    image,
                    &font,
                    "Hold the ALT key and click the name of the player in the message to talk.",
                    [46., knob[1] - 32.],
                    [255, 255, 0],
                );
            }
            if y < ceiling {
                continue;
            }
            let mut x = 4.0;
            let segments = format_chat_segments(msg);
            let last = segments.len() - 1;
            for (index, (segment, mut color)) in segments.into_iter().enumerate() {
                if index == last {
                    color = self.message_color(msg.channel).unwrap_or(color);
                }
                if segment.is_empty() {
                    continue;
                }
                x = self.chat_line(image, &font, &segment, [x, y], color);
            }
        }
        if let Some((x, y, panel)) = covered {
            image::imageops::replace(image, &panel, i64::from(x), i64::from(y));
        }
    }
}
