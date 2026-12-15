use super::*;
impl Worker {
    /// Advances the chase intent: re-plan between completed steps while
    /// approaching, then stop, face and attack once adjacent.
    pub(super) fn pump_chase(&self) -> Result<()> {
        use crate::chase::{Decision, Me, Target, decide};
        let Some(chase) = self.chase.lock().map_err(|_| "Chase lock failed")?.clone() else {
            return Ok(());
        };
        if self.paused.load(Ordering::Relaxed) {
            return Ok(());
        }
        let movement = self
            .movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .snapshot;
        let status = self
            .state
            .lock()
            .map_err(|_| "Character lock failed")?
            .snapshot();
        let (Some(movement), Some(status)) = (movement, status) else {
            return Ok(());
        };
        let now = Instant::now();
        let (target, attacking) = {
            let entities = self.entities.lock().map_err(|_| "Entity lock failed")?;
            let target = entities.actor(chase.target).map(|actor| Target {
                position: actor.position,
                alive: actor.motion != crate::actors::Motion::Dead
                    && !actor.is_ghost()
                    && actor.spawn.flags & 0x20 == 0
                    && actor
                        .attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(actor.spawn.health))
                        > 0,
            });
            (target, entities.attack_active(now))
        };
        let me = Me {
            map: movement.location.map,
            epoch: movement.epoch,
            position: movement.destination(),
            facing: movement.location.facing,
            stepping: movement.step.is_some(),
            attacking,
            alive: status
                .attributes
                .get(&0)
                .copied()
                .unwrap_or(u64::from(status.character.health))
                > 0,
        };
        let grid = self
            .grid
            .lock()
            .map_err(|_| "Walk grid lock failed")?
            .as_ref()
            .filter(|(map, _)| *map == me.map)
            .map(|(_, grid)| grid.clone());
        let repeating_active = self
            .repeat
            .lock()
            .map_err(|_| "Attack lock failed")?
            .is_some();
        // A repeating chase whose attacks were cancelled (server correction,
        // target gone) is over rather than silently idle.
        let decision = if chase.engaged && chase.repeating && !repeating_active {
            Decision::Cancel
        } else {
            decide(&chase, now, &me, target.as_ref(), grid.as_deref())
        };
        if decision == Decision::Wait {
            return Ok(());
        }
        // Apply under the chase lock: a movement plan submitted meanwhile has
        // already dropped the intent, and must not be overwritten by ours.
        let mut slot = self.chase.lock().map_err(|_| "Chase lock failed")?;
        if slot.as_ref() != Some(&chase) {
            return Ok(());
        }
        match &decision {
            Decision::Wait => {}
            Decision::Cancel => cancel_attacks(&self.repeat, &self.commands),
            Decision::Stop => {
                *self.intent.lock().map_err(|_| "Intent lock failed")? =
                    Some(crate::movement::Plan::Stop { epoch: me.epoch });
            }
            Decision::Engage { facing } => {
                let flags = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .status_flags();
                let request = if status
                    .items
                    .iter()
                    .any(|i| i.slot == 4 && i.kind / 1000 == 500)
                {
                    crate::combat::shoot
                } else {
                    crate::combat::attack
                };
                let Ok(bytes) = request(movement.identity, chase.target, me.position) else {
                    // An unbuildable request must not take the session down.
                    *slot = None;
                    return Ok(());
                };
                {
                    let mut queue = self
                        .commands
                        .lock()
                        .map_err(|_| "Command queue lock failed")?;
                    if queue.len() >= 16 {
                        return Ok(());
                    }
                    queue.push_back(bytes);
                }
                self.entities
                    .lock()
                    .map_err(|_| "Entity lock failed")?
                    .set_attack_duration(chase.attack_clip);
                *self.intent.lock().map_err(|_| "Intent lock failed")? = Some(match facing {
                    Some(facing) => crate::movement::Plan::Face {
                        epoch: me.epoch,
                        facing: *facing,
                    },
                    None => crate::movement::Plan::Stop { epoch: me.epoch },
                });
                if chase.repeating {
                    *self.repeat.lock().map_err(|_| "Attack lock failed")? =
                        Some(crate::combat::Repeat {
                            target: chase.target,
                            epoch: me.epoch,
                            map: me.map,
                            reach: chase.reach,
                            interval: chase.attack_clip,
                            last_sent: now,
                            next: now + crate::combat::attack_duration(chase.attack_clip, flags),
                        });
                }
            }
            Decision::Disengage => cancel_attacks(&self.repeat, &self.commands),
            Decision::Approach { goal, cells } => {
                if chase.goal != Some(*goal) {
                    cancel_attacks(&self.repeat, &self.commands);
                    *self.intent.lock().map_err(|_| "Intent lock failed")? =
                        Some(crate::movement::Plan::Route {
                            epoch: chase.epoch,
                            from: me.position,
                            cells: cells.clone(),
                            running: chase.running,
                            durations: chase.durations,
                        });
                }
            }
        }
        *slot = chase.after(&decision, now);
        Ok(())
    }
    pub(super) fn pump_attack(&self) -> Result<()> {
        let requested = self
            .repeat
            .lock()
            .map_err(|_| "Attack lock failed")?
            .clone();
        let Some(attack) = requested.as_ref() else {
            return Ok(());
        };
        let movement = self
            .movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .snapshot;
        let status = self
            .state
            .lock()
            .map_err(|_| "Character lock failed")?
            .snapshot();
        let entities = self.entities.lock().map_err(|_| "Entity lock failed")?;
        let target = entities.actor(attack.target);
        let valid = movement
            .zip(status.as_ref())
            .zip(target)
            .filter(|((m, s), target)| {
                !self.paused.load(Ordering::Relaxed)
                    && m.epoch == attack.epoch
                    && m.location.map == attack.map
                    && s.attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(s.character.health))
                        > 0
                    && target.motion != crate::actors::Motion::Dead
                    && !target.is_ghost()
                    && target.spawn.flags & 0x20 == 0
                    && target
                        .attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(target.spawn.health))
                        > 0
            });
        let mut repeat = self.repeat.lock().map_err(|_| "Attack lock failed")?;
        if *repeat != requested {
            return Ok(());
        }
        let Some(((movement, status), target)) = valid else {
            *repeat = None;
            return Ok(());
        };
        if movement.step.is_some()
            || movement
                .location
                .x
                .abs_diff(target.position[0])
                .max(movement.location.y.abs_diff(target.position[1]))
                > attack.reach.clamp(1, crate::chase::MAXIMUM_REACH)
        {
            return Ok(());
        }
        drop(entities);
        let flags = status.attributes.get(&26).copied().unwrap_or(0);
        if !repeat
            .as_mut()
            .expect("unchanged repeat intent")
            .due_with(Instant::now(), flags)
        {
            return Ok(());
        }
        let request = if status
            .items
            .iter()
            .any(|i| i.slot == 4 && i.kind / 1000 == 500)
        {
            crate::combat::shoot
        } else {
            crate::combat::attack
        };
        let mut bytes = request(movement.identity, attack.target, movement.destination())?;
        crate::combat::stamp_request(&mut bytes, self.timestamp())?;
        drop(repeat);
        self.send(bytes)
    }
}
