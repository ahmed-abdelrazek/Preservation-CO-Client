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
                                    portrait_character: None,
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
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && self.world_ui.help_under_cursor() =>
            {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                self.world_ui.scroll_help(if y > 0. { -3 } else { 3 });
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
                self.right_mouse_press(event_loop);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.left_mouse_input(state, event_loop);
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.key_pressed(event, event_loop);
            }
            WindowEvent::RedrawRequested => {
                self.redraw(event_loop);
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.update_window(event_loop);
    }
}

/// Maps `F1`–`F10` to hotbar indices `0..10`. Holding `Ctrl` is ignored when the
/// target slot is occupied so players holding `Ctrl` to jump/attack still trigger
/// their bound shortcuts.
pub(super) fn hotbar_key_index(
    code: KeyCode,
    ctrl: bool,
    alt: bool,
    occupied: impl Fn(usize) -> bool,
) -> Option<usize> {
    if alt {
        return None;
    }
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
    .position(|c| *c == code)?;
    (!ctrl || occupied(index)).then_some(index)
}

#[cfg(test)]
mod tests {
    use super::hotbar_key_index;
    use winit::keyboard::KeyCode;

    #[test]
    fn ctrl_f1_to_f10_triggers_only_occupied_hotbar_slots() {
        // Without Ctrl, every F1..F10 slot triggers regardless of occupancy.
        assert_eq!(
            hotbar_key_index(KeyCode::F1, false, false, |_| false),
            Some(0)
        );
        assert_eq!(
            hotbar_key_index(KeyCode::F2, false, false, |_| false),
            Some(1)
        );
        assert_eq!(
            hotbar_key_index(KeyCode::F10, false, false, |_| false),
            Some(9)
        );
        // With Ctrl, occupied slots (including F2) trigger; empty slots (including F6 FPS toggle) do not.
        assert_eq!(
            hotbar_key_index(KeyCode::F2, true, false, |i| i == 1),
            Some(1)
        );
        assert_eq!(hotbar_key_index(KeyCode::F6, true, false, |i| i == 1), None);
        // Alt still suppresses hotbar triggers.
        assert_eq!(hotbar_key_index(KeyCode::F1, false, true, |_| true), None);
    }
}
