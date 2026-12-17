use super::*;
impl App {
    pub(super) fn update_window(&mut self, event_loop: &ActiveEventLoop) {
        self.poll_network();
        self.update_status();
        self.npcs.furniture.preview = None;
        self.npcs.furniture.requested = None;
        if let Some(p) = self.session.as_ref().and_then(|s| s.placement()) {
            self.npcs.furniture.requested = Some(p.lookface);
            self.held = false;
            if self.pointer_in_world()
                && let Some(tile) = self.furniture_tile(p.lookface)
            {
                self.npcs.furniture.preview = Some((p.lookface, tile));
            }
        }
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
        self.world_ui.highlight_chat(
            self.focused
                && self.modifiers.alt_key()
                && !self.world_ui.contains(self.cursor, viewport)
                && !self.npc_dialog.contains(self.cursor, viewport),
        );
        let show_names = self.world_ui.preferences.show_names;
        let portrait = self.world_ui.portrait_rect(viewport);
        let inspected = self.world_ui.remote_portrait(viewport);
        let layers = self.world_ui.gpu_layers(&self.character);
        if let Some(renderer) = &mut self.renderer {
            renderer.inspected_portrait = inspected;
            renderer.set_hud(layers, world_ui::viewport_rect(viewport), portrait);
            renderer.show_names = show_names;
            renderer.full_shadow = self.world_ui.preferences.full_shadow;
            renderer.hud_above_dialog = !self.front.has_modal();
        }
        let preferences = &self.world_ui.preferences;
        if let Some(audio) = &mut self.audio {
            audio.set_volume(preferences.sound);
            let training = matches!(
                self.front.confirmation,
                Some(frontend::Confirmation::Training(..))
            );
            audio.update_windows(self.world_ui.audible_windows().with_training(training));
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
        self.world_audio.update_ambient(
            &self.map,
            self.player.position,
            self.audio.as_ref().and_then(|a| a.mixer()),
            preferences.sound,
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
        let (hover_npc, world_actor_hover) = if self.pointer_in_world() {
            self.renderer
                .as_ref()
                .map(|r| {
                    let scene = renderer::Scene {
                        map: &self.map,
                        character: &self.character,
                        portrait_character: None,
                        player: &self.player.pose(),
                        npcs: &self.npcs,
                    };
                    (
                        if self.world_ui.preferences.show_names
                            && !matches!(self.map.id, 1038 | 1039)
                        {
                            None
                        } else {
                            r.npc_at(scene, self.cursor, self.clock.presentation_seconds())
                        },
                        r.actor_at(scene, self.cursor),
                    )
                })
                .unwrap_or_default()
        } else {
            (None, None)
        };
        let world_cursor = self.pointer_in_world().then_some(self.cursor);
        if let Some(renderer) = &mut self.renderer {
            renderer.set_name_hover(hover_npc, world_actor_hover, world_cursor);
        }
        if self.player.moving() || !self.world_ready {
            self.npc_hover = false;
        }
        let world_hover_allowed = self.focused
            && self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && !self.world_ui.contains(self.cursor, self.viewport())
            && !self.npc_dialog.contains(self.cursor, self.viewport());
        let object = hover_npc
            .and_then(|id| self.npcs.records.get(&id))
            .is_some_and(|npc| npc.combat_object(self.map.id, self.world_ui.pk_mode()));
        let npc_hover = !object && self.npc_hover && !self.player.moving() && world_hover_allowed;
        let attack_hover = world_hover_allowed
            && matches!(self.world_ui.pk_mode(), 0 | 2)
            && (object
                || world_actor_hover
                    .and_then(|id| self.npcs.actors.records.get(&id))
                    .is_some_and(|actor| self.world_ui.attack_target(actor)));
        let over_dialog =
            self.npc_dialog.contains(self.cursor, self.viewport()) && !self.world_ui.modal();
        if let (Some(cursors), Some(window)) = (&mut self.cursors, &self.window) {
            let ui = self.front.page != frontend::Page::World || self.front.has_modal();
            let text = if ui {
                matches!(self.front.hover, Some(frontend::Action::Focus(_)))
            } else {
                self.world_ui.chat_text_hover()
            };
            let button =
                ui && self.front.hover.is_some() && !text || !ui && self.world_ui.hand_cursor();
            let target_pick_cursor = self.world_ui.social_ui.target_pick.map(|pick| match pick {
                crate::enums::world_ui::TargetPick::Trade => cursors::Kind::Trade,
                crate::enums::world_ui::TargetPick::Propose
                | crate::enums::world_ui::TargetPick::GuildJoin
                | crate::enums::world_ui::TargetPick::GuildInvite
                | crate::enums::world_ui::TargetPick::Mentor
                | crate::enums::world_ui::TargetPick::Apprentice
                | crate::enums::world_ui::TargetPick::TeamInvite
                | crate::enums::world_ui::TargetPick::TeamJoin => cursors::Kind::Invite,
                crate::enums::world_ui::TargetPick::AddFriend
                | crate::enums::world_ui::TargetPick::AddPartner => cursors::Kind::Friend,
            });
            let kind = if text {
                cursors::Kind::Text
            } else if !ui && self.world_ui.inspect_mode {
                cursors::Kind::Inspect
            } else if !ui && let Some(pick_cursor) = target_pick_cursor {
                pick_cursor
            } else if !ui && self.world_ui.repair_cursor() {
                cursors::Kind::Repair
            } else if !ui && over_dialog {
                if self.npc_dialog.text_hovered() {
                    cursors::Kind::Text
                } else if self.npc_dialog.hovered() {
                    cursors::Kind::Button
                } else {
                    cursors::Kind::Normal
                }
            } else if !ui && self.world_ui.item_hovered() {
                cursors::Kind::Normal
            } else if button {
                cursors::Kind::Button
            } else if npc_hover {
                cursors::Kind::Npc
            } else if attack_hover {
                cursors::Kind::Attack
            } else if pickup_hover {
                cursors::Kind::Pickup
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
