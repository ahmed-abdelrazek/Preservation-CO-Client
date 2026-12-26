use super::*;
impl App {
    pub(super) fn update_status(&mut self) {
        let Some(session) = &self.session else {
            return;
        };
        let was_dead = self.is_dead();
        if let Some(status) = session.status(self.world_ui.status.as_ref().map(|s| s.revision)) {
            if let Some(renderer) = &mut self.renderer {
                renderer.set_ground_names(
                    status
                        .ground
                        .iter()
                        .filter_map(|i| {
                            Some((i.identity, self.world_ui.catalog.known_name(i.kind)?))
                        })
                        .collect(),
                );
                renderer.set_ground(
                    status
                        .ground
                        .iter()
                        .cloned()
                        .map(|i| {
                            let path = self.world_ui.catalog.floor_path(i.kind, i.color);
                            (i, path)
                        })
                        .collect(),
                );
            }
            if self.front.page == frontend::Page::World
                && let Some(audio) = &mut self.audio
            {
                audio.drops(&status.drops, self.player.position);
                audio.ko_count(status.xp_ko_count);
                audio.service_cues(&status.cues);
            }
            // Fireworks are placed against the view they were launched in, and
            // draw with or without an audio device.
            if self.front.page == frontend::Page::World
                && let Some(renderer) = &mut self.renderer
            {
                let (origin, view) = renderer.view(&self.map, self.player.position);
                if self
                    .fireworks
                    .launch(&status.cues, origin, view, Instant::now())
                {
                    renderer.request_fireworks(&mut self.assets, self.fireworks.colours());
                }
            }
            self.world_ui.catalog.prepare_colored(
                &mut self.assets,
                status
                    .items
                    .iter()
                    .chain(
                        status
                            .inspected_equipment
                            .iter()
                            .flat_map(|e| e.items.iter()),
                    )
                    .chain(&status.trade.partner_items)
                    .map(|i| (i.kind, i.color))
                    .chain(
                        status
                            .items
                            .iter()
                            .flat_map(|i| i.raw[24..26].iter().copied())
                            .filter(|code| !matches!(code, 0 | 255))
                            .map(|code| (700_000 + u32::from(code), 3)),
                    )
                    .chain(
                        status
                            .booth
                            .items
                            .iter()
                            .map(|i| (i.item_type, u16::from(i.color))),
                    ),
            );
            if let Some(w) = &status.warehouse {
                self.world_ui.catalog.prepare_colored(
                    &mut self.assets,
                    w.items.iter().map(|i| (i.kind, i.color())),
                );
            }
            let old = self.world_ui.status.as_ref();
            let rank = status
                .broadcast_rank
                .filter(|r| old.and_then(|s| s.broadcast_rank) != Some(*r));
            let delivered = status.broadcasts.last().map(|m| m.id)
                != old.and_then(|s| s.broadcasts.last()).map(|m| m.id);
            if let Some((_, place)) = rank {
                let _ =
                    session.push_system_notice(format!("Your broadcast is in position {place}."));
            }
            if (delivered || rank.is_some())
                && let world_ui::Command::Queue { mine, index } = self.world_ui.broadcast_query()
                && let Err(e) = session.broadcast_queue(mine, index)
            {
                self.front.notice = Some(e.to_string());
                self.front.edited();
            }
            if let Some(peer) = self.world_ui.open_whisper_peer()
                && status
                    .whispers
                    .iter()
                    .any(|w| w.peer.eq_ignore_ascii_case(peer) && w.unread > 0)
            {
                session.mark_whisper_read(peer);
            }
            if status.booth.own_booth && !self.world_ui.vending() {
                self.held = false;
                self.queued_jump = None;
                self.online_goal = None;
                self.pending_pickup = None;
                self.pending_attack = None;
                self.auto_path = None;
                self.autorun_started = None;
                self.player.stop();
            }
            let following = self.world_ui.social_ui.team_follow.is_some();
            self.world_ui.update(status);
            self.npc_dialog.update_progress(&self.world_ui);
            if following && self.world_ui.social_ui.team_follow.is_none() {
                session.stop();
                self.online_goal = None;
            }
        }
        if !was_dead && self.is_dead() {
            self.held = false;
            self.online_goal = None;
            self.queued_jump = None;
            self.pending_pickup = None;
            self.player.stop();
            session.stop();
            if self.npc_dialog.visible() {
                let _ = session.answer(self.npc_dialog.page.revision, 255, "");
            }
            self.auto_path = None;
            self.autorun_started = None;
            self.pending_attack = None;
            session.cancel_chase();
            if self.world_ui.service().is_some() {
                self.world_ui.close();
            }
        }
        if self.is_ghost() {
            if self.pre_ghost_running.is_none() {
                self.pre_ghost_running = Some(self.player.running);
            }
            if self.player.running {
                self.player.running = false;
                self.world_ui.set_running(false);
            }
        } else if let Some(saved) = self.pre_ghost_running.take() {
            self.player.running = saved;
            self.world_ui.set_running(saved);
        }
        if self
            .appearance_job
            .as_ref()
            .is_some_and(|job| job.is_finished())
        {
            let result = self
                .appearance_job
                .take()
                .expect("finished appearance job")
                .join();
            if self.world_ui.status.as_ref().map(|s| s.appearance_revision)
                != self.appearance_revision
            {
                self.human_look = None;
            } else {
                match result {
                    Ok(Ok(appearance)) => {
                        self.character = appearance.character;
                        self.portrait_character = appearance.portrait_character;
                        if let Some(renderer) = &mut self.renderer {
                            for (path, image) in appearance.textures {
                                renderer.prepare_texture(&path, Some(image));
                            }
                            renderer.reset_character();
                        }
                        if let Some(audio) = &mut self.audio {
                            audio.apply(appearance.audio);
                        }
                    }
                    _ => {
                        self.human_look = None;
                        self.front.notice=Some("The server changed your appearance, but its assets could not be loaded.".into());
                        self.front.edited();
                    }
                }
            }
        }
        let Some(status) = &self.world_ui.status else {
            return;
        };
        if self.world_ready
            && self.appearance_job.is_none()
            && Some(status.appearance_revision) != self.appearance_revision
            && let Some(movement) = session.movement()
        {
            let world = sandbox_net::packet::World {
                character: status.character.clone(),
                items: status.items.clone(),
                location: movement.location,
            };
            let flags = status.attributes.get(&26).copied().unwrap_or(0);
            let look = online_world::HumanLook::from_world(&world);
            self.appearance_revision = Some(status.appearance_revision);
            if self.human_look.as_ref() == Some(&look)
                && (self.portrait_character.is_some() || matches!(self.character.body_id, 1..=4))
                && let Some(ghost) = self.npcs.actors.ghosts.get(world.character.lookface, flags)
            {
                if self.character.body_id != ghost.character.body_id {
                    let mut model = ghost.character.clone();
                    model.name.clone_from(&world.character.name);
                    let previous = std::mem::replace(&mut self.character, model);
                    self.portrait_character.get_or_insert(previous);
                    if let Some(renderer) = &mut self.renderer {
                        renderer.reset_character();
                    }
                    if let Some(audio) = &mut self.audio {
                        audio.apply(ghost.audio.clone());
                    }
                }
            } else {
                // Revive Here can arrive as attributes alone, without a World event.
                // Show the matching portrait while the job refreshes audio and textures.
                if look.can_restore_portrait(
                    self.human_look.as_ref(),
                    world.character.lookface,
                    flags,
                ) && let Some(human) = self.portrait_character.take()
                {
                    self.character = human;
                    if let Some(renderer) = &mut self.renderer {
                        renderer.reset_character();
                    }
                }
                self.human_look = Some(look);
                let root = self.asset_root.clone();
                self.appearance_job = Some(std::thread::spawn(move || {
                    online_world::Appearance::prepare_with_flags(&root, &world, flags)
                        .map_err(|e| e.to_string())
                }));
            }
        }
        let health = status
            .attributes
            .get(&0)
            .copied()
            .unwrap_or(0)
            .min(u32::MAX as u64) as u32;
        let maximum = self
            .world_ui
            .maximum_health()
            .unwrap_or(0)
            .min(u32::MAX as u64) as u32;
        if (self.character.health, self.character.maximum_health) != (health, maximum) {
            self.character.health = health;
            self.character.maximum_health = maximum;
            if let Some(renderer) = &mut self.renderer {
                renderer.reset_character();
            }
        }
    }
    pub(super) fn ui_hit(&self) -> Option<frontend::Action> {
        if self.front.page == frontend::Page::World {
            world_dialog::hit(&self.front, self.cursor, self.viewport())
        } else {
            frontend_view::hit(&self.front, self.cursor, self.viewport())
        }
    }
    pub(super) fn viewport(&self) -> [f32; 2] {
        self.window.as_ref().map_or([1024.0, 768.0], |w| {
            let size = w.inner_size();
            display_scale::logical_size([size.width, size.height], self.scale)
        })
    }
    pub(super) fn front_event(&mut self, event: frontend::Event, event_loop: &ActiveEventLoop) {
        match event {
            frontend::Event::None => {}
            frontend::Event::TrainingHelp(offer) => {
                if let Some(s) = &self.session {
                    s.revisit_training(offer);
                }
                let topic = if matches!(offer, sandbox_net::session::training::Offer::Start(_)) {
                    47
                } else {
                    46
                };
                let command = self.world_ui.show_help(topic);
                self.world_ui_command(command, event_loop);
            }
            frontend::Event::TrainingClose => self.world_ui.push_local_notice(
                "Talk to the Offline TG Admin to calculate your offline training EXP.".into(),
            ),
            frontend::Event::Training(offer) => {
                if let Some(session) = &self.session
                    && let Err(err) = session.training_request(offer)
                {
                    self.front.notice = Some(err.to_string());
                    self.front.edited();
                }
            }
            frontend::Event::Disconnect => self.reset_online_session(),
            frontend::Event::Connect(login) => {
                if !self.front.online {
                    return;
                }
                self.reset_online_session();
                match sandbox_net::session::Session::start(*login) {
                    Ok(session) => self.session = Some(session),
                    Err(error) => {
                        self.front.return_login();
                        self.front.error = Some(format!("Could not start connection: {error}"));
                    }
                }
            }
            frontend::Event::Exit => event_loop.exit(),
            frontend::Event::SaveHistory => {
                if let Err(error) = account_history::write(&self.profile_path, &self.front.history)
                {
                    self.front.error = Some(format!("Could not save account history: {error}"));
                    self.front.revision += 1;
                }
            }
            frontend::Event::Prepare(created) => {
                self.world_ready = false;
                if !self.front.online && self.map.id == 1002 {
                    let path = self.profile_path.with_file_name("offline-town.json");
                    if path.is_file() {
                        let mut town = npc::Scene::default();
                        match super::run::town::populate(&path, &self.map, &mut town) {
                            Ok(()) => self.npcs = town,
                            Err(error) => eprintln!("Offline Twin City unavailable: {error}"),
                        }
                    }
                }
                let root = self.asset_root.clone();
                self.character_job = Some(std::thread::spawn(move || {
                    if ![10, 20, 40, 100].contains(&created.profession) {
                        return Err("Invalid starting profession".into());
                    }
                    let mut assets = Assets::open(&root).map_err(|e| e.to_string())?;
                    let mut character = character::Character::load_preview(
                        &mut assets,
                        created.body,
                        created.profession,
                    )
                    .map_err(|e| e.to_string())?;
                    character.name = created.name;
                    Ok(character)
                }));
            }
            frontend::Event::CreateOnline(created) => {
                let body = created.body + if created.body <= 2 { 2000 } else { 1000 };
                let result = self
                    .session
                    .as_ref()
                    .ok_or("Creation session is closed")
                    .and_then(|session| {
                        session
                            .create_character(&created.name, body as u16, created.profession)
                            .map_err(|_| "Character creation request was not accepted")
                    });
                if let Err(error) = result {
                    self.front.page = frontend::Page::Details;
                    self.front.error = Some(error.into());
                }
            }
        }
    }
    pub(super) fn front_key(
        &mut self,
        event: &winit::event::KeyEvent,
        event_loop: &ActiveEventLoop,
    ) {
        let now = self.front_started.elapsed();
        let page = self.front.page;
        if self.front.has_modal()
            && !matches!(
                event.physical_key,
                PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Escape)
            )
        {
            return;
        }
        match event.physical_key {
            PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) if !event.repeat => {
                let cue = if self.front.has_modal() {
                    self.front.modal_action()
                } else if self.front.history_open {
                    frontend::Action::ChooseAccount(self.front.history_index)
                } else {
                    match self.front.page {
                        frontend::Page::Login => frontend::Action::Login,
                        frontend::Page::Class => frontend::Action::Next,
                        frontend::Page::Details => frontend::Action::Create,
                        _ => frontend::Action::Accept,
                    }
                };
                self.frontend_audio.click(
                    self.audio.as_ref().and_then(|a| a.mixer()),
                    self.front.page,
                    cue,
                );
                let action = self.front.enter(now);
                self.front_event(action, event_loop);
            }
            PhysicalKey::Code(KeyCode::Escape) if !event.repeat => {
                if self.front.has_modal() {
                    self.frontend_audio.click(
                        self.audio.as_ref().and_then(|a| a.mixer()),
                        page,
                        frontend::Action::DialogCancel,
                    );
                }
                self.ui_pressed = None;
                self.front.pressed = None;
                if page == frontend::Page::World {
                    self.held = false;
                    self.queued_jump = None;
                    self.player.stop();
                    if let Some(session) = &self.session {
                        session.stop();
                    }
                    self.online_goal = None;
                    self.cancel_auto_path();
                    self.pending_pickup = None;
                }
                let event = self.front.escape(now);
                self.front.hover = self.ui_hit();
                self.front_event(event, event_loop);
            }
            PhysicalKey::Code(KeyCode::Tab) => self.front.tab(self.modifiers.shift_key()),
            PhysicalKey::Code(KeyCode::ArrowDown | KeyCode::ArrowUp)
                if self.front.page == frontend::Page::Login
                    && self.front.focus == frontend::Field::Account =>
            {
                if !self.front.history_open {
                    self.front.history_open = true;
                    self.front.history_index = 0;
                } else if !self.front.history.is_empty() {
                    let len = self.front.history.len();
                    self.front.history_index =
                        if event.physical_key == PhysicalKey::Code(KeyCode::ArrowDown) {
                            (self.front.history_index + 1) % len
                        } else {
                            (self.front.history_index + len - 1) % len
                        };
                }
                self.front.edited();
            }
            _ => {
                let control = self.modifiers.control_key();
                let visual = self.front.focus != frontend::Field::Password;
                if let Some(input) = self.front.input() {
                    match event.physical_key {
                        PhysicalKey::Code(key @ (KeyCode::Backspace | KeyCode::Delete)) => {
                            let changed = if key == KeyCode::Backspace {
                                input.backspace()
                            } else {
                                input.delete()
                            };
                            // start.dat sprite 373 plays the typing cue on text changes.
                            if changed && page == frontend::Page::Login {
                                self.frontend_audio
                                    .typing(self.audio.as_ref().and_then(|a| a.mixer()), page);
                            }
                        }
                        PhysicalKey::Code(KeyCode::ArrowLeft) => {
                            if let Some(caret) = visual
                                .then(|| {
                                    unicode_text::visual_move(&input.value, input.caret, false)
                                })
                                .flatten()
                            {
                                input.caret = caret;
                                input.selected = false;
                            } else {
                                input.left();
                            }
                        }
                        PhysicalKey::Code(KeyCode::ArrowRight) => {
                            if let Some(caret) = visual
                                .then(|| unicode_text::visual_move(&input.value, input.caret, true))
                                .flatten()
                            {
                                input.caret = caret;
                                input.selected = false;
                            } else {
                                input.right();
                            }
                        }
                        PhysicalKey::Code(KeyCode::Home) => {
                            input.caret = 0;
                            input.selected = false;
                        }
                        PhysicalKey::Code(KeyCode::End) => {
                            input.caret = input.value.len();
                            input.selected = false;
                        }
                        PhysicalKey::Code(KeyCode::KeyA) if control => input.selected = true,
                        _ if !control && !self.modifiers.alt_key() => {
                            if let Some(text) = &event.text {
                                self.frontend_audio
                                    .typing(self.audio.as_ref().and_then(|a| a.mixer()), page);
                                input.insert(text);
                            }
                        }
                        _ => {}
                    }
                    self.front.edited();
                }
            }
        }
    }
}
