use super::*;
impl Session {
    pub fn attack(&self, target: u32) -> Result<()> {
        self.require_alive()?;
        let movement = self.movement().ok_or("World is not ready")?;
        if self
            .entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .actor(target)
            .is_none()
        {
            return Err("Target is no longer visible".into());
        }
        let status = self.status(None).ok_or("Character is not ready")?;
        if status.attributes.get(&0).copied() == Some(0) {
            return Err("Cannot attack while dead".into());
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
        self.transaction(request(
            movement.identity,
            target,
            [movement.location.x, movement.location.y],
        )?)
    }
    pub fn inspect_equipment(&self, target: u32, name: String) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        if target == movement.identity || target == 0 {
            return Err("Invalid inspection target".into());
        }
        self.state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .begin_inspect_equipment(target, name);
        self.transaction(
            packet::Action {
                timestamp: 0,
                identity: target,
                data: 0,
                x: movement.location.x,
                y: movement.location.y,
                facing: 0,
                subtype: 117,
            }
            .encode(),
        )
    }
    pub fn clear_inspected_equipment(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.clear_inspected_equipment();
        }
    }
    /// Native `Conquer.exe 0x4a8294`: sends `1010` subtype `94` (`0x5e` `actionReborn`),
    /// `data = 0` for city revive or `1` for revive here (Heaven Blessing).
    pub fn revive(&self, here: bool) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        self.transaction(
            packet::Action {
                timestamp: 0,
                identity: movement.identity,
                data: u32::from(here),
                x: 0,
                y: 0,
                facing: 0,
                subtype: 94,
            }
            .encode(),
        )
    }
    pub fn push_system_notice(&self, text: String) -> Result<()> {
        self.state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .push_system_notice(text)
    }
    pub fn cancel_attack(&self) {
        cancel_attacks(&self.repeat, &self.commands);
    }
    /// Shares the current map's walkable cells so the worker can re-plan a
    /// chase between completed steps. Call once per map, with the portals.
    pub fn set_walk_grid(&self, map: u32, grid: crate::pathing::Grid) {
        if let Ok(mut slot) = self.grid.lock() {
            *slot = Some((map, Arc::new(grid)));
        }
    }
    /// Walk up to `target` and attack. The worker re-plans the approach between
    /// completed steps and issues the attack itself, so nothing here depends on
    /// frame pacing. Replaces any previous chase; cancelled by any new movement.
    pub fn chase(
        &self,
        target: u32,
        repeating: bool,
        running: bool,
        durations: [Duration; 4],
        attack_clip: Duration,
        reach: u16,
    ) -> Result<()> {
        self.require_alive()?;
        if !(1..=crate::chase::MAXIMUM_REACH).contains(&reach) {
            return Err("Unsupported attack reach".into());
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        if !(Duration::from_millis(100)..=Duration::from_secs(5)).contains(&attack_clip)
            || !durations
                .iter()
                .all(|d| crate::movement::valid_duration(*d))
        {
            return Err("Unsupported chase timing".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        if !self
            .grid
            .lock()
            .map_err(|_| "Walk grid lock failed")?
            .as_ref()
            .is_some_and(|(map, _)| *map == movement.location.map)
        {
            return Err("Map pathing data is not ready yet".into());
        }
        let mut chase = crate::chase::Chase::new(
            target,
            movement.location.map,
            movement.epoch,
            attack_clip,
            Instant::now(),
        );
        chase.repeating = repeating;
        chase.running = running;
        chase.durations = durations;
        chase.reach = reach;
        *self.chase.lock().map_err(|_| "Chase lock failed")? = Some(chase);
        Ok(())
    }
    /// True while a chase (approaching or attacking) is still active.
    pub fn chasing(&self) -> bool {
        self.chase.lock().is_ok_and(|chase| chase.is_some())
    }
    /// Cancels the chase. An approach stops its future steps (the committed
    /// step finishes); an engaged chase cancels its attacks. Returns whether it
    /// was still approaching.
    pub fn cancel_chase(&self) -> bool {
        let approaching = self
            .chase
            .lock()
            .ok()
            .and_then(|mut chase| chase.take())
            .is_some_and(|chase| !chase.engaged);
        if approaching {
            self.stop();
        } else {
            self.cancel_attack();
        }
        approaching
    }
    /// Forgets the chase without touching movement or attacks.
    pub fn end_chase(&self) {
        if let Ok(mut chase) = self.chase.lock() {
            *chase = None;
        }
    }
    pub fn set_attack_clip(&self, duration: Duration) -> Result<()> {
        if duration < Duration::from_millis(100) || duration > Duration::from_secs(5) {
            return Err("Unsupported attack clip duration".into());
        }
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .set_attack_duration(duration);
        Ok(())
    }
    pub fn attack_busy(&self) -> bool {
        self.entities
            .lock()
            .is_ok_and(|e| e.attack_active(Instant::now()))
    }
    pub fn set_heal_skills(&self, skills: std::collections::HashSet<u16>) {
        if let Ok(mut entities) = self.entities.lock() {
            entities.set_heal_skills(skills);
        }
    }
    pub fn repeat_attack(&self, target: u32, interval: Duration) -> Result<()> {
        if interval < Duration::from_millis(100) || interval > Duration::from_secs(5) {
            return Err("Unsupported attack animation interval".into());
        }
        self.attack(target)?;
        let movement = self.movement().ok_or("World is not ready")?;
        let flags = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .status_flags();
        let now = Instant::now();
        *self.repeat.lock().map_err(|_| "Attack lock failed")? = Some(crate::combat::Repeat {
            target,
            epoch: movement.epoch,
            map: movement.location.map,
            reach: 1,
            interval,
            last_sent: now,
            next: now + crate::combat::attack_duration(interval, flags),
        });
        Ok(())
    }
    pub fn cast(&self, skill: u16, target: u32, position: [u16; 2]) -> Result<()> {
        self.require_alive()?;
        let movement = self.movement().ok_or("World is not ready")?;
        let status = self.status(None).ok_or("Character is not ready")?;
        let learned = status
            .skills
            .iter()
            .find(|s| s.identity == skill)
            .ok_or("Skill is not learned")?;
        crate::combat::validate_equipment(skill, &status.items)?;
        if status.attributes.get(&0).copied() == Some(0) {
            return Err("Cannot cast while dead".into());
        }
        // Conquer.exe 0x4c4c9e explicitly centers Hercules on the caster.
        let position = if skill == 1115 && target != 0 {
            [movement.location.x, movement.location.y]
        } else {
            position
        };
        self.transaction(crate::combat::cast(
            movement.identity,
            target,
            position,
            skill,
            learned.level,
        )?)
    }
}
