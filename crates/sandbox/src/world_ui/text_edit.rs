//! Caret, selection, and clipboard editing for HUD text fields.
use super::chat_text;
use crate::unicode_text;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDir {
    Left,
    Right,
    Home,
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditCursor {
    pub caret: usize,
    pub anchor: Option<usize>,
}

impl EditCursor {
    pub fn clamp(&mut self, text: &str, emotes: bool) {
        self.caret = snap_boundary(text, self.caret, emotes);
        self.anchor = self.anchor.map(|a| snap_boundary(text, a, emotes));
    }

    pub fn selection(&self, text: &str, emotes: bool) -> Option<Range<usize>> {
        let a = snap_boundary(text, self.anchor?, emotes);
        let b = snap_boundary(text, self.caret, emotes);
        (a != b).then(|| a.min(b)..a.max(b))
    }

    pub fn clear_selection(&mut self) {
        self.anchor = None;
    }

    pub fn move_to_end(&mut self, text: &str) {
        self.caret = text.len();
        self.anchor = None;
    }

    pub fn select_all(&mut self, text: &str) {
        if text.is_empty() {
            self.caret = 0;
            self.anchor = None;
        } else {
            self.anchor = Some(0);
            self.caret = text.len();
        }
    }

    pub fn set_from_pointer(&mut self, text: &str, index: usize, drag: bool, emotes: bool) {
        let index = snap_boundary(text, index, emotes);
        if drag {
            if self.anchor.is_none() {
                self.anchor = Some(snap_boundary(text, self.caret, emotes));
            }
            self.caret = index;
        } else {
            self.caret = index;
            self.anchor = Some(index);
        }
    }

    pub fn finish_pointer(&mut self) {
        if self.anchor == Some(self.caret) {
            self.anchor = None;
        }
    }

    pub fn move_cursor(&mut self, text: &str, dir: MoveDir, extend: bool, emotes: bool) {
        self.clamp(text, emotes);
        if !extend && let Some(sel) = self.selection(text, emotes) {
            self.caret = match dir {
                MoveDir::Left => sel.start,
                MoveDir::Right => sel.end,
                MoveDir::Home => 0,
                MoveDir::End => text.len(),
            };
            self.anchor = None;
            return;
        }
        if extend && self.anchor.is_none() {
            self.anchor = Some(self.caret);
        }
        self.caret = match dir {
            MoveDir::Left => step_left(text, self.caret, emotes),
            MoveDir::Right => step_right(text, self.caret, emotes),
            MoveDir::Home => 0,
            MoveDir::End => text.len(),
        };
        if !extend || self.anchor == Some(self.caret) {
            self.anchor = None;
        }
    }

    pub fn selected_text<'a>(&self, text: &'a str, emotes: bool) -> Option<&'a str> {
        let sel = self.selection(text, emotes)?;
        text.get(sel)
    }

    pub fn insert(
        &mut self,
        text: &mut String,
        incoming: &str,
        emotes: bool,
        digits_only: bool,
        limit: usize,
    ) -> bool {
        self.clamp(text, emotes);
        let mut sanitized = String::new();
        for ch in incoming.chars() {
            if matches!(ch, '\r' | '\n' | '\t') {
                if !digits_only {
                    sanitized.push(' ');
                }
                continue;
            }
            if ch.is_control() {
                continue;
            }
            if digits_only && !ch.is_ascii_digit() {
                continue;
            }
            sanitized.push(ch);
        }
        let had_selection = self.selection(text, emotes);
        let cleared_selection = had_selection.is_some();
        if sanitized.is_empty() && !cleared_selection {
            return false;
        }
        if let Some(sel) = had_selection {
            text.drain(sel.clone());
            self.caret = sel.start;
        }
        self.anchor = None;
        let mut inserted = false;
        let mut pos = self.caret;
        for ch in sanitized.chars() {
            if text.chars().count() >= limit {
                break;
            }
            text.insert(pos, ch);
            pos += ch.len_utf8();
            inserted = true;
        }
        self.caret = pos;
        cleared_selection || inserted
    }

    pub fn backspace(&mut self, text: &mut String, emotes: bool) -> bool {
        self.clamp(text, emotes);
        if let Some(sel) = self.selection(text, emotes) {
            text.drain(sel.clone());
            self.caret = sel.start;
            self.anchor = None;
            return true;
        }
        if self.caret == 0 {
            self.anchor = None;
            return false;
        }
        let prev = step_left(text, self.caret, emotes);
        text.drain(prev..self.caret);
        self.caret = prev;
        self.anchor = None;
        true
    }

    pub fn delete(&mut self, text: &mut String, emotes: bool) -> bool {
        self.clamp(text, emotes);
        if let Some(sel) = self.selection(text, emotes) {
            text.drain(sel.clone());
            self.caret = sel.start;
            self.anchor = None;
            return true;
        }
        if self.caret >= text.len() {
            self.anchor = None;
            return false;
        }
        let next = step_right(text, self.caret, emotes);
        text.drain(self.caret..next);
        self.anchor = None;
        true
    }

    pub fn cut(&mut self, text: &mut String, emotes: bool) -> Option<String> {
        self.clamp(text, emotes);
        let sel = self.selection(text, emotes)?;
        let copied = text.get(sel.clone())?.to_owned();
        text.drain(sel.clone());
        self.caret = sel.start;
        self.anchor = None;
        Some(copied)
    }
}

pub fn step_left(text: &str, index: usize, emotes: bool) -> usize {
    let index = index.min(text.len());
    if emotes
        && index >= 3
        && text.is_char_boundary(index - 3)
        && chat_text::face(&text[index - 3..index]).is_some()
    {
        return index - 3;
    }
    unicode_text::previous(text, index)
}

pub fn step_right(text: &str, index: usize, emotes: bool) -> usize {
    let index = index.min(text.len());
    if emotes && chat_text::face(&text[index..]).is_some() {
        return index + 3;
    }
    unicode_text::next(text, index)
}

pub fn snap_boundary(text: &str, raw: usize, emotes: bool) -> usize {
    let raw = raw.min(text.len());
    let mut pos = 0;
    while pos < raw {
        let next = step_right(text, pos, emotes);
        if next > raw {
            return if raw - pos <= next - raw { pos } else { next };
        }
        if next == pos {
            break;
        }
        pos = next;
    }
    pos
}
