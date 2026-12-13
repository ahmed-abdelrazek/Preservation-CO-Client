use super::*;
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
                    self.frame_stats_count += 1;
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
        let elapsed = self.frame_stats_since.elapsed();
        if elapsed >= Duration::from_millis(500) {
            let phase = match self.front.page {
                frontend::Page::Login => "Login",
                frontend::Page::Loading(..) => "Loading",
                frontend::Page::Class | frontend::Page::Details => "Create character",
                frontend::Page::Confirm => "Confirm character",
                _ => "",
            };
            if let Some(window) = &self.window {
                let frames = f64::from(self.frame_stats_count);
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
            self.frame_stats_since = Instant::now();
            self.frame_stats_count = 0;
        }
    }
    pub(super) fn move_cursor(&mut self) {
        self.end_attack_intent();
        self.cancel_auto_path();
        self.pending_pickup = None;
        if self.world_ui.contains(self.cursor, self.viewport()) {
            return;
        }
        if self.front.online {
            if let Some(renderer) = &self.renderer {
                let camera = renderer.camera(&self.map, self.player.position);
                let cursor = renderer.unzoom_cursor(self.cursor);
                let target = self
                    .map
                    .unproject([cursor[0] + camera[0], cursor[1] + camera[1]])
                    .map(|v| v.round() as i32);
                if self.modifiers.shift_key() {
                    self.held = false;
                    self.online_goal = None;
                    if let Some(session) = &self.session
                        && let Some(m) = session.movement()
                    {
                        let facing = u16::from(motion_math::direction_towards(
                            m.destination().map(f32::from),
                            target.map(|v| v as f32),
                        ));
                        if let Err(error) = session.plan(sandbox_net::movement::Plan::Face {
                            epoch: m.epoch,
                            facing,
                        }) {
                            self.front.notice = Some(error.to_string());
                            self.front.edited();
                        }
                    }
                } else {
                    self.move_online_to(target, self.modifiers.control_key());
                }
            }
            return;
        }
        if let Some(renderer) = &self.renderer {
            let camera = renderer.camera(&self.map, self.player.position);
            let cursor = renderer.unzoom_cursor(self.cursor);
            let target = self
                .map
                .unproject([cursor[0] + camera[0], cursor[1] + camera[1]])
                .map(|v| v.round() as i32);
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
                self.player
                    .jump(&self.map, target, self.character.duration(Action::Jump));
            } else if self.modifiers.shift_key() {
                self.player.face(target);
            } else {
                self.player.go(&self.map, target);
            }
        }
    }
    pub(super) fn move_online_to(&mut self, target: [i32; 2], jump: bool) {
        self.pending_pickup = None;
        if !jump {
            self.queued_jump = None;
        }
        if !self.world_ready {
            return;
        }
        if jump && self.attack_animating() {
            self.queued_jump = Some(target);
            return;
        }
        let goal = (target, self.player.running, jump);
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
                let Some(to) = movement::network_jump(&self.map, from, target) else {
                    return;
                };
                let motion = motion_math::jump_motion(
                    from.map(f32::from),
                    to.map(f32::from),
                    self.character.duration(Action::Jump),
                );
                sandbox_net::movement::Plan::Jump {
                    epoch: snapshot.epoch,
                    from,
                    to,
                    duration: motion.duration,
                    facing: u16::from(motion_math::direction_towards(
                        from.map(f32::from),
                        to.map(f32::from),
                    )),
                }
            } else {
                let Some(cells) = movement::network_route(&self.map, from, target) else {
                    return;
                };
                sandbox_net::movement::Plan::Route {
                    epoch: snapshot.epoch,
                    from,
                    cells,
                    running: self.player.running,
                    durations: self.character.step_durations(),
                }
            };
            match session.plan(plan) {
                Ok(true) => {
                    self.online_goal = Some(goal);
                    return;
                }
                Ok(false) => {}
                Err(error) => {
                    self.front.error = Some(format!("Movement failed: {error}"));
                    self.front.revision += 1;
                    return;
                }
            }
        }
    }
    pub(super) fn interact_npc(&mut self, id: u32) {
        let Some(session) = &self.session else {
            return;
        };
        let warehouse = session
            .npcs(None)
            .is_some_and(|s| s.npcs.iter().any(|n| n.identity == id && n.kind == 3));
        let shop = session
            .npcs(None)
            .is_some_and(|s| s.npcs.iter().any(|n| n.identity == id && n.kind == 1));
        if warehouse {
            session.stop();
            match session.warehouse_request(id, 0, 0, None) {
                Ok(()) => self.world_ui.warehouse(id),
                Err(e) => {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
        } else if shop && self.world_ui.shop(id, &mut self.assets) {
            session.stop();
        } else if let Err(e) = session.contact(id) {
            self.front.notice = Some(e.to_string());
            self.front.edited();
        }
    }
    pub(super) fn cancel_auto_path(&mut self) {
        self.auto_path = None;
        self.autorun_started = None;
    }
    pub(super) fn resolve_walkable_goal(&self, raw: [i32; 2], radius: u16) -> Option<[i32; 2]> {
        if self.map.walkable(raw) {
            return Some(raw);
        }
        let max_r = i32::from(radius.max(3));
        for r in 1..=max_r {
            let mut best: Option<(i32, [i32; 2])> = None;
            for dx in -r..=r {
                for dy in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let p = [raw[0] + dx, raw[1] + dy];
                    if self.map.walkable(p) {
                        let d2 = dx * dx + dy * dy;
                        if best.is_none_or(|(bd, _)| d2 < bd) {
                            best = Some((d2, p));
                        }
                    }
                }
            }
            if let Some((_, p)) = best {
                return Some(p);
            }
        }
        None
    }
    pub(super) fn start_auto_path(&mut self, target: world_ui::AutoPathTarget) {
        let dead = self
            .world_ui
            .status
            .as_ref()
            .and_then(|s| s.attributes.get(&26))
            .is_some_and(|&f| f & 0x20 != 0);
        if dead {
            self.world_ui
                .push_local_notice("Auto-pathfinding can't be used if you are dead.".into());
            return;
        }
        self.held = false;
        self.pending_pickup = None;
        self.queued_jump = None;
        let raw_target = target.pos.map(i32::from);
        let Some(goal) = self.resolve_walkable_goal(raw_target, target.radius) else {
            self.world_ui
                .push_local_notice("The destination can't be reached!".into());
            return;
        };
        let (from, epoch) = if self.front.online {
            let Some(snapshot) = self.session.as_ref().and_then(|s| s.movement()) else {
                return;
            };
            (snapshot.destination().map(i32::from), snapshot.epoch)
        } else {
            (self.player.cell(), 0)
        };
        let dist = (from[0] - raw_target[0])
            .abs()
            .max((from[1] - raw_target[1]).abs());
        if from == goal || dist <= i32::from(target.radius.max(2)) {
            self.cancel_auto_path();
            self.autorun_end = Some(Instant::now());
            if self.front.online && target.npc_id != 0 {
                self.interact_npc(target.npc_id);
            }
            return;
        }
        let Some(route) = sandbox_net::pathing::route(from, goal, |p| self.map.walkable(p)) else {
            self.world_ui
                .push_local_notice("The destination can't be reached!".into());
            return;
        };
        let mut cells: Vec<[u16; 2]> = Vec::with_capacity(route.len());
        for p in route {
            let (Ok(x), Ok(y)) = (u16::try_from(p[0]), u16::try_from(p[1])) else {
                self.world_ui
                    .push_local_notice("The destination can't be reached!".into());
                return;
            };
            cells.push([x, y]);
        }
        if let Some(prev) = &self.auto_path
            && prev.target.pos != target.pos
        {
            self.world_ui.push_local_notice(format!(
                "Destination changed. Now head to {}.",
                target.title
            ));
        }
        if self.front.online {
            let Some(session) = &self.session else {
                return;
            };
            let split = cells.len().min(sandbox_net::pathing::MAXIMUM_ROUTE);
            let chunk = cells[..split].to_vec();
            let remaining = cells.split_off(split);
            let plan = sandbox_net::movement::Plan::Route {
                epoch,
                from: [from[0] as u16, from[1] as u16],
                cells: chunk,
                running: true,
                durations: self.character.step_durations(),
            };
            match session.plan(plan) {
                Ok(true) => {
                    self.online_goal = None;
                    self.auto_path = Some(AutoPathState {
                        target,
                        goal,
                        remaining,
                        last_epoch: epoch,
                    });
                    self.autorun_started = Some(self.autorun_started.unwrap_or_else(Instant::now));
                    self.autorun_end = None;
                }
                Ok(false) => {}
                Err(error) => {
                    self.front.error = Some(format!("Movement failed: {error}"));
                    self.front.revision += 1;
                }
            }
        } else {
            self.player.running = true;
            self.player.go(&self.map, goal);
            self.auto_path = Some(AutoPathState {
                target,
                goal,
                remaining: Vec::new(),
                last_epoch: 0,
            });
            self.autorun_started = Some(self.autorun_started.unwrap_or_else(Instant::now));
            self.autorun_end = None;
        }
    }
    pub(super) fn update_auto_path(&mut self) {
        if self.auto_path.is_none() {
            return;
        }
        let dead = self
            .world_ui
            .status
            .as_ref()
            .and_then(|s| s.attributes.get(&26))
            .is_some_and(|&f| f & 0x20 != 0);
        if dead {
            self.cancel_auto_path();
            return;
        }
        if !self.front.online {
            if !self.player.moving() {
                self.cancel_auto_path();
                self.autorun_end = Some(Instant::now());
            }
            return;
        }
        let Some(session) = &self.session else {
            self.cancel_auto_path();
            return;
        };
        let Some(snapshot) = session.movement() else {
            return;
        };
        if snapshot.location.map != self.map.id {
            self.cancel_auto_path();
            return;
        }
        let Some(state) = self.auto_path.take() else {
            return;
        };
        let at = [
            i32::from(snapshot.location.x),
            i32::from(snapshot.location.y),
        ];
        let raw_target = state.target.pos.map(i32::from);
        let dist = (at[0] - raw_target[0])
            .abs()
            .max((at[1] - raw_target[1]).abs());

        if snapshot.epoch != state.last_epoch {
            let from = snapshot.destination();
            let Some(route) = sandbox_net::pathing::route(from.map(i32::from), state.goal, |p| {
                self.map.walkable(p)
            }) else {
                self.cancel_auto_path();
                self.world_ui.push_local_notice(
                    "You were stuck and auto-pathfinding was interrupted.".into(),
                );
                return;
            };
            let mut cells: Vec<[u16; 2]> = route
                .into_iter()
                .filter_map(|p| Some([u16::try_from(p[0]).ok()?, u16::try_from(p[1]).ok()?]))
                .collect();
            let split = cells.len().min(sandbox_net::pathing::MAXIMUM_ROUTE);
            let chunk = cells[..split].to_vec();
            let remaining = cells.split_off(split);
            if !chunk.is_empty()
                && session
                    .plan(sandbox_net::movement::Plan::Route {
                        epoch: snapshot.epoch,
                        from,
                        cells: chunk,
                        running: true,
                        durations: self.character.step_durations(),
                    })
                    .unwrap_or(false)
            {
                self.auto_path = Some(AutoPathState {
                    remaining,
                    last_epoch: snapshot.epoch,
                    ..state
                });
            } else {
                self.cancel_auto_path();
            }
            return;
        }

        if snapshot.step.is_some() {
            self.auto_path = Some(state);
            return;
        }

        if at == state.goal || dist <= i32::from(state.target.radius.max(2)) {
            self.cancel_auto_path();
            self.autorun_end = Some(Instant::now());
            if state.target.npc_id != 0 {
                self.interact_npc(state.target.npc_id);
            }
            return;
        }

        let from = snapshot.destination();
        let mut cells = if !state.remaining.is_empty() {
            state.remaining
        } else {
            let Some(route) = sandbox_net::pathing::route(from.map(i32::from), state.goal, |p| {
                self.map.walkable(p)
            }) else {
                self.cancel_auto_path();
                self.world_ui
                    .push_local_notice("The destination can't be reached!".into());
                return;
            };
            route
                .into_iter()
                .filter_map(|p| Some([u16::try_from(p[0]).ok()?, u16::try_from(p[1]).ok()?]))
                .collect()
        };
        if cells.is_empty() {
            self.cancel_auto_path();
            self.autorun_end = Some(Instant::now());
            if state.target.npc_id != 0 {
                self.interact_npc(state.target.npc_id);
            }
            return;
        }
        let split = cells.len().min(sandbox_net::pathing::MAXIMUM_ROUTE);
        let chunk = cells[..split].to_vec();
        let remaining = cells.split_off(split);
        if session
            .plan(sandbox_net::movement::Plan::Route {
                epoch: snapshot.epoch,
                from,
                cells: chunk,
                running: true,
                durations: self.character.step_durations(),
            })
            .unwrap_or(false)
        {
            self.auto_path = Some(AutoPathState {
                remaining,
                last_epoch: snapshot.epoch,
                ..state
            });
        } else {
            self.cancel_auto_path();
            self.world_ui
                .push_local_notice("The destination can't be reached!".into());
        }
    }
}
