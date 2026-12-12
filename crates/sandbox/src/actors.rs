//! Server actors with worker-prepared appearances and presentation-only motion.
use crate::{
    action::{Action, Flight},
    assets::Assets,
    character::Character,
};
use sandbox_net::actors::{Actor, Motion};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
    time::Instant,
};

fn key(actor: &Actor) -> String {
    let s = &actor.spawn;
    format!(
        "{}:{:?}:{:?}:{}:{}",
        s.lookface,
        s.equipment,
        s.colors,
        s.hair,
        if !s.human() { s.name() } else { "" }
    )
}
type Prepared = Vec<(String, Result<(Character, crate::audio::Prepared), String>)>;
type PreparedEffects = (
    Vec<(String, Result<crate::character::CoolEffect, String>)>,
    Vec<(String, Result<rodio::buffer::SamplesBuffer, String>)>,
    Vec<(
        String,
        Result<sandbox_data::terrain_magic::Sequence, String>,
    )>,
);
pub struct Visual {
    pub actor: u32,
    pub started: Instant,
    pub name: String,
    pub delay: f32,
    pub looping: bool,
    pub fixed_position: Option<[f32; 2]>,
    pub offset: [f32; 2],
    pub rotation: f32,
    /// False once a projectile has arrived: it keeps its name so the asset worker
    /// still prepares the effect, but nothing is drawn.
    pub visible: bool,
    /// The active-XP indicator (`KOfire01`): its remaining window in milliseconds.
    /// It is drawn at a screen position derived from it, not at a map tile.
    pub xp_fire: Option<u32>,
}
impl Visual {
    fn role(actor: u32, started: Instant, name: String, delay: f32, looping: bool) -> Self {
        Self {
            actor,
            started,
            name,
            delay,
            looping,
            fixed_position: None,
            offset: [0.; 2],
            rotation: 0.,
            visible: true,
            xp_fire: None,
        }
    }
}
#[derive(Default)]
pub struct Scene {
    terrain: HashMap<String, sandbox_data::terrain_magic::Sequence>,
    failed_terrain: HashSet<String>,
    local_identity: u32,
    pub local_flags: u64,
    /// Native attacker delays (`ActionDelay.ini`); `None` keeps the 200 ms fallback.
    pub action_delay: Option<std::sync::Arc<sandbox_data::action_delay::Table>>,
    /// The hero as an attacker: the facts the native delay key reads.
    pub hero_attacker: Attacker,
    /// Active-XP indicator window and the clock its looping effect started on.
    xp_fire: Option<(u32, Instant)>,
    pub status_catalog: Option<std::sync::Arc<sandbox_data::status_effect::Catalog>>,
    status_clocks: BTreeMap<(u32, u64), (String, Instant)>,
    recent_sounds: HashMap<u32, (Instant, crate::audio::Prepared)>,
    pub learned: Vec<sandbox_net::combat::Skill>,
    pub effect_sounds: HashMap<String, rodio::buffer::SamplesBuffer>,
    failed_sounds: HashSet<String>,
    pub magic: Option<std::sync::Arc<sandbox_data::magic::Catalog>>,
    pub effects: HashMap<String, crate::character::CoolEffect>,
    /// 3D effect names the HUD (status icons) needs loaded alongside actor effects.
    pub extra_effects: Vec<String>,
    failed_effects: HashSet<String>,
    effect_job: Option<std::thread::JoinHandle<PreparedEffects>>,
    pub events: Vec<(u64, Instant, sandbox_net::combat::Event)>,
    /// Hero hit reactions dropped at receipt (native 0x4be685 posts the command
    /// only when the hero is idle); they never appear later when a step ends.
    suppressed: HashSet<u64>,
    intake_seen: u64,
    /// Native 0x4b53fc fall direction (1 behind, 2 front, 3/4 sides) per victim,
    /// fixed when the kill is received.
    deaths: HashMap<u32, Death>,
    /// Value of the last damaging hit received per creature (native role+0xdac).
    last_damage: HashMap<u32, u32>,
    deaths_seen: u64,
    pub records: BTreeMap<u32, Actor>,
    models: HashMap<String, Character>,
    sounds: HashMap<String, crate::audio::Prepared>,
    failed: HashSet<String>,
    job: Option<std::thread::JoinHandle<Prepared>>,
}
impl Scene {
    /// Native 0x4a8a52: sets the active-XP indicator window (`None` hides it). The
    /// looping effect keeps its clock while the indicator stays on.
    pub fn set_xp_fire(&mut self, remaining: Option<u32>, now: Instant) {
        self.xp_fire = remaining.map(|r| (r, self.xp_fire.map_or(now, |(_, started)| started)));
    }
    pub fn sync_status(&mut self, local_identity: u32, local_flags: u64) {
        self.local_identity = local_identity;
        self.local_flags = local_flags;
        let Some(catalog) = &self.status_catalog else {
            return;
        };
        let mut active = BTreeMap::new();
        for (identity, flags) in std::iter::once((local_identity, local_flags)).chain(
            self.records
                .values()
                .map(|a| (a.spawn.identity, a.spawn.flags)),
        ) {
            if identity == 0 {
                continue;
            }
            for (mask, name) in &catalog.effects {
                if flags & mask != 0 && active.len() < 128 {
                    let value = self
                        .status_clocks
                        .get(&(identity, *mask))
                        .cloned()
                        .unwrap_or_else(|| (name.clone(), Instant::now()));
                    active.insert((identity, *mask), value);
                }
            }
        }
        self.status_clocks = active;
    }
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
                sandbox_net::combat::Event::Spell(p)
                    if p.targets.iter().any(|t| t.0 == identity && t.1 > 0) =>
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
    /// Native 0x4be685 delays a creature's death by the attacker's `DieDelay` record
    /// (key built by 0x4b5351 from the attacker's body digit, its distance to the victim,
    /// its weapon and its swing action), or 200 ms when no record matches.
    ///
    /// Assumptions: the attacker has already turned to face the victim (the native
    /// attack command does that), so the relative direction is 0; the swing is action
    /// 401 unless the attacker's latest action was a spell; the weapon code is the right
    /// hand class, or any two-weapon code when a second weapon is held.
    fn die_delay(
        &self,
        attacker: u32,
        from: Option<([f32; 2], u8)>,
        to: Option<([f32; 2], u8)>,
    ) -> u32 {
        use sandbox_data::action_delay::DEFAULT_MS;
        let (Some(table), Some((from, _)), Some((to, _))) = (self.action_delay.as_ref(), from, to)
        else {
            return DEFAULT_MS;
        };
        let facts = if attacker == self.local_identity {
            self.hero_attacker
        } else if let Some(actor) = self.records.get(&attacker) {
            // Spawn equipment is garment, headgear, armor, right hand, left hand.
            Attacker {
                lookface: actor.spawn.lookface,
                right: actor.spawn.equipment[3],
                left: actor.spawn.equipment[4],
            }
        } else {
            return DEFAULT_MS;
        };
        // A spell cast is not a melee swing: its action id has no record.
        for (_, _, event) in self.events.iter().rev() {
            match event {
                sandbox_net::combat::Event::Spell(p) if p.actor == attacker => {
                    return DEFAULT_MS;
                }
                sandbox_net::combat::Event::AttackStarted(p) if p.actor == attacker => break,
                sandbox_net::combat::Event::Interaction(p)
                    if p.actor == attacker && [2, 25].contains(&p.kind) =>
                {
                    break;
                }
                _ => {}
            }
        }
        let distance = (from[0] - to[0]).abs().max((from[1] - to[1]).abs()).round() as u32;
        let body = facts.lookface % 10;
        let weapon_class = |kind: u32| kind / 1000;
        let dual = facts.right != 0 && (400..600).contains(&weapon_class(facts.left));
        let delays = if dual {
            table.dual(body, distance, 401)
        } else {
            table.single(body, distance, weapon_class(facts.right), 401)
        };
        delays.map_or(DEFAULT_MS, |d| d.die)
    }
    /// Fixes each newly received kill's presentation (native 0x4be685) from what is
    /// known now: the fall direction (0x4b53fc), the severity type from the victim's
    /// previous hit, and any knockback flight. Later movement must not change it.
    fn intake_deaths(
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
            self.last_damage.clear();
        }
        let mut fresh: Vec<(u64, sandbox_net::combat::Interaction)> = self
            .events
            .iter()
            .filter(|(sequence, _, _)| *sequence > self.deaths_seen)
            .filter_map(|(sequence, _, event)| match event {
                sandbox_net::combat::Event::Interaction(p) if [2, 14].contains(&p.kind) => {
                    Some((*sequence, p.clone()))
                }
                _ => None,
            })
            .collect();
        fresh.sort_by_key(|(sequence, _)| *sequence);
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
        for (sequence, p) in fresh {
            if p.kind == 2 {
                // Native 0x4be685 remembers the last damaging hit on a creature
                // (role+0xdac); the kill's severity is measured against it.
                if p.value > 0 && p.target != hero {
                    self.last_damage.insert(p.target, p.value);
                }
                continue;
            }
            let victim = p.target;
            // An unknown attacker is native direction -1: the default 330/331 fall.
            let direction = match (place(self, p.actor), place(self, victim)) {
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
                self.die_delay(p.actor, place(self, p.actor), place(self, victim))
            };
            self.deaths.insert(
                victim,
                Death {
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
        self.intake_deaths(position, hero_facing, open);
        let identity = self.local_identity;
        self.intake_with(|scene| {
            if hero.is_locomotion() {
                return hero;
            }
            let swinging = scene.events.iter().any(|(_, received, event)| {
                matches!(event, sandbox_net::combat::Event::AttackStarted(p) if p.actor == identity)
                    && now.saturating_duration_since(*received)
                        < sandbox_net::combat::attack_duration(
                            model.duration(Action::Attack),
                            scene.local_flags,
                        )
            });
            if swinging {
                return Action::Attack;
            }
            match scene.reaction(identity, position, model, now) {
                Some((active @ (Action::Hit | Action::Hurt), _)) => active,
                _ => hero,
            }
        });
    }
    /// `current` reports the hero's pose given the already-accepted presentation.
    fn intake_with(&mut self, mut current: impl FnMut(&Self) -> Action) {
        let latest = self.events.iter().map(|e| e.0).max().unwrap_or(0);
        if latest < self.intake_seen {
            // Map/session reset restarted the sequence numbers.
            self.intake_seen = 0;
            self.suppressed.clear();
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
                    sandbox_net::combat::Event::Spell(p)
                        if p.targets.iter().any(|t| t.0 == identity && t.1 > 0)
                            && self
                                .magic
                                .as_ref()
                                .and_then(|c| {
                                    c.records.get(&(u32::from(p.skill), u32::from(p.level)))
                                })
                                .is_some_and(|d| [1, 3, 4, 5].contains(&d.sort())) =>
                    {
                        Action::Hit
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
        let Some(d) = self
            .magic
            .as_ref()
            .and_then(|c| c.records.get(&(u32::from(skill), u32::from(level))))
        else {
            return Vec::new();
        };
        [
            (856, 0.),
            (
                1184,
                (d.number(1116).min(60000) + d.number(1580).min(60000)) as f32 / 1000.,
            ),
        ]
        .into_iter()
        .filter_map(|(offset, delay)| d.asset(offset).map(|s| (s, delay)))
        .collect()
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
        for (_, time, event) in self.events.iter().rev() {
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
                            let delay = self.flight(p, d).map_or_else(
                                || d.number(1116).min(60000) as f32 / 1000.,
                                |(_, _, distance)| crate::projectile::arrival(distance),
                            );
                            result.extend(
                                p.targets
                                    .iter()
                                    .take(16)
                                    .map(|t| Visual::role(t.0, *time, name.clone(), delay, false)),
                            );
                        }
                        result.extend(self.terrain_visuals(p, *time, d));
                        result.extend(self.projectile_visuals(p, *time, d));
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
    /// Source tile, tile vector and screen-pixel length of a playback-2 missile path.
    /// The native object flies from the caster to the primary target, which sits
    /// 50 pixels above its ground tile (0x492b93); positions are those known at cast.
    fn flight(
        &self,
        p: &sandbox_net::combat::SpellEffect,
        d: &sandbox_data::magic::Definition,
    ) -> Option<([f32; 2], [f32; 2], f32)> {
        d.projectile()?;
        let source = p.source_position.map(|s| s.map(f32::from)).or_else(|| {
            self.records
                .get(&p.actor)
                .map(|a| a.position.map(f32::from))
        })?;
        let destination = p
            .targets
            .first()
            .and_then(|t| self.records.get(&t.0))
            .map_or(p.position.map(f32::from), |a| a.position.map(f32::from));
        let delta = [destination[0] - source[0], destination[1] - source[1]];
        let height = crate::projectile::TARGET_HEIGHT;
        let pixels = [
            (delta[0] - delta[1]) * 32.,
            (delta[0] + delta[1]) * 16. + height,
        ];
        Some((source, delta, pixels[0].hypot(pixels[1])))
    }
    fn projectile_visuals(
        &self,
        p: &sandbox_net::combat::SpellEffect,
        started: Instant,
        d: &sandbox_data::magic::Definition,
    ) -> Vec<Visual> {
        let (Some(name), Some((source, delta, distance))) = (d.projectile(), self.flight(p, d))
        else {
            return Vec::new();
        };
        let fraction = crate::projectile::progress(distance, started.elapsed().as_secs_f32());
        let f = fraction.unwrap_or(1.);
        let height = crate::projectile::TARGET_HEIGHT;
        let pixels = [
            (delta[0] - delta[1]) * 32.,
            (delta[0] + delta[1]) * 16. + height,
        ];
        vec![Visual {
            actor: p.actor,
            started,
            name,
            delay: 0.,
            looping: true,
            fixed_position: Some(source),
            // Stored position is 50 px below the displayed point (0x492b93 draws y - 50).
            offset: [pixels[0] * f, pixels[1] * f - height],
            rotation: crate::projectile::rotation(delta),
            visible: fraction.is_some(),
            xp_fire: None,
        }]
    }
    fn terrain_visuals(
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
                    xp_fire: None,
                }
            })
            .collect()
    }
    pub fn replace(&mut self, actors: Vec<Actor>) {
        let identities: HashSet<_> = actors.iter().map(|a| a.spawn.identity).collect();
        for (id, actor) in &self.records {
            if !identities.contains(id)
                && let Some(sound) = self.sounds.get(&key(actor))
            {
                self.recent_sounds
                    .insert(*id, (Instant::now(), sound.clone()));
            }
        }
        self.recent_sounds
            .retain(|id, (time, _)| !identities.contains(id) && time.elapsed().as_secs() < 3);
        while self.recent_sounds.len() > 64 {
            if let Some(id) = self
                .recent_sounds
                .iter()
                .min_by_key(|(_, v)| v.0)
                .map(|(id, _)| *id)
            {
                self.recent_sounds.remove(&id);
            }
        }
        self.records = actors.into_iter().map(|a| (a.spawn.identity, a)).collect();
    }
    pub fn model(&self, actor: &Actor) -> Option<&Character> {
        self.models.get(&key(actor))
    }
    pub fn sound(&self, identity: u32) -> Option<&crate::audio::Prepared> {
        self.records
            .get(&identity)
            .and_then(|a| self.sounds.get(&key(a)))
            .or_else(|| {
                self.recent_sounds
                    .get(&identity)
                    .filter(|(time, _)| time.elapsed().as_secs() < 3)
                    .map(|(_, sound)| sound)
            })
    }
    pub fn poll(&mut self, root: &Path) {
        self.poll_effects(root);
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.job.take().expect("finished actor job").join() {
                Ok(models) => {
                    for (k, result) in models {
                        match result {
                            Ok((model, sound)) => {
                                self.sounds.insert(k.clone(), sound);
                                self.models.insert(k, model);
                            }
                            Err(error) => {
                                eprintln!("Actor appearance unavailable ({k}): {error}");
                                self.failed.insert(k);
                            }
                        }
                    }
                }
                Err(_) => {
                    self.failed.extend(self.records.values().map(key));
                }
            }
        }
        if self.job.is_some() {
            return;
        }
        let visible: HashSet<_> = self.records.values().map(key).collect();
        self.models.retain(|k, _| visible.contains(k));
        self.sounds.retain(|k, _| visible.contains(k));
        self.failed.retain(|k| visible.contains(k));
        let capacity = 64_usize.saturating_sub(self.models.len() + self.failed.len());
        let mut seen = HashSet::new();
        let missing: Vec<_> = self
            .records
            .values()
            .filter_map(|a| {
                let k = key(a);
                (!self.models.contains_key(&k)
                    && !self.failed.contains(&k)
                    && seen.insert(k.clone()))
                .then(|| (k, a.spawn.clone()))
            })
            .take(capacity.min(4))
            .collect();
        if missing.is_empty() {
            return;
        }
        let root = root.to_owned();
        self.job = Some(std::thread::spawn(move || {
            let mut assets = match Assets::open(&root) {
                Ok(a) => a,
                Err(e) => {
                    return missing
                        .into_iter()
                        .map(|(k, _)| (k, Err(e.to_string())))
                        .collect();
                }
            };
            missing
                .into_iter()
                .map(|(k, s)| {
                    (
                        k,
                        Character::load_actor(&mut assets, &s)
                            .and_then(|model| {
                                let sound = crate::audio::Prepared::load(&mut assets, &model)?;
                                Ok((model, sound))
                            })
                            .map_err(|e| e.to_string()),
                    )
                })
                .collect()
        }));
    }
    fn poll_effects(&mut self, root: &Path) {
        if self.effect_job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.effect_job.take().expect("finished effect job").join() {
                Ok((results, sounds, terrain)) => {
                    for (name, result) in terrain {
                        match result {
                            Ok(sequence) => {
                                self.terrain.insert(name, sequence);
                            }
                            Err(error) => {
                                eprintln!("Terrain magic {name}: {error}");
                                self.failed_terrain.insert(name);
                            }
                        }
                    }
                    for (name, result) in sounds {
                        match result {
                            Ok(clip) => {
                                self.effect_sounds.insert(name, clip);
                            }
                            Err(error) => {
                                eprintln!("Combat sound {name}: {error}");
                                self.failed_sounds.insert(name);
                            }
                        }
                    }
                    for (name, result) in results {
                        match result {
                            Ok(effect) => {
                                self.effects.insert(name, effect);
                            }
                            Err(error) => {
                                eprintln!("Server effect {name} unavailable: {error}");
                                self.failed_effects.insert(name);
                            }
                        }
                    }
                }
                Err(_) => return,
            }
        }
        if self.effect_job.is_some() {
            return;
        }
        let mut names: HashSet<String> = self
            .visuals()
            .into_iter()
            .map(|v| v.name)
            .take(64)
            .collect();
        names.extend(self.extra_effects.iter().take(32).cloned());
        let profiles = self.learned.iter().map(|s| (s.identity, s.level)).chain(
            self.events.iter().filter_map(|(_, _, e)| {
                if let sandbox_net::combat::Event::Spell(p) = e {
                    Some((p.skill, p.level))
                } else {
                    None
                }
            }),
        );
        let terrain_names: HashSet<_> = profiles
            .filter_map(|(id, level)| {
                self.magic
                    .as_ref()?
                    .records
                    .get(&(u32::from(id), u32::from(level)))
            })
            .filter(|d| d.playback() == 3)
            .filter_map(|d| d.asset(1444))
            .take(64)
            .collect();
        self.terrain.retain(|name, _| terrain_names.contains(name));
        self.failed_terrain
            .retain(|name| terrain_names.contains(name));
        for sequence in self.terrain.values() {
            for row in &sequence.entries {
                if names.len() < 64 {
                    names.insert(row.effect.clone());
                }
            }
        }
        let missing_terrain: Vec<_> = terrain_names
            .into_iter()
            .filter(|name| !self.terrain.contains_key(name) && !self.failed_terrain.contains(name))
            .take(4)
            .collect();
        for skill in &self.learned {
            if let Some(d) = self.magic.as_ref().and_then(|c| {
                c.records
                    .get(&(u32::from(skill.identity), u32::from(skill.level)))
            }) {
                for offset in [792, 1120] {
                    if names.len() < 64
                        && let Some(name) = d.asset(offset)
                    {
                        names.insert(name);
                    }
                }
            }
        }
        let mut sounds: HashSet<_> = self
            .events
            .iter()
            .filter(|(_, time, _)| time.elapsed().as_secs() < 60)
            .filter_map(|(_, _, e)| {
                if let sandbox_net::combat::Event::Spell(p) = e {
                    Some(self.sound_cues(p.skill, p.level))
                } else {
                    None
                }
            })
            .flatten()
            .map(|(name, _)| name)
            .take(64)
            .collect();
        for skill in &self.learned {
            for (name, _) in self.sound_cues(skill.identity, skill.level) {
                if sounds.len() < 64 {
                    sounds.insert(name);
                }
            }
        }
        if self.events.iter().any(|(_, time, event)| {
            time.elapsed().as_secs() < 60 && is_local_level_up(event, self.local_identity)
        }) {
            sounds.insert(sandbox_net::state::LEVEL_UP_SOUND.to_owned());
        }
        self.effect_sounds.retain(|name, _| sounds.contains(name));
        self.failed_sounds.retain(|name| sounds.contains(name));
        let missing_audio: Vec<_> = sounds
            .into_iter()
            .filter(|name| {
                !self.effect_sounds.contains_key(name) && !self.failed_sounds.contains(name)
            })
            .take(4)
            .collect();
        self.effects.retain(|name, _| names.contains(name));
        self.failed_effects.retain(|name| names.contains(name));
        let missing: Vec<_> = names
            .into_iter()
            .filter(|name| !self.effects.contains_key(name) && !self.failed_effects.contains(name))
            .take(4)
            .collect();
        if missing.is_empty() && missing_audio.is_empty() && missing_terrain.is_empty() {
            return;
        }
        let root = root.to_owned();
        self.effect_job = Some(std::thread::spawn(move || {
            let prepare = || -> crate::assets::Result<_> {
                let mut assets = Assets::open(&root)?;
                let catalog = crate::weapon_effects::Catalog::load(&mut assets)?;
                let textures =
                    sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
                Ok((assets, catalog, textures))
            };
            let (mut assets, catalog, textures) = match prepare() {
                Ok(v) => v,
                Err(e) => {
                    return (
                        missing
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                        missing_audio
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                        missing_terrain
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                    );
                }
            };
            let models = missing
                .into_iter()
                .map(|name| {
                    let result = crate::character::CoolEffect::load(
                        &mut assets,
                        &catalog,
                        &textures,
                        name.clone(),
                    )
                    .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            let sounds = missing_audio
                .into_iter()
                .map(|name| {
                    let result = assets
                        .read(&name)
                        .and_then(crate::audio::decode_audio_bytes)
                        .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            let terrain = missing_terrain
                .into_iter()
                .map(|name| {
                    let result = assets
                        .read(&format!("ini/tme/{name}"))
                        .and_then(|b| sandbox_data::terrain_magic::Sequence::parse(&b))
                        .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            (models, sounds, terrain)
        }));
    }
}

/// Explicit headless regression through the same reaction/mesh path as the GPU.
pub fn export_pickup(
    assets: &mut Assets,
    character: &Character,
    output: &Path,
) -> crate::assets::Result<()> {
    let started = Instant::now();
    let position = [444, 453];
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    scene.events.push((
        1,
        started,
        sandbox_net::combat::Event::PickupStarted {
            actor: 42,
            position,
        },
    ));
    let duration = character.duration(Action::Pickup);
    let mut strip = image::RgbaImage::from_pixel(256 * 5, 384, image::Rgba([48, 56, 64, 255]));
    let mut samples = Vec::new();
    for (index, fraction) in [0., 0.25, 0.5, 0.75, 1.05].into_iter().enumerate() {
        let now = started + duration.mul_f32(fraction);
        if index == 2 || index == 4 {
            // Incoming self echoes, including one after the clip, never restart it.
            scene.events.push((
                index as u64 + 1,
                now,
                sandbox_net::combat::Event::Pickup {
                    actor: 42,
                    position,
                },
            ));
        }
        let reaction = scene.reaction(42, position.map(f32::from), character, now);
        if (fraction < 1.) != reaction.is_some()
            || reaction.is_some_and(|(a, _)| a != Action::Pickup)
        {
            return Err("Local pickup presentation requires no incoming animation echo and must finish once".into());
        }
        let (action, progress) = reaction.map_or((Action::Idle, Some(0.)), |(a, p)| (a, Some(p)));
        let batches = character
            .parts
            .iter()
            .filter(|part| part.effect.is_none())
            .map(|part| {
                let points = character.vertices(part, 0., action, 0., progress);
                crate::paperdoll::Batch {
                    texture: part.texture.clone(),
                    blend: crate::weapon_effects::Blend::Alpha,
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|i| {
                            let (p, uv) = points[*i as usize];
                            ([128. + p[0], 300. + p[1], p[2]], uv, 1.)
                        })
                        .collect(),
                }
            })
            .collect();
        let image = crate::paperdoll::render_batches(assets, batches, [256, 384])?;
        image::imageops::overlay(&mut strip, &image, index as i64 * 256, 0);
        samples.push(serde_json::json!({"fraction":fraction,"action":action.catalog_id(),"progress":progress}));
    }
    strip.save(output.join("synthetic-local-pickup-sequence.png"))?;
    std::fs::write(
        output.join("pickup-animation.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"synthetic":true,"socketsOpened":false,"incomingEchoRequired":false,"clipMilliseconds":duration.as_millis(),"samples":samples}),
        )?,
    )?;
    Ok(())
}
pub struct Pose {
    pub position: [f32; 2],
    pub height: f32,
    pub facing: f32,
    pub action: Action,
    pub progress: Option<f32>,
}
/// Whether a received 1105 spell has any presentation. Native 0x491e6e dispatches only
/// playback 1, 2, 3 (and the unreachable 98/99): playback 0 records end at once, and
/// receiver 0x4e6e34 returns early when record byte +75 has bit 0x10 (Intensify).
fn shows_presentation(d: &sandbox_data::magic::Definition) -> bool {
    d.playback() != 0 && d.raw[75] & 0x10 == 0
}
/// Native 0x4e6e34 (cast action 800, RapidFire): the first target's damage is split
/// over `level + 2` hits 150 ms apart; the last one carries the remainder.
pub fn volley(total: u32, level: u32) -> Vec<(f32, u32)> {
    let count = level.min(30) + 2;
    let share = total / count;
    (0..count)
        .map(|k| {
            let value = if k == count - 1 {
                total - (count - 1) * share
            } else {
                share
            };
            (k as f32 * 0.15, value)
        })
        .collect()
}
/// What the native delay key reads from an attacker (0x4b5351).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attacker {
    /// Role lookface; the key uses its last digit (role+0x40 is `lookface % 1000`).
    pub lookface: u32,
    /// Right- and left-hand item kinds (0 when empty).
    pub right: u32,
    pub left: u32,
}
/// A received kill's presentation, fixed when it arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Death {
    /// Native fall direction (0x4b53fc): 0 unknown, 1..4.
    direction: u8,
    flight: Option<FlightPlan>,
    /// Milliseconds between the kill packet and the fall starting (command 27 delay).
    delay_ms: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct FlightPlan {
    air: Action,
    landed: Action,
    from: [u16; 2],
    to: [u16; 2],
}
/// What a dying actor plays: the fall clip, the clip it holds afterwards, and the
/// tiles the body travels over the fall clip when it is thrown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub air: Action,
    pub landed: Action,
    pub travel: Option<([f32; 2], [f32; 2])>,
    /// Seconds between the kill packet and the fall clip starting.
    pub delay: f32,
}
impl Fall {
    const fn plain(air: Action, landed: Action) -> Self {
        Self {
            air,
            landed,
            travel: None,
            delay: 0.2,
        }
    }
}
/// Deterministic stand-in for the native `rand(100)` in the severity roll.
fn death_roll(victim: u32, sequence: u64) -> u32 {
    ((u64::from(victim).wrapping_mul(0x9E37_79B1) ^ sequence.wrapping_mul(0x85EB_CA6B)) % 100)
        as u32
}
/// Native 0x4be685's death severity: 1 plain fall, 2..4 knockback of 4, 6 or 8 cells.
/// `last_damage * 100 / max_life` is thresholded at 30/70/100/200/400 percent; the
/// middle bands add a 30% / 50% chance of 2. A value word of 2 forces 2; only
/// creatures (ids 400001..499999) and not flagged ones can be thrown.
pub fn death_type(
    victim: u32,
    last_damage: u32,
    max_life: u32,
    plain: bool,
    value_word: u16,
    roll: u32,
) -> u8 {
    let percent = u64::from(last_damage) * 100 / u64::from(max_life.max(1));
    let mut kind = if percent < 30 {
        1
    } else if percent < 70 {
        if roll % 100 < 30 { 2 } else { 1 }
    } else if percent < 100 {
        if roll % 100 < 50 { 2 } else { 1 }
    } else if percent < 200 {
        2
    } else if percent < 400 {
        3
    } else {
        4
    };
    if value_word == 2 {
        kind = 2;
    }
    if !(400_001..500_000).contains(&victim) || plain {
        kind = 1;
    }
    kind
}
/// Native 0x4d6b4e: the corpse is thrown 4, 6 or 8 cells (kinds 2, 3, 4) along a
/// direction derived from the victim's facing and the fall direction, stopping before
/// the first blocked cell. `open` is the native passability test (0x4b48a6).
fn plan_flight(
    kind: u8,
    direction: u8,
    facing: u8,
    position: [u16; 2],
    open: &dyn Fn([i32; 2]) -> bool,
) -> Option<FlightPlan> {
    let limit: i32 = match kind {
        2 => 4,
        3 => 6,
        4 => 8,
        _ => return None,
    };
    let (flight, heading) = match direction {
        1 => (Flight::Back, (facing + 4) % 8),
        2 => (Flight::Forward, facing % 8),
        3 => (Flight::Left, (facing + 2) % 8),
        4 => (Flight::Right, (facing + 6) % 8),
        _ => return None,
    };
    let step = sandbox_net::movement::DIRECTIONS[usize::from(heading)];
    let start = [i32::from(position[0]), i32::from(position[1])];
    let mut counter = 1;
    while counter <= limit {
        if !open([start[0] + step[0] * counter, start[1] + step[1] * counter]) {
            break;
        }
        counter += 1;
    }
    let travelled = counter - 1;
    let end = [
        start[0] + step[0] * travelled,
        start[1] + step[1] * travelled,
    ];
    // A back-thrown body stopped within half its range uses the short clip (370).
    let flight = if flight == Flight::Back && counter <= limit / 2 {
        Flight::Short
    } else {
        flight
    };
    Some(FlightPlan {
        air: Action::FlightAir(flight),
        landed: Action::FlightLanded(flight),
        from: position,
        to: [u16::try_from(end[0]).ok()?, u16::try_from(end[1]).ok()?],
    })
}
/// Native 0x4b53fc: the victim-relative fall direction. `towards` is the direction
/// from attacker to victim and `facing` the victim's own facing (both 0..7).
/// 2 = attacker behind the victim (it faces away), 3/4 = from either side, 1 = in front.
pub fn death_direction(towards: u8, facing: u8) -> u8 {
    let raw = (i32::from(towards) - i32::from(facing) + 8).rem_euclid(8);
    let near_side = raw < 5;
    let folded = if near_side { raw } else { 8 - raw };
    match folded {
        0 | 1 => 2,
        2 => 4 - u8::from(near_side),
        3 | 4 => 1,
        _ => 0,
    }
}
pub fn pose(actor: &Actor, model: &Character, now: Instant, fall: Fall) -> Pose {
    let elapsed = now.saturating_duration_since(actor.changed).as_secs_f32();
    // Native command 27 defaults to a 200ms impact delay, then action
    // 330's finite fall and action 331's grounded corpse phase.
    if actor.motion == Motion::Dead {
        let elapsed = (elapsed - fall.delay).max(0.);
        let duration = model.duration(fall.air).as_secs_f32().max(0.001);
        let (action, progress) = if elapsed < duration {
            (fall.air, elapsed / duration)
        } else {
            let corpse_duration = model.duration(fall.landed).as_secs_f32().max(0.001);
            (
                fall.landed,
                ((elapsed - duration) / corpse_duration).clamp(0., 1.),
            )
        };
        // A thrown body slides over the whole flight clip (the native role moves from
        // its cell to the destination while 340/342/344/346/370 plays), then stays.
        let position = fall
            .travel
            .map_or(actor.position.map(f32::from), |(from, to)| {
                let f = (elapsed / duration).clamp(0., 1.);
                [
                    from[0] + (to[0] - from[0]) * f,
                    from[1] + (to[1] - from[1]) * f,
                ]
            });
        return Pose {
            position,
            height: 0.,
            facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
            action,
            progress: Some(progress),
        };
    }
    if actor.motion == Motion::Revive {
        let duration = model.duration(Action::Revive).as_secs_f32().max(0.001);
        if elapsed < duration {
            return Pose {
                position: actor.position.map(f32::from),
                height: 0.,
                facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
                action: Action::Revive,
                progress: Some(elapsed / duration),
            };
        }
    }
    let (action, moving) = match actor.motion {
        Motion::Walk(false) => (
            if actor.sequence.is_multiple_of(2) {
                Action::WalkLeft
            } else {
                Action::WalkRight
            },
            true,
        ),
        Motion::Walk(true) => (
            if actor.sequence.is_multiple_of(2) {
                Action::RunLeft
            } else {
                Action::RunRight
            },
            true,
        ),
        Motion::Jump => (Action::Jump, true),
        Motion::Attack(_) => (Action::Attack, false),
        Motion::Pickup => (Action::Pickup, false),
        Motion::Dead => (Action::Dead, false),
        Motion::Social(id) => (
            sandbox_net::social::Social::from_id(id & 0xffff).map_or(Action::Idle, Action::Social),
            false,
        ),
        _ => (Action::Idle, false),
    };
    let jump = crate::motion_math::jump_motion(
        actor.from.map(f32::from),
        actor.position.map(f32::from),
        model.duration(action),
    );
    let base = if actor.motion == Motion::Jump {
        jump.duration
    } else {
        model.duration(action)
    };
    let duration = match actor.motion {
        Motion::Walk(_) | Motion::Jump => {
            sandbox_net::combat::locomotion_duration(base, actor.spawn.flags)
        }
        Motion::Attack(_) => sandbox_net::combat::attack_duration(base, actor.spawn.flags),
        _ => base,
    }
    .as_secs_f32()
    .max(0.001);
    let progress = (elapsed / duration).clamp(0., 1.);
    let position = [0, 1].map(|i| {
        if moving {
            f32::from(actor.from[i])
                + (f32::from(actor.position[i]) - f32::from(actor.from[i])) * progress
        } else {
            f32::from(actor.position[i])
        }
    });
    Pose {
        position,
        height: if actor.motion == Motion::Jump {
            crate::motion_math::jump_screen_height(jump.peak_screen_pixels, progress)
        } else {
            0.
        },
        facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
        action: if (moving || matches!(actor.motion, Motion::Attack(_) | Motion::Pickup))
            && progress >= 1.
        {
            Action::Idle
        } else {
            action
        },
        progress: if actor.motion == Motion::Dead {
            Some(progress)
        } else if matches!(actor.motion, Motion::Attack(_) | Motion::Pickup) {
            Some(progress.min(1.))
        } else if moving {
            (progress < 1.).then_some(progress)
        } else {
            action.presentation(elapsed, duration).1
        },
    }
}
pub fn check_assets(assets: &mut Assets, probe: &Path, output: &Path) -> crate::assets::Result<()> {
    if std::fs::metadata(probe)?.len() > 16 * 1024 * 1024 {
        return Err("Actor probe exceeds limit".into());
    }
    let input: serde_json::Value = serde_json::from_slice(&std::fs::read(probe)?)?;
    let records = input["actors"]
        .as_array()
        .filter(|v| v.len() <= 512)
        .ok_or("Missing bounded native actor records")?;
    std::fs::create_dir(output)?;
    let mut checked = HashSet::new();
    let mut results = Vec::new();
    let mut failed = false;
    for record in records {
        let hex = record["rawHex"]
            .as_str()
            .ok_or("Missing actor packet bytes")?;
        if hex.len() > 2048 || !hex.len().is_multiple_of(2) {
            return Err("Invalid actor hex length".into());
        }
        let bytes = hex
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| {
                let text = std::str::from_utf8(c)?;
                Ok(u8::from_str_radix(text, 16)?)
            })
            .collect::<crate::assets::Result<Vec<_>>>()?;
        let spawn = sandbox_net::actors::Spawn::decode(&bytes)?;
        let actor = Actor::new(spawn, Instant::now());
        if !checked.insert(key(&actor)) {
            continue;
        }
        let result = (|| -> crate::assets::Result<_> {
            let model = Character::load_actor(assets, &actor.spawn)?;
            let sound = crate::audio::Prepared::load(assets, &model)?.report();
            let mut textures = 0;
            for path in model.textures() {
                assets.image(path)?;
                textures += 1;
            }
            for action in Action::ALL {
                for part in &model.parts {
                    for p in [0., 0.5, 1.] {
                        let vertices = model.vertices(part, 0., action, 0., Some(p));
                        if vertices.is_empty()
                            || vertices
                                .iter()
                                .any(|(p, uv)| p.iter().chain(uv).any(|v| !v.is_finite()))
                        {
                            return Err("Invalid actor pose".into());
                        }
                    }
                }
            }
            let directory = output.join(format!("actor-{}", actor.spawn.identity));
            std::fs::create_dir(&directory)?;
            crate::paperdoll::export(assets, &model, &directory)?;
            Ok(
                serde_json::json!({"name":actor.spawn.name(),"identity":actor.spawn.identity,"lookface":actor.spawn.lookface,"body":model.body_id,"scale":model.display_scale,"textures":textures,"actions":Action::ALL.len(),"audio":sound,"groundZRange":model.parts.first().map(|part|{
                    let points=model.vertices(part,0.,Action::Idle,0.,Some(0.));
                    points.iter().map(|(p,_)|(p[1]+p[2])*std::f32::consts::FRAC_1_SQRT_2/(0.75*model.display_scale)).fold([f32::INFINITY,f32::NEG_INFINITY],|b,z|[b[0].min(z),b[1].max(z)])
                })}),
            )
        })();
        match result {
            Ok(report) => results.push(report),
            Err(error) => {
                failed = true;
                results.push(serde_json::json!({"name":actor.spawn.name(),"identity":actor.spawn.identity,"error":error.to_string()}));
            }
        }
    }
    std::fs::write(
        output.join("actors.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"renderedAppearances":results,"visualParityVerified":false,"socketsOpened":false}),
        )?,
    )?;
    let catalog = crate::weapon_effects::Catalog::load(assets)?;
    let textures = sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
    let mut effects = Vec::new();
    for name in [
        "goldendragon",
        "dragonhate",
        "reddragon",
        "phoenix",
        "fastflash",
        "rainbow",
        "goldenkylin",
        "purpleray",
        "moon",
        "recovery",
        "Aegis4",
        "zf2-e250",
        "zf2-e001",
        "SuperXp-3",
        "Tornado",
        "SuperSoldier",
        "Thunder",
        "flysword6",
        "ballblast1",
        crate::xp_timer::FIRE_EFFECT,
    ] {
        let check = (|| -> crate::assets::Result<_> {
            let effect =
                crate::character::CoolEffect::load(assets, &catalog, &textures, name.into())?;
            for part in &effect.parts {
                assets.image(&part.texture)?;
            }
            // Sampled geometry extent at half duration, to place screen-anchored effects.
            let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            for (frame, seconds) in [0., effect.duration * 0.5, (effect.duration - 0.001).max(0.)]
                .into_iter()
                .enumerate()
            {
                let mut batches = crate::world_effects::Model::sample_parts(
                    &effect.parts,
                    &effect.particles,
                    seconds,
                    false,
                );
                if batches
                    .iter()
                    .flat_map(|b| &b.vertices)
                    .any(|(p, uv, opacity)| {
                        p.iter()
                            .chain(uv)
                            .chain(std::iter::once(opacity))
                            .any(|v| !v.is_finite())
                    })
                {
                    return Err("Invalid standalone effect geometry".into());
                }
                if frame == 1 {
                    for (p, _, _) in batches.iter().flat_map(|b| &b.vertices) {
                        bounds = [
                            bounds[0].min(p[0]),
                            bounds[1].min(p[1]),
                            bounds[2].max(p[0]),
                            bounds[3].max(p[1]),
                        ];
                    }
                }
                for batch in &mut batches {
                    for (p, _, _) in &mut batch.vertices {
                        p[0] += 256.;
                        p[1] += 300.;
                    }
                }
                crate::paperdoll::render_batches(assets, batches, [512, 512])?
                    .save(output.join(format!("effect-{name}-{frame}.png")))?;
            }
            for p in &effect.particles {
                assets.image(&p.texture)?;
            }
            Ok(
                serde_json::json!({"name":name,"meshes":effect.parts.len(),"particles":effect.particles.len(),"seconds":effect.duration,"boundsAtHalfDuration":bounds}),
            )
        })();
        match check {
            Ok(value) => effects.push(value),
            Err(error) => {
                if ["goldendragon", "zf2-e250", "zf2-e001", "SuperXp-3"].contains(&name) {
                    failed = true;
                }
                effects.push(serde_json::json!({"name":name,"error":error.to_string()}));
            }
        }
    }
    // The screen-anchored active-XP indicator at three points of its window (1024x768).
    if let Ok(effect) = crate::character::CoolEffect::load(
        assets,
        &catalog,
        &textures,
        crate::xp_timer::FIRE_EFFECT.into(),
    ) {
        for remaining in [20_000_u32, 10_000, 1_000] {
            let Some(anchor) = crate::xp_timer::fire_position(remaining, [1024, 768]) else {
                continue;
            };
            let mut batches = crate::world_effects::Model::sample_parts(
                &effect.parts,
                &effect.particles,
                effect.duration * 0.5,
                true,
            );
            for batch in &mut batches {
                for (p, _, _) in &mut batch.vertices {
                    p[0] += anchor[0] + effect.offset[0];
                    p[1] += anchor[1] + effect.offset[1];
                }
            }
            crate::paperdoll::render_batches(assets, batches, [1024, 768])?
                .save(output.join(format!("xp-fire-{remaining}.png")))?;
        }
    }
    std::fs::write(
        output.join("combat-effects.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"effects":effects,"visualParityVerified":false,"socketsOpened":false}),
        )?,
    )?;
    if failed {
        return Err("Actor asset coverage has failures; inspect actors.json".into());
    }
    Ok(())
}

/// A server-confirmed level rise of the local character: the role effect the worker
/// emits for it (native 0x4a8902 runs it locally, not from a server effect packet).
pub fn is_local_level_up(event: &sandbox_net::combat::Event, local: u32) -> bool {
    matches!(event, sandbox_net::combat::Event::RoleEffect(p)
        if local != 0
            && p.actor == local
            && p.names.iter().any(|name| name == sandbox_net::state::LEVEL_UP_EFFECT))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn level_up_event_matches_only_the_local_actor_and_effect() {
        use sandbox_net::combat::{Event, RoleEffect};
        let make = |actor: u32, name: &str| {
            Event::RoleEffect(RoleEffect {
                actor,
                command: 10,
                names: vec![name.to_owned()],
                raw: Vec::new(),
            })
        };
        let up = sandbox_net::state::LEVEL_UP_EFFECT;
        assert!(is_local_level_up(&make(7, up), 7));
        assert!(!is_local_level_up(&make(8, up), 7));
        assert!(!is_local_level_up(&make(7, "other"), 7));
        assert!(!is_local_level_up(&make(0, up), 0));
    }
    #[test]
    fn volleys_split_damage_over_level_plus_two_hits_with_the_remainder_last() {
        let hits = volley(100, 3);
        assert_eq!(hits.len(), 5);
        assert_eq!(hits.iter().map(|h| h.1).sum::<u32>(), 100);
        assert_eq!(hits[0], (0., 20));
        assert!((hits[4].0 - 0.6).abs() < 1e-6);
        let uneven = volley(10, 0);
        assert_eq!(uneven.iter().map(|h| h.1).collect::<Vec<_>>(), vec![5, 5]);
        let tiny = volley(1, 2);
        assert_eq!(tiny.iter().map(|h| h.1).sum::<u32>(), 1);
        assert_eq!(tiny.last().unwrap().1, 1);
        assert_eq!(volley(0, 40).len(), 32);
    }
    #[test]
    fn playback_zero_and_flagged_records_have_no_presentation() {
        let record = |playback: u32, flags: u8, action: u32| {
            let mut raw = vec![0_u8; 1584];
            raw[140..144].copy_from_slice(&playback.to_le_bytes());
            raw[144..148].copy_from_slice(&action.to_le_bytes());
            raw[75] = flags;
            sandbox_data::magic::Definition {
                identity: 1,
                level: 3,
                name: "Synthetic".into(),
                raw,
            }
        };
        assert!(shows_presentation(&record(1, 0, 903)));
        assert!(shows_presentation(&record(3, 0x0f, 401)));
        assert!(!shows_presentation(&record(0, 0, 903)));
        assert!(!shows_presentation(&record(1, 0x10, 630)));
        // RapidFire numbers use the split schedule; ordinary spells show at once.
        let mut scene = Scene::default();
        let mut catalog = sandbox_data::magic::Catalog {
            records: Default::default(),
        };
        catalog.records.insert((8000, 3), record(1, 0, 800));
        catalog.records.insert((1150, 3), record(2, 0, 903));
        scene.magic = Some(std::sync::Arc::new(catalog));
        let spell = |skill| sandbox_net::combat::SpellEffect {
            source_position: None,
            actor: 1,
            position: [0, 0],
            skill,
            level: 3,
            targets: vec![(7, 100, 0), (8, 40, 0)],
            raw: Vec::new(),
        };
        let rapid = scene.spell_numbers(&spell(8000));
        assert_eq!(rapid.len(), 5);
        assert!(rapid.iter().all(|n| n.0 == 7));
        assert_eq!(
            scene.spell_numbers(&spell(1150)),
            vec![(7, 100, 0.), (8, 40, 0.)]
        );
        // Unknown skills fall back to the plain list.
        assert_eq!(scene.spell_numbers(&spell(9)).len(), 2);
    }
    #[test]
    fn the_active_xp_indicator_is_a_screen_anchored_looping_effect_with_a_steady_clock() {
        let mut scene = Scene {
            local_identity: 42,
            ..Default::default()
        };
        assert!(scene.visuals().is_empty());
        let t0 = Instant::now();
        scene.set_xp_fire(Some(20_000), t0);
        let first = scene.visuals();
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].name, crate::xp_timer::FIRE_EFFECT);
        assert_eq!(first[0].xp_fire, Some(20_000));
        assert!(first[0].looping && first[0].visible && first[0].fixed_position.is_none());
        assert_eq!(first[0].actor, 42);
        // Draining moves it but never restarts the effect's animation clock.
        scene.set_xp_fire(Some(12_000), t0 + std::time::Duration::from_secs(8));
        let later = scene.visuals();
        assert_eq!(later[0].xp_fire, Some(12_000));
        assert_eq!(later[0].started, first[0].started);
        // Turning it off removes it; turning it on again starts a fresh clock.
        scene.set_xp_fire(None, t0 + std::time::Duration::from_secs(9));
        assert!(scene.visuals().is_empty());
        let again = t0 + std::time::Duration::from_secs(10);
        scene.set_xp_fire(Some(20_000), again);
        assert_eq!(scene.visuals()[0].started, again);
        // It never leaks into the status-effect or spell visuals.
        assert_eq!(scene.visuals().len(), 1);
    }
    #[test]
    fn the_intone_effect_plays_for_the_local_hero_when_the_cast_is_sent() {
        let record = |intone: &[u8]| {
            let mut raw = vec![0_u8; 1584];
            raw[140..144].copy_from_slice(&1_u32.to_le_bytes());
            raw[468..468 + intone.len()].copy_from_slice(intone);
            sandbox_data::magic::Definition {
                identity: 1045,
                level: 3,
                name: "Synthetic".into(),
                raw,
            }
        };
        let mut scene = Scene {
            local_identity: 42,
            ..Default::default()
        };
        let mut catalog = sandbox_data::magic::Catalog {
            records: Default::default(),
        };
        catalog.records.insert((1045, 3), record(b"Intone-1"));
        catalog.records.insert((1046, 0), record(b"NULL"));
        scene.magic = Some(std::sync::Arc::new(catalog));
        let cue = |actor, skill, level| {
            (
                1,
                Instant::now(),
                sandbox_net::combat::Event::CastStarted {
                    actor,
                    skill,
                    level,
                },
            )
        };
        scene.events.push(cue(42, 1045, 3));
        let visuals = scene.visuals();
        assert_eq!(visuals.len(), 1);
        assert_eq!(visuals[0].name, "Intone-1");
        assert_eq!(visuals[0].actor, 42);
        assert!(!visuals[0].looping && visuals[0].visible);
        // Another caster, an unknown record, a NULL name: nothing is shown.
        for event in [cue(43, 1045, 3), cue(42, 9999, 0), cue(42, 1046, 0)] {
            scene.events = vec![event];
            assert!(scene.visuals().is_empty());
        }
        // The cue is not tied to the spell's playback type or flags.
        let mut flagged = record(b"Intone-1");
        flagged.raw[140..144].copy_from_slice(&0_u32.to_le_bytes());
        flagged.raw[75] = 0x10;
        let mut catalog = sandbox_data::magic::Catalog {
            records: Default::default(),
        };
        catalog.records.insert((1045, 3), flagged);
        scene.magic = Some(std::sync::Arc::new(catalog));
        scene.events = vec![cue(42, 1045, 3)];
        assert_eq!(scene.visuals().len(), 1);
    }
    #[test]
    fn projectile_spells_fly_from_the_caster_and_hide_after_arrival() {
        let definition = |playback: u32| {
            let mut raw = vec![0_u8; 1584];
            raw[140..144].copy_from_slice(&playback.to_le_bytes());
            raw[1508..1515].copy_from_slice(b"huojian");
            sandbox_data::magic::Definition {
                identity: 10100,
                level: 0,
                name: "Arrow".into(),
                raw,
            }
        };
        let spell = sandbox_net::combat::SpellEffect {
            source_position: Some([10, 10]),
            actor: 42,
            position: [20, 10],
            skill: 10100,
            level: 0,
            targets: vec![(7, 5, 0)],
            raw: Vec::new(),
        };
        let scene = Scene::default();
        let now = Instant::now();
        // Only playback 2 records produce a missile.
        assert!(
            scene
                .projectile_visuals(&spell, now, &definition(1))
                .is_empty()
        );
        let flying = scene.projectile_visuals(&spell, now, &definition(2));
        assert_eq!(flying.len(), 1);
        let visual = &flying[0];
        assert_eq!(visual.name, "huojian");
        assert!(visual.looping && visual.visible);
        assert_eq!(visual.fixed_position, Some([10., 10.]));
        // At launch the missile sits 50 px above the caster's ground point.
        assert!(visual.offset[1] < 0. && visual.offset[1] >= -50.);
        // Well after arrival it is hidden but still reported so its asset loads.
        let landed = scene.projectile_visuals(
            &spell,
            now - std::time::Duration::from_secs(30),
            &definition(2),
        );
        assert_eq!(landed.len(), 1);
        assert!(!landed[0].visible);
        // The same path gives the effect-time the hit delay uses.
        let (_, _, distance) = scene.flight(&spell, &definition(2)).unwrap();
        assert!(crate::projectile::arrival(distance) > 0.);
        // A caster with no known position cannot be placed: no missile, no panic.
        let unknown = sandbox_net::combat::SpellEffect {
            source_position: None,
            ..spell
        };
        assert!(
            scene
                .projectile_visuals(&unknown, now, &definition(2))
                .is_empty()
        );
    }
    #[test]
    fn fall_direction_follows_the_native_front_side_and_back_rule() {
        // Victim faces 0 and is struck while the attacker-to-victim direction is...
        assert_eq!(death_direction(0, 0), 2);
        assert_eq!(death_direction(1, 0), 2);
        assert_eq!(death_direction(7, 0), 2);
        assert_eq!(death_direction(2, 0), 3);
        assert_eq!(death_direction(6, 0), 4);
        assert_eq!(death_direction(3, 0), 1);
        assert_eq!(death_direction(4, 0), 1);
        assert_eq!(death_direction(5, 0), 1);
        // The rule depends only on the relative direction.
        assert_eq!(death_direction(5, 3), 3);
        assert_eq!(death_direction(1, 3), 4);
        assert_eq!(death_direction(0, 4), 1);
    }
    fn interaction(
        attacker: u32,
        victim: u32,
        kind: u16,
        value: u32,
    ) -> sandbox_net::combat::Interaction {
        sandbox_net::combat::Interaction {
            timestamp: 0,
            actor: attacker,
            target: victim,
            position: [0, 0],
            kind,
            value,
            extra: 0,
            raw: Vec::new(),
        }
    }
    fn event_at(
        sequence: u64,
        interaction: sandbox_net::combat::Interaction,
    ) -> (u64, Instant, sandbox_net::combat::Event) {
        (
            sequence,
            Instant::now(),
            sandbox_net::combat::Event::Interaction(interaction),
        )
    }
    #[test]
    fn kills_fix_their_fall_clips_from_the_positions_known_at_receipt() {
        let mut scene = Scene {
            local_identity: 42,
            ..Default::default()
        };
        let none = |_: [i32; 2]| true;
        // The hero is killed by an attacker whose position is unknown: default clips.
        scene
            .events
            .push(event_at(1, interaction(400001, 42, 14, 0)));
        scene.intake_deaths([10., 10.], 0, &none);
        assert_eq!(
            scene.death_actions(42),
            Fall::plain(Action::Dead, Action::Corpse)
        );
        // Unknown victims stay on the ordinary fall.
        assert_eq!(
            scene.death_actions(7),
            Fall::plain(Action::Dead, Action::Corpse)
        );
        for (direction, air, landed) in [
            (2, Action::DeadFront, Action::CorpseFront),
            (3, Action::DeadLeft, Action::CorpseLeft),
            (4, Action::DeadRight, Action::CorpseRight),
        ] {
            scene.deaths.insert(
                42,
                Death {
                    direction,
                    flight: None,
                    delay_ms: 200,
                },
            );
            assert_eq!(scene.death_actions(42), Fall::plain(air, landed));
        }
        // Later hero movement does not change a fixed result.
        scene.intake_deaths([99., 99.], 5, &none);
        assert_eq!(scene.death_actions(42).air, Action::DeadRight);
        // A session reset (sequence numbers restart) forgets old results.
        scene.events = vec![event_at(1, interaction(400001, 43, 14, 0))];
        scene.deaths_seen = 5;
        scene.intake_deaths([10., 10.], 0, &none);
        assert!(!scene.deaths.contains_key(&42));
    }
    fn delay_table() -> std::sync::Arc<sandbox_data::action_delay::Table> {
        let entry = |key: u64, die: u32| {
            format!("[{key}]\nWoundDelay=50\nBlockDelay=50\nDieDelay={die}\n\n")
        };
        let text = [
            entry(11_000_401, 300),
            entry(31_500_401, 350),
            entry(11_611_401, 330),
        ]
        .concat();
        std::sync::Arc::new(sandbox_data::action_delay::Table::parse(text.as_bytes()).unwrap())
    }
    #[test]
    fn creature_deaths_wait_for_the_attackers_die_delay_or_the_native_fallback() {
        let mut scene = Scene {
            local_identity: 42,
            action_delay: Some(delay_table()),
            hero_attacker: Attacker {
                lookface: 1001,
                right: 0,
                left: 0,
            },
            ..Default::default()
        };
        let at = |x: f32, y: f32| Some(([x, y], 0_u8));
        // Unarmed, body digit 1, adjacent: a record exists.
        assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 300);
        // Distance 2 has no record in this table: the native 200 ms fallback.
        assert_eq!(scene.die_delay(42, at(10., 10.), at(12., 10.)), 200);
        // The distance is Chebyshev: a diagonal neighbour is distance 1.
        assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 11.)), 300);
        // A bow (class 500) reaches distance 3.
        scene.hero_attacker.right = 500_003;
        assert_eq!(scene.die_delay(42, at(10., 10.), at(13., 10.)), 350);
        assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
        // Two weapons use the two-weapon record; a shield or arrows in the left hand do not.
        scene.hero_attacker = Attacker {
            lookface: 1001,
            right: 420_239,
            left: 480_239,
        };
        assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 330);
        scene.hero_attacker.left = 900_109;
        assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
        // Only bodies 1..4 appear natively; another digit has no record.
        scene.hero_attacker = Attacker {
            lookface: 1009,
            ..Default::default()
        };
        assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
        // Unknown positions, an unknown attacker or no table: the fallback.
        scene.hero_attacker.lookface = 1001;
        assert_eq!(scene.die_delay(42, None, at(11., 10.)), 200);
        assert_eq!(scene.die_delay(7, at(10., 10.), at(11., 10.)), 200);
        scene.action_delay = None;
        assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
    }
    #[test]
    fn a_spell_is_not_a_swing_and_player_victims_fall_at_once() {
        let mut scene = Scene {
            local_identity: 42,
            action_delay: Some(delay_table()),
            hero_attacker: Attacker {
                lookface: 1001,
                ..Default::default()
            },
            ..Default::default()
        };
        let at = |x: f32| Some(([x, 10.], 0_u8));
        scene.events.push((
            1,
            Instant::now(),
            sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
                source_position: None,
                actor: 42,
                position: [0, 0],
                skill: 1000,
                level: 0,
                targets: Vec::new(),
                raw: Vec::new(),
            }),
        ));
        // The latest action is a cast: no swing record applies.
        assert_eq!(scene.die_delay(42, at(10.), at(11.)), 200);
        // A later melee hit makes it a swing again.
        scene
            .events
            .push(event_at(2, interaction(42, 400_001, 2, 5)));
        assert_eq!(scene.die_delay(42, at(10.), at(11.)), 300);
        // A kill of a player (id >= 1,000,000) carries no delay at all.
        let mut scene = Scene {
            local_identity: 1_000_042,
            ..Default::default()
        };
        scene
            .events
            .push(event_at(1, interaction(400_001, 1_000_042, 14, 0)));
        scene.intake_deaths([10., 10.], 0, &|_| true);
        assert_eq!(scene.death_actions(1_000_042).delay, 0.);
    }
    #[test]
    fn the_last_damaging_hit_on_a_creature_is_remembered_in_order() {
        let mut scene = Scene {
            local_identity: 42,
            ..Default::default()
        };
        let none = |_: [i32; 2]| true;
        scene
            .events
            .push(event_at(1, interaction(42, 400001, 2, 30)));
        scene
            .events
            .push(event_at(2, interaction(42, 400001, 2, 0)));
        scene
            .events
            .push(event_at(3, interaction(42, 400001, 2, 55)));
        // Hits on the hero, and kinds other than 2, are not creature damage.
        scene
            .events
            .push(event_at(4, interaction(400009, 42, 2, 99)));
        scene
            .events
            .push(event_at(5, interaction(42, 400002, 25, 77)));
        scene.intake_deaths([0., 0.], 0, &none);
        assert_eq!(scene.last_damage.get(&400001), Some(&55));
        assert!(!scene.last_damage.contains_key(&42));
        assert!(!scene.last_damage.contains_key(&400002));
    }
    #[test]
    fn severity_follows_the_native_thresholds_and_exclusions() {
        let t = |damage, life, roll| death_type(450_000, damage, life, false, 0, roll);
        assert_eq!(t(0, 100, 0), 1);
        assert_eq!(t(29, 100, 0), 1);
        // 30..70 percent: a 30% chance of 2.
        assert_eq!((t(30, 100, 29), t(30, 100, 30)), (2, 1));
        assert_eq!((t(69, 100, 0), t(69, 100, 99)), (2, 1));
        // 70..100 percent: a 50% chance of 2.
        assert_eq!((t(70, 100, 49), t(70, 100, 50)), (2, 1));
        assert_eq!((t(99, 100, 0), t(99, 100, 99)), (2, 1));
        // 100..200 -> 2, 200..400 -> 3, 400+ -> 4, whatever the roll.
        assert_eq!((t(100, 100, 99), t(199, 100, 99)), (2, 2));
        assert_eq!((t(200, 100, 0), t(399, 100, 0)), (3, 3));
        assert_eq!((t(400, 100, 0), t(10_000, 100, 0)), (4, 4));
        // Percent uses integer division by the maximum life.
        assert_eq!((t(1, 3, 29), t(1, 3, 99)), (2, 1));
        // A value word of 2 forces 2; flagged or non-creature victims stay plain.
        assert_eq!(death_type(450_000, 0, 100, false, 2, 0), 2);
        assert_eq!(death_type(450_000, 500, 100, true, 0, 0), 1);
        assert_eq!(death_type(450_000, 500, 100, true, 2, 0), 1);
        for victim in [400_000, 500_000, 600_000, 1_000_050] {
            assert_eq!(death_type(victim, 500, 100, false, 2, 0), 1, "{victim}");
        }
        // A zero maximum divides by one, like the native guard.
        assert_eq!(death_type(450_000, 1, 0, false, 0, 0), 2);
        assert_eq!(death_type(450_000, 4, 0, false, 0, 0), 4);
    }
    #[test]
    fn flights_travel_along_the_native_heading_and_stop_before_walls() {
        let open = |_: [i32; 2]| true;
        // Direction 1 (attacker in front) throws the body backwards: facing 0 -> heading 4.
        let p = plan_flight(4, 1, 0, [20, 20], &open).unwrap();
        assert_eq!(p.air, Action::FlightAir(Flight::Back));
        assert_eq!(p.landed, Action::FlightLanded(Flight::Back));
        assert_eq!((p.from, p.to), ([20, 20], [20, 12]));
        // Direction 2 flies along the facing, 3 and 4 sideways.
        assert_eq!(
            plan_flight(2, 2, 6, [20, 20], &open).unwrap().to,
            [24, 20],
            "facing 6 steps +x for four cells"
        );
        assert_eq!(
            plan_flight(2, 3, 0, [20, 20], &open).unwrap().air,
            Action::FlightAir(Flight::Left)
        );
        assert_eq!(
            plan_flight(3, 4, 0, [20, 20], &open).unwrap().air,
            Action::FlightAir(Flight::Right)
        );
        // The kind chooses 4/6/8 cells: kind 3 along facing 6.
        assert_eq!(plan_flight(3, 2, 6, [20, 20], &open).unwrap().to, [26, 20]);
        // A wall at the third cell leaves two cells, and a back-thrown body stopped
        // within half its range (counter <= 4) uses the short clip (370).
        let third = |p: [i32; 2]| p[1] != 17;
        let short = plan_flight(4, 1, 0, [20, 20], &third).unwrap();
        assert_eq!(short.to, [20, 18]);
        assert_eq!(short.air, Action::FlightAir(Flight::Short));
        assert_eq!(short.landed, Action::FlightLanded(Flight::Short));
        // A wall at the sixth cell is beyond half the range: the normal clip, five cells.
        let sixth = |p: [i32; 2]| p[1] != 14;
        let far = plan_flight(4, 1, 0, [20, 20], &sixth).unwrap();
        assert_eq!(far.to, [20, 15]);
        assert_eq!(far.air, Action::FlightAir(Flight::Back));
        // A wall at once leaves the body in place with the short clip.
        let adjacent = |p: [i32; 2]| p[1] != 19;
        let none = plan_flight(4, 1, 0, [20, 20], &adjacent).unwrap();
        assert_eq!(
            (none.to, none.air),
            ([20, 20], Action::FlightAir(Flight::Short))
        );
        // Only the back-thrown clip shortens; sideways and forward keep theirs.
        let side = plan_flight(4, 4, 0, [20, 20], &|p| p[0] != 15).unwrap();
        assert_eq!(side.air, Action::FlightAir(Flight::Right));
        // Ordinary severity and an unknown fall direction have no flight.
        assert!(plan_flight(1, 1, 0, [20, 20], &open).is_none());
        assert!(plan_flight(2, 0, 0, [20, 20], &open).is_none());
        // Map edges stop the body; a path that would leave the coordinate range is dropped.
        let inside = |p: [i32; 2]| p[0] >= 0 && p[1] >= 0;
        assert_eq!(plan_flight(4, 2, 4, [2, 2], &inside).unwrap().to, [2, 0]);
        assert!(plan_flight(4, 2, 4, [2, 2], &open).is_none());
    }
    #[test]
    fn a_thrown_body_slides_over_the_flight_clip_and_then_stays() {
        let plan = FlightPlan {
            air: Action::FlightAir(Flight::Back),
            landed: Action::FlightLanded(Flight::Back),
            from: [20, 20],
            to: [20, 12],
        };
        let mut scene = Scene::default();
        scene.deaths.insert(
            7,
            Death {
                direction: 1,
                flight: Some(plan),
                delay_ms: 200,
            },
        );
        let fall = scene.death_actions(7);
        assert_eq!(fall.air, plan.air);
        assert_eq!(fall.landed, plan.landed);
        assert_eq!(fall.travel, Some(([20., 20.], [20., 12.])));
        // Without a plan nothing travels.
        scene.deaths.insert(
            8,
            Death {
                direction: 3,
                flight: None,
                delay_ms: 200,
            },
        );
        assert_eq!(scene.death_actions(8).travel, None);
    }
    fn hit_event(
        sequence: u64,
        target: u32,
        value: u32,
    ) -> (u64, Instant, sandbox_net::combat::Event) {
        (
            sequence,
            Instant::now(),
            sandbox_net::combat::Event::Interaction(sandbox_net::combat::Interaction {
                timestamp: 0,
                actor: 9,
                target,
                position: [0, 0],
                kind: 2,
                value,
                extra: 0,
                raw: Vec::new(),
            }),
        )
    }
    #[test]
    fn a_hit_received_mid_step_is_dropped_for_good() {
        let mut scene = Scene {
            local_identity: 42,
            ..Default::default()
        };
        // Received while the hero is stepping: never shown, even once the step ends.
        scene.events.push(hit_event(1, 42, 10));
        scene.intake_with(|_| Action::RunRight);
        assert!(scene.suppressed.contains(&1));
        scene.intake_with(|_| Action::Idle);
        assert!(
            scene.suppressed.contains(&1),
            "later idle must not revive it"
        );
        // Received while idle: shown.
        scene.events.push(hit_event(2, 42, 10));
        scene.intake_with(|_| Action::Idle);
        assert!(!scene.suppressed.contains(&2));
        // Hits on other targets are not evaluated against the hero.
        scene.events.push(hit_event(3, 7, 10));
        scene.intake_with(|_| Action::Jump);
        assert!(!scene.suppressed.contains(&3));
    }
    #[test]
    fn a_hit_received_during_a_hit_or_swing_is_dropped_and_sequence_reset_recovers() {
        let mut scene = Scene {
            local_identity: 42,
            ..Default::default()
        };
        scene.events.push(hit_event(5, 42, 0));
        scene.intake_with(|_| Action::Attack);
        assert!(scene.suppressed.contains(&5));
        scene.events.push(hit_event(6, 42, 3));
        scene.intake_with(|_| Action::Hit);
        assert!(scene.suppressed.contains(&6));
        // A new session restarts sequence numbers; old suppressions are discarded.
        scene.events = vec![hit_event(1, 42, 3)];
        scene.intake_with(|_| Action::Idle);
        assert!(scene.suppressed.is_empty());
    }
    #[test]
    fn persistent_effect_keeps_its_clock_until_received_status_clears() {
        let mut scene = Scene {
            status_catalog: Some(std::sync::Arc::new(
                sandbox_data::status_effect::Catalog::parse(
                    b"00800000 Tornado NULL\n00040000 SuperSoldier NULL\n",
                )
                .unwrap(),
            )),
            ..Default::default()
        };
        scene.sync_status(42, 0x800000);
        let started = scene.visuals()[0].started;
        scene.sync_status(42, 0x800000 | 0x40);
        let visual = &scene.visuals()[0];
        assert_eq!(visual.started, started);
        assert_eq!(visual.name, "Tornado");
        assert!(visual.looping);
        assert!(visual.fixed_position.is_none());
        assert_eq!(visual.rotation, 0.);
        scene.sync_status(42, 0);
        assert!(scene.visuals().is_empty());
        scene.sync_status(43, 0x40000);
        assert_eq!(scene.visuals()[0].actor, 43);
    }
}
