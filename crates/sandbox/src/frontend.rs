//! Shared native frontend; online transitions emit requests and await server data.
use sandbox_data::servers::ServerCatalog;
use std::borrow::Cow;
use std::time::Duration;

pub const LOADING_TIME: Duration = Duration::from_millis(3500);
pub const PROFESSIONS: [&str; 4] = ["Taoist", "Trojan", "Archer", "Warrior"];
pub use crate::enums::frontend::{Action, Confirmation, Destination, Event, Field, Link, Page};
#[derive(Clone, Debug)]
pub struct Created {
    pub name: String,
    pub body: u32,
    pub profession: u16,
}

#[derive(Default)]
pub struct Input {
    pub value: String,
    pub caret: usize,
    pub selected: bool,
}
impl Input {
    pub fn insert(&mut self, text: &str) {
        if text.len() > 1024 || text.chars().any(char::is_control) {
            return;
        }
        if crate::unicode_text::enabled() {
            let mut next = if self.selected {
                String::new()
            } else {
                self.value.clone()
            };
            let caret = if self.selected { 0 } else { self.caret };
            next.insert_str(caret, text);
            if !crate::unicode_text::valid_field(&next, 15) {
                return;
            }
            self.clear_selection();
            self.value = next;
            self.caret = caret + text.len();
            // An insertion may merge with following combining marks/ZWJ text.
            while self.caret < self.value.len()
                && !unicode_segmentation::UnicodeSegmentation::grapheme_indices(
                    self.value.as_str(),
                    true,
                )
                .any(|(i, _)| i == self.caret)
            {
                self.caret += self.value[self.caret..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8);
            }
            return;
        }
        let current = if self.selected {
            0
        } else {
            self.value.chars().count()
        };
        if current + text.chars().count() > 15 {
            return;
        }
        self.clear_selection();
        self.value.insert_str(self.caret, text);
        self.caret += text.len();
    }
    fn clear_selection(&mut self) {
        if self.selected {
            self.value.clear();
            self.caret = 0;
            self.selected = false;
        }
    }
    pub fn backspace(&mut self) -> bool {
        let before = self.value.len();
        if self.selected {
            self.clear_selection();
        } else if crate::unicode_text::enabled() {
            let start = crate::unicode_text::previous(&self.value, self.caret);
            self.value.drain(start..self.caret);
            self.caret = start;
        } else if let Some((index, _)) = self.value[..self.caret].char_indices().next_back() {
            self.value.drain(index..self.caret);
            self.caret = index;
        }
        self.value.len() != before
    }
    pub fn delete(&mut self) -> bool {
        let before = self.value.len();
        if self.selected {
            self.clear_selection();
        } else if crate::unicode_text::enabled() {
            let end = crate::unicode_text::next(&self.value, self.caret);
            self.value.drain(self.caret..end);
        } else if let Some(c) = self.value[self.caret..].chars().next() {
            self.value.drain(self.caret..self.caret + c.len_utf8());
        }
        self.value.len() != before
    }
    pub fn left(&mut self) {
        self.selected = false;
        if crate::unicode_text::enabled() {
            self.caret = crate::unicode_text::previous(&self.value, self.caret);
            return;
        }
        self.caret = self.value[..self.caret]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i);
    }
    pub fn right(&mut self) {
        self.selected = false;
        if crate::unicode_text::enabled() {
            self.caret = crate::unicode_text::next(&self.value, self.caret);
            return;
        }
        self.caret += self.value[self.caret..]
            .chars()
            .next()
            .map_or(0, char::len_utf8);
    }
}

