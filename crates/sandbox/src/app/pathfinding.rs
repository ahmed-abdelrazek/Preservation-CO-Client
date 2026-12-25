use super::*;

fn auto_route(map: &map::Map, from: [i32; 2], goal: [i32; 2]) -> Option<Vec<[u16; 2]>> {
    sandbox_net::pathing::route(from, goal, |p| map.walkable(p))?
        .into_iter()
        .map(|[x, y]| Some([u16::try_from(x).ok()?, u16::try_from(y).ok()?]))
        .collect()
}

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
        self.pending_booth = Some(pickup::Intent::new(
            pickup::Booth {
                identity: id,
                tile: target,
            },
            m,
        ));
    }
    pub(super) fn furniture_tile(&self, face: u16) -> Option<[u16; 2]> {
        let r = self.renderer.as_ref()?;
        let tile = r.cursor_tile(&self.map, self.cursor)?;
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
        self.npcs.note_hit(id);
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
        } else if let Some(state) = session.movement() {
            self.npcs
                .face_contact(id, [state.location.x, state.location.y]);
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
        let Some(mut cells) = auto_route(&self.map, from, goal) else {
            self.world_ui
                .push_local_notice("The destination can't be reached!".into());
            return;
        };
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
            let remaining = cells.split_off(split);
            let Some(&chunk_end) = cells.last() else {
                return;
            };
            let plan = sandbox_net::movement::Plan::Route {
                epoch,
                from: [from[0] as u16, from[1] as u16],
                cells,
                running: true,
                durations: self.character.step_timings(),
            };
            match session.plan(plan) {
                Ok(true) => {
                    self.online_goal = None;
                    self.auto_path = Some(AutoPathState {
                        target,
                        goal,
                        remaining,
                        chunk_end,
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
                chunk_end: [0, 0],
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
        let Some(snapshot) = session.idle_movement() else {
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

        if at == state.goal || dist <= i32::from(state.target.radius.max(2)) {
            self.cancel_auto_path();
            self.autorun_end = Some(Instant::now());
            if state.target.npc_id != 0 {
                self.interact_npc(state.target.npc_id);
            }
            return;
        }

        let from = snapshot.destination();
        // A correction or a gate closing mid-route invalidates the saved tail.
        let resume = snapshot.epoch == state.last_epoch && from == state.chunk_end;
        let mut cells = if resume && !state.remaining.is_empty() {
            state.remaining
        } else {
            let Some(cells) = auto_route(&self.map, at, state.goal) else {
                self.cancel_auto_path();
                self.world_ui.push_local_notice(
                    "You were stuck and auto-pathfinding was interrupted.".into(),
                );
                return;
            };
            cells
        };
        let remaining = cells.split_off(cells.len().min(sandbox_net::pathing::MAXIMUM_ROUTE));
        let Some(&chunk_end) = cells.last() else {
            self.cancel_auto_path();
            return;
        };
        let plan = sandbox_net::movement::Plan::Route {
            epoch: snapshot.epoch,
            from,
            cells,
            running: true,
            durations: self.character.step_timings(),
        };
        match session.plan(plan) {
            Ok(true) => {
                self.auto_path = Some(AutoPathState {
                    remaining,
                    chunk_end,
                    last_epoch: snapshot.epoch,
                    ..state
                });
            }
            Ok(false)
                if session
                    .movement()
                    .is_some_and(|m| m.epoch != snapshot.epoch) =>
            {
                // A correction arrived while A* was searching. Retry from the
                // fresh snapshot on the next update, never from the old tail.
                self.auto_path = Some(AutoPathState {
                    remaining: Vec::new(),
                    ..state
                });
            }
            result => {
                self.cancel_auto_path();
                let message = match result {
                    Err(error) => format!("Movement failed: {error}"),
                    _ => "You were stuck and auto-pathfinding was interrupted.".into(),
                };
                self.world_ui.push_local_notice(message);
            }
        }
    }
}

#[test]
fn twin_city_bird_island_return_to_warehouse_needs_three_valid_plans() {
    use sandbox_net::{
        movement::{Plan, StepTiming},
        pathing::MAXIMUM_ROUTE,
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let map = map::Map::load(&mut assets, 1002).unwrap();
    let catalog = sandbox_data::map_destination::Catalog::parse(
        &assets.read("ini/MapDestination.dat").unwrap(),
    )
    .unwrap();
    let destination = catalog
        .categories_for_map(1002)
        .into_iter()
        .flat_map(|category| std::iter::once(category).chain(catalog.children(category.id)))
        .find(|entry| entry.npc_id == 8)
        .unwrap();
    let goal = destination.position.unwrap();
    assert_eq!(goal, [409, 353]);
    let mut from = [232, 190];
    let cells = auto_route(&map, from.map(i32::from), goal.map(i32::from)).unwrap();
    assert_eq!(cells.chunks(MAXIMUM_ROUTE).len(), 3);
    for chunk in cells.chunks(MAXIMUM_ROUTE) {
        Plan::Route {
            epoch: 0,
            from,
            cells: chunk.to_vec(),
            running: true,
            durations: [StepTiming::from_frames(10, 20); 4],
        }
        .validate()
        .unwrap();
        from = *chunk.last().unwrap();
    }
    assert_eq!(from, goal);
}
