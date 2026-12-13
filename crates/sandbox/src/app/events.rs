use super::*;
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let result = (|| -> Result<_> {
            let icon = app_icon(if cfg!(target_os = "windows") { 16 } else { 32 })?;
            let window = Arc::new(
                event_loop.create_window(
                    Window::default_attributes()
                        .with_window_icon(icon)
                        .with_title(if self.front.online {
                            "Conquer 5065 | Online | FPS: -- | Frame: -- ms"
                        } else {
                            "Conquer 5065 | Offline preview | FPS: -- | Frame: -- ms"
                        })
                        .with_inner_size(winit::dpi::LogicalSize::new(1366.0, 768.0))
                        .with_min_inner_size(winit::dpi::LogicalSize::new(640.0, 480.0)),
                )?,
            );
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowExtWindows;
                window.set_taskbar_icon(app_icon(32)?);
            }
            let mut renderer = pollster::block_on(renderer::Renderer::new(window.clone()))?;
            if !self.front.online {
                renderer.set_map_effects(world_effects::load(&mut self.assets, &self.map.data)?);
            }
            window.set_ime_allowed(true);
            self.scale = display_scale::clamp_scale(window.scale_factor());
            self.front_view.set_viewport(display_scale::logical_size(
                [window.inner_size().width, window.inner_size().height],
                self.scale,
            ));
            let cursors = cursors::Cursors::load(&mut self.assets, event_loop)?;
            #[cfg(target_os = "windows")]
            {
                // Restore once after initialization; background launchers may
                // supply a minimized startup state. Later user minimization wins.
                window.set_visible(true);
                window.set_minimized(false);
                window.focus_window();
            }
            Ok((window, renderer, cursors))
        })();
        match result {
            Ok((window, renderer, cursors)) => {
                self.window = Some(window);
                self.renderer = Some(renderer);
                self.cursors = Some(cursors);
                self.last = Instant::now();
                self.clock.reset();
                self.previous_pose = self.player.pose();
                self.next_redraw = self.last;
                self.frame_stats_since = self.last;
                self.frame_stats_count = 0;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                event_loop.exit();
            }
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                // Moved to a display with another scale: the logical viewport changes even
                // when the physical size does not, so re-derive it from the window.
                self.scale = display_scale::clamp_scale(scale_factor);
                if let Some(renderer) = &mut self.renderer {
                    renderer.set_scale(self.scale);
                }
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    let logical =
                        display_scale::logical_size([size.width, size.height], self.scale);
                    self.world_ui.set_viewport(logical);
                    self.front_view.set_viewport(logical);
                }
                if let Some(gate) = &mut self.world_handoff {
                    gate.invalidate();
                }
            }
            WindowEvent::Resized(size) => {
                let logical = display_scale::logical_size([size.width, size.height], self.scale);
                self.world_ui.set_viewport(logical);
                if let Some(gate) = &mut self.world_handoff {
                    gate.invalidate();
                }
                self.front_view.set_viewport(logical);
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height)
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(cursors) = &mut self.cursors {
                    cursors.invalidate();
                }
                self.cursor = display_scale::to_logical([position.x, position.y], self.scale);
                let viewport = self.viewport();
                if self.front.page == frontend::Page::World && !self.front.has_modal() {
                    let cursor = if self.npc_dialog.contains(self.cursor, viewport)
                        && !self.world_ui.modal()
                    {
                        [-1.; 2]
                    } else {
                        self.cursor
                    };
                    self.world_ui.pointer(cursor, viewport);
                }
                self.npc_dialog.pointer(self.cursor, self.viewport());
                // Pick on pointer changes, not on every redraw. Reuse the same
                // native-model hit test as clicking a shopkeeper/NPC.
                self.npc_hover = self.focused
                    && self.world_ready
                    && self.front.online
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && !self.world_ui.contains(self.cursor, viewport)
                    && !self.npc_dialog.contains(self.cursor, viewport)
                    && self.renderer.as_ref().is_some_and(|r| {
                        !r.minimap_contains(self.cursor)
                            && r.npc_at(
                                renderer::Scene {
                                    map: &self.map,
                                    character: &self.character,
                                    player: &self.player.pose(),
                                    npcs: &self.npcs,
                                },
                                self.cursor,
                                self.clock.presentation_seconds(),
                            )
                            .is_some()
                    });
                if self.front.online
                    && self.held
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && !self.npc_dialog.contains(self.cursor, self.viewport())
                {
                    self.move_cursor();
                }
                if let Some(point) = frontend_view::stage_position(self.cursor, self.viewport()) {
                    self.front.pointer = point;
                }
                if self.front.page != frontend::Page::World || self.front.has_modal() {
                    let hover = self.ui_hit();
                    if self.front.hover != hover {
                        self.front.hover = hover;
                        self.front.revision = self.front.revision.wrapping_add(1);
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.ui_pressed = None;
                self.cursor = [-1.0, -1.0];
                self.npc_dialog.pointer(self.cursor, self.viewport());
                self.front.hover = None;
                self.front.pressed = None;
                self.front.revision += 1;
            }
            WindowEvent::Ime(Ime::Commit(text)) if self.front.page != frontend::Page::World => {
                self.frontend_audio
                    .typing(self.audio.as_ref().and_then(|a| a.mixer()), self.front.page);
                self.front.insert(&text)
            }
            WindowEvent::Ime(Ime::Commit(text))
                if self.npc_dialog.visible() && self.npc_dialog.input_focused =>
            {
                self.npc_dialog.insert(&text);
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::Focused(focused) => {
                if let Some(cursors) = &mut self.cursors {
                    cursors.invalidate();
                }
                self.focused = focused;
                self.last = Instant::now();
                self.next_redraw = self.last;
                self.clock.reset();
                self.previous_pose = self.player.pose();
                if !focused {
                    self.world_ui.cancel_pointer();
                    self.ui_pressed = None;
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
            }
            WindowEvent::MouseWheel { delta, .. }
                if self.focused
                    && !self.world_transfer
                    && self.npc_dialog.contains(self.cursor, self.viewport())
                    && !self.front.has_modal() =>
            {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                self.npc_dialog.scroll(if y > 0.0 { -1 } else { 1 });
            }
            WindowEvent::MouseWheel { delta, .. }
                if self.focused
                    && !self.world_transfer
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && !self.world_ui.contains(self.cursor, self.viewport())
                    && !self.npc_dialog.contains(self.cursor, self.viewport()) =>
            {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 120.0,
                };
                if let Some(renderer) = &mut self.renderer {
                    renderer.scroll_zoom(lines);
                }
                self.npc_hover = false;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } if self.focused
                && self.front.page == frontend::Page::World
                && !self.front.has_modal()
                && self.world_ready =>
            {
                if self.npc_dialog.contains(self.cursor, self.viewport()) && !self.world_ui.modal()
                {
                    return;
                }
                if self.front.online
                    && !self.world_ui.contains(self.cursor, self.viewport())
                    && let Some(skill) = self.world_ui.selected_skill
                    && let (Some(renderer), Some(session)) = (&self.renderer, &self.session)
                    && !renderer.minimap_contains(self.cursor)
                {
                    if let Some(status) = session.status(None)
                        && !self.world_ui.skill_enabled_for(&status, skill)
                    {
                        self.world_ui.update(status);
                        return;
                    }
                    let scene = renderer::Scene {
                        map: &self.map,
                        character: &self.character,
                        player: &self.player.pose(),
                        npcs: &self.npcs,
                    };
                    let target = renderer.actor_at(scene, self.cursor).unwrap_or(0);
                    let cursor = renderer.unzoom_cursor(self.cursor);
                    let camera = renderer.camera(&self.map, self.player.pose().position);
                    let p = self
                        .map
                        .unproject([cursor[0] + camera[0], cursor[1] + camera[1]])
                        .map(|n| n.round() as i32);
                    if let (Ok(x), Ok(y)) = (u16::try_from(p[0]), u16::try_from(p[1])) {
                        self.held = false;
                        self.online_goal = None;
                        self.pending_pickup = None;
                        self.queued_jump = None;
                        self.pending_attack = None;
                        session.stop();
                        let result = session
                            .movement()
                            .ok_or_else(|| -> Box<dyn std::error::Error> {
                                "World is not ready".into()
                            })
                            .and_then(|movement| {
                                self.world_ui.cast_target(
                                    skill,
                                    (movement.identity, movement.destination()),
                                    self.npcs
                                        .actors
                                        .records
                                        .get(&target)
                                        .map(|a| (target, a.position)),
                                    [x, y],
                                )
                            })
                            .and_then(|(target, position)| session.cast(skill, target, position));
                        if let Err(error) = result {
                            if let Some(status) = session.status(None)
                                && !self.world_ui.skill_enabled_for(&status, skill)
                            {
                                self.world_ui.update(status);
                                return;
                            }
                            self.front.notice = Some(error.to_string());
                            self.front.edited();
                        }
                    }
                    return;
                }
                let command = self.world_ui.right_click(self.cursor, self.viewport());
                self.end_attack_intent();
                self.held = false;
                self.world_ui_command(command, event_loop);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if state == ElementState::Released {
                    self.held = false;
                }
                if state == ElementState::Pressed {
                    self.cancel_attack_intent();
                }
                if !self.focused {
                    return;
                }
                if self.world_transfer
                    && !self.world_ready
                    && self.front.page == frontend::Page::World
                {
                    return;
                }
                if self.front.page != frontend::Page::World || self.front.has_modal() {
                    let action = self.ui_hit();
                    if state == ElementState::Pressed {
                        self.ui_pressed = action;
                        self.front.pressed = action;
                        if self.front.history_open
                            && !matches!(
                                action,
                                Some(
                                    frontend::Action::ChooseAccount(_)
                                        | frontend::Action::ToggleHistory
                                )
                            )
                        {
                            self.front.history_open = false;
                        }
                        self.front.revision = self.front.revision.wrapping_add(1);
                    } else {
                        self.front.pressed = None;
                        self.front.revision = self.front.revision.wrapping_add(1);
                        let pressed = self.ui_pressed.take();
                        if let Some(action) = action.filter(|action| Some(*action) == pressed) {
                            self.frontend_audio.click(
                                self.audio.as_ref().and_then(|a| a.mixer()),
                                self.front.page,
                                action,
                            );
                            let event = self.front.apply(action, self.front_started.elapsed());
                            self.front_event(event, event_loop);
                        }
                    }
                    return;
                }
                if self.world_ui.contains(self.cursor, self.viewport())
                    && (!self.npc_dialog.contains(self.cursor, self.viewport())
                        || self.world_ui.modal())
                    || self.world_ui.pointer_captured()
                {
                    self.held = false;
                    if state == ElementState::Pressed {
                        let viewport = self.viewport();
                        self.world_ui.press(self.cursor, viewport);
                    } else {
                        let floor = !self.world_ui.contains(self.cursor, self.viewport())
                            && !self.npc_dialog.contains(self.cursor, self.viewport())
                            && !self
                                .renderer
                                .as_ref()
                                .is_some_and(|r| r.minimap_contains(self.cursor));
                        let command = self.world_ui.release_at(floor);
                        self.world_ui_command(command, event_loop);
                        if let Err(error) = self.world_ui.save() {
                            self.front.notice =
                                Some(format!("Settings could not be saved: {error}"));
                            self.front.edited();
                        }
                    }
                    return;
                }
                if self.npc_dialog.contains(self.cursor, self.viewport())
                    || self.npc_pressed.is_some()
                {
                    let hit = self.npc_dialog.hit(self.cursor, self.viewport());
                    if state == ElementState::Pressed {
                        self.npc_pressed = hit;
                    } else {
                        let pressed = self.npc_pressed.take();
                        if let Some(action) = hit.filter(|action| Some(*action) == pressed)
                            && let Some(link) = self.npc_dialog.activate(action)
                        {
                            if self
                                .npc_dialog
                                .page
                                .input
                                .as_ref()
                                .is_some_and(|i| i.0 == link)
                            {
                                self.npc_dialog.input_focused = true;
                            } else {
                                self.npc_answer(link);
                            }
                        }
                    }
                    return;
                }
                self.npc_dialog.input_focused = false;
                if self.renderer.as_mut().is_some_and(|renderer| {
                    renderer.minimap_pointer(self.cursor, state == ElementState::Pressed)
                }) {
                    if state == ElementState::Pressed {
                        self.pending_pickup = None;
                    }
                    self.held = false;
                    return;
                }
                if state == ElementState::Pressed && self.modifiers.shift_key() {
                    self.held = false;
                    self.move_cursor();
                    return;
                }
                if state == ElementState::Pressed && self.world_ui.inspect_mode && self.front.online
                {
                    self.held = false;
                    let target = self.renderer.as_ref().and_then(|r| {
                        r.actor_at(
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &self.player.pose(),
                                npcs: &self.npcs,
                            },
                            self.cursor,
                        )
                    });
                    if let Some(id) = target.filter(|id| *id >= 1_000_000) {
                        let name = self
                            .npcs
                            .actors
                            .records
                            .get(&id)
                            .map(|a| a.spawn.name().to_owned())
                            .unwrap_or_else(|| format!("Player {id}"));
                        if let Some(session) = &self.session
                            && let Err(error) = session.inspect_equipment(id, name)
                        {
                            let _ = session.push_system_notice(error.to_string());
                        }
                        self.world_ui.set_inspect_mode(false);
                    } else if let Some(session) = &self.session {
                        let _ = session.push_system_notice(
                            "Click another player to inspect equipment.".into(),
                        );
                    }
                    return;
                }
                if state == ElementState::Pressed
                    && self.front.online
                    && let Some(target) = self.renderer.as_ref().and_then(|r| {
                        r.actor_at(
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &self.player.pose(),
                                npcs: &self.npcs,
                            },
                            self.cursor,
                        )
                    })
                {
                    self.held = false;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    if let Some(session) = &self.session {
                        session.stop();
                        let clip = self
                            .character
                            .duration(Action::Attack)
                            .clamp(Duration::from_millis(100), Duration::from_secs(5));
                        match session.chase(
                            target,
                            self.modifiers.control_key(),
                            self.player.running,
                            self.character.step_durations(),
                            clip,
                            self.world_ui
                                .status
                                .as_ref()
                                .map_or(1, |s| self.world_ui.catalog.attack_reach(&s.items)),
                        ) {
                            Ok(()) => self.pending_attack = Some(target),
                            Err(error) => {
                                self.front.notice = Some(error.to_string());
                                self.front.edited();
                            }
                        }
                    }
                    return;
                }
                if state == ElementState::Pressed
                    && self.front.online
                    && !self.modifiers.control_key()
                    && let Some(id) = self.renderer.as_ref().and_then(|r| {
                        r.ground_at(
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &self.player.pose(),
                                npcs: &self.npcs,
                            },
                            self.cursor,
                        )
                    })
                {
                    self.held = false;
                    self.cancel_auto_path();
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    let target = self
                        .session
                        .as_ref()
                        .and_then(|s| s.status(None))
                        .and_then(|s| {
                            s.ground
                                .iter()
                                .find(|i| i.identity == id)
                                .map(|i| [i.x, i.y])
                        });
                    if let Some(target) = target {
                        let movement = self.session.as_ref().and_then(|s| s.movement());
                        if let Some(movement) = movement {
                            self.move_online_to(target.map(i32::from), false);
                            self.pending_pickup = Some(pickup::Intent::new(id, target, movement));
                        }
                    }
                    return;
                }
                if state == ElementState::Pressed
                    && self.front.online
                    && let Some(id) = self.renderer.as_ref().and_then(|r| {
                        r.npc_at(
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &self.player.pose(),
                                npcs: &self.npcs,
                            },
                            self.cursor,
                            self.clock.presentation_seconds(),
                        )
                    })
                {
                    self.held = false;
                    self.cancel_auto_path();
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    self.interact_npc(id);
                    return;
                }
                self.held = state == ElementState::Pressed;
                if self.held {
                    self.move_cursor();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if self.world_transfer && !self.world_ready {
                    return;
                }
                if self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && event.physical_key == PhysicalKey::Code(KeyCode::Escape)
                    && !event.repeat
                {
                    if self.world_ui.close() {
                        return;
                    }
                    if self
                        .world_ui
                        .status
                        .as_ref()
                        .is_some_and(|s| s.inspected_equipment.is_some())
                        && let Some(session) = &self.session
                    {
                        session.clear_inspected_equipment();
                        return;
                    }
                }
                if self.front.page == frontend::Page::World
                    && self.world_ui.editing()
                    && !self.front.has_modal()
                {
                    if !event.repeat {
                        match event.physical_key {
                            PhysicalKey::Code(KeyCode::Enter) => {
                                let command = self.world_ui.accept();
                                self.world_ui_command(command, event_loop);
                            }
                            PhysicalKey::Code(KeyCode::Backspace) => {
                                self.world_ui.bank_text("", true)
                            }
                            _ => {
                                if let Some(text) = event.text {
                                    self.world_ui.bank_text(&text, false);
                                }
                            }
                        }
                    }
                    return;
                }
                if self.front.page == frontend::Page::World
                    && self.world_ui.modal()
                    && !self.front.has_modal()
                {
                    if !event.repeat && event.physical_key == PhysicalKey::Code(KeyCode::Enter) {
                        let command = self.world_ui.accept();
                        self.world_ui_command(command, event_loop);
                    }
                    return;
                }
                if self.front.page == frontend::Page::World
                    && self.npc_dialog.visible()
                    && (self.npc_dialog.input_focused
                        || event.physical_key == PhysicalKey::Code(KeyCode::Escape))
                    && !self.front.has_modal()
                {
                    if !event.repeat {
                        match event.physical_key {
                            PhysicalKey::Code(KeyCode::Escape) => self.npc_answer(255),
                            PhysicalKey::Code(KeyCode::Enter) => {
                                if let Some((link, _, _)) = self.npc_dialog.page.input {
                                    if self.npc_dialog.input_focused {
                                        self.npc_answer(link);
                                    } else {
                                        self.npc_dialog.input_focused = true;
                                    }
                                }
                            }
                            PhysicalKey::Code(KeyCode::Backspace) => self.npc_dialog.backspace(),
                            _ => {
                                if let Some(text) = event.text {
                                    self.npc_dialog.insert(&text);
                                }
                            }
                        }
                    }
                    return;
                }
                if self.front.page != frontend::Page::World
                    || self.front.has_modal()
                    || event.physical_key == PhysicalKey::Code(KeyCode::Escape)
                {
                    self.front_key(&event, event_loop);
                    return;
                }
                match event.physical_key {
                    PhysicalKey::Code(code)
                        if !event.repeat
                            && !self.modifiers.control_key()
                            && !self.modifiers.alt_key()
                            && [
                                KeyCode::F1,
                                KeyCode::F2,
                                KeyCode::F3,
                                KeyCode::F4,
                                KeyCode::F5,
                                KeyCode::F6,
                                KeyCode::F7,
                                KeyCode::F8,
                                KeyCode::F9,
                                KeyCode::F10,
                            ]
                            .contains(&code) =>
                    {
                        let index = [
                            KeyCode::F1,
                            KeyCode::F2,
                            KeyCode::F3,
                            KeyCode::F4,
                            KeyCode::F5,
                            KeyCode::F6,
                            KeyCode::F7,
                            KeyCode::F8,
                            KeyCode::F9,
                            KeyCode::F10,
                        ]
                        .iter()
                        .position(|c| *c == code)
                        .expect("function key");
                        let command = self.world_ui.activate_hotbar(index);
                        self.world_ui_command(command, event_loop);
                    }
                    PhysicalKey::Code(code)
                        if !event.repeat && format!("{code:?}").starts_with("Key") =>
                    {
                        let name = format!("{code:?}");
                        if let Some(key) = name.as_bytes().get(3).copied()
                            && let Some(command) = self.world_ui.shortcut(key)
                        {
                            self.world_ui_command(command, event_loop);
                            if let Err(error) = self.world_ui.save() {
                                self.front.notice = Some(error.to_string());
                                self.front.edited();
                            }
                        }
                    }
                    PhysicalKey::Code(KeyCode::F2)
                        if !event.repeat && self.modifiers.control_key() =>
                    {
                        self.session = None;
                        self.appearance_job = None;
                        self.appearance_revision = None;
                        self.world_ui.clear();
                        self.world_job = None;
                        self.world_handoff = None;
                        self.world_progress = None;
                        self.world_textures = None;
                        self.npcs = npc::Scene::default();
                        self.front.return_login();
                        self.held = false;
                        self.queued_jump = None;
                        self.player.stop();
                        if let Some(session) = &self.session {
                            session.stop();
                        }
                        self.online_goal = None;
                        self.pending_pickup = None;
                    }
                    PhysicalKey::Code(KeyCode::Space) => {
                        self.pending_attack = None;
                        self.held = false;
                        self.queued_jump = None;
                        self.player.stop();
                        if let Some(session) = &self.session {
                            session.stop();
                        }
                        self.online_goal = None;
                        self.pending_pickup = None;
                    }
                    PhysicalKey::Code(KeyCode::Slash) if !event.repeat => {
                        self.player.running = !self.player.running;
                        if self.front.online
                            && let Some((target, _, false)) = self.online_goal
                        {
                            self.online_goal = None;
                            self.pending_pickup = None;
                            self.move_online_to(target, false);
                        }
                    }
                    PhysicalKey::Code(KeyCode::F6)
                        if !event.repeat && self.modifiers.control_key() =>
                    {
                        self.fps_limit = match self.fps_limit {
                            None => Some(30),
                            Some(30) => Some(60),
                            Some(60) => Some(144),
                            _ => None,
                        };
                        self.next_redraw = Instant::now();
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                if now < self.next_redraw {
                    return;
                }
                let elapsed = now.duration_since(self.last);
                if elapsed > simulation_clock::MAX_GAP {
                    self.previous_pose = self.player.pose();
                }
                self.last = now;
                self.next_redraw = self.fps_limit.map_or(now, |fps| {
                    now + Duration::from_secs_f64(1.0 / f64::from(fps))
                });
                if self.front.page != frontend::Page::World {
                    self.last = now;
                    self.clock.reset();
                    self.previous_pose = self.player.pose();
                    self.draw_front(event_loop);
                    return;
                }
                // Native in-world transfer message; no login loading page/timer.
                if self.world_transfer && !self.world_ready {
                    let size = self.viewport().map(|v| v.max(1.) as u32);
                    let result = self
                        .transfer_view
                        .render(size)
                        .and_then(|(image, revision)| {
                            self.renderer
                                .as_mut()
                                .ok_or("Missing renderer")?
                                .draw_front(image, revision)
                        });
                    match result {
                        Ok(true) => {
                            self.transfer_presented = true;
                            if let Some(gate) = &mut self.world_handoff {
                                gate.transfer_presented = true;
                            }
                        }
                        Ok(false) => {}
                        Err(error) => {
                            eprintln!("Map transfer presentation: {error}");
                            event_loop.exit();
                        }
                    }
                    return;
                }
                if self.front.online
                    && let Some(snapshot) =
                        self.session.as_ref().and_then(|session| session.movement())
                {
                    // Movement is published by the network worker before the
                    // queued World event can be observed by the UI. Retain the
                    // old frame until that destination is installed.
                    if snapshot.location.map != self.map.id {
                        self.held = false;
                        self.queued_jump = None;
                        self.online_goal = None;
                        self.pending_pickup = None;
                        self.poll_network();
                        return;
                    }
                    if snapshot.epoch != self.movement_epoch {
                        self.movement_epoch = snapshot.epoch;
                        self.online_goal = None;
                        self.pending_pickup = None;
                        self.held = false;
                        self.queued_jump = None;
                    }
                    if let Err(error) = self.player.present_network(&self.map, snapshot, now) {
                        self.online_load_failed(error);
                        self.draw_front(event_loop);
                        return;
                    }
                    if let Some(audio) = &mut self.audio {
                        audio.update(&self.player);
                    }
                }
                let steps = self.clock.advance(elapsed);
                for _ in 0..steps {
                    if self.front.online {
                        continue;
                    }
                    self.previous_pose = self.player.pose();
                    if !self.player.moving()
                        && let Some(target) = self.queued_jump.take()
                    {
                        self.player
                            .jump(&self.map, target, self.character.duration(Action::Jump));
                    } else if self.held && !self.player.moving() {
                        self.move_cursor();
                    }
                    self.player.tick(simulation_clock::STEP.as_secs_f32());
                    if let Some(audio) = &mut self.audio {
                        audio.update(&self.player);
                    }
                }
                let pose = if self.front.online {
                    self.player.pose()
                } else {
                    movement::Pose::interpolate(
                        self.previous_pose,
                        self.player.pose(),
                        self.clock.alpha(),
                    )
                };
                let server = self.front.server_label();
                let telemetry = self
                    .session
                    .as_ref()
                    .map(|s| s.telemetry())
                    .unwrap_or_default();
                self.world_ui.set_clock(telemetry);
                let cell = if self.front.online {
                    self.session
                        .as_ref()
                        .and_then(|s| s.movement())
                        .map(|s| [s.location.x, s.location.y])
                } else {
                    let [x, y] = self.player.cell();
                    Some([x.max(0) as u16, y.max(0) as u16])
                };
                let banner = world_info::line(
                    server,
                    cell,
                    telemetry.ping_ms,
                    self.world_fps,
                    telemetry.calendar(now),
                );
                let viewport = self.viewport();
                let overlay = if self.front.has_modal() {
                    self.world_dialog
                        .render(&self.front)
                        .map(|(i, r)| (i, r.wrapping_mul(2), world_dialog::panel(viewport)))
                } else {
                    self.npc_dialog.overlay(viewport)
                };
                self.world_ui.set_map(self.map.id);
                if let Some(renderer) = &mut self.renderer {
                    renderer.minimap_visible = self.world_ui.minimap_visible;
                    renderer.minimap_region = self.region_tracker.current_name().map(str::to_owned);
                    renderer.region_banner = self
                        .region_tracker
                        .active_banner()
                        .map(|(name, started)| (name.to_owned(), started));
                    renderer.autorun_effect = if let Some(started) = self.autorun_started {
                        Some(("autorun".to_owned(), started, true))
                    } else {
                        self.autorun_end
                            .filter(|t| t.elapsed() < Duration::from_secs(3))
                            .map(|started| ("autorun_end".to_owned(), started, false))
                    };
                    renderer.hero_level = self
                        .world_ui
                        .status
                        .as_ref()
                        .map_or(1, |s| s.character.level);
                    renderer.ko_display = self.world_ui.status.as_ref().and_then(|s| {
                        let flags = s.attributes.get(&26).copied().unwrap_or(0);
                        if flags & 0x20 != 0 {
                            return None;
                        }
                        let normal = self
                            .world_ui
                            .preferences
                            .counter
                            .then_some(s.normal_ko_count);
                        let active_xp = (flags & 0x10 == 0 && flags & 0x84_0000 != 0)
                            .then_some((s.xp_ko_count, flags & 0x40000 != 0));
                        let xp_bonus = self
                            .world_ui
                            .preferences
                            .counter
                            .then_some(s.xp_ko_bonus)
                            .flatten();
                        (normal.is_some() || active_xp.is_some() || xp_bonus.is_some()).then_some(
                            renderer::KoDisplay {
                                normal,
                                active_xp,
                                xp_bonus,
                            },
                        )
                    });
                    if self.world_ui.screen_move
                        && self.front.page == frontend::Page::World
                        && !self.front.has_modal()
                        && self.cursor[0] >= 0.0
                        && self.cursor[1] >= 0.0
                        && self.cursor[0] <= viewport[0]
                        && self.cursor[1] <= viewport[1]
                    {
                        let edge = 24.0;
                        let step = 12.0;
                        let dx = if self.cursor[0] < edge {
                            -step
                        } else if self.cursor[0] > viewport[0] - edge {
                            step
                        } else {
                            0.0
                        };
                        let dy = if self.cursor[1] < edge {
                            -step
                        } else if self.cursor[1] > viewport[1] - edge {
                            step
                        } else {
                            0.0
                        };
                        renderer.camera_pan[0] = (renderer.camera_pan[0] + dx)
                            .clamp(-viewport[0] * 0.6, viewport[0] * 0.6);
                        renderer.camera_pan[1] = (renderer.camera_pan[1] + dy)
                            .clamp(-viewport[1] * 0.6, viewport[1] * 0.6);
                    } else if !self.world_ui.screen_move {
                        renderer.camera_pan = [0.0, 0.0];
                    }
                    let draw_started = Instant::now();
                    let result = renderer.set_world_info(&banner).and_then(|()| {
                        renderer.draw(
                            &mut self.assets,
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &pose,
                                npcs: &self.npcs,
                            },
                            self.clock.presentation_seconds(),
                            overlay,
                        )
                    });
                    match result {
                        Ok(true) => {
                            self.frame_stats_count += 1;
                            if self
                                .warmup_check
                                .as_mut()
                                .is_some_and(|check| check.frame(elapsed, draw_started.elapsed()))
                            {
                                self.finish_warmup_check(event_loop, None);
                                return;
                            }
                        }
                        Ok(false) => {}
                        Err(error) => {
                            self.error = Some(error.to_string());
                            event_loop.exit();
                            return;
                        }
                    }
                }
                if let Some(window) = &self.window {
                    let elapsed = self.frame_stats_since.elapsed();
                    if elapsed.as_secs_f64() >= 0.5 {
                        let seconds = elapsed.as_secs_f64();
                        let frames = f64::from(self.frame_stats_count);
                        self.world_fps = Some((frames / seconds).round() as u32);
                        let frame_time = if frames > 0.0 {
                            format!("{:.2} ms", seconds * 1000.0 / frames)
                        } else {
                            "-- ms".to_owned()
                        };
                        window.set_title(&format!(
                            "Conquer 5065 | {} | [{server}] | {} | {} | Zoom: {:.0}% | FPS: {:.1} | Frame: {frame_time} | Cap: {}",
                            if self.front.online {"Online"} else {"Offline preview"},
                            self.character.name,
                            self.character.profession_name(),
                            self.renderer.as_ref().map_or(100.0, |renderer| renderer.zoom_factor() * 100.0),
                            frames / seconds,
                            self.fps_limit
                                .map_or_else(|| "display".to_owned(), |fps| fps.to_string()),
                        ));
                        self.frame_stats_since = Instant::now();
                        self.frame_stats_count = 0;
                    }
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.poll_network();
        self.update_status();
        if self.front.page == frontend::Page::World
            && (!self.front.online || self.world_ui.status.is_some())
        {
            let identity = self
                .world_ui
                .status
                .as_ref()
                .map_or(0, |s| s.character.identity);
            match self
                .world_ui
                .select_hotbar_profile(self.front.server_label(), identity)
            {
                Ok(true) => {
                    let kinds = self.world_ui.hotbar.item_types();
                    self.world_ui.catalog.prepare(&mut self.assets, kinds);
                }
                Ok(false) => {}
                Err(error) => eprintln!("Shortcut settings: {error}"),
            }
        }
        let viewport = self.viewport();
        self.world_ui.set_viewport(viewport);
        if self.front.has_modal() || self.front.page != frontend::Page::World {
            self.world_ui.cancel_pointer();
        }
        self.world_ui.pointer(
            if self.front.page == frontend::Page::World && !self.front.has_modal() {
                self.cursor
            } else {
                [-1.0, -1.0]
            },
            viewport,
        );
        let show_names = self.world_ui.preferences.show_names;
        let portrait = self.world_ui.portrait_rect(viewport);
        let layers = self.world_ui.gpu_layers(&self.character);
        if let Some(renderer) = &mut self.renderer {
            renderer.set_hud(layers, world_ui::viewport_rect(viewport), portrait);
            renderer.show_names = show_names;
            renderer.hud_above_dialog = !self.front.has_modal();
        }
        let preferences = &self.world_ui.preferences;
        if let Some(audio) = &mut self.audio {
            audio.set_volume(preferences.sound);
        }
        self.frontend_audio
            .set_levels(preferences.music, preferences.sound);
        self.world_audio.update(
            self.map.id,
            self.player.cell().map(|v| v.max(0) as u32),
            self.audio.as_ref().and_then(|a| a.mixer()),
            preferences.music,
            self.front.page == frontend::Page::World && self.world_ready,
        );
        if self.front.page == frontend::Page::World && self.world_ready {
            self.region_tracker
                .update(self.map.id, self.player.cell(), Instant::now());
        }
        self.update_npcs();
        if let Err(error) = self.update_world_handoff() {
            self.online_load_failed(error.to_string());
        }
        if self.warmup_check.is_some() {
            let error = self.front.error.clone().or_else(|| {
                self.warmup_check
                    .as_ref()
                    .filter(|check| check.timed_out())
                    .map(|_| "World warm-up check timed out".into())
            });
            if error.is_some() {
                self.finish_warmup_check(event_loop, error);
                return;
            }
        }
        self.update_attack();
        self.update_interactions();
        self.frontend_audio
            .update(self.audio.as_ref().and_then(|a| a.mixer()), &self.front);
        let floor = self.floor_hover();
        let pickup_hover = floor.is_some();
        if let Some(renderer) = &mut self.renderer {
            renderer.set_ground_hover(floor);
        }
        // With names disabled, an NPC, creature or other player shows its name
        // only while the pointer is over it (like floor items).
        let (hover_npc, hover_actor) =
            if !self.world_ui.preferences.show_names && self.pointer_in_world() {
                self.renderer
                    .as_ref()
                    .map(|r| {
                        let scene = renderer::Scene {
                            map: &self.map,
                            character: &self.character,
                            player: &self.player.pose(),
                            npcs: &self.npcs,
                        };
                        (
                            r.npc_at(scene, self.cursor, self.clock.presentation_seconds()),
                            r.actor_at(scene, self.cursor),
                        )
                    })
                    .unwrap_or_default()
            } else {
                (None, None)
            };
        if let Some(renderer) = &mut self.renderer {
            renderer.set_name_hover(hover_npc, hover_actor);
        }
        if self.player.moving() || !self.world_ready {
            self.npc_hover = false;
        }
        let npc_hover = self.npc_hover
            && self.focused
            && !self.player.moving()
            && self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && !self.world_ui.contains(self.cursor, self.viewport())
            && !self.npc_dialog.contains(self.cursor, self.viewport());
        let over_dialog =
            self.npc_dialog.contains(self.cursor, self.viewport()) && !self.world_ui.modal();
        if let (Some(cursors), Some(window)) = (&mut self.cursors, &self.window) {
            let ui = self.front.page != frontend::Page::World || self.front.has_modal();
            let text = ui && matches!(self.front.hover, Some(frontend::Action::Focus(_)));
            let button =
                ui && self.front.hover.is_some() && !text || !ui && self.world_ui.hand_cursor();
            let kind = if !ui && over_dialog {
                if self.npc_dialog.text_hovered() {
                    cursors::Kind::Text
                } else if self.npc_dialog.hovered() {
                    cursors::Kind::Button
                } else {
                    cursors::Kind::Normal
                }
            } else if text {
                cursors::Kind::Text
            } else if !ui && self.world_ui.repair_cursor() {
                cursors::Kind::Repair
            } else if !ui && self.world_ui.item_hovered() {
                cursors::Kind::Normal
            } else if button {
                cursors::Kind::Button
            } else if pickup_hover {
                cursors::Kind::Pickup
            } else if npc_hover {
                cursors::Kind::Npc
            } else {
                cursors::Kind::Normal
            };
            cursors.update(window, self.front_started.elapsed(), kind);
        }
        if let Some(window) = &self.window {
            if Instant::now() >= self.next_redraw {
                window.request_redraw();
                event_loop.set_control_flow(ControlFlow::Wait);
            } else {
                event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_redraw));
            }
        }
    }
}
