use super::*;
impl App {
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
            world_ui::Command::Exit
            | world_ui::Command::Resize(_)
            | world_ui::Command::Fullscreen
            | world_ui::Command::Notice(_)
            | world_ui::Command::Revive { .. }
            | world_ui::Command::SendChat { .. }
            | world_ui::Command::None => {}
            _ if self.front.online && self.is_dead() => {
                // Dead (pre-ghost or ghost) players cannot use skills, items,
                // shops, warehouses, trade, booth, or social actions.
                return;
            }
            _ => {}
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
            } => self.handle_purchase(revision, npc, item, quantity),
            world_ui::Command::OpenMall => self.handle_open_mall(),
            world_ui::Command::Repair {
                revision,
                npc,
                item,
            } => self.handle_repair(revision, npc, item),
            world_ui::Command::Improve {
                equip,
                material,
                uplevel,
            } => self.handle_improve(equip, material, uplevel),
            world_ui::Command::Enchant { equip, gem } => self.handle_enchant(equip, gem),
            world_ui::Command::Fuse { npc, items } => self.handle_fuse(npc, items),
            world_ui::Command::Compose { items } => self.handle_compose(items),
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
                if self.front.online && self.is_ghost() {
                    self.player.running = false;
                    self.world_ui.set_running(false);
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
            world_ui::Command::Revive { here } => {
                if let Some(session) = &self.session {
                    let status = self.world_ui.status.as_ref();
                    let flags = status
                        .and_then(|s| s.attributes.get(&26).copied())
                        .unwrap_or(0);
                    let wait_20s = status.is_some_and(|s| {
                        s.revive_started
                            .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(20))
                    });
                    if flags & 0x400 == 0 {
                        // Ignore revive outside ghost state.
                    } else if wait_20s {
                        let _ =
                            session.push_system_notice("You can't revive at the moment!".into());
                    } else if session.movement().is_some_and(|m| m.step.is_some()) {
                        let _ = session.push_system_notice("You can't revive while moving!".into());
                    } else if here
                        && !status.is_some_and(sandbox_net::state::Snapshot::has_heaven_blessing)
                    {
                        let _ = session.push_system_notice(
                            "You can't revive here unless blessed by a Praying Stone!".into(),
                        );
                    } else if let Err(error) = session.revive(here) {
                        self.front.notice = Some(error.to_string());
                        self.front.edited();
                    }
                }
            }
            world_ui::Command::AutoPath(target) => {
                self.start_auto_path(target);
            }
            world_ui::Command::Board {
                channel,
                index,
                action,
                name,
            } => {
                if let Some(s) = &self.session
                    && let Err(e) = s.board(channel, index, action, &name)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Queue { mine, index } => {
                if let Some(s) = &self.session
                    && let Err(e) = s.broadcast_queue(mine, index)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::SendChat {
                channel,
                recipient,
                message,
            } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.send_chat(channel, &recipient, &message)
                {
                    if self
                        .world_ui
                        .restore_communication(channel, &recipient, &message)
                    {
                        self.front.notice = Some(e.to_string());
                        self.front.edited();
                        return;
                    }
                    if self.world_ui.social_ui.chat_input.is_empty()
                        && self.world_ui.social_ui.chat_channel == channel
                    {
                        self.world_ui.social_ui.chat_input = message;
                    }
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::FriendAction {
                identity,
                action,
                name,
            } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.friend_action(identity, action, &name)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::QueryFriendInfo(id) => {
                if let Some(session) = &self.session {
                    let _ = session.query_friend_info(id);
                }
            }
            world_ui::Command::TradeBuddyAction {
                identity,
                action,
                name,
            } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.trade_buddy_action(identity, action, &name)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::TeamAction { action, player_id } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.team_action(action, player_id)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::GuildAction {
                action,
                param,
                name,
            } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.guild_action(action, param, name.as_deref())
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::TradeAction { action, param } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.trade_action(action, param)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::BoothOpen => {
                if let Some(session) = &self.session
                    && let Err(e) = session.booth_open()
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::BoothClose => {
                if let Some(session) = &self.session
                    && let Err(e) = session.booth_close()
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::BoothItemAction {
                action,
                identity,
                parameter,
            } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.booth_item_action(action, identity, parameter)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::StartTargetPick(pick) => {
                sandbox_net::trace::line(format_args!("target_pick={pick:?}"));
            }
            world_ui::Command::InspectPeer(id, name) => {
                if let Some(session) = &self.session
                    && let Err(e) = session.inspect_equipment(id, name)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::MarkWhisperRead(peer) => {
                if let Some(session) = &self.session {
                    session.mark_whisper_read(&peer);
                    if let Err(e) = session.request_whisper_profile(&peer) {
                        let _ = session.push_system_notice(e.to_string());
                    }
                }
            }
            world_ui::Command::BlacklistAdd(name) => {
                if let Some(session) = &self.session {
                    session.blacklist_add(&name);
                }
            }
            world_ui::Command::BlacklistRemove(name) => {
                if let Some(session) = &self.session {
                    session.blacklist_remove(&name);
                }
            }
            world_ui::Command::DismissPrompt => {
                if let Some(session) = &self.session {
                    session.dismiss_prompt();
                }
            }
            world_ui::Command::SetPkMode(mode) => {
                if let Some(session) = &self.session
                    && let Err(e) = session.set_pk_mode(mode)
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Bank {
                npc,
                amount,
                withdraw,
            } => self.handle_bank(npc, amount, withdraw),
            world_ui::Command::Warehouse {
                revision,
                npc,
                action,
                item,
            } => self.handle_warehouse(revision, npc, action, item),
            world_ui::Command::Drop { revision, identity } => self.handle_drop(revision, identity),
            world_ui::Command::Shop {
                revision,
                npc,
                item,
                sell,
            } => self.handle_shop(revision, npc, item, sell),
            world_ui::Command::Allocate { revision, points } => {
                self.handle_allocate(revision, points)
            }
            world_ui::Command::Item {
                revision,
                identity,
                kind,
                parameter,
            } => self.handle_item(revision, identity, kind, parameter),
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
}
