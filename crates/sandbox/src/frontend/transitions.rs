use super::*;
impl Frontend {
    pub(super) fn connect(&mut self, now: Duration) -> Event {
        let request = (|| -> sandbox_net::Result<_> {
            let selected = self.selected_server().ok_or("Select an available server")?;
            match &self.profile {
                sandbox_net::profile::Profile::Legacy => {
                    let target =
                        std::net::SocketAddr::new(selected.address.parse()?, selected.port);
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
                }
                sandbox_net::profile::Profile::Modern(tls) => {
                    let target =
                        sandbox_net::profile::Endpoint::new(&selected.address, selected.port)?;
                    let game = selected
                        .game_endpoint
                        .as_ref()
                        .map(|(host, port)| sandbox_net::profile::Endpoint::new(host, *port))
                        .transpose()?;
                    sandbox_net::session::Login::modern(
                        target,
                        game,
                        tls.clone(),
                        &selected.wire_name,
                        self.account.value.trim(),
                        &self.password.value,
                    )
                }
            }
        })();
        self.password = Input::default();
        match request {
            Ok(request) => {
                self.online_progress = None;
                self.online_phase = Some(sandbox_net::session::Phase::ConnectingAccount);
                self.page = Page::Loading(Destination::World, now);
                Event::Connect(Box::new(request))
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
            && self.modal_action() == Action::DialogAccept
            && let Some(Confirmation::Training(offer, ..)) = &self.confirmation
        {
            let event = match action {
                Action::TrainingHelp => Some(Event::TrainingHelp(*offer)),
                Action::TrainingContinue
                    if matches!(offer, sandbox_net::session::training::Offer::Settle { .. }) =>
                {
                    self.return_login();
                    return Event::Disconnect;
                }
                Action::TrainingClose => Some(Event::TrainingClose),
                _ => None,
            };
            if let Some(event) = event {
                self.confirmation = None;
                self.edited();
                return event;
            }
        }
        if self.page == Page::World
            && self.confirmation == Some(Confirmation::Exit)
            && action == Action::OfflineTraining
        {
            self.confirmation = None;
            if self.online {
                self.edited();
                return Event::Training(None);
            }
            self.notice = Some("Offline training is unavailable in this local preview.".into());
            self.revision = self.revision.wrapping_add(1);
            return Event::None;
        }
        if self.page == Page::World
            && self.confirmation == Some(Confirmation::Exit)
            && action == Action::Logout
        {
            self.return_login();
            return Event::Disconnect;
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
                    Some(Confirmation::Training(offer, ..)) => return Event::Training(Some(offer)),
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
                self.notice=Some(if self.online {match link{Link::SignUp=>"Account registration is not available here.",Link::Purchase=>"DragonBall purchases are not available here.",Link::Help=>"Select your server and enter its account credentials. Press Escape while connecting to cancel. Start with --offline to use the separate local preview."}} else {match link{Link::SignUp=>"Account registration is unavailable in this local preview.",Link::Purchase=>"DragonBall purchases are unavailable in this local preview.",Link::Help=>"Select a server, enter preview credentials and press Enter. Choose a character, body size and name. Press Escape in the world to log out or exit."}}.into());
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
