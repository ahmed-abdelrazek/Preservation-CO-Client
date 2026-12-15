use super::*;
impl Worker {
    pub(super) fn pump_movement(&self) -> Result<()> {
        if self.output.borrow().is_none() {
            return Ok(());
        }
        let flags = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .status_flags();
        self.movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .set_status_flags(flags);
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .set_local_flags(flags);
        let (xp_clear, ghost_request) = {
            let mut state = self
                .state
                .lock()
                .map_err(|_| "Character state lock failed")?;
            let now = Instant::now();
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
            let Some(mut bytes) = bytes else {
                break;
            };
            if packet::word(&bytes, 2)? == 1022 {
                crate::combat::stamp_request(&mut bytes, self.timestamp())?;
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
                let dead_or_ghost = self
                    .state
                    .lock()
                    .ok()
                    .and_then(|s| s.snapshot())
                    .is_some_and(|s| {
                        let flags = s.attributes.get(&26).copied().unwrap_or(0);
                        flags & 0x20 != 0 || crate::actors::is_ghost(s.character.lookface, flags)
                    });
                let entrance = if dead_or_ghost {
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
                    state.advance(Instant::now(), self.timestamp())?
                }
            }
        };
        if let Some(packet) = packet {
            self.send(packet)?;
        }
        self.prune_out_of_range()?;
        self.pump_chase()?;
        self.pump_attack()?;
        let active = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?
            .snapshot
            .is_some();
        if active {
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
