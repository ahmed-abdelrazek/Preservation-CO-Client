use super::*;
impl Scene {
    /// Native 0x4be685 delays a creature's death by the attacker's `DieDelay` record
    /// (key built by 0x4b5351 from the attacker's body digit, its distance to the victim,
    /// its weapon and its swing action), or 200 ms when no record matches.
    ///
    /// Assumptions: the attacker has already turned to face the victim (the native
    /// attack command does that), so the relative direction is 0. Missing swing
    /// history uses 401. The weapon code is the right
    /// hand class, or any two-weapon code when a second weapon is held.
    #[cfg(test)]
    pub(super) fn die_delay(
        &self,
        attacker: u32,
        from: Option<([f32; 2], u8)>,
        to: Option<([f32; 2], u8)>,
    ) -> u32 {
        self.die_delay_at(u64::MAX, attacker, from, to)
    }
    /// Equipment and lookface of an attacker, when known.
    pub(super) fn attacker(&self, identity: u32) -> Option<Attacker> {
        if identity == self.local_identity {
            return Some(self.hero_attacker);
        }
        // Spawn equipment is garment, headgear, armor, right hand, left hand.
        self.records.get(&identity).map(|actor| Attacker {
            lookface: actor.spawn.lookface,
            right: actor.spawn.equipment[3],
            left: actor.spawn.equipment[4],
        })
    }
    fn die_delay_at(
        &self,
        kill_sequence: u64,
        attacker: u32,
        from: Option<([f32; 2], u8)>,
        to: Option<([f32; 2], u8)>,
    ) -> u32 {
        self.delays_at(kill_sequence, attacker, from, to)
            .map_or(sandbox_data::action_delay::DEFAULT_MS, |d| d.die)
    }
    /// The `ActionDelay.ini` record of the last swing sequenced below `before`.
    pub(super) fn delays_at(
        &self,
        before: u64,
        attacker: u32,
        from: Option<([f32; 2], u8)>,
        to: Option<([f32; 2], u8)>,
    ) -> Option<sandbox_data::action_delay::Delays> {
        let table = self.action_delay.as_ref()?;
        let ((from, _), (to, _)) = (from?, to?);
        let facts = self.attacker(attacker)?;
        // A spell cast is not a melee swing: its action id has no record.
        let mut action = Action::Attack;
        for (_, _, event) in self.events.iter().rev().filter(|e| e.0 < before) {
            match event {
                sandbox_net::combat::Event::Spell(p) if p.actor == attacker => {
                    return None;
                }
                sandbox_net::combat::Event::AttackStarted(p) if p.actor == attacker => {
                    action = Action::swing(p.swing);
                    break;
                }
                sandbox_net::combat::Event::Interaction(p)
                    if p.actor == attacker && [2, 25].contains(&p.kind) =>
                {
                    action = Action::swing(p.swing);
                    break;
                }
                _ => {}
            }
        }
        let distance = (from[0] - to[0]).abs().max((from[1] - to[1]).abs()).round() as u32;
        let body = facts.lookface % 10;
        let weapon_class = |kind: u32| kind / 1000;
        let dual = facts.right != 0 && (400..600).contains(&weapon_class(facts.left));
        if dual {
            table.dual(body, distance, action.catalog_id())
        } else {
            table.single(
                body,
                distance,
                weapon_class(facts.right),
                action.catalog_id(),
            )
        }
    }
    /// Fixes each newly received kill's presentation (native 0x4be685) from what is
    /// known now: the fall direction (0x4b53fc), the severity type from the victim's
    /// previous hit, and any knockback flight. Later movement must not change it.
    pub(super) fn intake_deaths(
        &mut self,
        hero_position: [f32; 2],
        hero_facing: u16,
        open: &dyn Fn([i32; 2]) -> bool,
    ) {
        let hero = self.local_identity;
        let latest = self.events.iter().map(|e| e.0).max().unwrap_or(0);
        if latest < self.deaths_seen {
            self.deaths_seen = 0;
            self.deaths.clear();
            self.souls.clear();
            self.last_damage.clear();
        }
        let mut fresh: Vec<(u64, Instant, sandbox_net::combat::Interaction)> = self
            .events
            .iter()
            .filter(|(sequence, _, _)| *sequence > self.deaths_seen)
            .filter_map(|(sequence, received, event)| match event {
                sandbox_net::combat::Event::Interaction(p) if [2, 14].contains(&p.kind) => {
                    Some((*sequence, *received, p.clone()))
                }
                _ => None,
            })
            .collect();
        fresh.sort_by_key(|(sequence, _, _)| *sequence);
        let place = |scene: &Self, id: u32| -> Option<([f32; 2], u8)> {
            if id == hero {
                Some((hero_position, (hero_facing % 8) as u8))
            } else {
                scene
                    .records
                    .get(&id)
                    .map(|a| (a.position.map(f32::from), (a.facing % 8) as u8))
            }
        };
        for (sequence, received, p) in fresh {
            if p.kind == 2 {
                // Native 0x4be685 remembers the last damaging hit on a creature
                // (role+0xdac); the kill's severity is measured against it.
                if p.value > 0 && p.target != hero {
                    self.last_damage.insert(p.target, p.value);
                }
                continue;
            }
            let victim = p.target;
            if victim == hero {
                if self.life.revived.is_some_and(|t| received <= t) {
                    continue;
                }
                // Death status and kill can arrive separately. Keep the
                // earliest onset even if a duplicate kill arrives later.
                self.life.fallen = Some(self.life.fallen.map_or(received, |at| at.min(received)));
                self.life.revived = None;
            }
            if p.actor >= 1_000_000
                && victim < 1_000_000
                && let Some((victim_pos, _)) = place(self, victim)
            {
                if self.souls.len() >= 32 {
                    self.souls.remove(0);
                }
                self.souls.push(SoulFlight {
                    victim_pos,
                    killer: p.actor,
                    started: received,
                    step: 0,
                    trail: [[0.0; 2]; 13],
                    arrived: None,
                });
            }
            // An unknown attacker is native direction -1: the default 330/331 fall.
            let victim_pose = place(self, victim);
            let direction = match (place(self, p.actor), victim_pose) {
                (Some((from, _)), Some((to, facing))) => {
                    death_direction(crate::motion_math::direction_towards(from, to), facing)
                }
                _ => 0,
            };
            let monster = self
                .records
                .get(&victim)
                .and_then(|a| self.model(a).map(|m| (a, m.maximum_health, m.plain_death)));
            let kind = match monster {
                Some((_, maximum, plain)) if maximum > 0 => death_type(
                    victim,
                    self.last_damage.get(&victim).copied().unwrap_or(0),
                    maximum,
                    plain,
                    p.value as u16,
                    death_roll(victim, sequence),
                ),
                // Unknown capacity (an unmatched name): the plain fall, not a guess.
                _ => 1,
            };
            let flight = match monster {
                Some((actor, _, _)) if direction != 0 => plan_flight(
                    kind,
                    direction,
                    actor.facing as u8 % 8,
                    actor.position,
                    open,
                ),
                _ => None,
            };
            let delay_ms = if victim >= 1_000_000 {
                // Player victims get the command at once (0x4be685 posts it directly).
                0
            } else {
                self.die_delay_at(sequence, p.actor, place(self, p.actor), place(self, victim))
            };
            self.last_damage.remove(&victim);
            self.deaths.insert(
                victim,
                Death {
                    facing: victim_pose.map(|(_, facing)| facing),
                    direction,
                    flight,
                    delay_ms,
                },
            );
        }
        self.deaths_seen = self.deaths_seen.max(latest);
        if self.deaths.len() > 512 {
            self.deaths
                .retain(|id, _| *id == hero || self.records.contains_key(id));
        }
        if self.last_damage.len() > 512 {
            self.last_damage
                .retain(|id, _| self.records.contains_key(id));
        }
    }
    pub(super) fn death_facing(&self, identity: u32, fallback: f32) -> f32 {
        self.deaths
            .get(&identity)
            .and_then(|death| death.facing)
            .map_or(fallback, |f| {
                -(f32::from(f) + 1.) * std::f32::consts::FRAC_PI_4
            })
    }
    /// Fall and corpse clips for `identity`'s received kill (native 0x4d68c6 and
    /// 0x4d6b4e): the direction picks 330/331, 336/337, 332/333 or 334/335, and a
    /// knockback kill throws the corpse along its planned path first.
    pub fn death_actions(&self, identity: u32) -> Fall {
        let Some(death) = self.deaths.get(&identity) else {
            return Fall::plain(Action::Dead, Action::Corpse);
        };
        let delay = death.delay_ms as f32 / 1000.;
        if let Some(flight) = death.flight {
            return Fall {
                air: flight.air,
                landed: flight.landed,
                travel: Some((flight.from.map(f32::from), flight.to.map(f32::from))),
                delay,
            };
        }
        let plain = match death.direction {
            2 => Fall::plain(Action::DeadFront, Action::CorpseFront),
            3 => Fall::plain(Action::DeadLeft, Action::CorpseLeft),
            4 => Fall::plain(Action::DeadRight, Action::CorpseRight),
            _ => Fall::plain(Action::Dead, Action::Corpse),
        };
        Fall { delay, ..plain }
    }
    /// Applies the native receipt-time rule to newly received hero hits/misses.
    ///
    /// Client 0x4be685 posts action 320/310 only if the hero is not already in a
    /// walk/run/jump, hit or swing (0x4b4ad5/0x4b4b91). A blocked reaction is
    /// discarded for good, so it cannot appear once the step or swing ends.
    /// `hero` is the hero's current locomotion/idle pose and `position` its tile.
    pub fn intake_hits(
        &mut self,
        hero: Action,
        position: [f32; 2],
        hero_facing: u16,
        open: &dyn Fn([i32; 2]) -> bool,
        model: &Character,
        now: Instant,
    ) {
        self.steer(position, now);
        self.update_map_pulse(now);
        self.intake_deaths(position, hero_facing, open);
        self.intake_impacts(position);
        self.advance_souls(position, now);
        let identity = self.local_identity;
        self.intake_with(|scene| {
            if hero.is_locomotion() {
                return hero;
            }
            let swinging = scene.events.iter().rev().find_map(|(_, received, event)| {
                event
                    .hero_swing(identity)
                    .map(|p| (*received, Action::swing(p.swing)))
            });
            if let Some((received, action)) = swinging
                && scene
                    .swing_progress(received, model.duration(action), now)
                    .is_some()
            {
                return action;
            }
            match scene.reaction(identity, position, model, now) {
                Some((active @ (Action::Hit | Action::Hurt), _)) => active,
                _ => hero,
            }
        });
    }
    /// `current` reports the hero's pose given the already-accepted presentation.
    pub(super) fn intake_with(&mut self, mut current: impl FnMut(&Self) -> Action) {
        use sandbox_net::combat::Event;
        let latest = self.events.iter().map(|e| e.0).max().unwrap_or(0);
        if latest < self.intake_seen {
            // Map/session reset restarted the sequence numbers.
            self.intake_seen = 0;
            self.spell_stun_triggered.clear();
            self.suppressed.clear();
            self.interrupted_bless.clear();
        }
        // Interrupt only the caster's presentation. Server flags and the
        // stored Lucky Time balance remain authoritative.
        for (seq, _, event) in &self.events {
            if *seq <= self.intake_seen {
                continue;
            }
            match event {
                Event::Spell(p) if p.skill == 9876 => {
                    self.interrupted_bless.remove(&p.actor);
                }
                Event::Interaction(p) if p.damaging_hit() => {
                    if self.status_clocks.contains_key(&(p.target, 0x4000_0000)) {
                        self.interrupted_bless.insert(p.target);
                    }
                }
                Event::Spell(p)
                    if self
                        .magic
                        .as_ref()
                        .and_then(|c| c.records.get(&(p.skill.into(), p.level.into())))
                        .is_some_and(|d| matches!(d.sort(), 1 | 3..=5)) =>
                {
                    for &(target, damage, _) in &p.targets {
                        if target != p.actor
                            && damage > 0
                            && self.status_clocks.contains_key(&(target, 0x4000_0000))
                        {
                            self.interrupted_bless.insert(target);
                        }
                    }
                }
                _ => {}
            }
        }
        let identity = self.local_identity;
        let fresh: Vec<(u64, Action)> = self
            .events
            .iter()
            .filter(|(sequence, _, _)| *sequence > self.intake_seen)
            .filter_map(|(sequence, _, event)| {
                let reaction = match event {
                    sandbox_net::combat::Event::Interaction(p)
                        if p.target == identity && [2, 25].contains(&p.kind) =>
                    {
                        if p.value > 0 {
                            Action::Hit
                        } else {
                            Action::Hurt
                        }
                    }
                    _ => return None,
                };
                Some((*sequence, reaction))
            })
            .collect();
        let mut ordered = fresh;
        ordered.sort_by_key(|(sequence, _)| *sequence);
        for (sequence, reaction) in ordered {
            // Evaluate with the candidate excluded, so only earlier presentation counts.
            self.suppressed.insert(sequence);
            if crate::action::reaction_allowed(current(self), reaction) {
                self.suppressed.remove(&sequence);
            }
        }
        self.intake_seen = self.intake_seen.max(latest);
        let live: HashSet<u64> = self.events.iter().map(|e| e.0).collect();
        self.suppressed.retain(|sequence| live.contains(sequence));
    }
    /// Native `Conquer.exe 0x4921e2`: hostile `sort 1/3/4/5` spells stun the hero
    /// in place with `Action::Hit` (`320`) once the spell lands, overriding active locomotion.
    pub fn take_local_spell_stun(&mut self, model: &Character, now: Instant) -> Option<Instant> {
        let live: HashSet<u64> = self.events.iter().map(|e| e.0).collect();
        self.spell_stun_triggered
            .retain(|sequence, _| live.contains(sequence));
        let identity = self.local_identity;
        let hit_duration =
            sandbox_net::combat::locomotion_duration(model.duration(Action::Hit), self.local_flags);
        let mut until = None;
        for (sequence, received, event) in &self.events {
            if self.suppressed.contains(sequence)
                || !self.life.can_react(self.local_flags, *received)
            {
                continue;
            }
            if let sandbox_net::combat::Event::Spell(p) = event
                && p.actor != identity
                && p.targets.iter().any(|t| t.0 == identity && t.1 > 0)
                && let Some(d) = self
                    .magic
                    .as_ref()
                    .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                && shows_presentation(d)
                && [1, 3, 4, 5].contains(&d.sort())
            {
                let Some((hit, impact)) =
                    self.spell_impact(p, d, identity, (*sequence, *received), now)
                else {
                    continue;
                };
                if self
                    .spell_stun_triggered
                    .get(sequence)
                    .is_some_and(|prev| *prev >= hit)
                {
                    continue;
                }
                let end = impact + hit_duration;
                if now >= impact && now < end {
                    self.spell_stun_triggered.insert(*sequence, hit);
                    until = Some(until.map_or(end, |prev: Instant| prev.max(end)));
                }
            }
        }
        until
    }
}
#[test]
fn a_later_cast_cannot_retime_an_earlier_creature_death() {
    let mut scene = Scene {
        local_identity: 42,
        hero_attacker: Attacker {
            lookface: 1001,
            ..Default::default()
        },
        action_delay: Some(std::sync::Arc::new(
            sandbox_data::action_delay::Table::parse(
                b"[11000401]\nWoundDelay=50\nBlockDelay=50\nDieDelay=300\n",
            )
            .unwrap(),
        )),
        ..Default::default()
    };
    scene.events.push((
        4,
        Instant::now(),
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            actor: 42,
            source_position: None,
            position: [11, 10],
            skill: 1000,
            level: 0,
            targets: vec![],
            raw: vec![],
        }),
    ));
    let from = Some(([10., 10.], 0));
    let to = Some(([11., 10.], 0));
    assert_eq!(scene.die_delay_at(3, 42, from, to), 300);
    assert_eq!(scene.die_delay_at(5, 42, from, to), 200);
    scene.last_damage.insert(400001, 99);
    scene.replace(vec![]);
    assert!(scene.last_damage.is_empty());
}
