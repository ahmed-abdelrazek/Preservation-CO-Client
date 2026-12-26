use super::*;

// 1010/81 carries the effect grant independently of the visible equipment.
fn remote_cool(data: u32) -> Option<&'static str> {
    if data as u16 != 230 {
        return None;
    }
    let (armor, full) = match ((data >> 16) as u8) / 10 {
        1 => ("warrior-s", "warrior"),
        2 => ("fighter-s", "fighter"),
        4 => ("archer-s", "archer"),
        10..=15 => ("taoist-s", "taoist"),
        _ => return None,
    };
    Some(if data >> 24 != 0 { full } else { armor })
}

#[test]
fn remote_cool_requires_a_packed_grant() {
    assert_eq!(remote_cool(230), None);
    assert_eq!(remote_cool(250 | (15 << 16)), None);
    for (job, name) in [
        (15, "warrior"),
        (25, "fighter"),
        (45, "archer"),
        (135, "taoist"),
        (155, "taoist"),
    ] {
        let data = 230 | (job << 16);
        assert_eq!(remote_cool(data | 1 << 24), Some(name));
        assert_eq!(remote_cool(data).unwrap(), format!("{name}-s"));
    }
}
impl Scene {
    pub fn pose(
        &self,
        actor: &Actor,
        model: &Character,
        now: Instant,
        map: &crate::map::Map,
    ) -> Pose {
        let mut result = pose(
            actor,
            model,
            now,
            self.player_fall(actor.spawn.identity, model),
        );
        if result.action == Action::Jump
            && let Some(progress) = result.progress
        {
            let from = actor.from.map(f32::from);
            let to = actor.position.map(f32::from);
            result.height = crate::motion_math::JumpArc::on_map(map, from, to).screen_height(
                map,
                result.position,
                progress,
            );
            result.facing = crate::motion_math::jump_facing(from, to).unwrap_or(result.facing);
        }
        if actor.motion == Motion::Dead && !actor.is_ghost() {
            result.facing = self.death_facing(actor.spawn.identity, result.facing);
        } else if actor.motion != Motion::Dead
            && let Some((action, progress)) =
                self.reaction(actor.spawn.identity, result.position, model, now)
        {
            result.action = action;
            result.progress = Some(progress);
        }
        if !actor.is_ghost() {
            let lift = self.remote_lifts.get(&actor.spawn.identity).copied();
            if actor.motion != Motion::Dead {
                if let Some((clip, p)) =
                    lift.and_then(|l| l.transition_pose(result.action, model, now))
                {
                    result.action = clip;
                    result.progress = Some(p);
                } else {
                    result.action =
                        fly_action(result.action, actor.spawn.flags, model.body_id, lift, now);
                }
            }
            result.height = lift_height(lift, model, now, result.height);
        }
        result
    }
    pub fn sound_cues(&self, skill: u16, level: u16) -> Vec<(String, f32)> {
        self.timed_sounds(skill, level, None)
            .into_iter()
            .map(|(name, delay, _)| (name, delay))
            .collect()
    }
    pub fn bow_swing(&self, spell: &sandbox_net::combat::SpellEffect) -> bool {
        !spell.targets.is_empty()
            && self
                .magic
                .as_ref()
                .and_then(|c| c.records.get(&(spell.skill.into(), spell.level.into())))
                .is_some_and(|d| shows_presentation(d) && matches!(d.number(144), 800 | 801))
    }
    /// Roles this event wounds, with the delay from receipt to the blow. Their
    /// `320` action clip is the hit sound.
    pub fn hit_reactions(
        &self,
        key: (u64, Instant),
        event: &sandbox_net::combat::Event,
    ) -> Vec<(u32, f32)> {
        use sandbox_net::combat::Event;
        match event {
            Event::Interaction(p) if [2, 25].contains(&p.kind) && p.value > 0 => {
                let delay = if p.kind == 25 {
                    self.arrow_delay(key, p.target)
                } else {
                    // Blows on the hero are posted at once.
                    self.impact(key).map_or(0., |impact| impact.delay)
                };
                vec![(p.target, delay)]
            }
            Event::Spell(p) => {
                let Some(d) = self
                    .magic
                    .as_ref()
                    .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                else {
                    return Vec::new();
                };
                if !shows_presentation(d) || ![1, 3, 4, 5].contains(&d.sort()) {
                    return Vec::new();
                }
                let delay = self.flight(p, d).map_or_else(
                    || Self::role_delay(d),
                    |(_, _, distance)| crate::projectile::arrival(distance),
                );
                p.targets
                    .iter()
                    .filter(|t| t.0 != p.actor && t.1 > 0)
                    .map(|t| (t.0, delay))
                    .collect()
            }
            _ => Vec::new(),
        }
    }
    /// The hero drops reactions it cannot show (see `intake_hits`).
    pub fn hero_reaction_allowed(&self, sequence: u64) -> bool {
        !self.suppressed.contains(&sequence)
    }
    /// Path, delay from receipt, and impact offset (absent for caster sounds).
    pub fn spell_sounds(
        &self,
        spell: &sandbox_net::combat::SpellEffect,
    ) -> Vec<(String, f32, Option<f32>)> {
        self.timed_sounds(spell.skill, spell.level, Some(spell))
    }
    fn timed_sounds(
        &self,
        skill: u16,
        level: u16,
        spell: Option<&sandbox_net::combat::SpellEffect>,
    ) -> Vec<(String, f32, Option<f32>)> {
        let Some(d) = self
            .magic
            .as_ref()
            .and_then(|c| c.records.get(&(u32::from(skill), u32::from(level))))
        else {
            return Vec::new();
        };
        // Playback 98 uses the role's action sound. It never queues the
        // generic MagicType impact sound for the individual arrows.
        if !shows_presentation(d) || matches!(d.number(144), 800 | 801) {
            return Vec::new();
        }
        let hit = spell.and_then(|p| self.flight(p, d)).map_or_else(
            || Self::role_delay(d),
            |(_, _, distance)| crate::projectile::arrival(distance),
        );
        let mut sounds = Vec::new();
        if let Some(name) = d.asset(856) {
            sounds.push((name, 0., None));
        }
        if let Some(name) = d.asset(1184) {
            sounds.push((name, hit, Some(0.)));
        }
        sounds
    }
    pub fn visuals(&self) -> Vec<Visual> {
        let mut result = Vec::new();
        for ((actor, mask), (name, started)) in self
            .status_clocks
            .iter()
            .filter(|((id, _), _)| *id == self.local_identity)
            .chain(
                self.status_clocks
                    .iter()
                    .filter(|((id, _), _)| *id != self.local_identity),
            )
            .take(64)
        {
            if *mask != 0x4000_0000 || !self.interrupted_bless.contains(actor) {
                result.push(Visual::role(*actor, *started, name.clone(), 0., true));
            }
        }

        if let Some(started) = self.life.revived
            && started.elapsed().as_secs_f32()
                < self
                    .effects
                    .get("bless")
                    .map_or(4., |effect| effect.duration)
        {
            result.push(Visual::role(
                self.local_identity,
                started,
                "bless".into(),
                0.,
                false,
            ));
        }
        self.noble_visuals(&mut result);
        self.impact_visuals(&mut result);
        for actor in self.records.values() {
            let Motion::Social(data) = actor.motion else {
                continue;
            };
            if actor.spawn.human()
                && actor.spawn.identity != self.local_identity
                && let Some(name) = remote_cool(data)
            {
                result.push(Visual::role(
                    actor.spawn.identity,
                    actor.changed,
                    name.into(),
                    0.,
                    false,
                ));
            }
        }
        if let Some((remaining, started)) = self.xp_fire {
            let mut fire = Visual::role(
                self.local_identity,
                started,
                crate::xp_timer::FIRE_EFFECT.into(),
                0.,
                true,
            );
            fire.xp_fire = Some(remaining);
            result.push(fire);
        }
        for (sequence, time, event) in self.events.iter().rev() {
            if time.elapsed().as_secs() > 60 {
                continue;
            }
            let key = (*sequence, *time);
            let cast = self.bow_casts.get(&key);
            let arrow = cast
                .and_then(|c| c.gear)
                .and_then(|(bow, ammo)| self.flying_objects.lookup(bow, ammo));
            if let Some(shots) = self.bow_shots.get(&key) {
                use sandbox_net::combat::Event;
                let (actor, confirmed) = match event {
                    Event::AttackStarted(p) => (p.actor, false),
                    Event::Interaction(p) => (p.actor, true),
                    Event::Spell(p) => (p.actor, true),
                    _ => continue,
                };
                let age = time.elapsed().as_secs_f32();
                for shot in shots {
                    if let Some(flight) = &shot.flight {
                        flight.append(
                            &mut result,
                            actor,
                            *time,
                            1,
                            age,
                            arrow.and_then(|p| p.attachment.as_deref()),
                        );
                    }
                    if confirmed
                        && !self.returned_after(shot.target, *time, shot.impact)
                        && let Some(name) = arrow.and_then(|p| p.target.as_ref())
                    {
                        result.push(Visual::role(
                            shot.target,
                            *time,
                            name.clone(),
                            shot.impact,
                            false,
                        ));
                    }
                }
                // 0x4e6e34 returns from the Scatter loop before terrain playback.
                if result.len() >= 128 {
                    result.truncate(128);
                    break;
                }
                continue;
            }
            match event {
                sandbox_net::combat::Event::RoleEffect(p) => result.extend(
                    p.names
                        .iter()
                        .take(4)
                        .map(|name| Visual::role(p.actor, *time, name.clone(), 0., false)),
                ),
                sandbox_net::combat::Event::CastStarted {
                    actor,
                    skill,
                    level,
                } => {
                    // Native hero cast functions play record+468 when the request is sent.
                    if *actor == self.local_identity
                        && let Some(name) = self
                            .magic
                            .as_ref()
                            .and_then(|c| c.records.get(&(u32::from(*skill), u32::from(*level))))
                            .and_then(|d| d.asset(468))
                    {
                        result.push(Visual::role(*actor, *time, name, 0., false));
                    }
                }
                sandbox_net::combat::Event::Spell(p) => {
                    if let Some(d) = self
                        .magic
                        .as_ref()
                        .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                    {
                        if !shows_presentation(d) || d.number(144) == 801 {
                            continue;
                        }
                        if let Some(name) = d.asset(792) {
                            result.push(Visual::role(p.actor, *time, name, 0., false));
                        }
                        // Playback 98 uses the flying object's TargetEffect, including NULL.
                        let target_effect = match arrow {
                            Some(profile) => profile.target.clone(),
                            None => d.asset(1120),
                        };
                        if let Some(name) = target_effect {
                            // Native 0x492b93 applies target effects when the missile arrives.
                            let first = result.len();
                            let delay =
                                self.missile_delay((*sequence, *time)).unwrap_or_else(|| {
                                    self.flight(p, d).map_or_else(
                                        || d.number(1116).min(60000) as f32 / 1000.,
                                        |(_, _, distance)| crate::projectile::arrival(distance),
                                    )
                                });
                            if d.number(144) == 800 {
                                let delay = self.rapid_delay(key, p);
                                if let Some(first) = p.targets.first() {
                                    result.extend(
                                        volley(first.1, d.level)
                                            .into_iter()
                                            .filter(|(offset, _)| {
                                                !self.returned_after(first.0, *time, delay + offset)
                                            })
                                            .map(|(offset, _)| {
                                                Visual::role(
                                                    first.0,
                                                    *time,
                                                    name.clone(),
                                                    delay + offset,
                                                    false,
                                                )
                                            }),
                                    );
                                }
                            } else {
                                result.extend(
                                    p.targets
                                        .iter()
                                        .take(sandbox_net::combat::SpellEffect::MAX_TARGETS)
                                        .map(|t| {
                                            Visual::role(t.0, *time, name.clone(), delay, false)
                                        }),
                                );
                            }
                            if self
                                .missiles
                                .get(&(*sequence, *time))
                                .is_some_and(|m| m.landed.is_none())
                            {
                                for effect in &mut result[first..] {
                                    effect.visible = false;
                                }
                            }
                        }
                        if d.number(144) == 800
                            && !p.targets.is_empty()
                            && let Some(flight) = self.rapid_flight(key, p)
                        {
                            flight.append(
                                &mut result,
                                p.actor,
                                *time,
                                volley_count(d.level),
                                time.elapsed().as_secs_f32(),
                                arrow.and_then(|profile| profile.attachment.as_deref()),
                            );
                        }
                        result.extend(self.terrain_visuals(p, *time, d));
                        result.extend(self.projectile_visuals(*sequence, p, *time, d));
                    }
                }
                _ => {}
            }
            if result.len() >= 128 {
                result.truncate(128);
                break;
            }
        }
        result
    }
    /// Native 0x491eeb raises the orb 100 pixels, then homes in on the killer.
    /// Sample at the trail cadence so rendering more frames cannot speed up flight.
    pub(super) fn advance_souls(&mut self, hero_pos: [f32; 2], now: Instant) {
        const RISE_MS: u32 = 1500;
        const STEP_MS: u32 = 32;
        const GLOW_MS: u64 = 800;
        let hero = self.local_identity;
        self.souls.retain_mut(|soul| {
            if let Some(at) = soul.arrived {
                return now.saturating_duration_since(at).as_millis() < u128::from(GLOW_MS);
            }
            let age = now.saturating_duration_since(soul.started).as_millis();
            // Bound catch-up work if the client stalls or a target never stops moving.
            if age > 6000 {
                return false;
            }
            let ms = age as u32;
            if soul.step == 0 {
                let rise = ms.min(RISE_MS);
                for (i, point) in soul.trail.iter_mut().enumerate() {
                    let t = rise.saturating_sub(i as u32 * STEP_MS);
                    *point = [0.0, -((t * 100 / RISE_MS) as f32)];
                }
            }
            if ms < RISE_MS {
                return true;
            }
            let target = if soul.killer == hero {
                hero_pos
            } else if let Some(actor) = self.records.get(&soul.killer) {
                actor.position.map(f32::from)
            } else {
                return false;
            };
            let dx = target[0] - soul.victim_pos[0];
            let dy = target[1] - soul.victim_pos[1];
            // Native targets the killer's projected point + 50 with a -100 lift.
            let goal = [(dx - dy) * 32.0, (dx + dy) * 16.0 - 50.0];
            while soul.step < (ms - RISE_MS) / STEP_MS {
                soul.step += 1;
                let flight_ms = soul.step * STEP_MS;
                let [x, y] = soul.trail[0];
                let delta = [goal[0] - x, goal[1] - y];
                let distance = delta[0].hypot(delta[1]);
                // 0x4920a9..0x49212a: speed uses total flight time, distance uses dt.
                let speed = 100 + flight_ms * 300 / 1000;
                let travel = (speed * STEP_MS / 1000) as f32;
                if distance <= travel {
                    let arrival_ms = RISE_MS + flight_ms;
                    soul.arrived = Some(
                        soul.started + std::time::Duration::from_millis(u64::from(arrival_ms)),
                    );
                    return soul.killer == hero && u64::from(ms - arrival_ms) < GLOW_MS;
                }
                soul.trail.rotate_right(1);
                let scale = travel / distance;
                soul.trail[0] = [x + delta[0] * scale, y + delta[1] * scale];
            }
            true
        });
    }

