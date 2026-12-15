use super::{social_panels::SocialTextField, *};
use crate::unicode_text::{self as shaping, Style};

pub(super) fn face(s: &str) -> Option<u8> {
    let [b'#', a, b, ..] = *s.as_bytes() else {
        return None;
    };
    if !a.is_ascii_digit() || !b.is_ascii_digit() {
        return None;
    }
    let id = (a - b'0') * 10 + b - b'0';
    (id < 62).then_some(id)
}
fn runs(mut text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let n = if face(text).is_some() {
            3
        } else {
            text.match_indices('#')
                .find(|(i, _)| *i > 0 && face(&text[*i..]).is_some())
                .map_or(text.len(), |x| x.0)
        };
        let (part, rest) = text.split_at(n);
        text = rest;
        Some(part)
    })
}
fn width(font: &fontdue::Font, text: &str) -> f32 {
    runs(text)
        .map(|s| {
            if face(s).is_some() {
                20.
            } else {
                shaping::width(s, 12., Style::Chat)
                    .unwrap_or_else(|| s.chars().map(|c| font.metrics(c, 12.).advance_width).sum())
            }
        })
        .sum()
}
impl View {
    pub(super) fn draw_face(&self, image: &mut RgbaImage, id: u8, x: f32, y: f32) {
        if let Some(frames) = self.art.get(&format!("ICON{id}")) {
            let frame = &frames[self.social_ui.face_tick as usize % frames.len()];
            image::imageops::overlay(image, frame, x.round() as i64, y.round() as i64);
        }
    }
    pub(super) fn chat_line(
        &self,
        image: &mut RgbaImage,
        font: &fontdue::Font,
        text: &str,
        [mut x, y]: [f32; 2],
        color: [u8; 3],
    ) -> f32 {
        let mut parts = runs(text).collect::<Vec<_>>();
        if shaping::rtl(text, 12., Style::Chat) {
            parts.reverse()
        }
        for part in parts {
            if let Some(id) = face(part) {
                self.draw_face(image, id, x, y - 4.);
            } else {
                crate::labels::write_chat(image, font, part, [x, y], 12., color);
            }
            x += width(font, part);
        }
        x
    }
    pub(super) fn draw_field(
        &self,
        image: &mut RgbaImage,
        field: SocialTextField,
        text: &str,
        [x, y, w, h]: [f32; 4],
        font: &fontdue::Font,
    ) {
        let focused = self.social_ui.active_input == Some(field);
        let text = if !focused
            && text.is_empty()
            && field == SocialTextField::Chat
            && self.social_ui.chat_channel == 2500
        {
            "Enter the message to broadcast here."
        } else {
            text
        };
        let rtl = shaping::rtl(text, 12., Style::Chat);
        let len = width(font, text);
        let caret = if text.contains('#') {
            if rtl { 0. } else { len }
        } else {
            shaping::caret(text, text.len(), 12., Style::Chat).unwrap_or(len)
        };
        let left = if rtl { w - 2. - len } else { 0. };
        let left = left.clamp(-caret, w - 2. - caret);
        let mut field_image = RgbaImage::new(w as u32, h as u32);
        let saved = field == SocialTextField::Recipient && self.saved_index().is_some();
        self.chat_line(
            &mut field_image,
            font,
            text,
            [left, 4.],
            if saved { [255, 0, 0] } else { [255; 3] },
        );
        if focused {
            for row in 4..17 {
                field_image.put_pixel(
                    (left + caret).round().max(0.) as u32,
                    row,
                    image::Rgba([255; 4]),
                );
            }
        }
        image::imageops::overlay(image, &field_image, x as i64, y as i64);
    }
    pub(super) fn chat_wrap(&self, font: &fontdue::Font, text: &str, limit: f32) -> Vec<String> {
        let has_faces = runs(text).any(|part| face(part).is_some());
        if has_faces {
            None
        } else {
            shaping::wrap(text, limit, 12., Style::Chat)
        }
        .unwrap_or_else(|| {
            let mut lines = Vec::new();
            let mut line = String::new();
            let mut used = 0.;
            for part in runs(text) {
                let mut rest = part;
                while !rest.is_empty() {
                    let n = if face(rest).is_some() {
                        3
                    } else {
                        shaping::next(rest, 0)
                    };
                    let token = &rest[..n];
                    let advance = width(font, token);
                    if !line.is_empty() && used + advance > limit {
                        lines.push(std::mem::take(&mut line));
                        used = 0.;
                    }
                    line.push_str(token);
                    used += advance;
                    rest = &rest[n..];
                }
            }
            lines.push(line);
            lines
        })
    }
    pub fn speech_image(&self, text: &str) -> RgbaImage {
        let mut image = image::RgbaImage::new(156, 86);
        for (x, y, p) in image.enumerate_pixels_mut() {
            let dx = x.abs_diff(x.clamp(6, 149));
            let dy = y.abs_diff(y.clamp(6, 67));
            if dx * dx + dy * dy <= 36 || (y >= 73 && x >= 92 + (y - 73) * 5 && x <= 135 + (y - 73))
            {
                *p = image::Rgba([90, 90, 90, 104]);
            }
        }
        let font = &crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let lines = self.chat_wrap(font, text, 138.);
        let mut y = 4.;
        for line in lines {
            if y > 56. {
                break;
            }
            let x = if shaping::rtl(text, 12., Style::Chat) {
                (147. - width(font, &line)).max(9.)
            } else {
                9.
            };
            self.chat_line(&mut image, font, &line, [x, y], [255, 255, 0]);
            y += if runs(&line).any(|s| face(s).is_some()) {
                20.
            } else {
                13.
            };
        }
        image
    }
}
#[test]
fn native_faces_keep_invalid_codes_and_unicode_intact() {
    assert_eq!(
        runs("Hi#00#61مرحبا#62").collect::<Vec<_>>(),
        ["Hi", "#00", "#61", "مرحبا#62"]
    );
    assert!(shaping::applies("مرحبا 123"));
    assert_eq!(face("#62"), None);
}
