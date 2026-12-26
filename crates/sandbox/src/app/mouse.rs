use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WorldTarget {
    Actor(u32),
    Drop(sandbox_net::ground::Target),
    Npc(u32),
}

fn first_target(
    actor: Option<u32>,
    drop: impl FnOnce() -> Option<sandbox_net::ground::Target>,
    npc: impl FnOnce() -> Option<u32>,
) -> Option<WorldTarget> {
    actor
        .map(WorldTarget::Actor)
        .or_else(|| drop().map(WorldTarget::Drop))
        .or_else(|| npc().map(WorldTarget::Npc))
}

#[test]
fn overlapping_targets_keep_the_left_click_priority() {
    let item = sandbox_net::ground::Target {
        identity: 3,
        position: [1, 2],
        kind: 7,
        color: 2,
    };
    assert_eq!(
        first_target(Some(1), || Some(item), || Some(2)),
        Some(WorldTarget::Actor(1))
    );
    assert_eq!(
        first_target(None, || Some(item), || Some(2)),
        Some(WorldTarget::Drop(item))
    );
    assert_eq!(
        first_target(None, || None, || Some(2)),
        Some(WorldTarget::Npc(2))
    );
}

impl App {
    pub(super) fn world_target(&self) -> Option<WorldTarget> {
        let r = self.renderer.as_ref()?;
        let pose = self.player.pose();
        let scene = renderer::Scene {
            map: &self.map,
            character: &self.character,
            portrait_character: None,
            player: &pose,
            npcs: &self.npcs,
        };
        if self.world_ui.vending() {
            return r.npc_at(scene, self.cursor).map(WorldTarget::Npc);
        }
        let actor = r.actor_at(scene, self.cursor);
        if self.modifiers.shift_key() || self.is_dead() {
            return actor.map(WorldTarget::Actor);
        }
        first_target(
            actor,
            || {
                if self.modifiers.control_key() {
                    None
                } else {
                    r.ground_at(scene, self.cursor)
                }
            },
            || r.npc_at(scene, self.cursor),
        )
    }
}
impl App {
    fn engage_target(&mut self, target: u32) {
        if let Some(session) = &self.session {
            session.stop();
            let clips = [
                Action::Attack,
                Action::AttackSecond,
                Action::Spin,
                Action::AttackFourth,
            ]
            .map(|action| {
                self.character
                    .duration(action)
                    .clamp(Duration::from_millis(100), Duration::from_secs(5))
            });
            match session.chase_with_clips(
                target,
                self.modifiers.control_key(),
                self.player.running,
                self.character.step_timings(),
                clips,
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
    }
    fn npc_under_cursor(&self) -> Option<u32> {
        self.renderer.as_ref().and_then(|r| {
            r.npc_at(
                renderer::Scene {
                    map: &self.map,
                    character: &self.character,
                    portrait_character: None,
                    player: &self.player.pose(),
                    npcs: &self.npcs,
                },
                self.cursor,
            )
        })
    }
    pub(super) fn right_mouse_press(&mut self, event_loop: &ActiveEventLoop) {
        use crate::enums::world_ui::TargetPick;
        if self.session.as_ref().is_some_and(|s| s.cancel_placement())
            || std::mem::take(&mut self.world_ui.social_ui.removing_furniture)
            || self.world_ui.cancel_inspect()
            || matches!(
                self.world_ui.social_ui.target_pick,
                Some(
                    TargetPick::GuildInvite
                        | TargetPick::GuildJoin
                        | TargetPick::Trade
                        | TargetPick::TeamJoin
                        | TargetPick::TeamInvite
                )
            )
        {
            self.world_ui.social_ui.target_pick = None;
            self.held = false;
            return;
        }
        if self.front.online && self.is_dead() {
            return;
        }
        if !self.world_ui.contains(self.cursor, self.viewport()) {
            self.world_ui.clear_text_focus();
        }
        self.world_ui.close_pk_menu();
        if self.npc_dialog.contains(self.cursor, self.viewport()) && !self.world_ui.modal() {
            return;
        }
        if self.world_ui.repair_cursor() {
            let command = self.world_ui.right_click(self.cursor, self.viewport());
            self.world_ui_command(command, event_loop);
            return;
        }
        // The team strip is painted above the minimap. Resolve the current
        // topmost control again in case a panel opened under a still cursor.
        self.route_world_pointer();
        let portrait = self.world_ui.portrait_target();
        if self.snapshot_preview()
            && self.scene_under_cursor()
            && let Some(skill) = self.world_ui.selected_skill
        {
            self.preview_skill(skill);
            return;
        }
        if self.front.online
            && !self.world_ui.vending()
            && !self.world_transfer
            && self.npc_pressed.is_none()
            && (portrait.is_some() || self.scene_under_cursor())
            && let Some(skill) = self.world_ui.selected_skill
            && let (Some(renderer), Some(session)) = (&self.renderer, &self.session)
            && !renderer.minimap_captured()
        {
            if !session.cast_ready() {
                return;
            }
            if let Some(status) = session.status(None)
                && !self.world_ui.skill_enabled_for(&status, skill)
            {
                self.world_ui.update(status);
                return;
            }
            let scene = renderer::Scene {
                map: &self.map,
                character: &self.character,
                portrait_character: None,
                player: &self.player.pose(),
                npcs: &self.npcs,
            };
            let target = portrait.or_else(|| {
                renderer.skill_actor_at(scene, self.cursor, skill, self.world_ui.pk_mode())
            });
            if let Some(id) = portrait
                && !self.npcs.actors.records.contains_key(&id)
            {
                self.front.notice = Some("That teammate is out of sight.".into());
                self.front.edited();
                return;
            }
            let object = if target.is_none() && matches!(self.map.id, 1038 | 1039) {
                self.npc_under_cursor()
                    .and_then(|id| self.npcs.records.get(&id))
                    .filter(|n| n.combat_object(self.map.id, self.world_ui.pk_mode()))
            } else {
                None
            };
            let tile = portrait
                .and_then(|id| self.npcs.actors.records.get(&id))
                .map(|a| a.position)
                .or_else(|| {
                    let [x, y] = renderer.cursor_tile(&self.map, self.cursor)?;
                    Some([u16::try_from(x).ok()?, u16::try_from(y).ok()?])
                });
            if let Some([x, y]) = tile {
                let result = session
                    .movement()
                    .ok_or_else(|| -> Box<dyn std::error::Error> { "World is not ready".into() })
                    .and_then(|movement| {
                        self.world_ui.cast_target(
                            skill,
                            (movement.identity, movement.destination()),
                            target.and_then(|id| self.npcs.actors.records.get(&id)),
                            renderer.hero_at(self.cursor),
                            [x, y],
                            object,
                        )
                    })
                    .and_then(|(target, position)| {
                        self.held = false;
                        self.online_goal = None;
                        self.world_ui.social_ui.team_follow = None;
                        self.pending_pickup = None;
                        self.queued_jump = None;
                        self.pending_attack = None;
                        session.stop();
                        Ok(session.cast(
                            skill,
                            target,
                            position,
                            self.world_ui.cast_recovery(skill),
                            self.world_ui
                                .status
                                .as_ref()
                                .and_then(|s| self.world_ui.cast_requirements(s, skill))
                                .ok_or("Skill unavailable")?,
                        )?)
                    });
                if let Err(error) = result {
                    if let Some(status) = session.status(None)
                        && !self.world_ui.skill_enabled_for(&status, skill)
                    {
                        self.world_ui.update(status);
                        return;
                    }
                    let _ = session.push_system_notice(error.to_string());
                }
            }
            return;
        }
        let command = self.world_ui.right_click(self.cursor, self.viewport());
        self.end_attack_intent();
        self.held = false;
        self.world_ui_command(command, event_loop);
    }
    pub(super) fn left_mouse_input(&mut self, state: ElementState, event_loop: &ActiveEventLoop) {
        if self.front.page == frontend::Page::World && self.is_ghost() {
            sandbox_net::trace::line(format_args!(
                "ghost left={state:?} cursor={:?} focused={}",
                self.cursor, self.focused
            ));
        }
        if state == ElementState::Released {
            self.held = false;
        }
        if state == ElementState::Pressed {
            self.cancel_attack_intent();
        }
        if !self.focused {
            return;
        }
        if self.world_transfer && !self.world_ready && self.front.page == frontend::Page::World {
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
                        Some(frontend::Action::ChooseAccount(_) | frontend::Action::ToggleHistory)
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
        if state == ElementState::Pressed {
            self.npc_pressed = None;
            if !self.npc_dialog.contains(self.cursor, self.viewport()) || self.world_ui.modal() {
                self.npc_dialog.input_focused = false;
            }
        }
        if self.modifiers.alt_key()
            && !self.world_ui.dragging_footer_binding()
            && !self.world_ui.contains(self.cursor, self.viewport())
            && !self.npc_dialog.contains(self.cursor, self.viewport())
        {
            self.world_ui.pointer(self.cursor, self.viewport());
            self.world_ui.highlight_chat(true);
            if self.world_ui.chat_row_click(state == ElementState::Pressed) {
                return;
            }
        }
        if self.world_ui.contains(self.cursor, self.viewport())
            && (!self.npc_dialog.contains(self.cursor, self.viewport()) || self.world_ui.modal())
            || self.world_ui.pointer_captured()
        {
            self.held = false;
            if state == ElementState::Pressed {
                let viewport = self.viewport();
                self.world_ui.press(self.cursor, viewport);
            } else {
                let floor = self.drop_surface_under_cursor();
                if self.world_ui.button_released()
                    && let Some(audio) = &mut self.audio
                {
                    audio.cue(self.world_ui.release_cue());
                }
                let command = self.world_ui.release_at(floor);
                self.world_ui_command(command, event_loop);
                if let Err(error) = self.world_ui.save() {
                    self.front.notice = Some(format!("Settings could not be saved: {error}"));
                    self.front.edited();
                }
            }
            return;
        }
        self.world_ui.close_pk_menu();
        if state == ElementState::Pressed {
            self.world_ui.clear_text_focus();
        }
        if self.npc_dialog.contains(self.cursor, self.viewport()) || self.npc_pressed.is_some() {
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
        if !self.scene_under_cursor() {
            self.held = false;
            return;
        }
        if self.furniture_click(state, event_loop) {
            return;
        }
        if self.world_ui.vending() {
            self.held = false;
            if state == ElementState::Pressed {
                if self.modifiers.shift_key() {
                    self.move_cursor();
                } else if let Some(id) = self.npc_under_cursor() {
                    self.world_ui.reopen_booth(id);
                }
            }
            return;
        }
        if state == ElementState::Pressed {
            self.world_ui.social_ui.team_follow = None;
        }
        if state == ElementState::Pressed && self.modifiers.shift_key() {
            self.held = false;
            let target = self.renderer.as_ref().and_then(|r| {
                r.actor_at(
                    renderer::Scene {
                        map: &self.map,
                        character: &self.character,
                        portrait_character: None,
                        player: &self.player.pose(),
                        npcs: &self.npcs,
                    },
                    self.cursor,
                )
            });
            if let Some(actor) = target.and_then(|id| self.npcs.actors.records.get(&id))
                && actor.spawn.human()
                && !actor.spawn.name().is_empty()
            {
                let position = actor.position;
                self.world_ui.address_player(actor.spawn.name().to_owned());
                self.move_cursor_or_face(Some(position));
            } else if !self.front.online || !self.is_dead() {
                self.move_cursor();
            }
            return;
        }
        let hit = if state == ElementState::Pressed
            && (self.front.online || self.snapshot_preview())
            && !self.is_dead()
        {
            self.world_target()
        } else {
            None
        };
        if let Some(WorldTarget::Actor(target)) = hit {
            if self.world_ui.inspect_mode
                && let Some(actor) = self.npcs.actors.records.get(&target)
                && actor.spawn.human()
            {
                self.held = false;
                self.world_ui.cancel_inspect();
                if let Some(session) = &self.session
                    && let Err(error) =
                        session.inspect_equipment(target, actor.spawn.name().to_owned())
                {
                    let _ = session.push_system_notice(error.to_string());
                }
                return;
            }
            if let Some(pick) = self.world_ui.social_ui.target_pick.take() {
                if let Some(session) = &self.session
                    && let Some(actor) = self.npcs.actors.records.get(&target)
                    && actor.spawn.human()
                {
                    let res = match pick {
                        crate::enums::world_ui::TargetPick::GuildJoin => {
                            session.guild_action(1, target, None)
                        }
                        crate::enums::world_ui::TargetPick::GuildInvite => {
                            session.guild_action(2, target, None)
                        }
                        crate::enums::world_ui::TargetPick::Propose => {
                            session.marriage(target, false)
                        }
                        crate::enums::world_ui::TargetPick::Mentor => {
                            session.guide(sandbox_net::state::mentor::Request::Ask(target))
                        }
                        crate::enums::world_ui::TargetPick::Apprentice => {
                            session.guide(sandbox_net::state::mentor::Request::Recruit(target))
                        }
                        crate::enums::world_ui::TargetPick::AddFriend => {
                            session.friend_action(target, 10, actor.spawn.name())
                        }
                        crate::enums::world_ui::TargetPick::AddPartner => {
                            session.trade_buddy_action(target, 0, actor.spawn.name())
                        }
                        crate::enums::world_ui::TargetPick::TeamInvite => {
                            session.team_action(4, target)
                        }
                        crate::enums::world_ui::TargetPick::TeamJoin => {
                            session.team_action(1, target)
                        }
                        crate::enums::world_ui::TargetPick::Trade => {
                            session.trade_action(1, target)
                        }
                    };
                    if let Err(e) = res {
                        let _ = session.push_system_notice(e.to_string());
                    }
                }
                return;
            }
            self.held = false;
            self.online_goal = None;
            self.pending_pickup = None;
            self.queued_jump = None;
            let Some(actor) = self.npcs.actors.records.get(&target) else {
                return;
            };
            if actor
                .spawn
                .guard_click_blocked(self.world_ui.pk_mode(), self.modifiers.control_key())
            {
                if let Some(session) = &self.session {
                    let _ = session.push_system_notice(
                        "Hold the Ctrl key and left click to attack the guard.".into(),
                    );
                }
                return;
            }
            if !self.world_ui.attack_target(actor) {
                return;
            }
            if self.snapshot_preview() {
                self.begin_preview_attack(target);
            } else {
                self.engage_target(target);
            }
            return;
        }
        if let Some(WorldTarget::Drop(target)) = hit {
            self.held = false;
            self.cancel_auto_path();
            self.online_goal = None;
            self.pending_pickup = None;
            self.queued_jump = None;
            if let Some(session) = &self.session
                && let Some(movement) = session.movement()
                && movement.location.map == self.map.id
                && session
                    .status(None)
                    .is_some_and(|s| s.ground.iter().any(|i| i.target() == target))
            {
                self.move_online_to(target.position.map(i32::from), false);
                self.pending_pickup = Some(pickup::Intent::new(target, movement));
            }
            return;
        }
        if let Some(WorldTarget::Npc(id)) = hit {
            self.held = false;
            if self.snapshot_preview() {
                // A spawn record contains no dialog or offered links.
                self.player.stop();
                return;
            }
            self.cancel_auto_path();
            self.online_goal = None;
            self.pending_pickup = None;
            self.queued_jump = None;
            let Some(npc) = self.npcs.records.get(&id) else {
                return;
            };
            if npc.combat_object(self.map.id, self.world_ui.pk_mode()) {
                self.engage_target(id);
            } else if !(self.map.id == 1039 && matches!(npc.kind, 21 | 22) && npc.sort == 17) {
                // A depleted training target is not a dialog NPC.
                self.interact_npc(id);
            }
            return;
        }
        self.held = state == ElementState::Pressed;
        if self.held {
            self.move_cursor();
        }
    }
}
