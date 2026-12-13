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
    pub fn backspace(&mut self) {
        if self.selected {
            self.clear_selection();
            return;
        }
        if crate::unicode_text::enabled() {
            let start = crate::unicode_text::previous(&self.value, self.caret);
            self.value.drain(start..self.caret);
            self.caret = start;
            return;
        }
        if let Some((index, _)) = self.value[..self.caret].char_indices().next_back() {
            self.value.drain(index..self.caret);
            self.caret = index;
        }
    }
    pub fn delete(&mut self) {
        if self.selected {
            self.clear_selection();
            return;
        }
        if crate::unicode_text::enabled() {
            let end = crate::unicode_text::next(&self.value, self.caret);
            self.value.drain(self.caret..end);
            return;
        }
        if let Some(c) = self.value[self.caret..].chars().next() {
            self.value.drain(self.caret..self.caret + c.len_utf8());
        }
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
    fn connect(&mut self, now: Duration) -> Event {
        let request = (|| -> sandbox_net::Result<_> {
            let selected = self.selected_server().ok_or("Select an available server")?;
            let target = std::net::SocketAddr::new(selected.address.parse()?, selected.port);
            let game = selected
                .game_endpoint
                .as_ref()
                .map(|(ip, port)| ip.parse().map(|ip| std::net::SocketAddr::new(ip, *port)))
                .transpose()?;
            sandbox_net::session::Login::new(
                target,
                game,
                &selected.wire_name,
                self.account.value.trim(),
                &self.password.value,
            )
        })();
        self.password = Input::default();
        match request {
            Ok(request) => {
                self.online_progress = None;
                self.online_phase = Some(sandbox_net::session::Phase::ConnectingAccount);
                self.page = Page::Loading(Destination::World, now);
                Event::Connect(request)
            }
            Err(error) => {
                self.error = Some(error.to_string());
                Event::None
            }
        }
    }
    pub fn progress(&self, now: Duration) -> f32 {
        if self.online {
            return self.online_progress.as_ref().map_or_else(
                || self.online_phase.map_or(0.0, |p| p.progress() * 0.45),
                |p| p.0.clamp(0.0, 1.0),
            );
        }
        if let Page::Loading(_, start) = self.page {
            (now.saturating_sub(start).as_secs_f32() / LOADING_TIME.as_secs_f32()).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
    pub fn update(&mut self, now: Duration, world_ready: bool) {
        if let Some(intro) = &self.intro {
            if !intro.finished(now) {
                return;
            }
            self.intro = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if self.online {
            return;
        }
        if self.has_modal() {
            return;
        }
        if let Page::Loading(destination, start) = self.page
            && now.saturating_sub(start) >= LOADING_TIME
            && (destination == Destination::Creation || world_ready)
        {
            self.page = match destination {
                Destination::Creation => Page::Class,
                Destination::World => Page::World,
            };
            self.edited();
        }
    }
    pub fn enter(&mut self, now: Duration) -> Event {
        if self.intro.is_some() {
            return Event::None;
        }
        if self.has_modal() {
            return self.apply(self.modal_action(), now);
        }
        if self.history_open && !self.history.is_empty() {
            return self.apply(Action::ChooseAccount(self.history_index), now);
        }
        let action = match self.page {
            Page::Login => Action::Login,
            Page::Class => Action::Next,
            Page::Details => Action::Create,
            Page::Confirm => Action::Accept,
            _ => return Event::None,
        };
        self.apply(action, now)
    }
    pub fn escape(&mut self, now: Duration) -> Event {
        if self.intro.is_some() {
            return Event::None;
        }
        if self.has_modal() {
            return self.apply(Action::DialogCancel, now);
        }
        if self.history_open {
            self.history_open = false;
            self.edited();
            return Event::None;
        }
        match self.page {
            Page::Login | Page::World => self.apply(Action::Exit, now),
            Page::Class | Page::Details | Page::Confirm => self.apply(Action::Back, now),
            Page::Loading(..) if self.online => {
                self.return_login();
                Event::Disconnect
            }
            Page::Loading(..) => Event::None,
        }
    }
    pub fn apply(&mut self, action: Action, now: Duration) -> Event {
        if self.intro.is_some() {
            return Event::None;
        }
        if self.page == Page::World
            && self.confirmation == Some(Confirmation::Exit)
            && action == Action::OfflineTraining
        {
            self.confirmation = None;
            self.notice = Some("Offline training is unavailable in this local preview.".into());
            self.revision = self.revision.wrapping_add(1);
            return Event::None;
        }
        if self.has_modal() {
            if !matches!(
                action,
                Action::Dismiss | Action::DialogAccept | Action::DialogCancel
            ) {
                return Event::None;
            }
            let accept =
                action == Action::DialogAccept && self.modal_action() == Action::DialogAccept;
            self.error = None;
            self.notice = None;
            let confirmation = self.confirmation.take();
            self.revision = self.revision.wrapping_add(1);
            if accept {
                match confirmation {
                    Some(Confirmation::Remember(name)) => {
                        self.history.retain(|old| !old.eq_ignore_ascii_case(&name));
                        self.history.insert(0, name);
                        self.history.truncate(10);
                        return Event::SaveHistory;
                    }
                    Some(Confirmation::Clear(name)) => {
                        self.history.retain(|old| !old.eq_ignore_ascii_case(&name));
                        self.account = Input::default();
                        self.password = Input::default();
                        self.focus = Field::Account;
                        return Event::SaveHistory;
                    }
                    Some(Confirmation::Exit) => return Event::Exit,
                    None => {}
                }
            }
            return Event::None;
        }
        self.error = None;
        self.revision = self.revision.wrapping_add(1);
        match (self.page, action) {
            (_, Action::Dismiss) => self.notice = None,
            (Page::Login, Action::ToggleHistory) => {
                self.history_open = !self.history_open;
                self.history_index = 0;
            }
            (Page::Login, Action::ChooseAccount(i)) if i < self.history.len() => {
                self.account.value = self.history[i].clone();
                self.account.caret = self.account.value.len();
                self.account.selected = false;
                self.focus = Field::Account;
                self.history_open = false;
            }
            (Page::Login, Action::Remember) => {
                let account = self.account.value.trim();
                if account.is_empty() {
                    self.error = Some("Enter an account name to remember.".into());
                } else {
                    self.history_open = false;
                    self.confirmation = Some(Confirmation::Remember(account.to_owned()));
                }
            }
            (Page::Login, Action::ClearAccount) => {
                let account = self.account.value.trim();
                self.history_open = false;
                if account.is_empty() {
                    self.error = Some("Select an account to clear.".into());
                } else {
                    self.confirmation = Some(Confirmation::Clear(account.to_owned()));
                }
            }
            (Page::Login, Action::Link(link)) => {
                self.history_open = false;
                self.notice=Some(if self.online {match link{Link::SignUp=>"Account registration is not available here.",Link::Purchase=>"DragonBall purchases are not available here.",Link::Help=>"Select your server and enter its account credentials. Press Escape while connecting to cancel. Start with --offline to use the separate local preview."}} else {match link{Link::SignUp=>"Account registration is unavailable in this local preview.",Link::Purchase=>"DragonBall purchases are unavailable in this local preview.",Link::Help=>"Select a server, enter preview credentials and press Enter. Choose a character, body size and name. Press F2 in the world to return to login."}}.into());
            }
            (_, Action::Exit) => {
                self.history_open = false;
                self.confirmation = Some(Confirmation::Exit);
            }
            (Page::Login, Action::Group(g)) if g < self.catalog.groups.len() => {
                self.group = g;
                self.server = 0;
                self.server_page = 0;
            }
            (Page::Login, Action::Server(s))
                if s < self.catalog.groups[self.group].servers.len() =>
            {
                self.server = s
            }
            (Page::Login, Action::GroupPage(next)) => {
                let max = self.catalog.groups.len().saturating_sub(1) / 16;
                self.group_page = if next {
                    (self.group_page + 1).min(max)
                } else {
                    self.group_page.saturating_sub(1)
                };
            }
            (Page::Login, Action::ServerPage(next)) => {
                let max = self.catalog.groups[self.group]
                    .servers
                    .len()
                    .saturating_sub(1)
                    / 12;
                self.server_page = if next {
                    (self.server_page + 1).min(max)
                } else {
                    self.server_page.saturating_sub(1)
                };
            }
            (Page::Login, Action::Focus(field @ (Field::Account | Field::Password))) => {
                self.focus = field
            }
            (Page::Details, Action::Focus(Field::Name)) => self.focus = Field::Name,
            (Page::Login, Action::Login) => {
                self.history_open = false;
                if self.account.value.trim().is_empty() || self.password.value.is_empty() {
                    self.error = Some("Enter an account and password.".into());
                } else if self.selected_server().is_none() {
                    self.error = Some("Select an available server.".into());
                } else if self.online {
                    return self.connect(now);
                } else {
                    self.password = Input::default();
                    self.page = Page::Loading(Destination::Creation, now);
                }
            }
            (Page::Class, Action::Card(card)) if card < 8 => {
                self.profession = card / 2;
                self.female = card % 2 == 1;
            }
            (Page::Details, Action::Large(large)) => self.large = large,
            (Page::Class, Action::Next) => {
                self.page = Page::Details;
                self.focus = Field::Name;
            }
            (Page::Class, Action::Back) => {
                self.return_login();
                if self.online {
                    return Event::Disconnect;
                }
            }
            (Page::Details, Action::Back) => self.page = Page::Class,
            (Page::Details, Action::Create) => {
                if self.name.value.trim().is_empty() {
                    self.error = Some("Choose a character name.".into());
                } else {
                    self.page = Page::Confirm;
                }
            }
            (Page::Confirm, Action::Cancel | Action::Back) => self.page = Page::Details,
            (Page::Confirm, Action::Accept) => {
                if self.online {
                    self.page = Page::Loading(Destination::World, now);
                    return Event::CreateOnline(self.created());
                }
                self.page = Page::Loading(Destination::World, now);
                return Event::Prepare(self.created());
            }
            _ => {}
        }
        Event::None
    }
}

#[cfg(test)]
#[path = "tests/frontend.rs"]
mod tests;
