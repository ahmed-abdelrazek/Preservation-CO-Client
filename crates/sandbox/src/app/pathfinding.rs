use super::*;
impl App {
    pub(super) fn approach_booth(&mut self, id: u32) {
        let Some(session) = &self.session else {
            return;
        };
        let Some(m) = session.movement() else {
            return;
        };
        let target = match session.booth_target(id) {
            Ok(target) => target,
            Err(error) => {
                let _ = session.push_system_notice(error.to_string());
                return;
            }
        };
        if m.destination() != target {
            self.move_online_to(target.map(i32::from), false);
            if self
                .online_goal
                .is_none_or(|(g, _, _)| g != target.map(i32::from))
            {
                return;
            }
        }
        self.pending_booth = Some(pickup::Intent::new(id, target, m));
    }
    pub(super) fn furniture_tile(&self, face: u16) -> Option<[u16; 2]> {
        let r = self.renderer.as_ref()?;
        let c = r.camera(&self.map, self.player.position);
        let p = r.unzoom_cursor(self.cursor);
        let tile = self
            .map
            .unproject([p[0] + c[0], p[1] + c[1]])
            .map(|v| v.round() as i32);
        if !self.map.walkable(tile) {
            return None;
        }
        let tile = [u16::try_from(tile[0]).ok()?, u16::try_from(tile[1]).ok()?];
        (self.session.as_ref()?.furniture_space(tile)
            && self
                .npcs
                .furniture
                .clear_at(face, tile, &self.npcs.records, |p| self.map.walkable(p)))
        .then_some(tile)
    }
    pub(super) fn guild_director(&mut self) {
        const DIRECTOR: u32 = 10003;
        if self.npcs.records.contains_key(&DIRECTOR) {
            self.world_ui.panel = None;
            self.interact_npc(DIRECTOR);
        } else if let Some(s) = &self.session {
            let _ = s.push_system_notice("Visit the Guild Director in Twin City (398, 392) to manage deputies, alliances and enemies.".into());
        }
    }
    pub(super) fn interact_npc(&mut self, id: u32) {
        if self.is_dead() {
            return;
        }
        let Some(session) = &self.session else {
            return;
        };
        self.pending_booth = None;
        if let Some(n) = self.npcs.records.get(&id)
            && matches!(n.kind, 14 | 16)
        {
            session.stop();
            if n.kind == 16 {
                match session.booth_target(id) {
                    Ok(_) => self.world_ui.confirm_booth(id),
                    Err(error) => {
                        let _ = session.push_system_notice(error.to_string());
                    }
                }
                return;
            }
            let result = session.booth_query(id, n.name.clone().unwrap_or_default());
            if let Err(e) = result {
                self.front.notice = Some(e.to_string());
                self.front.edited();
            }
            return;
        }
        self.last_npc_id = Some(id);
        let improve = session
            .npcs(None)
            .is_some_and(|s| s.npcs.iter().any(|n| n.identity == id && n.kind == 6));
        let warehouse = session
            .npcs(None)
            .is_some_and(|s| s.npcs.iter().any(|n| n.identity == id && n.kind == 3));
        let shop = session
            .npcs(None)
            .is_some_and(|s| s.npcs.iter().any(|n| n.identity == id && n.kind == 1));
        if self.npcs.records.get(&id).is_some_and(|n| n.kind == 7) {
            session.stop();
            match session.gem_artisan(id) {
                Ok(()) => self.world_ui.open_embed(id),
                Err(err) => {
                    let _ = session.push_system_notice(err.to_string());
                }
            }
        } else if improve {
            session.stop();
            self.world_ui.open_improve();
        } else if warehouse {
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
