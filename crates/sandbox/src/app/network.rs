use super::*;
impl App {
    /// The pointer is over the game world, not a window, dialog or the minimap.
    pub(super) fn pointer_in_world(&self) -> bool {
        self.focused
            && self.world_ready
            && self.front.online
            && self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && !self.world_ui.contains(self.cursor, self.viewport())
            && !self.npc_dialog.contains(self.cursor, self.viewport())
            && self
                .renderer
                .as_ref()
                .is_some_and(|r| !r.minimap_contains(self.cursor))
    }
    pub(super) fn floor_hover(&self) -> Option<u32> {
        if !self.pointer_in_world() {
            return None;
        }
        let renderer = self.renderer.as_ref()?;
        renderer.ground_at(
            renderer::Scene {
                map: &self.map,
                character: &self.character,
                player: &self.player.pose(),
                npcs: &self.npcs,
            },
            self.cursor,
        )
    }
    pub(super) fn world_ui_command(
        &mut self,
        command: world_ui::Command,
        event_loop: &ActiveEventLoop,
    ) {
        self.cancel_attack_intent();
        if self.world_ui.modal() || matches!(&command, world_ui::Command::Exit) {
            self.held = false;
            self.online_goal = None;
            self.pending_pickup = None;
            self.queued_jump = None;
            self.player.stop();
            if let Some(session) = &self.session {
                session.stop();
            }
        }
        match command {
            world_ui::Command::CastSelf(skill) => {
                if let Some(session) = &self.session
                    && let Some(m) = session.movement()
                    && let Some(status) = session.status(None)
                    && self.world_ui.skill_enabled_for(&status, skill)
                    && let Err(error) = session.cast(skill, m.identity, m.destination())
                {
                    eprintln!("Skill activation: {error}");
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Purchase {
                revision,
                npc,
                item,
                quantity,
            } => {
                if let Err(e) = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "An online character is required".into())
                    .and_then(|s| s.purchase(revision, npc, item, quantity))
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::OpenMall => {
                if !self.front.online || self.session.is_none() {
                    self.front.notice =
                        Some("The Shopping Mall requires an online character.".into());
                    self.front.edited();
                } else {
                    self.held = false;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    if let Some(session) = &self.session {
                        session.stop();
                    }
                    if !self
                        .world_ui
                        .shop(sandbox_net::items::MALL_ID, &mut self.assets)
                    {
                        self.front.notice =
                            Some("The Shopping Mall catalog is unavailable.".into());
                        self.front.edited();
                    }
                }
            }
            world_ui::Command::Repair {
                revision,
                npc,
                item,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Repair requires an online character".into())
                    .and_then(|s| s.repair_request(revision, npc, item));
                if let Err(error) = result {
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Social(action) => {
                self.held = false;
                self.online_goal = None;
                self.pending_pickup = None;
                self.queued_jump = None;
                if self.front.online {
                    if let Some(session) = &self.session
                        && let Err(error) = session.social(action)
                    {
                        self.front.notice = Some(error.to_string());
                        self.front.edited();
                    }
                } else {
                    self.player.play_social(action);
                }
            }
            world_ui::Command::WalkRun => {
                self.player.running = !self.player.running;
                self.world_ui.set_running(self.player.running);
                if self.front.online
                    && let Some((target, _, false)) = self.online_goal
                {
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.move_online_to(target, false);
                }
            }
            world_ui::Command::ToggleMinimap(visible) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.minimap_visible = visible;
                }
            }
            world_ui::Command::ToggleInspect(active) => {
                if !active && let Some(session) = &self.session {
                    session.clear_inspected_equipment();
                }
            }
            world_ui::Command::ToggleScreenMove(active) => {
                if !active && let Some(renderer) = &mut self.renderer {
                    renderer.camera_pan = [0.0, 0.0];
                }
            }
            world_ui::Command::CloseInspect => {
                if let Some(session) = &self.session {
                    session.clear_inspected_equipment();
                }
            }
            world_ui::Command::AutoPath(target) => {
                self.start_auto_path(target);
            }
            world_ui::Command::Bank {
                npc,
                amount,
                withdraw,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Warehouse actions require an online character".into())
                    .and_then(|s| s.warehouse_money(npc, amount, withdraw));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Warehouse {
                revision,
                npc,
                action,
                item,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Warehouse actions require an online character".into())
                    .and_then(|s| s.warehouse_request(npc, action, item, Some(revision)));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Drop { revision, identity } => {
                use std::hash::BuildHasher;
                let seed = std::collections::hash_map::RandomState::new().hash_one(identity);
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Dropping requires an online character".into())
                    .and_then(|s| {
                        let m = s.movement().ok_or("World is not ready")?;
                        let npcs = s.npcs(None).ok_or("NPC state is not ready")?;
                        let snapshot = s.status(None).ok_or("Character state is not ready")?;
                        let origin = [m.location.x, m.location.y];
                        let target = sandbox_net::items::drop_tile_random(origin, seed, |p| {
                            self.map.walkable([i32::from(p[0]), i32::from(p[1])])
                                && !npcs.npcs.iter().any(|n| [n.x, n.y] == p)
                                && !snapshot.ground.iter().any(|i| [i.x, i.y] == p)
                        })
                        .ok_or("No empty nearby tile is available for this item")?;
                        s.item_request(
                            revision,
                            identity,
                            3,
                            sandbox_net::items::drop_position(target[0], target[1]),
                        )
                    });
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Shop {
                revision,
                npc,
                item,
                sell,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Shop actions require an online character".into())
                    .and_then(|s| s.shop_request(revision, npc, item, sell));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Allocate { revision, points } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Attribute allocation requires an online character".into())
                    .and_then(|s| s.allocate(revision, points));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                } else {
                    self.world_ui.allocation_sent(points);
                }
            }
            world_ui::Command::Item {
                revision,
                identity,
                kind,
                parameter,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Item actions require an online character".into())
                    .and_then(|s| s.item_request(revision, identity, kind, parameter));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::None => {}
            world_ui::Command::Notice(text) => {
                if let Some(session) = &self.session {
                    let _ = session.push_system_notice(text);
                } else {
                    self.world_ui.push_local_notice(text);
                }
            }
            world_ui::Command::Exit => {
                self.world_ui.close();
                let event = self
                    .front
                    .apply(frontend::Action::Exit, self.front_started.elapsed());
                self.front_event(event, event_loop);
            }
            world_ui::Command::Resize(size) => {
                if let Some(window) = &self.window {
                    window.set_fullscreen(None);
                    let _ =
                        window.request_inner_size(winit::dpi::LogicalSize::new(size[0], size[1]));
                }
            }
            world_ui::Command::Fullscreen => {
                if let Some(window) = &self.window {
                    window.set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
                }
            }
        }
    }
    pub(super) fn update_status(&mut self) {
        let Some(session) = &self.session else {
            return;
        };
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
            self.world_ui.catalog.prepare_colored(
                &mut self.assets,
                status.items.iter().map(|i| (i.kind, i.color)),
            );
            if let Some(w) = &status.warehouse {
                self.world_ui.catalog.prepare_colored(
                    &mut self.assets,
                    w.items.iter().map(|i| (i.kind, i.color())),
                );
            }
            self.world_ui.update(status);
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
                == self.appearance_revision
            {
                match result {
                    Ok(Ok(appearance)) => {
                        self.character = appearance.character;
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
            let root = self.asset_root.clone();
            self.appearance_revision = Some(status.appearance_revision);
            self.appearance_job = Some(std::thread::spawn(move || {
                online_world::Appearance::prepare_with_flags(&root, &world, flags)
                    .map_err(|e| e.to_string())
            }));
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
            frontend::Event::Disconnect => self.reset_online_session(),
            frontend::Event::Connect(login) => {
                self.reset_online_session();
                match sandbox_net::session::Session::start(
                    self.asset_root.join("Conquer.exe"),
                    login,
                ) {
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
                        PhysicalKey::Code(KeyCode::Backspace) => input.backspace(),
                        PhysicalKey::Code(KeyCode::Delete) => input.delete(),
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
    pub(super) fn poll_network(&mut self) {
        let events = self
            .session
            .as_ref()
            .map_or_else(Vec::new, |s| s.events.try_iter().take(16).collect());
        for event in events {
            match event {
                sandbox_net::session::Event::Phase(phase) => {
                    self.front.online_phase = Some(phase);
                    self.front.revision = self.front.revision.wrapping_add(1);
                }
                sandbox_net::session::Event::Character(character) => {
                    if self.warmup_check.is_some() && character.name != "Test[PM]" {
                        self.online_load_failed(
                            "Warm-up check expected the private Test[PM] fixture".into(),
                        );
                        continue;
                    }
                    eprintln!(
                        "Received character {} (level {})",
                        character.name, character.level
                    );
                    self.front.revision = self.front.revision.wrapping_add(1);
                }
                sandbox_net::session::Event::CreationRequired => {
                    self.front.page = frontend::Page::Class;
                    self.front.online_phase = None;
                    self.front.online_progress = None;
                    self.front.edited();
                }
                sandbox_net::session::Event::CreationRejected(error) => {
                    self.front.page = frontend::Page::Details;
                    self.front.error = Some(error);
                    self.front.edited();
                }
                sandbox_net::session::Event::CreationAccepted => {
                    self.front.page = frontend::Page::Loading(
                        frontend::Destination::World,
                        self.front_started.elapsed(),
                    );
                    self.front.online_phase =
                        Some(sandbox_net::session::Phase::WaitingForCharacter);
                    self.front.edited();
                }
                sandbox_net::session::Event::World(world) => {
                    self.world_started = Some(Instant::now());
                    if let Some(renderer) = &self.renderer {
                        // Art last drawn before this load belongs to the old map.
                        self.texture_floor = renderer.frame();
                    }
                    eprintln!(
                        "Preparing server map {} at ({},{})",
                        world.location.map, world.location.x, world.location.y
                    );
                    self.world_transfer = self.front.page == frontend::Page::World;
                    self.transfer_presented = false;
                    let appearance_revision = self
                        .session
                        .as_ref()
                        .and_then(|s| s.status(None))
                        .map(|s| s.appearance_revision);
                    let reuse = online_world::Reuse {
                        character: (self.world_transfer
                            && appearance_revision.is_some()
                            && self.appearance_revision == appearance_revision
                            && self.appearance_job.is_none())
                        .then(|| self.character.clone()),
                        textures: if self.world_transfer {
                            self.renderer
                                .as_ref()
                                .map_or_else(Default::default, |r| r.prepared_paths())
                        } else {
                            Default::default()
                        },
                    };
                    self.appearance_job = None;
                    self.appearance_revision = appearance_revision;
                    self.world_handoff = None;
                    if let Some(renderer) = &mut self.renderer {
                        renderer.stop_streaming();
                    }
                    if !self.world_transfer {
                        self.front.page = frontend::Page::Loading(
                            frontend::Destination::World,
                            self.front_started.elapsed(),
                        );
                    }
                    self.front.online_phase = Some(sandbox_net::session::Phase::WorldReceived);
                    self.front.notice = None;
                    self.front.confirmation = None;
                    self.front.edited();
                    self.world_ready = false;
                    self.held = false;
                    self.queued_jump = None;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.npcs = npc::Scene::default();
                    self.npc_dialog
                        .replace(&mut self.assets, sandbox_net::dialog::Snapshot::default());
                    let root = self.asset_root.clone();
                    let progress = Arc::new(online_world::Progress::default());
                    self.world_progress = Some(progress.clone());
                    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
                    self.world_textures = Some(receiver);
                    let viewport = self.viewport();
                    self.world_job = Some(std::thread::spawn(move || {
                        online_world::Loaded::prepare_with_reuse(
                            &root, &world, &progress, sender, viewport, reuse,
                        )
                        .map_err(|e| e.to_string())
                    }));
                }
                sandbox_net::session::Event::Failed(error) => {
                    eprintln!("Online session failed: {error}");
                    self.reset_online_session();
                    self.front.return_login();
                    self.front.error = Some(format!("Connection failed: {error}"));
                }
            }
        }
        let mut textures_pending = self.world_textures.is_some();
        if let (Some(receiver), Some(renderer)) = (&self.world_textures, &mut self.renderer) {
            let started = Instant::now();
            for _ in 0..2 {
                match receiver.try_recv() {
                    Ok((path, image)) => {
                        renderer.prepare_texture(&path, image);
                        if let Some(progress) = &self.world_progress {
                            progress
                                .uploaded
                                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        textures_pending = true;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        textures_pending = false;
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                }
                if started.elapsed() >= Duration::from_millis(4) {
                    break;
                }
            }
        }
        if let Some(progress) = &self.world_progress {
            self.front.online_progress = Some(progress.status());
        }
        if !textures_pending && self.world_job.as_ref().is_some_and(|job| job.is_finished()) {
            let result = self.world_job.take().expect("finished world job").join();
            match result {
                Ok(Ok(mut world)) if self.session.is_some() => {
                    if let (Some(renderer), Some(assets)) =
                        (&mut self.renderer, world.stream_assets.take())
                        && let Err(error) = renderer.enable_streaming(assets)
                    {
                        self.online_load_failed(error.to_string());
                        return;
                    }
                    self.map = world.map;
                    self.region_tracker.enter_map(self.map.id);
                    self.cancel_auto_path();
                    self.autorun_end = None;
                    self.character = world.character;
                    self.player = world.player;
                    if let Some(audio) = &mut self.audio {
                        audio.reset_combat();
                    }
                    self.previous_pose = self.player.pose();
                    self.initial_spawn = self.player.cell();
                    self.held = false;
                    self.queued_jump = None;
                    self.clock.reset();
                    self.last = Instant::now();
                    if let Some(renderer) = &mut self.renderer {
                        if !world.appearance_reused {
                            renderer.reset_character();
                        }
                        renderer.set_map_effects(std::mem::take(&mut world.effects));
                        renderer.prepare_minimap(self.map.id, world.minimap.take());
                        // Resident textures the loader skipped as already uploaded.
                        renderer.touch_textures(&world.retained);
                    }
                    if let (Some(audio), Some(prepared)) = (&mut self.audio, world.audio.take()) {
                        audio.apply(prepared);
                    }
                    self.world_ready = false;
                    self.world_progress = None;
                    self.world_textures = None;
                    self.world_handoff = Some(world_handoff::Handoff {
                        requires_loading_frame: !self.world_transfer,
                        transfer_presented: self.transfer_presented,
                        animations_warmed: world.appearance_reused,
                        started: self.world_started.take().unwrap_or_else(Instant::now),
                        ..Default::default()
                    });
                    self.front.online_progress = Some((0.95, String::new()));
                    self.front.edited();
                }
                Ok(Err(error)) => self.online_load_failed(error),
                Err(_) => self.online_load_failed("Online world asset worker failed".into()),
                _ => {}
            }
        }
    }
    pub(super) fn update_world_handoff(&mut self) -> Result<()> {
        let Some(gate) = &mut self.world_handoff else {
            return Ok(());
        };
        let Some(renderer) = &mut self.renderer else {
            return Ok(());
        };
        renderer.poll_gpu()?;
        if gate.revision != self.npcs.revision || !self.npcs.ready() || !renderer.assets_ready() {
            if gate.fence.is_some() {
                gate.invalidate();
            }
            gate.revision = self.npcs.revision;
        }
        if gate.ready() {
            let points = self
                .map
                .data
                .portals
                .iter()
                .filter_map(|p| Some([u16::try_from(p.x).ok()?, u16::try_from(p.y).ok()?]))
                .collect();
            if let Some(session) = &self.session
                && session.configure_portals(self.map.id, points)?
            {
                // Lets the session worker re-plan a chase between completed steps.
                let map = &self.map;
                if let Some(grid) =
                    sandbox_net::pathing::Grid::new(map.data.width, map.data.height, |x, y| {
                        map.walkable([x as i32, y as i32])
                    })
                {
                    session.set_walk_grid(map.id, grid);
                }
                if let Some(check) = &mut self.warmup_check {
                    let snapshot = session.movement().ok_or("Missing warm-up movement state")?;
                    check.input_ready = session.plan(sandbox_net::movement::Plan::Route {
                        epoch: snapshot.epoch,
                        from: snapshot.destination(),
                        cells: Vec::new(),
                        running: false,
                        durations: [Duration::from_millis(200); 4],
                    })?;
                    check.handoff = Some(
                        serde_json::json!({"passes":gate.passes,"gpuComplete":gate.gpu_ready(),"barPresented":gate.bar_presented,"barComplete":self.front_view.loading_complete(),"npcsReady":self.npcs.ready(),"texturesIdle":renderer.assets_ready(),"warmupSeconds":gate.started.elapsed().as_secs_f64()}),
                    );
                }
                eprintln!(
                    "World handoff ready after {:.2}s: GPU complete, NPCs ready, {}",
                    gate.started.elapsed().as_secs_f64(),
                    if gate.requires_loading_frame {
                        "full bar presented"
                    } else {
                        "direct map transfer"
                    }
                );
                let freed = renderer.trim_textures(self.texture_floor);
                if freed > 0 {
                    eprintln!("Released {freed} previous-map GPU textures");
                }
                self.world_ready = true;
                self.world_transfer = false;
                self.front.page = frontend::Page::World;
                self.front.online_phase = None;
                self.front.online_progress = None;
                self.front.notice = None;
                self.front.edited();
                self.held = false;
                self.online_goal = None;
                self.pending_pickup = None;
                self.queued_jump = None;
                self.last = Instant::now();
                self.frame_stats_since = self.last;
                self.frame_stats_count = 0;
                self.clock.reset();
                self.previous_pose = self.player.pose();
                self.world_handoff = None;
            }
            return Ok(());
        }
        if gate.gpu_ready() {
            self.front.online_progress = Some((1.0, String::new()));
            return Ok(());
        }
        if gate.fence.is_some() {
            return Ok(());
        }
        if gate
            .last_draw
            .is_some_and(|last| last.elapsed() < Duration::from_millis(33))
        {
            return Ok(());
        }
        gate.last_draw = Some(Instant::now());
        let mut pose = self.player.pose();
        pose.action = if gate.animations_warmed {
            Action::Idle
        } else {
            Action::ALL[gate.passes % Action::ALL.len()]
        };
        pose.progress = (pose.action != Action::Idle).then_some(0.5);
        renderer.set_server_name(self.front.server_label())?;
        renderer.warm_scene(
            &mut self.assets,
            renderer::Scene {
                map: &self.map,
                character: &self.character,
                player: &pose,
                npcs: &self.npcs,
            },
            gate.passes as f32 * 0.1,
        )?;
        gate.passes += 1;
        if gate.passes >= gate.required_passes() && self.npcs.ready() && renderer.assets_ready() {
            gate.fence = Some(renderer.gpu_fence());
        }
        Ok(())
    }
    /// Forgets the attack intent (UI mirror and the worker's chase) without
    /// touching movement or attacks already in flight.
    pub(super) fn end_attack_intent(&mut self) {
        if self.pending_attack.take().is_some()
            && let Some(session) = &self.session
        {
            session.end_chase();
        }
    }
    pub(super) fn cancel_attack_intent(&mut self) {
        self.pending_attack = None;
        if let Some(session) = &self.session {
            // An approach stops its future steps (the committed step finishes);
            // an engaged chase cancels its attacks.
            if session.cancel_chase() {
                self.online_goal = None;
                self.held = false;
            }
        }
        // Do not clear combat presentation events or reset their animation clock.
        // Cancelling an intent never truncates the accepted attack's finite clip.
    }
    pub(super) fn attack_animating(&self) -> bool {
        if self.session.as_ref().is_some_and(|s| s.attack_busy()) {
            return true;
        }
        self.npcs
            .actors
            .events
            .iter()
            .rev()
            .find_map(|(_, received, event)| {
                if let sandbox_net::combat::Event::AttackStarted(p) = event
                    && p.actor == self.npcs.local_identity
                {
                    Some(
                        received.elapsed()
                            < sandbox_net::combat::attack_duration(
                                self.character.duration(Action::Attack),
                                self.npcs.actors.local_flags,
                            ),
                    )
                } else {
                    None
                }
            })
            .unwrap_or(false)
    }
    pub(super) fn update_attack(&mut self) {
        if !self.attack_animating()
            && self
                .session
                .as_ref()
                .and_then(|s| s.movement())
                .is_some_and(|m| m.step.is_none())
            && let Some(target) = self.queued_jump.take()
        {
            self.move_online_to(target, true);
        }
        if self.pending_attack.is_none() {
            return;
        }
        if !self.focused
            || !self.world_ready
            || self.front.page != frontend::Page::World
            || self.front.has_modal()
            || self.world_ui.modal()
        {
            self.pending_attack = None;
            if let Some(session) = &self.session {
                session.cancel_chase();
            }
            return;
        }
        // The session worker owns approach, re-planning and the attack itself;
        // here we only notice that it has finished or given up.
        if !self.session.as_ref().is_some_and(|s| s.chasing()) {
            self.pending_attack = None;
        }
    }
    pub(super) fn update_interactions(&mut self) {
        if self.front.page != frontend::Page::World {
            return;
        }
        self.update_auto_path();
        let Some(session) = &self.session else {
            return;
        };
        if let Some(intent) = self.pending_pickup {
            let state = session
                .movement()
                .zip(self.world_ui.status.as_ref())
                .map(|(m, s)| {
                    intent.poll(
                        m,
                        s.ground
                            .iter()
                            .find(|i| i.identity == intent.identity)
                            .map(|i| [i.x, i.y]),
                        self.player.position,
                    )
                });
            if !self.focused
                || !self.world_ready
                || self.front.has_modal()
                || self.world_ui.modal()
                || !matches!(state, Some(pickup::State::Waiting))
            {
                self.pending_pickup = None;
                if self.focused
                    && self.world_ready
                    && !self.front.has_modal()
                    && !self.world_ui.modal()
                    && state == Some(pickup::State::Ready)
                    && let Err(error) = session.pickup(intent.identity)
                {
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                }
            }
        }
        let page = session.dialog();
        if let Some(id) = self.world_ui.service() {
            let nearby = session
                .npcs(None)
                .zip(session.movement())
                .is_some_and(|(n, m)| {
                    n.npcs.iter().any(|n| {
                        n.identity == id
                            && n.x.abs_diff(m.location.x) <= 18
                            && n.y.abs_diff(m.location.y) <= 18
                    })
                });
            if !nearby {
                self.world_ui.close();
            }
        }
        if page.revision != self.npc_dialog.page.revision {
            self.interaction_since = Instant::now();
            self.npc_pressed = None;
            self.npc_dialog.replace(&mut self.assets, page);
            let pointer = if self.npc_dialog.contains(self.cursor, self.viewport())
                && !self.world_ui.modal()
            {
                [-1.; 2]
            } else {
                self.cursor
            };
            self.world_ui.pointer(pointer, self.viewport());
        }
        self.npc_dialog.pointer(self.cursor, self.viewport());
        if self.npc_dialog.visible()
            && self.npc_dialog.page.awaiting
            && self.interaction_since.elapsed() > Duration::from_secs(8)
        {
            let _ = session.answer(self.npc_dialog.page.revision, 255, "");
            // One notice per timeout window even if the cancel could not be queued.
            self.interaction_since = Instant::now();
            self.front.notice=Some("The NPC did not return a dialog page. This special service may not be supported yet.".into());
            self.front.edited();
        }
    }
    pub(super) fn finish_warmup_check(
        &mut self,
        event_loop: &ActiveEventLoop,
        error: Option<String>,
    ) {
        if error.is_none()
            && let Some(check) = &mut self.warmup_check
        {
            if let Some(status) = &self.world_ui.status
                && let Some(handoff) = &mut check.handoff
            {
                handoff["liveAttributes"] = serde_json::json!(status.attributes);
                handoff["displayCapacities"] =
                    serde_json::json!(self.world_ui.display_capacities());
                handoff["battlePower"] =
                    serde_json::json!(sandbox_net::battle_power::calculate(status).total());
                handoff["nobilityBonus"] =
                    serde_json::json!(status.nobility.as_ref().map(|n| n.bonus));
                handoff["nobilityPacketBytes"] =
                    serde_json::json!(status.nobility.as_ref().map(|n| n.raw.len()));
            }
            if let Err(error) = self
                .world_ui
                .export(&check.output.with_extension("ui"), &self.character)
            {
                self.error = Some(format!("UI export failed: {error}"));
            }
        }
        if let Some(check) = self.warmup_check.take()
            && let Err(failure) = check.finish(error.as_deref())
        {
            self.error = Some(failure.to_string());
        }
        self.session = None;
        self.appearance_job = None;
        self.appearance_revision = None;
        self.world_ui.clear();
        event_loop.exit();
    }
    pub(super) fn npc_answer(&mut self, link: u8) {
        if let Some(session) = &self.session
            && let Err(error) =
                session.answer(self.npc_dialog.page.revision, link, &self.npc_dialog.input)
        {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        }
    }
    pub(super) fn update_npcs(&mut self) {
        self.npcs.actors.extra_effects = self.world_ui.status_effect_names();
        if let Some(status) = &self.world_ui.status
            && self.npcs.actors.learned != status.skills
        {
            self.npcs.actors.learned = status.skills.clone();
        }
        if self.npcs.actors.magic.is_none() {
            self.npcs.actors.magic = Some(self.world_ui.magic.clone());
        }
        if self.npcs.actors.status_catalog.is_none() {
            self.npcs.actors.status_catalog = Some(self.world_ui.status_effects.clone());
        }
        if let Some(session) = &self.session {
            self.npcs.local_identity = session.movement().map_or(0, |s| s.identity);
            if let Some(snapshot) = session.npcs(self.npcs.revision) {
                self.npcs.replace(snapshot);
            }
            if self.npcs.actors.action_delay.is_none() {
                self.npcs.actors.action_delay = Some(self.world_ui.action_delay.clone());
            }
            if let Some(status) = &self.world_ui.status {
                let held = |slot: u8| {
                    status
                        .items
                        .iter()
                        .find(|i| i.slot == slot)
                        .map_or(0, |i| i.kind)
                };
                self.npcs.actors.hero_attacker = actors::Attacker {
                    lookface: status.character.lookface,
                    right: held(4),
                    left: held(5),
                };
            }
            let hero = self.player.pose();
            // Native passability for knockback flights (0x4b48a6): inside the map and
            // the cell's access word is not 1.
            let map = &self.map;
            let open = |p: [i32; 2]| {
                p[0] >= 0
                    && p[1] >= 0
                    && map
                        .data
                        .cell(p[0] as u32, p[1] as u32)
                        .is_some_and(|c| c.access != 1)
            };
            self.npcs.actors.intake_hits(
                hero.action,
                hero.position,
                // Native facing index from the pose's radians (-(index + 1) * pi / 4).
                ((-hero.facing / std::f32::consts::FRAC_PI_4).round() as i32 - 1).rem_euclid(8)
                    as u16,
                &open,
                &self.character,
                std::time::Instant::now(),
            );
            let flags = self
                .world_ui
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&26))
                .copied()
                .unwrap_or(0);
            self.npcs
                .actors
                .sync_status(self.npcs.local_identity, flags);
            // Native 0x4a8a52: the active-XP indicator and its extra-time hold.
            let fire = self.world_ui.status.as_ref().and_then(|s| {
                crate::xp_timer::fire_remaining(
                    flags,
                    s.attributes
                        .get(&22)
                        .and_then(|v| u32::try_from(*v).ok())
                        .unwrap_or(0),
                    s.xp_active_since?.elapsed(),
                    s.xp_active_started?.elapsed(),
                )
            });
            self.npcs
                .actors
                .set_xp_fire(fire, std::time::Instant::now());
            if self.world_ready
                && self.front.page == frontend::Page::World
                && let Some(audio) = &mut self.audio
            {
                audio.combat(
                    &self.npcs.actors.events,
                    self.npcs.local_identity,
                    &self.npcs.actors,
                );
            }
            if self.front.page == frontend::Page::World
                || self.world_job.is_some()
                || self.world_handoff.is_some()
            {
                self.npcs.poll(&self.asset_root);
            }
        }
    }
    /// Discards every piece of per-session state so nothing from a finished
    /// connection (queued attacks, jumps, goals, an open dialog, in-flight
    /// loads) can act on the next one.
    pub(super) fn reset_online_session(&mut self) {
        self.session = None;
        self.appearance_job = None;
        self.appearance_revision = None;
        self.world_ui.clear();
        self.world_job = None;
        self.world_handoff = None;
        self.world_progress = None;
        self.world_textures = None;
        self.world_ready = false;
        self.npcs = npc::Scene::default();
        self.held = false;
        self.queued_jump = None;
        self.online_goal = None;
        self.cancel_auto_path();
        self.autorun_end = None;
        self.region_tracker.reset();
        self.pending_pickup = None;
        self.pending_attack = None;
        self.movement_epoch = 0;
        self.npc_pressed = None;
        self.npc_dialog
            .replace(&mut self.assets, sandbox_net::dialog::Snapshot::default());
    }
    pub(super) fn online_load_failed(&mut self, error: String) {
        eprintln!("Online world load failed: {error}");
        self.reset_online_session();
        self.front.return_login();
        self.front.error = Some(format!("Could not load server world: {error}"));
    }
}
