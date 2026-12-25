use super::events::hotbar_key_index;
use super::*;

impl App {
    fn clipboard_action(&mut self, action: crate::clipboard::Action) {
        #[cfg(windows)]
        {
            use crate::clipboard::{Action, get_text, set_text};
            match action {
                Action::Copy | Action::Cut => {
                    if let (Some(window), Some(text)) =
                        (&self.window, self.world_ui.handle_edit_copy())
                    {
                        let copied = set_text(window, &text);
                        if matches!(action, Action::Cut) {
                            self.world_ui.finish_cut(copied);
                        }
                    }
                }
                Action::Paste => {
                    if let Some(text) = get_text().filter(|text| !text.is_empty()) {
                        self.world_ui.handle_edit_paste(&text);
                    }
                }
            }
        }
        #[cfg(unix)]
        self.clipboard.request(&self.world_ui, action);
    }

    pub(super) fn key_pressed(
        &mut self,
        event: winit::event::KeyEvent,
        event_loop: &ActiveEventLoop,
    ) {
        if self.world_transfer && !self.world_ready {
            return;
        }
        if event.physical_key == PhysicalKey::Code(KeyCode::F12)
            && self.front.page == frontend::Page::World
            && self.world_ready
        {
            if !event.repeat
                && self.focused
                && let Some(renderer) = &mut self.renderer
            {
                renderer.request_screenshot();
            }
            return;
        }
        if self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && !self.world_ui.modal()
            && self.npc_dialog.visible()
            && (self.npc_dialog.input_focused
                || event.physical_key == PhysicalKey::Code(KeyCode::Escape))
        {
            if !event.repeat {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => self.npc_answer(255),
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                        if let Some((link, _, _)) = self.npc_dialog.page.input {
                            self.npc_answer(link);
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
        if self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && !self.world_ui.modal()
            && !self.npc_dialog.input_focused
            && self.modifiers.control_key()
            && !self.modifiers.alt_key()
            && !self.modifiers.shift_key()
            && let PhysicalKey::Code(code) = event.physical_key
            && let Some(i) = [
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
                KeyCode::Digit6,
                KeyCode::Digit7,
            ]
            .iter()
            .position(|k| *k == code)
        {
            // Consume the chord even when another editor keeps focus.
            if !event.repeat {
                self.world_ui.channel_shortcut(i);
            }
            return;
        }
        if self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && event.physical_key == PhysicalKey::Code(KeyCode::Escape)
            && !event.repeat
        {
            if self.session.as_ref().is_some_and(|s| s.cancel_placement())
                || std::mem::take(&mut self.world_ui.social_ui.removing_furniture)
            {
                return;
            }
            if let Some(cmd) = self.world_ui.market_escape() {
                self.world_ui_command(cmd, event_loop);
                return;
            }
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
            && self.world_ready
            && !self.front.has_modal()
            && !self.world_ui.modal()
            && !self.npc_dialog.input_focused
            && !self.world_ui.editing_binding()
            && !event.repeat
            && let PhysicalKey::Code(code) = event.physical_key
            && let Some(index) = hotbar_key_index(
                code,
                self.modifiers.control_key(),
                self.modifiers.alt_key(),
                |i| self.world_ui.hotbar.slots[i].is_some(),
            )
        {
            let command = self.world_ui.activate_hotbar(index);
            self.world_ui_command(command, event_loop);
            return;
        }
        if self.front.page == frontend::Page::World
            && self.world_ui.editing()
            && !self.front.has_modal()
        {
            let ctrl = self.modifiers.control_key() && !self.modifiers.alt_key();
            if ctrl && let PhysicalKey::Code(code) = event.physical_key {
                if !event.repeat {
                    match code {
                        KeyCode::KeyC => self.clipboard_action(crate::clipboard::Action::Copy),
                        KeyCode::KeyX => self.clipboard_action(crate::clipboard::Action::Cut),
                        KeyCode::KeyV => self.clipboard_action(crate::clipboard::Action::Paste),
                        KeyCode::KeyA => {
                            self.world_ui.handle_edit_select_all();
                        }
                        _ => {}
                    }
                }
                return;
            }
            if !event.repeat
                || (self.world_ui.chat_editing()
                    && !matches!(
                        event.physical_key,
                        PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Escape)
                    ))
            {
                let shift = self.modifiers.shift_key();
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                        let command = self.world_ui.accept();
                        self.world_ui_command(command, event_loop);
                    }
                    PhysicalKey::Code(KeyCode::Backspace) => self.world_ui.bank_text("", true),
                    PhysicalKey::Code(KeyCode::Delete) => {
                        self.world_ui.handle_edit_delete();
                    }
                    PhysicalKey::Code(KeyCode::ArrowLeft) => {
                        self.world_ui
                            .handle_edit_move(crate::world_ui::text_edit::MoveDir::Left, shift);
                    }
                    PhysicalKey::Code(KeyCode::ArrowRight) => {
                        self.world_ui
                            .handle_edit_move(crate::world_ui::text_edit::MoveDir::Right, shift);
                    }
                    PhysicalKey::Code(KeyCode::Home) => {
                        self.world_ui
                            .handle_edit_move(crate::world_ui::text_edit::MoveDir::Home, shift);
                    }
                    PhysicalKey::Code(KeyCode::End) => {
                        self.world_ui
                            .handle_edit_move(crate::world_ui::text_edit::MoveDir::End, shift);
                    }
                    PhysicalKey::Code(KeyCode::ArrowDown) => {
                        self.world_ui.handle_social_history(true);
                    }
                    PhysicalKey::Code(KeyCode::ArrowUp) => {
                        self.world_ui.handle_social_history(false);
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
        // Frontend and modal input has priority over world shortcuts.
        if self.front.page != frontend::Page::World
            || self.front.has_modal()
            || event.physical_key == PhysicalKey::Code(KeyCode::Escape)
        {
            self.front_key(&event, event_loop);
            return;
        }
        if event.physical_key == PhysicalKey::Code(KeyCode::Enter) && !event.repeat {
            self.world_ui.handle_social_enter();
            return;
        }
        match event.physical_key {
            PhysicalKey::Code(code) if !event.repeat && format!("{code:?}").starts_with("Key") => {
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
            PhysicalKey::Code(KeyCode::Space) => {
                self.cancel_auto_path();
                self.world_ui.social_ui.team_follow = None;
                self.pending_attack = None;
                self.held = false;
                self.queued_jump = None;
                self.player.stop();
                if let Some(session) = &self.session {
                    session.stop_player();
                }
                self.online_goal = None;
                self.pending_pickup = None;
            }
            PhysicalKey::Code(KeyCode::Slash) if !event.repeat => {
                if self.front.online && self.is_ghost() {
                    return;
                }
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
            _ => {}
        }
    }
}
