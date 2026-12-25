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
pub(super) fn width(font: &fontdue::Font, text: &str) -> f32 {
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
pub(super) fn field_positions(
    font: &fontdue::Font,
    text: &str,
    emotes: bool,
) -> (Vec<(usize, f32)>, f32) {
    let mut positions = Vec::with_capacity(text.len() + 1);
    positions.push((0, 0.0));
    let mut x = 0.0;
    let mut pos = 0;
    let use_shaping = shaping::applies(text) && !(emotes && runs(text).any(|p| face(p).is_some()));
    while pos < text.len() {
        let next = super::text_edit::step_right(text, pos, emotes);
        if next <= pos {
            break;
        }
        let token = &text[pos..next];
        if use_shaping {
            if let Some(cx) = shaping::caret(text, next, 12., Style::Chat) {
                x = cx;
            } else {
                x += width(font, token);
            }
        } else {
            x += width(font, token);
        }
        positions.push((next, x));
        pos = next;
    }
    let total = if use_shaping {
        width(font, text).max(x)
    } else {
        x
    };
    (positions, total)
}

fn position_at(positions: &[(usize, f32)], index: usize) -> f32 {
    positions
        .iter()
        .find(|(i, _)| *i == index)
        .map_or_else(|| positions.last().map_or(0.0, |p| p.1), |p| p.1)
}

pub(super) fn field_scroll_left(
    text: &str,
    w: f32,
    total_width: f32,
    caret_x: f32,
    prev_scroll: f32,
) -> f32 {
    let rtl = shaping::rtl(text, 12., Style::Chat);
    let max_x = (w - 2.0).max(0.0);
    if total_width <= max_x {
        return if rtl { max_x - total_width } else { 0.0 };
    }
    let mut left = prev_scroll;
    if left + caret_x < 0.0 {
        left = -caret_x;
    } else if left + caret_x > max_x {
        left = max_x - caret_x;
    }
    left.clamp(max_x - total_width, 0.0)
}

pub(super) fn hit_index_at(
    font: &fontdue::Font,
    text: &str,
    w: f32,
    caret: usize,
    prev_scroll: f32,
    local_x: f32,
    emotes: bool,
) -> usize {
    let (positions, total) = field_positions(font, text, emotes);
    let caret_x = position_at(&positions, caret);
    let left = field_scroll_left(text, w, total, caret_x, prev_scroll);
    let target_x = local_x - left;
    positions
        .iter()
        .min_by(|(_, a), (_, b)| (a - target_x).abs().total_cmp(&(b - target_x).abs()))
        .map_or(0, |(idx, _)| *idx)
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
        let (cursor, prev_scroll, emotes) = match field {
            SocialTextField::Chat => (self.social_ui.chat_cursor, self.social_ui.chat_scroll, true),
            SocialTextField::Recipient => (
                self.social_ui.recipient_cursor,
                self.social_ui.recipient_scroll,
                false,
            ),
            _ => (
                super::text_edit::EditCursor {
                    caret: text.len(),
                    anchor: None,
                },
                0.0,
                matches!(field, SocialTextField::Whisper),
            ),
        };
        let (positions, total) = field_positions(font, text, emotes);
        let caret_idx = super::text_edit::snap_boundary(text, cursor.caret, emotes);
        let caret = position_at(&positions, caret_idx);
        let left = field_scroll_left(text, w, total, caret, prev_scroll);
        let mut field_image = RgbaImage::new(w as u32, h as u32);
        if focused && let Some(sel) = cursor.selection(text, emotes) {
            let x0 = (left + position_at(&positions, sel.start)).clamp(0.0, w);
            let x1 = (left + position_at(&positions, sel.end)).clamp(0.0, w);
            let (sx, sw) = (x0.min(x1), (x1 - x0).abs());
            if sw >= 1.0 {
                super::social_panels::fill_rect(
                    &mut field_image,
                    [sx, 3.0, sw, (h - 6.0).max(12.0)],
                    [51, 153, 255, 190],
                );
            }
        }
        let saved = field == SocialTextField::Recipient && self.saved_index().is_some();
        self.chat_line(
            &mut field_image,
            font,
            text,
            [left, 4.],
            if saved { [255, 0, 0] } else { [255; 3] },
        );
        if focused {
            let cx = (left + caret)
                .round()
                .clamp(0.0, (w as u32).saturating_sub(1) as f32) as u32;
            for row in 4..17 {
                if row < field_image.height() && cx < field_image.width() {
                    field_image.put_pixel(cx, row, image::Rgba([255; 4]));
                }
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

            for part in runs(text) {
                let mut rest = part;
                while !rest.is_empty() {
                    let n = if face(rest).is_some() {
                        3
                    } else {
                        shaping::next(rest, 0)
                    };
                    let token = &rest[..n];
                    let start = line.len();
                    line.push_str(token);
                    if start != 0 && width(font, &line) > limit {
                        line.truncate(start);
                        lines.push(std::mem::take(&mut line));
                        line.push_str(token);
                    }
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
