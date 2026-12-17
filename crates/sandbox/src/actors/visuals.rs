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
    ] {
        let data = 230 | (job << 16);
        assert_eq!(remote_cool(data | 1 << 24), Some(name));
        assert_eq!(remote_cool(data).unwrap(), format!("{name}-s"));
    }
}
impl Scene {
    pub fn pose(&self, actor: &Actor, model: &Character, now: Instant) -> Pose {
        let mut result = pose(actor, model, now, self.death_actions(actor.spawn.identity));
        if actor.motion != Motion::Dead
            && let Some((action, progress)) =
                self.reaction(actor.spawn.identity, result.position, model, now)
        {
            result.action = action;
            result.progress = Some(progress);
        }
        result
    }
    pub fn sound_cues(&self, skill: u16, level: u16) -> Vec<(String, f32)> {
        self.timed_sounds(skill, level, None)
            .into_iter()
            .map(|(name, delay, _)| (name, delay))
            .collect()
    }
    /// Path, fallback delay from receipt, and optional offset from tracked impact.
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
        if !shows_presentation(d) {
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
            let missile = d.projectile().is_some();
            if d.number(144) == 800
                && let Some(p) = spell
            {
                if let Some(first) = p.targets.first() {
                    sounds.extend(
                        volley(first.1, d.level).into_iter().map(|(delay, _)| {
                            (name.clone(), delay + hit, missile.then_some(delay))
                        }),
                    );
                }
            } else {
                sounds.push((name, hit, missile.then_some(0.)));
            }
        }
        sounds
    }
    pub fn visuals(&self) -> Vec<Visual> {
        let mut result = Vec::new();
        for ((actor, _), (name, started)) in self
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
            result.push(Visual::role(*actor, *started, name.clone(), 0., true));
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
                        if !shows_presentation(d) {
                            continue;
                        }
                        if let Some(name) = d.asset(792) {
                            result.push(Visual::role(p.actor, *time, name, 0., false));
                        }
                        if let Some(name) = d.asset(1120) {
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
                                if let Some(first) = p.targets.first() {
                                    result.extend(volley(first.1, d.level).into_iter().map(
                                        |(offset, _)| {
                                            Visual::role(
                                                first.0,
                                                *time,
                                                name.clone(),
                                                delay + offset,
                                                false,
                                            )
                                        },
                                    ));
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
    /// Native 0x4be685 -> 0x491d78 -> 0x491eeb: when a player kills a creature, `"soul"`
    /// rises above the corpse for 1.5 s, accelerates to the killer, and plays `"GreenGlow"`.
    pub fn soul_visuals(&self, hero_pos: [f32; 2], now: Instant) -> Vec<Visual> {
        const RISE_SECS: f32 = 1.5;
        const ARRIVAL_SECS: f32 = 0.8;
        const TRAIL_SEGMENTS: usize = 12;
        const TRAIL_STEP_SECS: f32 = 0.032;
        let soul_offset = |t: f32, px: f32, py: f32, flight_secs: f32| -> [f32; 2] {
            if t <= 0.0 {
                [0.0, 0.0]
            } else if t < RISE_SECS {
                [0.0, -(t / RISE_SECS) * 100.0]
            } else {
                let u = ((t - RISE_SECS) / flight_secs).clamp(0.0, 1.0);
                let sq = u * u;
                [px * sq, -100.0 + py * sq]
            }
        };
        let mut visuals = Vec::new();
        for soul in &self.souls {
            let elapsed = now.saturating_duration_since(soul.started).as_secs_f32();
            if elapsed < RISE_SECS {
                let mut v = Visual::role(soul.killer, soul.started, SOUL_EFFECT.into(), 0., true);
                v.fixed_position = Some(soul.victim_pos);
                v.offset = soul_offset(elapsed, 0.0, 0.0, 1.0);
                v.trail = (0..=TRAIL_SEGMENTS)
                    .map(|k| {
                        soul_offset(
                            (elapsed - k as f32 * TRAIL_STEP_SECS).max(0.0),
                            0.0,
                            0.0,
                            1.0,
                        )
                    })
                    .collect();
                v.trail_texture = Some("c3/effect/soul/1.dds".into());
                visuals.push(v);
                continue;
            }
            let killer_pos = if soul.killer == self.local_identity {
                hero_pos
            } else if let Some(actor) = self.records.get(&soul.killer) {
                actor.position.map(f32::from)
            } else {
                continue;
            };
            let dx = killer_pos[0] - soul.victim_pos[0];
            let dy = killer_pos[1] - soul.victim_pos[1];
            let px = (dx - dy) * 32.0;
            let py = (dx + dy) * 16.0 + 50.0;
            let dist_px = px.hypot(py);
            let flight_secs = (dist_px / 650.0).clamp(0.25, 0.75);
            let flight_elapsed = elapsed - RISE_SECS;
            if flight_elapsed < flight_secs {
                let mut v = Visual::role(soul.killer, soul.started, SOUL_EFFECT.into(), 0., true);
                v.fixed_position = Some(soul.victim_pos);
                v.offset = soul_offset(elapsed, px, py, flight_secs);
                v.trail = (0..=TRAIL_SEGMENTS)
                    .map(|k| {
                        soul_offset(
                            (elapsed - k as f32 * TRAIL_STEP_SECS).max(0.0),
                            px,
                            py,
                            flight_secs,
                        )
                    })
                    .collect();
                v.trail_texture = Some("c3/effect/soul/1.dds".into());
                visuals.push(v);
            } else if flight_elapsed < flight_secs + ARRIVAL_SECS
                && soul.killer == self.local_identity
            {
                let arrival =
                    soul.started + std::time::Duration::from_secs_f32(RISE_SECS + flight_secs);
                visuals.push(Visual::role(
                    self.local_identity,
                    arrival,
                    SOUL_ARRIVAL_EFFECT.into(),
                    0.,
                    false,
                ));
            }
        }
        visuals
    }
    /// Source tile, tile vector and screen-pixel length of a playback-2 missile path.
    /// The native object flies from the caster to the primary target, which sits
    /// 50 pixels above its ground tile (0x492b93); positions are those known at cast.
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
        let delta = [destination[0] - source[0], destination[1] - source[1]];
        let height = crate::projectile::TARGET_HEIGHT;
        let pixels = [
            (delta[0] - delta[1]) * 32.,
            (delta[0] + delta[1]) * 16. + height,
        ];
        Some((source, delta, pixels[0].hypot(pixels[1])))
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
            let offset = [
                (delta[0] - delta[1]) * 32. * f,
                ((delta[0] + delta[1]) * 16. + height) * f - height,
            ];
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
