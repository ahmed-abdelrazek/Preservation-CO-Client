use super::*;
impl View {
    pub(in super::super) fn board_query(&mut self) -> Command {
        if self.panel != Some(Panel::Messages) {
            return Command::None;
        }
        let c = &mut self.social_ui.comm;
        c.selected = None;
        c.editing = false;
        c.reading = None;
        Command::Board {
            channel: 2201 + c.category as u16,
            index: c.page as u16,
            action: 2,
            name: String::new(),
        }
    }
    pub fn broadcast_query(&self) -> Command {
        let c = &self.social_ui.comm;
        if self.broadcasts_open && c.tab < 2 {
            Command::Queue {
                mine: c.tab == 1,
                index: (c.offset / 10) as u32,
            }
        } else {
            Command::None
        }
    }
    pub(in super::super) fn communication_action(&mut self, a: Control) -> Command {
        self.revision = self.revision.wrapping_add(1);
        let ui = &mut self.social_ui;
        let c = &mut ui.comm;
        match a {
            Background | Window | List => {}
            Conceal => c.strip.toggle(),
            More => c.strip.more(),
            ListPage(next) => c.strip.page(next),
            Settings => {
                c.settings = false;
                c.palette = None
            }
            History => {
                ui.chat_log_open = !ui.chat_log_open;
                c.dates_open = false;
                c.scroll = 0;
            }
            Filter => ui.blacklist_open = true,
            Toggle(i) => c.toggled[i] = !c.toggled[i],
            FriendsOnly => c.friends_only = !c.friends_only,
            Palette(i) => c.palette = (c.palette != Some(i)).then_some(i),
            Color(j) => {
                if let Some(i) = c.palette.take() {
                    c.colors[i] = Some(j)
                }
            }
            Record | Delete(_) => {
                if a == Record {
                    c.recording = !c.recording
                } else if a == Delete(true) {
                    c.log.clear();
                    c.date = None;
                } else {
                    let date = c.date.clone().or_else(|| c.log.last().map(|r| r.0.clone()));
                    c.log.retain(|r| {
                        Some(&r.0) != date.as_ref() || (c.filter != 0 && r.2 != c.filter)
                    });
                }
                c.scroll = 0;
                if let Some(s) = &self.status
                    && let Err(e) = self.save_log(s.character.identity)
                {
                    return Command::Notice(e.to_string());
                }
            }
            Dates => c.dates_open = !c.dates_open,
            Date(i) => {
                self.social_ui.comm.date = self.log_dates().get(i).map(|d| d.to_string());
                self.social_ui.comm.dates_open = false;
                self.social_ui.comm.scroll = 0;
            }
            LogFilter(i) => {
                c.filter = LOG[i];
                c.scroll = 0;
                c.dates_open = false;
            }
            Scroll(older) => {
                let pos = if older {
                    c.scroll + 1
                } else {
                    c.scroll.saturating_sub(1)
                };
                self.social_ui.comm.scroll = pos.min(self.log_rows().count().saturating_sub(1));
            }
            BroadcastClose => self.broadcasts_open = false,
            Tab(i) => {
                c.tab = i;
                c.offset = 0;
                return self.broadcast_query();
            }
            Page(next) => {
                if next && self.broadcast_rows().len() < 10 {
                    return Command::None;
                }
                let c = &mut self.social_ui.comm;
                c.offset = if next {
                    (c.offset + 10).min(65530)
                } else {
                    c.offset.saturating_sub(10)
                };
                return self.broadcast_query();
            }
            Promote(i, first) => {
                let selected = self
                    .pending_broadcasts()
                    .nth(i)
                    .filter(|r| {
                        r.position > 0
                            && self
                                .status
                                .as_ref()
                                .is_some_and(|s| s.character.identity == r.sender_id)
                    })
                    .cloned();
                if let Some(row) = selected {
                    self.social_ui.promotion = Some(sandbox_net::communication::Promotion {
                        id: row.id,
                        position: row.position,
                        first,
                    });
                }
            }
            Contact(i) => {
                if let Some((peer, _)) = self.broadcast_rows().get(i) {
                    let peer = peer.clone();
                    self.open_whisper(&peer);
                    return Command::MarkWhisperRead(peer);
                }
            }
            BoardClose => {
                c.editing = false;
                c.reading = None;
                c.selected = None;
                ui.active_input = None;
                self.panel = None;
                c.editing = false;
            }
            Category(i) => {
                ui.active_input = None;
                c.category = i;
                c.page = 0;
                return self.board_query();
            }
            BoardPage(next) => {
                if next && self.board_rows().len() < 8 {
                    return Command::None;
                }
                let c = &mut self.social_ui.comm;
                c.page = if next {
                    (c.page + 8).min(65528)
                } else {
                    c.page.saturating_sub(8)
                };
                return self.board_query();
            }
            Row(i) => self.social_ui.comm.selected = self.board_rows().get(i).map(|r| r.0.clone()),
            Refresh => {
                c.page = 0;
                return self.board_query();
            }
            Compose => {
                c.reading = None;
                c.editing = true;
                ui.active_input = Some(Field::Board);
            }
            Cancel => {
                c.editing = false;
                c.reading = None;
                ui.active_input = None;
            }
            Publish => {
                if !c.editing || c.draft.trim().is_empty() {
                    return Command::None;
                }
                c.editing = false;
                c.page = 0;
                c.selected = None;
                ui.active_input = None;
                return Command::SendChat {
                    channel: 2201 + c.category as u16,
                    recipient: String::new(),
                    message: std::mem::take(&mut c.draft),
                };
            }
            Watch | Remove => {
                let Some(name) = c.selected.clone() else {
                    return Command::Notice("Select a message first.".into());
                };
                if a == Remove
                    && !self
                        .status
                        .as_ref()
                        .is_some_and(|s| s.character.name == name)
                {
                    return Command::Notice("You can only delete your own message.".into());
                }
                let channel = 2201 + c.category as u16;
                if !self.status.as_ref().is_some_and(|s| {
                    s.board.channel == channel
                        && usize::from(s.board.index) == c.page
                        && s.board.rows.iter().any(|r| r.0 == name)
                }) {
                    c.selected = None;
                    return Command::Notice(
                        "The message list changed. Select a message again.".into(),
                    );
                }
                if a == Remove {
                    ui.removing_post = Some((channel, c.page as u16, name));
                    return Command::None;
                }
                if a == Watch {
                    c.reading = Some(
                        self.status
                            .as_ref()
                            .and_then(|s| s.social.board_body.as_ref())
                            .map_or(0, |m| m.id),
                    );
                }
                return Command::Board {
                    channel: 2201 + c.category as u16,
                    index: c.page as u16,
                    action: 4,
                    name,
                };
            }
            Peer(id) | ListPeer(id) => {
                if let Some(peer) = c.strip.peer(id) {
                    self.open_whisper(&peer);
                    return Command::MarkWhisperRead(peer);
                }
            }
            Input => return self.handle_social_action(Action::WhisperInputFocus),
            Send => return self.handle_social_action(Action::WhisperSend),
            Minimize => return self.handle_social_action(Action::WhisperMinimize),
            End => {
                if let Some(peer) = c.peer.take() {
                    c.strip.remove(&peer);
                    c.drafts.remove(&peer);
                }
                ui.whisper_input.clear();
                ui.active_input = None;
                c.faces = None;
                ui.whisper_minimized = false;
            }
            Emotes => c.faces = if c.faces.is_some() { None } else { Some(0) },
            Emote(i) => {
                if ui.whisper_input.chars().count() <= 117 {
                    ui.whisper_input.push_str(&format!("#{i:02}"))
                }
                ui.active_input = Some(Field::Whisper);
                c.faces = None;
            }
            Turn(next) => {
                let page = c.faces.unwrap_or(0);
                c.faces = Some((page + if next { 1 } else { 2 }) % 3);
            }
            Block => {
                ui.blacklist_open = !ui.blacklist_open;
                if ui.blacklist_open {
                    ui.blacklist_input = c.peer.clone().unwrap_or_default();
                }
            }
            BlockName => return self.handle_social_action(Action::BlacklistInputFocus),
            BlackRow(i) => {
                if let Some(name) = self.status.as_ref().and_then(|s| s.blacklist.get(i)) {
                    ui.blacklist_input = name.clone()
                }
            }
            Add => return self.handle_social_action(Action::BlacklistAdd),
            Unblock => {
                if let Some(i) = self.status.as_ref().and_then(|s| {
                    s.blacklist
                        .iter()
                        .position(|n| n.eq_ignore_ascii_case(ui.blacklist_input.trim()))
                }) {
                    return self.handle_social_action(Action::BlacklistRemove(i));
                }
            }
            Details => {
                if let Some(name) = c.peer.clone()
                    && let Some(s) = &self.status
                {
                    let id = s
                        .social
                        .whisper_profiles
                        .get(&name.to_ascii_lowercase())
                        .map(|p| p.identity)
                        .or_else(|| {
                            s.social
                                .friends
                                .values()
                                .find(|f| f.name.eq_ignore_ascii_case(&name))
                                .map(|f| f.identity)
                        })
                        .or_else(|| {
                            s.team
                                .members
                                .iter()
                                .find(|f| f.name.eq_ignore_ascii_case(&name))
                                .map(|f| f.identity)
                        });
                    if let Some(id) = id {
                        ui.whisper_minimized = true;
                        ui.active_input = None;
                        c.faces = None;
                        return Command::InspectPeer(id, name);
                    }
                }
                return Command::Notice("Player information unavailable.".into());
            }
            Heart | HelpWindow => {}
            Help(id) => return self.show_help(id),
            HelpMore => return self.show_help(0),
            HelpTrack => self.help_track(),
            HelpClose => c.help = None,
        }
        Command::None
    }
    pub fn restore_communication(&mut self, ch: u16, peer: &str, text: &str) -> bool {
        let ui = &mut self.social_ui;
        if (2201..=2205).contains(&ch) {
            ui.comm.editing = true;
            ui.active_input = Some(Field::Board);
            ui.comm.draft = text.into();
        } else if ch == 2001
            && ui.comm.peer.as_deref() == Some(peer)
            && ui.active_input == Some(Field::Whisper)
        {
            ui.whisper_input = text.into();
        } else {
            return false;
        }
        self.revision = self.revision.wrapping_add(1);
        true
    }
    pub(in super::super) fn close_communication(&mut self) -> bool {
        let ui = &mut self.social_ui;
        if ui.comm.help.take().is_some() {
            return true;
        }
        if ui.comm.strip.close_list() {
            return true;
        }
        if ui.chat_log_open {
            ui.chat_log_open = false
        } else if ui.blacklist_open {
            ui.blacklist_open = false
        } else if ui.comm.faces.take().is_some() || ui.comm.palette.take().is_some() {
            return true;
        } else if ui.comm.peer.is_some() && !ui.whisper_minimized {
            ui.whisper_minimized = true;
        } else if ui.comm.settings {
            ui.comm.settings = false;
        } else if self.panel == Some(Panel::Messages)
            && (ui.comm.editing || ui.comm.reading.is_some())
        {
            ui.comm.reading = None;
            ui.comm.editing = false
        } else {
            return false;
        }
        ui.active_input = None;
        true
    }
}
