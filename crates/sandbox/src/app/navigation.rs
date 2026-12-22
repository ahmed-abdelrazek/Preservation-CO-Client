use super::*;

#[derive(PartialEq)]
enum OnlineMove {
    Walk,
    Jump,
    TeamFollow,
}

impl App {
    pub(super) fn draw_front(&mut self, event_loop: &ActiveEventLoop) {
        if self
            .character_job
            .as_ref()
            .is_some_and(|job| job.is_finished())
        {
            let result = self.character_job.take().map(|job| job.join());
            match result {
                Some(Ok(Ok(character))) => {
                    match movement::Player::new(
                        &self.map,
                        Some(self.initial_spawn),
                        character.step_durations(),
                    ) {
                        Ok(player) => {
                            self.player = player;
                            self.previous_pose = self.player.pose();
                            if let Some(audio) = &mut self.audio
                                && let Err(error) = audio.reconfigure(&mut self.assets, &character)
                            {
                                eprintln!("Character audio unavailable: {error}");
                            }
                            self.character = character;
                            if let Some(renderer) = &mut self.renderer {
                                renderer.reset_character();
                            }
                            self.world_ready = true;
                        }
                        Err(error) => {
                            self.front.page = frontend::Page::Details;
                            self.front.error = Some(error);
                            self.front.revision += 1;
                        }
                    }
                }
                Some(Ok(Err(error))) => {
                    self.front.page = frontend::Page::Details;
                    self.front.error = Some(error);
                    self.front.revision += 1;
                }
                _ => {
                    self.front.page = frontend::Page::Details;
                    self.front.error =
                        Some("Character preview could not be loaded. Please retry.".into());
                    self.front.revision += 1;
                }
            }
        }
        let now = self.front_started.elapsed();
        self.front.update(now, self.world_ready);
        if self.front.page != frontend::Page::World {
            let hover = frontend_view::hit(&self.front, self.cursor, self.viewport());
            if hover != self.front.hover {
                self.front.hover = hover;
                self.front.revision += 1;
            }
        }
        if self.front.page == frontend::Page::World {
            self.last = Instant::now();
            self.clock.reset();
            self.previous_pose = self.player.pose();
            return;
        }
        let movie_frame = self
            .front
            .intro
            .as_ref()
            .map(|i| i.frame(now))
            .filter(|frame| *frame <= 24);
        let (image, revision) = if let Some(frame) = movie_frame {
            self.front_view
                .intro_movie_image(frame)
                .expect("predecoded intro movie frame")
        } else {
            self.front_view.render(&self.front, now)
        };
        if let Some(renderer) = &mut self.renderer {
            let result = if movie_frame.is_some() {
                renderer.draw_front_movie(image, revision)
            } else {
                renderer.draw_front(image, revision)
            };
            match result {
                Ok(true) => {
                    self.frame_stats.count += 1;
                    if let Some(intro) = &mut self.front.intro {
                        intro.presented(now);
                    }
                    if self.front_view.loading_complete()
                        && let Some(gate) = &mut self.world_handoff
                        && gate.gpu_ready()
                    {
                        gate.bar_presented = true;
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
        let elapsed = self.frame_stats.since.elapsed();
        if elapsed >= Duration::from_millis(500) {
            let phase = match self.front.page {
                frontend::Page::Login => "Login",
                frontend::Page::Loading(..) => "Loading",
                frontend::Page::Class | frontend::Page::Details => "Create character",
                frontend::Page::Confirm => "Confirm character",
                _ => "",
            };
            if let Some(window) = &self.window {
                let frames = f64::from(self.frame_stats.count);
                window.set_title(&format!(
                    "Conquer 5065 | {} | {} | FPS: {:.1} | Frame: {:.2} ms",
                    if self.front.online {
                        "Online"
                    } else {
                        "Offline preview"
                    },
                    phase,
                    frames / elapsed.as_secs_f64(),
                    elapsed.as_secs_f64() * 1000.0 / frames.max(1.0)
                ));
            }
            self.frame_stats.reset(Instant::now());
        }
    }
    pub(super) fn move_cursor(&mut self) {
        self.move_cursor_or_face(None);
    }
    pub(super) fn move_cursor_or_face(&mut self, peer: Option<[u16; 2]>) {
        if self.world_ui.vending() && !self.modifiers.shift_key() {
            self.held = false;
            return;
        }
        if !self.scene_under_cursor() {
            return;
        }
        self.end_attack_intent();
        self.cancel_auto_path();
        self.pending_pickup = None;
        if self.front.online {
            if self
                .spell_stun_until
                .is_some_and(|until| Instant::now() < until)
            {
                self.held = false;
                return;
            }
            if self.is_dead() && !self.is_ghost() {
                self.held = false;
                return;
            }
            if self.is_ghost() && (self.modifiers.control_key() || self.modifiers.shift_key()) {
                self.held = false;
                return;
            }
            if let Some(renderer) = &self.renderer {
                if self.modifiers.shift_key() {
                    self.held = false;
                    self.online_goal = None;
                    if let Some(session) = &self.session
                        && let Some(m) = session.movement()
                    {
                        let facing = if let Some(tile) = peer {
                            let Some(direction) = motion_math::turn_to_player(
                                m.destination(),
                                tile,
                                m.location.facing,
                            ) else {
                                return;
                            };
                            direction
                        } else {
                            let Some(tile) = renderer.cursor_tile(&self.map, self.cursor) else {
                                return;
                            };
                            u16::from(motion_math::direction_towards(
                                m.destination().map(f32::from),
                                tile.map(|v| v as f32),
                            ))
                        };

                        if let Err(error) = session.plan(sandbox_net::movement::Plan::Face {
                            epoch: m.epoch,
                            facing,
                        }) {
                            self.front.notice = Some(error.to_string());
                            self.front.edited();
                        }
                    }
                } else if let Some(tile) = renderer.cursor_tile(&self.map, self.cursor) {
                    self.move_online_to(tile, self.modifiers.control_key());
                }
            }
            return;
        }
        if let Some(renderer) = &self.renderer {
            let Some(target) = peer
                .map(|p| p.map(i32::from))
                .or_else(|| renderer.cursor_tile(&self.map, self.cursor))
            else {
                return;
            };
            if self.modifiers.control_key() {
                self.player.stop();
                if let Some(session) = &self.session {
                    session.stop();
                }
                self.online_goal = None;
                self.pending_pickup = None;
                if self.player.moving() {
                    self.queued_jump = Some(target);
                    return;
                }
                self.preview_jump(target);
            } else if self.modifiers.shift_key() {
                self.player.face(target);
            } else {
                self.player.go(&self.map, target);
            }
        }
    }
    pub(super) fn update_team_map(&mut self) {
        let ready =
            self.focused && self.world_ready && !self.front.has_modal() && !self.world_ui.modal();

        let Some(renderer) = &mut self.renderer else {
            return;
        };
        let mut marks = crate::minimap::Markers::default();
        let mut nearby = [None; 4];
        if let Some(s) = &self.world_ui.status
            && self.world_ready
        {
            let team = &s.team;
            if let Some(p) = team.captain_location
                && team.leader_id == Some(p.identity)
                && p.received.elapsed().as_millis() < 8000
            {
                marks.captain = Some(p.tile);
            }
            if let Some(p) = team.member_location {
                let elapsed = p.received.elapsed().as_millis();
                if elapsed <= 6000 {
                    marks.searched = Some((p.tile, (elapsed / 30) as usize));
                }
            }
            for (i, m) in team
                .members
                .iter()
                .filter(|m| m.identity != s.character.identity)
                .take(4)
                .enumerate()
            {
                let slot = &mut marks.nearby[i];
                if let Some(actor) = self.npcs.actors.records.get(&m.identity) {
                    nearby[i] = Some((m.identity, actor.nobility));
                    if team.leader_id == Some(m.identity) {
                        // The visible actor can have moved since the last 101 sample.
                        marks.captain = Some(actor.position);
                    } else {
                        *slot = Some(actor.position);
                    }
                }
            }
        }
        self.world_ui.visible_teammates(nearby);
        if let Some(id) = self.world_ui.team_lookup(ready, Instant::now())
            && let Some(session) = &self.session
        {
            let _ = session.query_teammate(id);
        }
        renderer.update_team_markers(marks);
    }

    pub(super) fn preview_jump(&mut self, target: [i32; 2]) {
        if let Err(message) = self
            .player
            .jump(&self.map, target, self.character.jump_clip())
        {
            self.held = false;
            self.world_ui.push_local_notice(message.into());
        }
    }
    pub(super) fn move_online_to(&mut self, target: [i32; 2], jump: bool) {
        self.plan_online_move(
            target,
            if jump {
                OnlineMove::Jump
            } else {
                OnlineMove::Walk
            },
        );
    }

    pub(super) fn follow_online_to(&mut self, target: [i32; 2]) {
        self.plan_online_move(target, OnlineMove::TeamFollow);
    }

    fn plan_online_move(&mut self, target: [i32; 2], mode: OnlineMove) {
        let jump = mode == OnlineMove::Jump;
        self.pending_booth = None;
        self.pending_pickup = None;
        if !jump {
            self.queued_jump = None;
        }
        if !self.world_ready {
            return;
        }
        if self
            .spell_stun_until
            .is_some_and(|until| Instant::now() < until)
        {
            return;
        }
        if self.is_dead() && !self.is_ghost() {
            return;
        }
        if jump && (self.is_ghost() || !self.world_ui.form_allows_jump()) {
            self.queued_jump = None;
            return;
        }
        let running = if self.is_ghost() {
            false
        } else {
            self.player.running
        };
        if jump && self.attack_animating() {
            self.queued_jump = Some(target);
            return;
        }
        let goal = (target, running, jump);
        if self.online_goal == Some(goal) {
            return;
        }
        let Some(session) = &self.session else {
            return;
        };
        for _ in 0..2 {
            let Some(snapshot) = session.movement() else {
                return;
            };
            if snapshot.epoch != self.movement_epoch {
                return;
            }
            let from = snapshot.destination();
            let plan = if jump {
                if target == from.map(i32::from) {
                    return;
                }
                let to = match movement::network_jump(&self.map, from, target).and_then(|to| {
                    movement::check_jump_occupants(to, self.npcs.actors.records.values())
                }) {
                    Ok(to) => to,
                    Err(message) => {
                        self.held = false;
                        let _ = session.push_system_notice(message.into());
                        return;
                    }
                };
                let duration = self
                    .character
                    .jump_clip()
                    .timing(from.map(f32::from), to.map(f32::from));
                sandbox_net::movement::Plan::Jump {
                    epoch: snapshot.epoch,
                    from,
                    to,
                    duration,
                    facing: u16::from(motion_math::direction_towards(
                        from.map(f32::from),
                        to.map(f32::from),
                    )),
                }
            } else {
                let Some(mut cells) = movement::network_route(&self.map, from, target) else {
                    return;
                };
                if mode == OnlineMove::TeamFollow {
                    team_follow::stop_before_portals(&mut cells, &self.map.data.portals);
                    if cells.is_empty() {
                        session.stop();
                        self.online_goal = None;
                        self.world_ui.social_ui.team_follow = None;
                        return;
                    }
                }
                sandbox_net::movement::Plan::Route {
                    epoch: snapshot.epoch,
                    from,
                    cells,
                    running,
                    durations: self.character.step_timings(),
                }
            };
            match session.plan(plan) {
                Ok(true) => {
                    self.online_goal = Some(goal);
                    return;
                }
                Ok(false) => {}
                Err(error) if jump => {
                    self.held = false;
                    let _ = session.push_system_notice(error.to_string());
                    return;
                }
                Err(error) => {
                    self.front.error = Some(format!("Movement failed: {error}"));
                    self.front.revision += 1;
                    return;
                }
            }
        }
    }
}
