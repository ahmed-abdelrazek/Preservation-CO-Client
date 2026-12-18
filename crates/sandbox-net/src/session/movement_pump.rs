use super::*;
impl Worker {
    pub(super) fn pump_movement(&self) -> Result<()> {
        if self.output.borrow().is_none() {
            return Ok(());
        }
        let (flags, life, booth, facing, pk_mode) = {
            let s = self
                .state
                .lock()
                .map_err(|_| "Character state lock failed")?;
            (
                s.status_flags(),
                s.life(),
                s.booth.own_booth.then_some(s.booth.booth_id),
                s.booth.facing,
                s.pk_mode(),
            )
        };
        {
            let mut movement = self.movement.lock().map_err(|_| "Movement lock failed")?;
            movement.set_status_flags(flags);
            movement.update_life(life);
            movement.vending(booth, facing);
        }
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .set_local_flags(flags);
        let inactive = life != crate::movement::Life::Alive;
        if !inactive && booth.is_none() && !self.paused.load(Ordering::Relaxed) {
            let requests = {
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?;
                let now = Instant::now();
                if let Some(scan) = state.team_scan_due(now) {
                    let entities = self
                        .entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?;
                    state.auto_requests(now, scan, entities.team_candidates())
                } else {
                    Vec::new()
                }
            };
            for request in requests {
                self.send(request)?;
            }
        }
        self.dialog
            .lock()
            .map_err(|_| "Dialog lock failed")?
            .expire_contact(Instant::now());
        let (xp_clear, ghost_request) = {
            let mut state = self
                .state
                .lock()
                .map_err(|_| "Character state lock failed")?;
            let now = Instant::now();
            state.expire_listings(now)?;
            state.expire_scores(now);
            (state.expire_xp(now), state.due_ghost_request(now))
        };
        if let Some(mut action) = xp_clear {
            action.timestamp = self.timestamp();
            self.send(action.encode())?;
        }
        if let Some(mut action) = ghost_request {
            action.timestamp = self.timestamp();
            self.send(action.encode())?;
        }
        for _ in 0..16 {
            let bytes = self
                .commands
                .lock()
                .map_err(|_| "Command queue lock failed")?
                .pop_front();
            let Some(QueuedCommand {
                mut bytes,
                dialog_revision,
            }) = bytes
            else {
                break;
            };
            if let Some(revision) = dialog_revision {
                let movement = if inactive || self.paused.load(Ordering::Relaxed) {
                    None
                } else {
                    self.movement
                        .lock()
                        .map_err(|_| "Movement lock failed")?
                        .snapshot
                };
                let entities = self.entities.lock().map_err(|_| "Entity lock failed")?;
                let mut dialog = self.dialog.lock().map_err(|_| "Dialog lock failed")?;
                if !dialog.allow_write(revision, movement, &entities) {
                    continue;
                }
            }
            let kind = packet::word(&bytes, 2)?;
            let service = if kind == 1009 {
                packet::word(&bytes, 12)?
            } else {
                0
            };
            if matches!(kind, 1028 | 2036) || matches!(service, 19 | 20 | 28) {
                let nearby = if matches!(service, 19 | 20) {
                    let pos = self
                        .movement
                        .lock()
                        .map_err(|_| "Movement lock failed")?
                        .snapshot;
                    let entities = self.entities.lock().map_err(|_| "Entity lock failed")?;
                    pos.is_some_and(|m| entities.near_upgrade_npc(m.location.x, m.location.y))
                } else {
                    true
                };
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?;
                if !nearby
                    || inactive
                    || booth.is_some()
                    || state.trade.open
                    || self.paused.load(Ordering::Relaxed)
                    || !state.snapshot().is_some_and(|s| {
                        crate::items::composition::current_request(&s.items, &bytes)
                    })
                {
                    state.push_system_notice(
                        "Crafting canceled. Check your inventory and try again.".into(),
                    )?;
                    continue;
                }
            }
            if kind == 1010 && packet::word(&bytes, 22)? == 94 {
                let id = packet::dword(&bytes, 8)?;
                let mode = packet::dword(&bytes, 12)?;
                let standing = self
                    .movement
                    .lock()
                    .map_err(|_| "Movement lock failed")?
                    .snapshot
                    .is_some_and(|m| m.identity == id && m.step.is_none());
                if mode > 1
                    || !standing
                    || self.paused.load(Ordering::Relaxed)
                    || !self
                        .state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .snapshot()
                        .is_some_and(|s| s.can_revive(id, mode == 1, Instant::now()))
                {
                    continue;
                }
                bytes[4..8].copy_from_slice(&self.timestamp().to_le_bytes());
            }
            if kind == 1022 && matches!(packet::word(&bytes, 20)?, 2 | 21 | 25) {
                // Check plaintext before stamp_request encodes spell targets.
                let snapshot = self
                    .movement
                    .lock()
                    .map_err(|_| "Movement lock failed")?
                    .snapshot;
                let spell = packet::word(&bytes, 20)? == 21;
                let target = packet::dword(&bytes, 12)?;
                let skill = packet::word(&bytes, 24)?;
                let valid = {
                    let entities = self
                        .entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?;
                    snapshot.is_some_and(|s| {
                        if !entities.siege_permitted(s.location.map, target, pk_mode) {
                            return false;
                        }
                        if spell {
                            entities.spell_target(s.location.map, s.identity, target, skill)
                        } else {
                            entities.attack_target(s.location.map, target)
                        }
                    })
                };
                if !valid {
                    if spell {
                        self.movement
                            .lock()
                            .map_err(|_| "Movement lock failed")?
                            .casting
                            .discard();
                    }
                    continue;
                }
            }
            if kind == 1022 && packet::word(&bytes, 20)? == 21 {
                let status = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .snapshot();
                let mut movement = self.movement.lock().map_err(|_| "Movement lock failed")?;
                if booth.is_some()
                    || inactive
                    || self.paused.load(Ordering::Relaxed)
                    || status.as_ref().is_none_or(|s| {
                        !movement
                            .casting
                            .valid(movement.snapshot.map(|m| m.epoch), s)
                    })
                {
                    movement.casting.discard();
                    continue;
                }
            }
            if (inactive || booth.is_some())
                && (matches!(kind, 1022 | 1101) || kind == 1010 && packet::word(&bytes, 22)? == 85)
            {
                continue;
            }
            if kind == 1009 && matches!(packet::word(&bytes, 12)?, 21..=24 | 29) {
                // Conquer 0x4bbf16 uses the sender's UID and the send clock.
                let uid = self
                    .movement
                    .lock()
                    .map_err(|_| "Movement lock failed")?
                    .snapshot
                    .ok_or("Missing booth sender")?
                    .identity;
                bytes[16..20].copy_from_slice(&(self.timestamp() ^ uid).to_le_bytes());
            }
            if kind == 1022 {
                crate::combat::stamp_request(&mut bytes, self.timestamp())?;
            }
            if packet::word(&bytes, 2)? == 1010
                && matches!(packet::word(&bytes, 22)?, 79 | 106 | 111 | 114)
            {
                bytes[4..8].copy_from_slice(&self.timestamp().to_le_bytes());
            }
            if packet::word(&bytes, 2)? == 1010 && packet::word(&bytes, 22)? == 85 {
                bytes[4..8].copy_from_slice(&self.timestamp().to_le_bytes());
                self.paused.store(true, Ordering::Relaxed);
                self.portal_deadline
                    .replace(Some(Instant::now() + Duration::from_secs(8)));
            }
            self.send(bytes)?;
        }
        if self
            .portal_deadline
            .borrow()
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.portal_deadline.take();
            self.paused.store(false, Ordering::Relaxed);
        }
        let packet = {
            let mut state = self
                .movement
                .lock()
                .map_err(|_| "Movement state lock failed")?;
            let mut intent = self
                .intent
                .lock()
                .map_err(|_| "Movement intent lock failed")?;
            let defer = matches!(
                intent.as_ref(),
                Some(crate::movement::Plan::Route { .. } | crate::movement::Plan::Jump { .. })
            ) && self
                .entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .attack_active(Instant::now());
            let plan = if defer { None } else { intent.take() };
            drop(intent);
            if let Some(plan) = plan {
                state.plan(plan)?;
            }
            if self.paused.load(Ordering::Relaxed) {
                None
            } else {
                let entrance = if inactive || booth.is_some() {
                    None
                } else {
                    state.snapshot.and_then(|snapshot| {
                        self.portals.lock().ok()?.poll(snapshot, Instant::now())
                    })
                };
                if let Some(entrance) = entrance {
                    let snapshot = state.snapshot.ok_or("Missing portal position")?;
                    state.plan(crate::movement::Plan::Stop {
                        epoch: snapshot.epoch,
                    })?;
                    self.paused.store(true, Ordering::Relaxed);
                    self.portal_deadline
                        .replace(Some(Instant::now() + Duration::from_secs(8)));
                    Some(
                        packet::Action {
                            timestamp: self.timestamp(),
                            identity: snapshot.identity,
                            data: u32::from(entrance[0]) | (u32::from(entrance[1]) << 16),
                            x: snapshot.location.x,
                            y: snapshot.location.y,
                            facing: snapshot.location.facing,
                            subtype: 85,
                        }
                        .encode(),
                    )
                } else {
                    if state.snapshot.is_some_and(|s| s.location.map == 1038) {
                        let entities = self
                            .entities
                            .lock()
                            .map_err(|_| "Entity state lock failed")?;
                        state.check_gate(&entities);
                    }
                    state.advance(Instant::now(), self.timestamp())?
                }
            }
        };
        if let Some(packet) = packet {
            self.send(packet)?;
        }
        self.prune_out_of_range()?;
        if inactive || booth.is_some() {
            self.chase.lock().map_err(|_| "Chase lock failed")?.take();
            self.repeat.lock().map_err(|_| "Attack lock failed")?.take();
        } else {
            self.pump_chase()?;
            self.pump_attack()?;
        }
        let active = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?
            .snapshot;
        if let Some(hero) = active {
            if !self.paused.load(Ordering::Relaxed) {
                let vendor = self
                    .entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .due_hawk(Instant::now());
                if let Some(data) = vendor.filter(|id| *id != hero.identity) {
                    self.send(
                        packet::Action {
                            identity: hero.identity,
                            data,
                            timestamp: self.timestamp(),
                            x: hero.location.x,
                            y: hero.location.y,
                            facing: hero.location.facing,
                            subtype: 115,
                        }
                        .encode(),
                    )?;
                }
            }
            let ping = self
                .telemetry
                .lock()
                .map_err(|_| "Telemetry lock failed")?
                .poll_ping(Instant::now(), self.timestamp());
            if let Some(ping) = ping {
                self.send(ping)?;
            }
        }
        Ok(())
    }
}
