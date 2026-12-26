use super::*;
impl App {
    pub(super) fn world_ui_command(
        &mut self,
        command: world_ui::Command,
        event_loop: &ActiveEventLoop,
    ) {
        if self.world_ui.take_refusal() {
            self.cue(audio::Ui::Error);
        }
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
            world_ui::Command::CastSelf(skill) => self.cast_self_skill(skill),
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
                meteors,
            } => self.handle_repair(revision, npc, item, meteors),
            world_ui::Command::Improve {
                equip,
                material,
                uplevel,
            } => self.handle_improve(equip, material, uplevel),
            world_ui::Command::Socket(npc, r) => self.handle_socket(npc, r),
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
                    if !visible {
                        renderer.cancel_minimap_press();
                    }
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
            world_ui::Command::RestoreAppearance(form) => {
                if let Some(session) = &self.session {
                    let _ = session.restore_appearance(form);
                }
            }
            world_ui::Command::Revive { here } => {
                sandbox_net::trace::line(format_args!("revive click here={here}"));
                if let Some(session) = &self.session {
                    let Some(status) = self
                        .world_ui
                        .status
                        .as_ref()
                        .filter(|s| s.revive_controls_visible())
                    else {
                        return;
                    };
                    if !status.revive_ready_at(Instant::now()) {
                        sandbox_net::trace::line(format_args!("revive blocked: countdown"));
                        let _ =
                            session.push_system_notice("You can't revive at the moment!".into());
                    } else if session.movement().is_some_and(|m| m.step.is_some()) {
                        sandbox_net::trace::line(format_args!("revive blocked: moving"));
                        let _ = session.push_system_notice("You can't revive while moving!".into());
                    } else if here && !status.has_heaven_blessing() {
                        sandbox_net::trace::line(format_args!("revive blocked: blessing"));
                        let _ = session.push_system_notice(
                            "You can't revive here unless blessed by a Praying Stone!".into(),
                        );
                    } else if let Err(error) = session.revive(here) {
                        sandbox_net::trace::line(format_args!("revive rejected by session"));
                        self.front.notice = Some(error.to_string());
                        self.front.edited();
                    }
                }
            }
            world_ui::Command::AutoPath(target) => {
                self.start_auto_path(target);
            }
            world_ui::Command::Peerage(request) => {
                if let Some(s) = &self.session
                    && let Err(error) = s.peerage(request)
                {
                    self.world_ui.push_local_notice(error.to_string());
                }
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
            world_ui::Command::Promote(p) => {
                if let Some(s) = &self.session
                    && let Err(e) = s.promote_broadcast(p)
                {
                    let _ = s.push_system_notice(e.to_string());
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
                    if channel == 2104 {
                        let _ = session.push_system_notice(e.to_string());
                        return;
                    }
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
            world_ui::Command::QueryFriendInfo(id, enemy) => {
                if let Some(session) = &self.session
                    && let Err(error) = session.query_friend_info(id, enemy)
                {
                    let _ = session.push_system_notice(error.to_string());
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
            world_ui::Command::TeamFollow => {
                self.cancel_auto_path();
                self.cancel_attack_intent();
                self.pending_pickup = None;
                self.pending_booth = None;
                self.queued_jump = None;
                self.held = false;
                self.online_goal = None;
                if let Some(session) = &self.session {
                    session.stop();
                }
            }
            world_ui::Command::TeamAuto(invite, enabled) => {
                if let Some(session) = &self.session
                    && let Err(e) = session.set_team_auto(invite, enabled)
                {
                    let _ = session.push_system_notice(e.to_string());
                }
            }
            world_ui::Command::TeamAction { action, player_id } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.team_action(action, player_id)
                {
                    let _ = session.push_system_notice(e.to_string());
                }
            }
            world_ui::Command::GuildLookup(name) => {
                if let Some(s) = &self.session {
                    let _ = s.request_whisper_profile(&name);
                }
            }
            world_ui::Command::GuildList(cursor) => {
                if let Some(s) = &self.session
                    && let Err(e) = s.guild_members(cursor)
                {
                    let _ = s.push_system_notice(e.to_string());
                }
            }
            world_ui::Command::RemoveFurniture(id) => self.handle_furniture(id),
            world_ui::Command::GuildAction {
                action,
                param,
                name,
            } => {
                if let Some(session) = &self.session
                    && let Err(e) = session.guild_action(action, param, name.as_deref())
                {
                    let _ = session.push_system_notice(e.to_string());
                }
            }
            world_ui::Command::AcceptOffer(_)
            | world_ui::Command::ConfirmFunds(..)
            | world_ui::Command::BuyListing(_) => {
                if let Some(session) = &self.session {
                    let result = match command {
                        world_ui::Command::AcceptOffer(ref offer) => session.accept_offer(offer),
                        world_ui::Command::ConfirmFunds(silver, cp) => {
                            session.trade_funds(silver, cp)
                        }
                        world_ui::Command::BuyListing(ref item) => session.buy_listing(item),
                        _ => unreachable!(),
                    };
                    if let Err(e) = result {
                        self.front.notice = Some(e.to_string());
                        self.front.edited();
                    }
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
            world_ui::Command::BoothOpen(id) => self.approach_booth(id),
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
                    let _ = session.push_system_notice(e.to_string());
                }
            }
            world_ui::Command::ChangeLock(item) => {
                if let Some(session) = &self.session
                    && let Err(e) = session.change_item_lock(&item)
                {
                    let _ = session.push_system_notice(e.to_string());
                }
            }
            world_ui::Command::CancelUnlock(id, date) => {
                if let Some(session) = &self.session
                    && let Err(err) = session.cancel_unlock(id, date)
                {
                    let _ = session.push_system_notice(err.to_string());
                }
            }
            world_ui::Command::StartTargetPick(pick) => {
                sandbox_net::trace::line(format_args!("target_pick={pick:?}"));
                use crate::enums::world_ui::TargetPick;
                if let Some(prompt) = match pick {
                    TargetPick::TeamJoin => Some("Click the captain of the team you want to join."),
                    TargetPick::TeamInvite => Some("Click a player to invite to your team."),
                    TargetPick::GuildJoin => {
                        Some("Select the leader of the guild you wish to join.")
                    }
                    TargetPick::GuildInvite => Some("Select a player to invite to your guild."),
                    TargetPick::Trade => Some("Click a player to request Trade."),
                    TargetPick::Mentor => Some("Click a player to request a mentor."),
                    TargetPick::Apprentice => Some("Click a player to recruit an apprentice."),
                    TargetPick::AddFriend => Some("Click a player to add as a friend."),
                    _ => None,
                } {
                    let text = prompt.to_owned();
                    if let Some(session) = &self.session {
                        let _ = session.push_system_notice(text);
                    } else {
                        self.world_ui.push_local_notice(text);
                    }
                }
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
            world_ui::Command::AcceptProposal(id) => {
                if let Some(s) = &self.session
                    && let Err(err) = s.marriage(id, true)
                {
                    let _ = s.push_system_notice(err.to_string());
                }
            }
            world_ui::Command::Guide(request) => {
                if let Some(session) = &self.session
                    && let Err(e) = session.guide(request)
                {
                    let _ = session.push_system_notice(e.to_string());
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
            world_ui::Command::Drop { revision, identity } => {
                self.handle_drop(revision, identity, false)
            }
            world_ui::Command::DropSilver(revision, amount) => {
                self.handle_drop(revision, amount, true)
            }
            world_ui::Command::DeleteCharacter(id, password) => {
                if let Some(session) = &self.session
                    && let Err(e) = session.delete_character(id, password)
                {
                    let _ = session.push_system_notice(e.to_string());
                }
            }
            world_ui::Command::CreditPage => self.handle_credit_page(),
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