    pub fn soul_visuals(&self) -> Vec<Visual> {
        self.souls
            .iter()
            .map(|soul| {
                if let Some(arrival) = soul.arrived {
                    return Visual::role(
                        soul.killer,
                        arrival,
                        SOUL_ARRIVAL_EFFECT.into(),
                        0.,
                        false,
                    );
                }
                let mut v = Visual::role(soul.killer, soul.started, SOUL_EFFECT.into(), 0., true);
                v.fixed_position = Some(soul.victim_pos);
                v.offset = soul.trail[0];
                v.trail = soul.trail.to_vec();
                v.trail_texture = Some("c3/effect/soul/1.dds".into());
                v
            })
            .collect()
    }
    /// Source tile, screen vector and pixel length at cast time (0x492b93).
    pub(super) fn flight(
        &self,
        p: &sandbox_net::combat::SpellEffect,
        d: &sandbox_data::magic::Definition,
    ) -> Option<([f32; 2], [f32; 2], f32)> {
        d.projectile()?;
        let tile = |id: &u32| {
            self.records
                .get(id)
                .map(|a| a.position)
                .or_else(|| self.siege_tiles.get(id).copied())
                .map(|p| p.map(f32::from))
        };
        let source = p
            .source_position
            .map(|s| s.map(f32::from))
            .or_else(|| tile(&p.actor))?;
        let destination = p
            .targets
            .first()
            .and_then(|t| tile(&t.0))
            .unwrap_or(p.position.map(f32::from));
        let pixels = crate::projectile::screen_delta(source, destination);
        Some((source, pixels, pixels[0].hypot(pixels[1])))
    }
    pub(super) fn projectile_visuals(
        &self,
        sequence: u64,
        p: &sandbox_net::combat::SpellEffect,
        started: Instant,
        d: &sandbox_data::magic::Definition,
    ) -> Vec<Visual> {
        let Some(name) = d.projectile() else {
            return Vec::new();
        };
        let (source, offset, rotation, visible) = if let Some(track) =
            self.missiles.get(&(sequence, started))
        {
            (
                track.source,
                track.draw_offset(started.elapsed()),
                track.heading,
                !track.lost && track.landed.is_none(),
            )
        } else {
            let Some((source, delta, distance)) = self.flight(p, d) else {
                return Vec::new();
            };
            let fraction = crate::projectile::progress(distance, started.elapsed().as_secs_f32());
            let f = fraction.unwrap_or(1.);
            let height = crate::projectile::TARGET_HEIGHT;
            let offset = [delta[0] * f, delta[1] * f - height];
            (
                source,
                offset,
                crate::projectile::rotation(delta),
                fraction.is_some(),
            )
        };
        vec![Visual {
            actor: p.actor,
            started,
            name,
            delay: 0.,
            looping: true,
            fixed_position: Some(source),
            offset,
            rotation,
            visible,
            scale: 1.,
            xp_fire: None,
            trail: Vec::new(),
            trail_texture: None,
        }]
    }
    pub(super) fn terrain_visuals(
        &self,
        p: &sandbox_net::combat::SpellEffect,
        started: Instant,
        d: &sandbox_data::magic::Definition,
    ) -> Vec<Visual> {
        if d.playback() != 3 {
            return Vec::new();
        }
        let Some(sequence) = d.asset(1444).and_then(|name| self.terrain.get(&name)) else {
            return Vec::new();
        };
        let Some(source) = p.source_position else {
            return Vec::new();
        };
        let directional = [3, 4, 14].contains(&d.sort());
        let origin = if directional { source } else { p.position };
        let dx = f32::from(p.position[0]) - f32::from(source[0]);
        let dy = f32::from(p.position[1]) - f32::from(source[1]);
        let facing =
            crate::motion_math::direction_towards(source.map(f32::from), p.position.map(f32::from));
        sequence
            .entries
            .iter()
            .enumerate()
            .take(64)
            .map(|(index, row)| {
                // Stable per-cast presentation jitter; the original resamples at tick.
                let jitter = if row.parameter > 0 {
                    u32::from(p.skill)
                        .wrapping_mul(1664525)
                        .wrapping_add(index as u32 * 1013)
                        % row.parameter as u32
                } else {
                    0
                };
                Visual {
                    actor: p.actor,
                    started,
                    name: row.effect.clone(),
                    delay: (row.delay_ms + jitter) as f32 / 1000.,
                    looping: false,
                    fixed_position: Some(origin.map(f32::from)),
                    offset: if directional {
                        row.directed_offset([(dx - dy) * 32., (dx + dy) * 16.])
                    } else {
                        row.offset
                    },
                    rotation: if directional {
                        (-3. - f32::from(facing)) * 45. * 0.017444445
                    } else {
                        0.
                    },
                    visible: true,
                    scale: 1.,
                    xp_fire: None,
                    trail: Vec::new(),
                    trail_texture: None,
                }
            })
            .collect()
    }
}