pub struct Frontend {
    pub intro: Option<crate::login_intro::Playback>,
    pub online: bool,
    pub profile: sandbox_net::profile::Profile,
    pub online_progress: Option<(f32, String)>,
    pub online_phase: Option<sandbox_net::session::Phase>,
    pub page: Page,
    pub catalog: ServerCatalog,
    pub group: usize,
    pub server: usize,
    pub group_page: usize,
    pub server_page: usize,
    pub account: Input,
    pub password: Input,
    pub name: Input,
    pub focus: Field,
    pub profession: usize,
    pub female: bool,
    pub large: bool,
    pub error: Option<String>,
    pub hover: Option<Action>,
    pub revision: u64,
    pub history: Vec<String>,
    pub history_open: bool,
    pub history_index: usize,
    pub notice: Option<String>,
    pub confirmation: Option<Confirmation>,
    pub pointer: [f32; 2],
    pub pressed: Option<Action>,
}
impl Frontend {
    pub fn new(catalog: ServerCatalog, scene: bool) -> Self {
        Self {
            intro: None,
            online: false,
            profile: sandbox_net::profile::Profile::Legacy,
            online_progress: None,
            online_phase: None,
            page: if scene { Page::World } else { Page::Login },
            catalog,
            group: 0,
            server: 0,
            group_page: 0,
            server_page: 0,
            account: Input::default(),
            password: Input::default(),
            name: Input::default(),
            focus: Field::Account,
            profession: 1,
            female: false,
            large: false,
            error: None,
            hover: None,
            revision: 1,
            history: Vec::new(),
            history_open: false,
            history_index: 0,
            notice: None,
            confirmation: None,
            pointer: [0.0, 0.0],
            pressed: None,
        }
    }
    pub fn has_modal(&self) -> bool {
        self.error.is_some() || self.notice.is_some() || self.confirmation.is_some()
    }
    pub fn begin_intro(&mut self) {
        self.intro = Some(Default::default());
        self.hover = None;
        self.pressed = None;
        self.history_open = false;
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn modal_action(&self) -> Action {
        if self.error.is_none() && self.notice.is_none() && self.confirmation.is_some() {
            Action::DialogAccept
        } else {
            Action::Dismiss
        }
    }
    pub fn modal_message(&self) -> Option<Cow<'_, str>> {
        if let Some(message) = self.error.as_deref().or(self.notice.as_deref()) {
            return Some(Cow::Borrowed(message));
        }
        self.confirmation.as_ref().map(|confirmation|match confirmation {
            Confirmation::Training(_,message,_)=>Cow::Borrowed(message.as_str()),
Confirmation::Remember(_)=>Cow::Borrowed("Remember this account? We do not recommend this if you use a public or shared computer."),
            Confirmation::Clear(name)=>Cow::Owned(format!("Clear the remembered account \"{name}\"?")),
            Confirmation::Exit=>Cow::Borrowed("Are you sure you want to exit?"),
        })
    }
    pub fn input(&mut self) -> Option<&mut Input> {
        if self.has_modal() || self.intro.is_some() {
            return None;
        }
        match (self.page, self.focus) {
            (Page::Login, Field::Account) => Some(&mut self.account),
            (Page::Login, Field::Password) => Some(&mut self.password),
            (Page::Details, Field::Name) => Some(&mut self.name),
            _ => None,
        }
    }
    pub fn edited(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.error = None;
    }
    pub fn insert(&mut self, text: &str) {
        if let Some(input) = self.input() {
            input.insert(text);
            self.edited();
        }
    }
    pub fn tab(&mut self, backwards: bool) {
        if self.has_modal() || self.intro.is_some() {
            return;
        }
        if self.page == Page::Login {
            self.focus = if self.focus == Field::Account {
                Field::Password
            } else {
                Field::Account
            };
        } else if self.page == Page::Details {
            self.focus = Field::Name;
        }
        let _ = backwards;
        self.edited();
    }
    pub fn selected_server(&self) -> Option<&sandbox_data::servers::Server> {
        self.catalog
            .groups
            .get(self.group)?
            .servers
            .get(self.server)
    }
    pub fn server_label(&self) -> &str {
        self.selected_server()
            .map_or("Local preview", |server| server.name.as_str())
    }
    pub fn created(&self) -> Created {
        Created {
            name: self.name.value.trim().to_owned(),
            body: match (self.female, self.large) {
                (false, false) => 3,
                (false, true) => 4,
                (true, false) => 1,
                (true, true) => 2,
            },
            profession: [100, 10, 40, 20][self.profession],
        }
    }
    pub fn creation_rejected(&mut self, reason: String) {
        self.page = Page::Details;
        self.online_phase = None;
        self.online_progress = None;
        self.edited();
        self.error = Some(reason);
    }
    pub fn return_login(&mut self) {
        self.online_progress = None;
        self.online_phase = None;
        self.page = Page::Login;
        self.password = Input::default();
        self.focus = Field::Account;
        self.hover = None;
        self.history_open = false;
        self.notice = None;
        self.confirmation = None;
        self.edited();
    }
}

#[cfg(test)]
#[path = "tests/frontend.rs"]
mod tests;
mod transitions;
