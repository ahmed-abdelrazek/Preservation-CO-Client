use super::*;
impl Session {
    pub fn attack(&self, target: u32) -> Result<()> {
        self.require_alive()?;
        self.require_mobile()?;
        let movement = self.movement().ok_or("World is not ready")?;
        if !super::lock(&self.entities, "Entity state")?
            .attack_target(movement.location.map, target)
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
    pub fn marriage(&self, target: u32, accept: bool) -> Result<()> {
        self.require_alive()?;
        self.require_mobile()?;
        let movement = self.movement().ok_or("World is not ready")?;
        if movement.location.map != 1036
            || !super::lock(&self.entities, "Entity state")?
                .actor(target)
                .is_some_and(|a| a.spawn.human())
        {
            return Err("Select a nearby player in Market.".into());
        }
        let mut state = super::lock(&self.state, "Character state")?;
        let status = state.snapshot().ok_or("Character is not ready")?;
        if accept
            && !matches!(status.pending_prompt,Some(crate::state::PendingPrompt::Proposal{id,..}) if id==target)
        {
            return Err("That proposal is no longer available.".into());
        }
        let mut bytes = crate::combat::attack(movement.identity, target, [0, 0])?;
        bytes[20] = if accept { 9 } else { 8 };
        self.transaction(bytes)?;
        if accept {
            state.clear_proposal();
        }
        Ok(())
    }
    pub fn inspect_equipment(&self, target: u32, name: String) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        if target == movement.identity || target == 0 {
            return Err("Invalid inspection target".into());
        }
        let mut state = super::lock(&self.state, "Character state")?;
        self.transaction(inspect_request(
            movement.identity,
            target,
            movement.location,
        ))?;
        state.begin_inspect_equipment(target, name.clone());
        drop(state);
        // The separate profile reply supplies spouse, rank and battle power.
        let _ = self.request_whisper_profile(&name);
        Ok(())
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
        let status = self.status(None).ok_or("Character is not ready")?;
        if movement.step.is_some() || !status.can_revive(movement.identity, here, Instant::now()) {
            return Err("Cannot revive at the moment.".into());
        }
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
    pub fn restore_appearance(&self, form: u32) -> Result<()> {
        self.restore_appearance_at(form, Instant::now())
    }
    pub(super) fn restore_appearance_at(&self, form: u32, now: Instant) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        if self.paused.load(Ordering::Relaxed)
            || self.cancelled.load(Ordering::Relaxed)
            || !self.status(None).is_some_and(|s| {
                s.character.identity == movement.identity && s.restorable_form_at(now) == Some(form)
            })
        {
            return Ok(());
        }
        self.cancel_attack();
        let mut commands = super::lock(&self.commands, "Command queue")?;
        if commands.len() < 16 && !commands.iter().any(|c| c.restore_form.is_some()) {
            commands.push_back(QueuedCommand {
                bytes: packet::Action {
                    identity: movement.identity,
                    timestamp: 0,
                    data: 0,
                    x: 0,
                    y: 0,
                    facing: 0,
                    subtype: 118,
                }
                .encode(),
                dialog_revision: None,
                restore_form: Some((movement.epoch, form)),
            });
        }
        Ok(())
    }
    pub fn push_system_notice(&self, text: String) -> Result<()> {
        super::lock(&self.state, "Character state")?.push_system_notice(text)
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
        durations: [crate::movement::StepTiming; 4],
        attack_clip: Duration,
        reach: u16,
    ) -> Result<()> {
        self.chase_with_clips(
            target,
            repeating,
            running,
            durations,
            [attack_clip; 4],
            reach,
        )
    }
    pub fn chase_with_clips(
        &self,
        target: u32,
        repeating: bool,
        running: bool,
        durations: [crate::movement::StepTiming; 4],
        attack_clips: [Duration; 4],
        reach: u16,
    ) -> Result<()> {
        self.require_alive()?;
        self.require_mobile()?;
        if !(1..=crate::chase::MAXIMUM_REACH).contains(&reach) {
            return Err("Unsupported attack reach".into());
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        if !attack_clips
            .iter()
            .all(|d| (Duration::from_millis(100)..=Duration::from_secs(5)).contains(d))
            || !durations
                .iter()
                .all(|d| crate::movement::valid_duration(*d))
        {
            return Err("Unsupported chase timing".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        if !super::lock(&self.grid, "Walk grid")?
            .as_ref()
            .is_some_and(|(map, _)| *map == movement.location.map)
        {
            return Err("Map pathing data is not ready yet".into());
        }
        let mut chase = crate::chase::Chase::new(
            target,
            movement.location.map,
            movement.epoch,
            attack_clips[0],
            Instant::now(),
        );
        chase.running = running;
        chase.attack_clips = attack_clips;
        chase.durations = durations;
        {
            let entities = super::lock(&self.entities, "Entity state")?;
            chase.repeating = repeating || entities.training_stake(movement.location.map, target);
            chase.reach = entities.attack_reach(movement.location.map, target, reach);
        }
        *super::lock(&self.chase, "Chase")? = Some(chase);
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
        super::lock(&self.entities, "Entity state")?.set_attack_duration(duration);
        Ok(())
    }
    pub fn attack_busy(&self) -> bool {
        self.entities
            .lock()
            .is_ok_and(|e| e.attack_active(Instant::now()))
    }
    pub fn set_spell_sorts(&self, records: impl Iterator<Item = (u16, u16, u32)>) {
        let mut heals = std::collections::HashSet::new();
        let mut attacks = std::collections::HashSet::new();
        let mut forms = std::collections::HashSet::new();
        for (id, level, sort) in records {
            match sort {
                2 => {
                    heals.insert(id);
                }
                1 | 3..=5 => {
                    attacks.insert((id, level));
                }
                19 => {
                    forms.insert((id, level));
                }
                _ => {}
            }
        }
        if let Ok(mut state) = self.state.lock() {
            state.form_skills = forms;
        }
        if let Ok(mut entities) = self.entities.lock() {
            entities.set_heal_skills(heals);
            entities.attack_skills = attacks;
        }
    }
    pub fn repeat_attack(&self, target: u32, interval: Duration) -> Result<()> {
        if interval < Duration::from_millis(100) || interval > Duration::from_secs(5) {
            return Err("Unsupported attack animation interval".into());
        }
        self.attack(target)?;
        let movement = self.movement().ok_or("World is not ready")?;
        let flags = super::lock(&self.state, "Character state")?.status_flags();
        let now = Instant::now();
        *super::lock(&self.repeat, "Attack")? = Some(crate::combat::Repeat {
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
    pub fn cast_ready(&self) -> bool {
        self.movement
            .lock()
            .is_ok_and(|m| m.casting.ready(Instant::now()))
    }
    pub fn cast(
        &self,
        skill: u16,
        target: u32,
        position: [u16; 2],
        recovery: Duration,
        requirements: crate::movement::CastRequirements,
    ) -> Result<()> {
        self.require_alive()?;
        self.require_mobile()?;
        let movement = self.movement().ok_or("World is not ready")?;
        let status = self.status(None).ok_or("Character is not ready")?;
        if status.active_form().is_some() && !requirements.transformation {
            return Err("Cannot cast while transformed.".into());
        }
        let learned = status
            .skills
            .iter()
            .find(|s| s.identity == skill)
            .ok_or("Skill is not learned")?;
        crate::combat::validate_equipment(skill, &status.items)?;
        if status.attributes.get(&0).copied() == Some(0) {
            return Err("Cannot cast while dead".into());
        }
        // The HUD can still have the previous visibility snapshot after a despawn.
        if !super::lock(&self.entities, "Entity state")?.spell_target(
            movement.location.map,
            movement.identity,
            target,
            skill,
        ) {
            return Err("Target is no longer available.".into());
        }
        // Conquer.exe 0x4c4c9e explicitly centers Hercules on the caster.
        let position = if skill == 1115 && target != 0 {
            [movement.location.x, movement.location.y]
        } else {
            position
        };
        let bytes = crate::combat::cast(movement.identity, target, position, skill, learned.level)?;
        let mut m = super::lock(&self.movement, "Movement")?;
        if m.snapshot
            .is_none_or(|current| current.epoch != movement.epoch)
        {
            return Err("World changed".into());
        }
        if !m.casting.ready(Instant::now()) {
            return Err("Skill is recovering.".into());
        }
        if !requirements.affordable(&status) {
            return Err("Not enough mana or stamina.".into());
        }
        if requirements.xp && !status.xp_ready() {
            return Err("XP is no longer ready.".into());
        }
        self.transaction(bytes)?;
        m.casting.queue(
            recovery,
            crate::movement::casting::Context {
                epoch: movement.epoch,
                form: crate::actors::transform_id(status.character.lookface),
                skill,
                level: learned.level,
                xp: status.xp_started,
                requirements,
            },
        );
        Ok(())
    }
}
impl Worker {
    pub(super) fn refresh_inspection(&self, target: u32, map: u32) -> Result<()> {
        let hero = super::lock(&self.movement, "Movement state")?.snapshot;
        if let Some(hero) = hero
            && hero.location.map == map
            && hero.identity != target
            && super::lock(&self.state, "Character state")?.refresh_inspection(target)
        {
            self.send(inspect_request(hero.identity, target, hero.location))?;
        }
        Ok(())
    }
}
fn inspect_request(hero: u32, target: u32, location: packet::WorldLocation) -> Vec<u8> {
    packet::Action {
        timestamp: 0,
        identity: hero,
        data: target,
        x: location.x,
        y: location.y,
        facing: 0,
        subtype: 117,
    }
    .encode()
}
#[test]
fn inspect_target_follows_requester() {
    let bytes = inspect_request(
        11,
        22,
        packet::WorldLocation {
            map: 1002,
            x: 123,
            y: 234,
            facing: 0,
        },
    );
    assert_eq!(packet::dword(&bytes, 8).unwrap(), 11);
    assert_eq!(packet::dword(&bytes, 12).unwrap(), 22);
    assert_eq!(packet::word(&bytes, 22).unwrap(), 117);
}
