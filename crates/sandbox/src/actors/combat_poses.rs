use super::*;
impl Scene {
    // Playback 98 looks up the target at impact, before queuing its digits.
    // A later spawn with the same ID cannot inherit that queue.
    pub(crate) fn returned_after(&self, target: u32, received: Instant, delay: f32) -> bool {
        self.records.get(&target).is_some_and(|actor| {
            actor.visible_since > received + std::time::Duration::from_secs_f32(delay)
        })
    }

    /// Losing a speed buff can extend a pending swing, but cannot reopen one
    /// that had already finished at the faster rate.
    pub fn swing_progress(
        &self,
        start: Instant,
        base: std::time::Duration,
        now: Instant,
    ) -> Option<f32> {
        use sandbox_net::combat::attack_duration;
        let mut flags = self.local_flags;
        if let Some((end, previous)) = self.attack_speed_ended
            && start < end
        {
            if now < end {
                flags = previous;
            } else if end.duration_since(start) >= attack_duration(base, previous) {
                return None;
            }
        }
        let elapsed = now.checked_duration_since(start)?;
        let duration = attack_duration(base, flags);
        (elapsed < duration).then(|| elapsed.as_secs_f32() / duration.as_secs_f32())
    }
    fn impact_delay(
        &self,
        key: (u64, Instant),
        p: &sandbox_net::combat::SpellEffect,
        d: &sandbox_data::magic::Definition,
    ) -> Option<f32> {
        if let Some(track) = self.missiles.get(&key) {
            return track.landed;
        }
        if d.number(144) == 800 {
            return Some(self.rapid_delay(key, p));
        }
        Some(self.flight(p, d).map_or_else(
            || Self::role_delay(d),
            |(_, _, distance)| crate::projectile::arrival(distance),
        ))
    }
    pub(super) fn rapid_flight(
        &self,
        key: (u64, Instant),
        p: &sandbox_net::combat::SpellEffect,
    ) -> Option<ArrowFlight> {
        let lift = self.bow_casts.get(&key).map_or(0., |cast| cast.lift);
        Some(ArrowFlight::new(p)?.with_height(lift))
    }
    pub(super) fn rapid_delay(
        &self,
        key: (u64, Instant),
        p: &sandbox_net::combat::SpellEffect,
    ) -> f32 {
        self.rapid_flight(key, p)
            .as_ref()
            .map_or(ArrowFlight::LAUNCH, ArrowFlight::impact)
    }
    pub(super) fn role_delay(d: &sandbox_data::magic::Definition) -> f32 {
        (d.number(1116).min(60000) + d.number(1580).min(60000)) as f32 / 1000.
    }
    // Choose the latest impact that has actually arrived, even on a late frame.
    pub(super) fn spell_impact(
        &self,
        p: &sandbox_net::combat::SpellEffect,
        d: &sandbox_data::magic::Definition,
        identity: u32,
        key: (u64, Instant),
        now: Instant,
    ) -> Option<(u32, Instant)> {
        let received = key.1;
        if identity == self.local_identity && !self.life.can_react(self.local_flags, received) {
            return None;
        }
        let delay = if d.number(144) == 801 {
            self.arrow_delay(key, identity)
        } else {
            self.impact_delay(key, p, d)?
        };
        let first = received + std::time::Duration::from_secs_f32(delay);
        let elapsed = now.checked_duration_since(first)?;
        if d.number(144) != 800 {
            return Some((0, first));
        }
        let &(id, total, _) = p.targets.first()?;
        if id != identity {
            return None;
        }
        let count = volley_count(d.level);
        let index = (elapsed.as_millis() / 150).min(u128::from(count - 1)) as u32;
        if total < count && index + 1 < count {
            return None;
        }
        Some((
            index,
            first + std::time::Duration::from_millis(u64::from(index) * 150),
        ))
    }
    pub fn reaction(
        &self,
        identity: u32,
        position: [f32; 2],
        model: &Character,
        now: Instant,
    ) -> Option<(Action, f32)> {
        let remote = (identity != self.local_identity && identity >= 1_000_000)
            .then(|| self.records.get(&identity))
            .flatten();
        for (sequence, received, event) in self.events.iter().rev() {
            if self.suppressed.contains(sequence)
                || remote.is_some_and(|actor| !actor.can_react(*received))
                || (identity == self.local_identity
                    && !self.life.can_react(self.local_flags, *received))
            {
                continue;
            }
            let (action, delay) = match event {
                sandbox_net::combat::Event::PickupStarted {
                    actor,
                    position: tile,
                } if *actor == identity
                    && identity == self.local_identity
                    && [0, 1]
                        .iter()
                        .all(|i| (position[*i] - f32::from(tile[*i])).abs() < 0.1) =>
                {
                    (Action::Pickup, 0.)
                }
                sandbox_net::combat::Event::Interaction(p)
                    if p.target == identity && [2, 25].contains(&p.kind) =>
                {
                    let delay = if p.kind == 25 {
                        let delay = self.arrow_delay((*sequence, *received), identity);
                        if self.returned_after(identity, *received, delay) {
                            continue;
                        }
                        delay
                    } else {
                        0.
                    };
                    // Remote command 0x14 replaces an earlier reaction
                    // (0x4be685 -> 0x4b6b29). Compare arrow impact, not
                    // receipt, so an arrow still in flight can land later.
                    if remote
                        .and_then(|actor| actor.last_swing)
                        .is_some_and(|swing| {
                            swing.saturating_duration_since(*received).as_secs_f32() > delay
                        })
                    {
                        continue;
                    }
                    (
                        if p.value > 0 {
                            Action::Hit
                        } else {
                            Action::Hurt
                        },
                        delay,
                    )
                }
                sandbox_net::combat::Event::Spell(p) if p.actor == identity => {
                    let Some(d) = self
                        .magic
                        .as_ref()
                        .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                    else {
                        continue;
                    };
                    if !shows_presentation(d) {
                        continue;
                    }
                    let clip = d.number(144);
                    let action = match clip {
                        // 0x4d59d1 normalizes command 620 to the attack cycle.
                        // Standalone magic keeps its isolated 401 mapping.
                        401 | 800 | 801 => Action::Attack,
                        403 => Action::Spin,
                        903 => Action::Magic,
                        _ => continue,
                    };
                    // A passive proc received mid-swing shares its start even
                    // when the next rendered frame arrives after the swing.
                    if identity == self.local_identity && matches!(clip, 401 | 403) {
                        let start = self.events.iter().rev().find_map(|(seq, at, event)| {
                            if let Some(a) = event.hero_swing(identity)
                                && seq < sequence
                            {
                                Some((*at, Action::swing(a.swing)))
                            } else {
                                None
                            }
                        });
                        if let Some((at, swing)) = start
                            && self.life.can_react(self.local_flags, at)
                            && self
                                .swing_progress(at, model.duration(swing), *received)
                                .is_some()
                        {
                            // A passive 401 shares the selected swing's clock
                            // even when the proc outlives a shorter 402 clip.
                            let action = if clip == 401 { swing } else { action };
                            return self
                                .swing_progress(at, model.duration(action), now)
                                .map(|t| (action, t));
                        }
                    }
                    (action, 0.)
                }
                sandbox_net::combat::Event::Spell(p)
                    if p.actor != identity
                        && p.targets.iter().any(|t| t.0 == identity && t.1 > 0) =>
                {
                    let Some(d) = self
                        .magic
                        .as_ref()
                        .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                    else {
                        continue;
                    };
                    if !shows_presentation(d) || ![1, 3, 4, 5].contains(&d.sort()) {
                        continue;
                    }
                    let Some((_, impact)) =
                        self.spell_impact(p, d, identity, (*sequence, *received), now)
                    else {
                        continue;
                    };
                    let delay = impact.duration_since(*received).as_secs_f32();
                    if matches!(d.number(144), 800 | 801)
                        && self.returned_after(identity, *received, delay)
                    {
                        continue;
                    }
                    (Action::Hit, delay)
                }
                _ => continue,
            };
            let elapsed = now.saturating_duration_since(*received).as_secs_f32() - delay;
            if elapsed < 0. {
                continue;
            }
            let flags = if identity == self.local_identity {
                self.local_flags
            } else {
                self.records.get(&identity).map_or(0, |a| a.spawn.flags)
            };
            let base = model.duration(action);
            let duration = (if action == Action::Hit {
                sandbox_net::combat::locomotion_duration(base, flags)
            } else if action.is_attacking() {
                sandbox_net::combat::attack_duration(base, flags)
            } else {
                base
            })
            .as_secs_f32()
            .max(0.001);
            return (elapsed < duration).then_some((action, elapsed / duration));
        }
        None
    }
    pub(super) fn spell_target_facing(&self, position: [f32; 2], fallback: f32) -> f32 {
        for (_, received, event) in self.events.iter().rev() {
            if let sandbox_net::combat::Event::Spell(p) = event
                && p.actor == self.local_identity
                && self.life.can_react(self.local_flags, *received)
            {
                let target_pos = p
                    .targets
                    .first()
                    .and_then(|(id, _, _)| {
                        self.records
                            .get(id)
                            .map(|a| a.position)
                            .or_else(|| self.siege_tiles.get(id).copied())
                    })
                    .map(|p| p.map(f32::from))
                    .or_else(|| {
                        if p.position == [0, 0] {
                            return None;
                        }
                        let pos = p.position.map(f32::from);
                        ((pos[0] - position[0]).abs() > 0.1 || (pos[1] - position[1]).abs() > 0.1)
                            .then_some(pos)
                    });
                if let Some(target_pos) = target_pos {
                    let dir = crate::motion_math::direction_towards(position, target_pos);
                    return -(f32::from(dir) + 1.) * std::f32::consts::FRAC_PI_4;
                }
                break;
            }
        }
        fallback
    }
    /// Resolves the hero's active combat/reaction pose and facing, keeping
    /// passive weapon-skill procs (`401`/`403`) aligned to the ongoing swing
    /// clock so Cyclone (`0x800000`) speeds up every melee proc uniformly.
    #[allow(clippy::too_many_arguments)]
    pub fn hero_combat_pose(
        &self,
        mut action: Action,
        mut progress: Option<f32>,
        position: [f32; 2],
        player_facing: f32,
        model: &Character,
        local_ghost: bool,
        health: u32,
        now: Instant,
    ) -> (Action, Option<f32>, f32) {
        if local_ghost {
            return (action, None, player_facing);
        }
        if let Some((clip, t)) = self.life_pose(now, health, action, model) {
            let facing = if clip == Action::Revive {
                player_facing
            } else {
                self.death_facing(self.local_identity, player_facing)
            };
            return (clip, Some(t), facing);
        }
        let mut attack_facing = player_facing;
        let mut attack_started: Option<Instant> = None;
        for (_, received, event) in self.events.iter().rev() {
            if let Some(p) = event.hero_swing(self.local_identity)
                && self.life.can_react(self.local_flags, *received)
            {
                let attack = Action::swing(p.swing);
                if !crate::action::reaction_allowed(action, attack) {
                    break;
                }
                if let Some(t) = self.swing_progress(*received, model.duration(attack), now) {
                    action = attack;
                    progress = Some(t);
                    attack_started = Some(*received);
                    if let Some(target) = self
                        .records
                        .get(&p.target)
                        .map(|a| a.position)
                        .or_else(|| self.siege_tiles.get(&p.target).copied())
                    {
                        let direction =
                            crate::motion_math::direction_towards(position, target.map(f32::from));
                        attack_facing = -(f32::from(direction) + 1.) * std::f32::consts::FRAC_PI_4;
                    }
                } else if action == Action::Idle
                    && let Some(t) =
                        super::motion::combat_idle(model, attack, *received, now, self.local_flags)
                {
                    action = Action::CombatIdle;
                    progress = Some(t);
                }
                break;
            }
        }
        if !matches!(action, Action::Dead | Action::Corpse)
            && let Some((reaction, reaction_progress)) =
                self.reaction(self.local_identity, position, model, now)
            && crate::action::reaction_allowed(action, reaction)
        {
            if attack_started.is_some() && (reaction == action || reaction == Action::Attack) {
                // Keep the ongoing 401 swing clock and facing; do not restart from 0
                // when a passive 401 weapon proc (`Phoenix`/`Rage`/etc.) arrives.
            } else if let Some(started) = attack_started
                && reaction == Action::Spin
            {
                let spin_dur = sandbox_net::combat::attack_duration(
                    model.duration(Action::Spin),
                    self.local_flags,
                )
                .as_secs_f32()
                .max(0.001);
                let spin_elapsed = now.saturating_duration_since(started).as_secs_f32();
                if spin_elapsed < spin_dur {
                    action = Action::Spin;
                    progress = Some(spin_elapsed / spin_dur);
                }
            } else {
                action = reaction;
                progress = Some(reaction_progress);
                attack_facing = if attack_started.is_none() && reaction.is_attacking() {
                    self.spell_target_facing(position, player_facing)
                } else {
                    player_facing
                };
            }
        }
        if let Some((clip, p)) = self
            .local_lift
            .and_then(|l| l.transition_pose(action, model, now))
        {
            return (clip, Some(p), attack_facing);
        }
        (
            fly_action(
                action,
                self.local_flags,
                model.body_id,
                self.local_lift,
                now,
            ),
            progress,
            attack_facing,
        )
    }
    /// Floating damage numbers a spell shows: `(target, value, delay seconds)`.
    #[cfg(test)]
    pub fn spell_numbers(
        &self,
        key: (u64, Instant),
        p: &sandbox_net::combat::SpellEffect,
    ) -> Vec<(u32, u32, f32)> {
        let mut numbers = Vec::new();
        self.visit_numbers(key, p, |id, value, delay, _| {
            numbers.push((id, value, delay))
        });
        numbers
    }
    pub fn visible_numbers(
        &self,
        key: (u64, Instant),
        p: &sandbox_net::combat::SpellEffect,
        elapsed: f32,
        out: &mut Vec<(u32, u32, f32, Option<u32>)>,
    ) {
        self.visit_numbers(key, p, |id, value, delay, arrow| {
            if arrow.is_some() && self.returned_after(id, key.1, delay) {
                return;
            }
            // 0x4921e2, 0x49271d and 0x492b93 queue the ordinary number
            // 100 ms after impact. This delay does not apply to sound or HP.
            // Playback 98 uses the longer 300 ms queue (0x4a251b).
            let shown = elapsed - (delay + if arrow.is_some() { 0.3 } else { 0.1 });
            if (0. ..=1.45).contains(&shown) {
                out.push((id, value, shown, arrow));
            }
        });
    }
    fn visit_numbers(
        &self,
        key: (u64, Instant),
        p: &sandbox_net::combat::SpellEffect,
        mut emit: impl FnMut(u32, u32, f32, Option<u32>),
    ) {
        let record = self
            .magic
            .as_ref()
            .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))));
        if record.is_some_and(|d| !shows_presentation(d)) {
            return;
        }
        if record.is_some_and(|d| d.number(144) == 801) {
            for &(id, value, _) in p
                .targets
                .iter()
                .take(sandbox_net::combat::SpellEffect::MAX_TARGETS)
            {
                if id != 0 && id != p.actor {
                    emit(id, value, self.arrow_delay(key, id), Some(0));
                }
            }
            return;
        }
        let delay = match record {
            Some(d) if matches!(d.number(140), 1 | 2) => {
                let Some(delay) = self.impact_delay(key, p, d) else {
                    return;
                };
                delay
            }
            _ => 0.,
        };
        if let (Some(d), Some(first)) = (record, p.targets.first())
            && d.number(144) == 800
        {
            for (index, (offset, value)) in volley(first.1, d.level).into_iter().enumerate() {
                emit(first.0, value, delay + offset, Some(index as u32));
            }
        } else {
            for &(id, value, _) in p
                .targets
                .iter()
                .take(sandbox_net::combat::SpellEffect::MAX_TARGETS)
            {
                emit(id, value, delay, None);
            }
        }
    }
}
