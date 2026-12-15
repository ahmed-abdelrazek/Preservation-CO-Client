use super::*;
impl Scene {
    pub fn reaction(
        &self,
        identity: u32,
        position: [f32; 2],
        model: &Character,
        now: Instant,
    ) -> Option<(Action, f32)> {
        for (sequence, received, event) in self.events.iter().rev() {
            if self.suppressed.contains(sequence) {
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
                    (
                        if p.value > 0 {
                            Action::Hit
                        } else {
                            Action::Hurt
                        },
                        0.,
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
                    let action = match d.number(144) {
                        401 => Action::Attack,
                        403 => Action::Spin,
                        903 => Action::Magic,
                        _ => continue,
                    };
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
                    // A playback-2 missile reacts on arrival (0x492b93), not after a fixed delay.
                    let delay = self.flight(p, d).map_or_else(
                        || (d.number(1116).min(60_000) + d.number(1580).min(60_000)) as f32 / 1000.,
                        |(_, _, distance)| crate::projectile::arrival(distance),
                    );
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
            } else if matches!(action, Action::Attack | Action::Spin) {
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
        for (_, _, event) in self.events.iter().rev() {
            if let sandbox_net::combat::Event::Spell(p) = event
                && p.actor == self.local_identity
            {
                let target_pos = p
                    .targets
                    .first()
                    .and_then(|(id, _, _)| self.records.get(id).map(|a| a.position.map(f32::from)))
                    .or_else(|| {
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
        let mut attack_facing = player_facing;
        let mut attack_started: Option<Instant> = None;
        for (_, received, event) in self.events.iter().rev() {
            if let sandbox_net::combat::Event::Interaction(p) = event
                && p.target == self.local_identity
                && p.kind == 14
                && health == 0
                && !local_ghost
            {
                action = self.death_actions(self.local_identity).air;
                progress = Some(
                    (now.saturating_duration_since(*received).as_secs_f32()
                        / model.duration(action).as_secs_f32())
                    .min(1.),
                );
                break;
            }
            if let sandbox_net::combat::Event::AttackStarted(p) = event
                && p.actor == self.local_identity
            {
                let elapsed = now.saturating_duration_since(*received).as_secs_f32();
                let attack = Action::Attack;
                if !crate::action::reaction_allowed(action, attack) {
                    break;
                }
                let duration =
                    sandbox_net::combat::attack_duration(model.duration(attack), self.local_flags)
                        .as_secs_f32();
                if elapsed < duration {
                    action = attack;
                    progress = Some(elapsed / duration);
                    attack_started = Some(*received);
                    if let Some(target) = self.records.get(&p.target) {
                        let direction = crate::motion_math::direction_towards(
                            position,
                            target.position.map(f32::from),
                        );
                        attack_facing = -(f32::from(direction) + 1.) * std::f32::consts::FRAC_PI_4;
                    }
                }
                break;
            }
        }
        if !matches!(action, Action::Dead | Action::Corpse)
            && let Some((reaction, reaction_progress)) =
                self.reaction(self.local_identity, position, model, now)
            && crate::action::reaction_allowed(action, reaction)
        {
            if attack_started.is_some() && reaction == Action::Attack {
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
                attack_facing = if attack_started.is_none()
                    && matches!(reaction, Action::Attack | Action::Spin)
                {
                    self.spell_target_facing(position, player_facing)
                } else {
                    player_facing
                };
            }
        }
        (action, progress, attack_facing)
    }
    /// Floating damage numbers a spell shows: `(target, value, delay seconds)`.
    pub fn spell_numbers(&self, p: &sandbox_net::combat::SpellEffect) -> Vec<(u32, u32, f32)> {
        let record = self
            .magic
            .as_ref()
            .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))));
        if let (Some(d), Some(first)) = (record, p.targets.first())
            && d.number(144) == 800
        {
            return volley(first.1, d.level)
                .into_iter()
                .map(|(delay, value)| (first.0, value, delay))
                .collect();
        }
        p.targets
            .iter()
            .take(16)
            .map(|(id, value, _)| (*id, *value, 0.))
            .collect()
    }
}
