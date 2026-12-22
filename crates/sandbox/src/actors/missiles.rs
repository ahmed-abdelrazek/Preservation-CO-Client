//! Native 0x492b93 steers from the last stored point on every flight tick.
use super::*;
use crate::projectile::{FRAME_MS, TARGET_HEIGHT, screen_delta, step};

pub(super) struct Track {
    pub source: [f32; 2],
    pub offset: [f32; 2],
    pub heading: f32,
    frame: u32,
    pub landed: Option<f32>,
    pub lost: bool,
    target: [f32; 2],
}

impl Track {
    fn new(source: [f32; 2], target: [f32; 2]) -> Self {
        Self {
            source,
            target,
            offset: [0.; 2],
            heading: 0.,
            frame: 0,
            landed: None,
            lost: false,
        }
    }
    pub(super) fn draw_offset(&self, elapsed: std::time::Duration) -> [f32; 2] {
        let t = (elapsed.as_secs_f32() * 1000. / FRAME_MS as f32 - self.frame as f32).clamp(0., 1.);
        let goal = screen_delta(self.source, self.target);
        let x = goal[0] - self.offset[0];
        let y = goal[1] - self.offset[1];
        let f = (step(self.frame + 1) / x.hypot(y).max(0.001)).min(1.) * t;
        [
            self.offset[0] + x * f,
            self.offset[1] + y * f - TARGET_HEIGHT,
        ]
    }
    fn advance(&mut self, elapsed: std::time::Duration, target: Option<[f32; 2]>) {
        if self.landed.is_some() || self.lost {
            return;
        }
        let Some(tile) = target else {
            self.lost = true;
            return;
        };
        self.target = tile;
        let goal = screen_delta(self.source, tile);
        let x = goal[0] - self.offset[0];
        let y = goal[1] - self.offset[1];
        let distance = x.hypot(y);
        self.heading = crate::projectile::rotation([x, y]);
        let frame = (elapsed.as_millis() / u128::from(FRAME_MS)).min(300) as u32;
        let mut travel = 0.;
        while self.frame < frame {
            self.frame += 1;
            travel += step(self.frame);
            if travel >= distance || self.frame == 300 {
                self.landed = Some((self.frame * FRAME_MS) as f32 * 0.001);
                self.offset = goal;
                return;
            }
        }
        if distance > 0. {
            self.offset[0] += x * travel / distance;
            self.offset[1] += y * travel / distance;
        }
    }
}

impl Scene {
    // Pair only the most recent local write to this target. A second result
    // with no intervening write is a server repeat and needs its own flight.
    fn pending_arrow_delay(&self, index: usize, target: u32) -> Option<f32> {
        use sandbox_net::combat::Event;
        let received = self.events[index].1;
        let (id, at, Event::AttackStarted(_)) =
            Event::previous_bow(self.events[..index].iter(), self.local_identity, target)?
        else {
            return None;
        };
        let shot = self.bow_shots.get(&(*id, *at))?.first()?;
        Some((shot.impact - received.saturating_duration_since(*at).as_secs_f32()).max(0.))
    }

    // The bow command snapshots each role separately. Scatter's 1105 position
    // is the aim point, never a substitute for a missing target.
    fn snapshot_arrows(&mut self, hero: [f32; 2]) {
        use sandbox_net::combat::{Event, SpellEffect};
        let live = |key: &(u64, Instant)| self.events.iter().any(|e| (e.0, e.1) == *key);
        self.bow_casts.retain(|key, _| live(key));
        self.bow_shots.retain(|key, _| live(key));
        let tile = |id| {
            if id == 0 {
                None
            } else if id == self.local_identity {
                Some(hero)
            } else {
                self.records
                    .get(&id)
                    .map(|a| a.position)
                    .or_else(|| self.siege_tiles.get(&id).copied())
                    .map(|pos| pos.map(f32::from))
            }
        };
        for (i, (seq, start, event)) in self.events.iter().enumerate() {
            let key = (*seq, *start);
            if self.bow_casts.contains_key(&key) {
                continue;
            }
            let actor = match event {
                Event::AttackStarted(p) if p.kind == 25 && p.actor == self.local_identity => {
                    p.actor
                }
                Event::Interaction(p) if p.kind == 25 => p.actor,
                Event::Spell(p) if self.bow_swing(p) => p.actor,
                _ => continue,
            };
            let gear = if actor == self.local_identity {
                Some((self.hero_attacker.right, self.hero_attacker.left))
            } else {
                self.records
                    .get(&actor)
                    .map(|a| (a.spawn.equipment[3], a.spawn.equipment[4]))
            };
            let lift = self.bow_lift(actor, *start);
            self.bow_casts.insert(key, BowCast { gear, lift });
            let mut shots = Vec::new();
            let source = match event {
                Event::Spell(p) => p
                    .source_position
                    .map(|pos| pos.map(f32::from))
                    .or_else(|| tile(actor)),
                _ => tile(actor),
            };
            let mut add = |target, previous: Option<f32>| {
                if target == 0 || target == actor {
                    return;
                }
                let flight = if previous.is_some() {
                    None
                } else {
                    source
                        .zip(tile(target))
                        .and_then(|(from, to)| ArrowFlight::between(from, to))
                        .map(|flight| flight.with_height(lift))
                };
                let impact = previous.unwrap_or_else(|| {
                    flight
                        .as_ref()
                        .map_or(ArrowFlight::LAUNCH, ArrowFlight::impact)
                });
                shots.push(BowShot {
                    target,
                    flight,
                    impact,
                });
            };
            match event {
                Event::Spell(p) => {
                    if self
                        .magic
                        .as_ref()
                        .and_then(|m| m.records.get(&(p.skill.into(), p.level.into())))
                        .is_some_and(|d| d.number(144) == 800)
                    {
                        continue;
                    }
                    for &(target, _, _) in p.targets.iter().take(SpellEffect::MAX_TARGETS) {
                        add(target, None);
                    }
                }
                Event::AttackStarted(p) => add(p.target, None),
                Event::Interaction(p) if actor == self.local_identity => {
                    add(p.target, self.pending_arrow_delay(i, p.target));
                }
                Event::Interaction(p) => add(p.target, None),
                _ => unreachable!(),
            }
            self.bow_shots.insert(key, shots);
        }
    }

    pub(crate) fn arrow_delay(&self, key: (u64, Instant), target: u32) -> f32 {
        self.bow_shots
            .get(&key)
            .and_then(|shots| shots.iter().find(|s| s.target == target))
            .map_or(ArrowFlight::LAUNCH, |s| s.impact)
    }

    pub(super) fn steer(&mut self, hero: [f32; 2], now: Instant) {
        self.snapshot_arrows(hero);
        if !self.missiles.is_empty() {
            self.missiles
                .retain(|key, _| self.events.iter().any(|e| (e.0, e.1) == *key));
        }
        let Some(magic) = self.magic.as_ref() else {
            return;
        };
        for (seq, start, event) in &self.events {
            let sandbox_net::combat::Event::Spell(p) = event else {
                continue;
            };
            let key = (*seq, *start);
            if self
                .missiles
                .get(&key)
                .is_some_and(|m| m.landed.is_some() || m.lost)
            {
                continue;
            }
            let Some(d) = magic.records.get(&(p.skill.into(), p.level.into())) else {
                continue;
            };
            if d.playback() != 2 || !shows_presentation(d) {
                continue;
            }
            let location = |id| {
                if id == self.local_identity {
                    Some(hero)
                } else {
                    self.records
                        .get(&id)
                        .map(|a| {
                            self.model(a).map_or_else(
                                || a.position.map(f32::from),
                                |model| pose(a, model, now, self.death_actions(id)).position,
                            )
                        })
                        .or_else(|| self.siege_tiles.get(&id).map(|tile| tile.map(f32::from)))
                }
            };
            let target = p.targets.first().and_then(|t| location(t.0));
            let source = p
                .source_position
                .map(|a| a.map(f32::from))
                .or_else(|| location(p.actor));
            let track = match self.missiles.entry(key) {
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let Some(source) = source else { continue };
                    if d.projectile().is_none() {
                        continue;
                    }
                    entry.insert(Track::new(
                        source,
                        target.unwrap_or(p.position.map(f32::from)),
                    ))
                }
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            };
            track.advance(now.saturating_duration_since(*start), target);
        }
    }
    pub fn missile_pending(&self, key: (u64, Instant)) -> bool {
        self.missiles
            .get(&key)
            .is_some_and(|m| !m.lost && m.landed.is_none())
    }
    pub fn missile_delay(&self, key: (u64, Instant)) -> Option<f32> {
        self.missiles.get(&key).and_then(|m| m.landed)
    }
    pub fn tracked_missile(&self, key: (u64, Instant)) -> bool {
        self.missiles.contains_key(&key)
    }
}

#[test]
fn remote_cast_follows_local_player_and_resolves_each_target_once() {
    use std::time::Duration;
    let mut raw = vec![0; 1584];
    raw[140] = 2;
    raw[1508..1512].copy_from_slice(b"bolt");
    let d = sandbox_data::magic::Definition {
        identity: 1160,
        level: 3,
        name: "Bolt".into(),
        raw,
    };
    let catalog = sandbox_data::magic::Catalog {
        records: [((1160, 3), d)].into(),
    };
    let mut scene = Scene {
        local_identity: 7,
        magic: Some(std::sync::Arc::new(catalog)),
        ..Default::default()
    };
    let p = sandbox_net::combat::SpellEffect {
        source_position: Some([10, 10]),
        actor: 1,
        position: [0, 0],
        skill: 1160,
        level: 3,
        targets: vec![(7, 100, 0), (8, 40, 0)],
        raw: vec![],
    };
    let start = Instant::now();
    let key = (42, start);
    scene
        .events
        .push((42, start, sandbox_net::combat::Event::Spell(p.clone())));
    scene.steer([20., 10.], start + Duration::from_millis(99));
    assert!(scene.spell_numbers(key, &p).is_empty());
    assert!(scene.visuals()[0].visible);
    scene.steer([10., 20.], start + Duration::from_secs(1));
    let delay = scene.missile_delay(key).unwrap();
    assert!(delay > 0. && delay < 1.);
    assert_eq!(
        scene.spell_numbers(key, &p),
        vec![(7, 100, delay), (8, 40, delay)]
    );
    scene.steer([200., 200.], start + Duration::from_secs(2));
    assert!(!scene.visuals()[0].visible);
    assert_eq!(scene.missile_delay(key), Some(delay));
    scene.missiles.get_mut(&key).unwrap().landed = Some(3.5);
    let mut shown = Vec::new();
    for elapsed in [3.25, 3.59, 3.6, 5.06] {
        scene.visible_numbers(key, &p, elapsed, &mut shown);
    }
    assert_eq!(shown, [(7, 100, 0., None), (8, 40, 0., None)]);
    shown.clear();
    scene.visible_numbers(key, &p, 4.85, &mut shown);
    assert_eq!(shown, [(7, 100, 1.25, None), (8, 40, 1.25, None)]);
    scene.events.clear();
    scene.steer([10., 10.], start + Duration::from_secs(3));
    assert!(scene.missiles.is_empty());

    // A siege structure has a tile, but no actor model.
    scene.siege_tiles.insert(42, [14, 10]);
    let mut siege = p;
    siege.targets = vec![(42, 28, 0)];
    siege.actor = scene.local_identity;
    let magic = &scene.magic.as_ref().unwrap().records[&(1160, 3)];
    let (_, vector, distance) = scene.flight(&siege, magic).unwrap();
    assert_eq!(vector, [128., 114.]);
    let fallback = scene.projectile_visuals(43, &siege, start, magic);
    assert_eq!(fallback[0].rotation, crate::projectile::rotation(vector));
    scene
        .events
        .push((43, start, sandbox_net::combat::Event::Spell(siege.clone())));
    scene.steer([1., 1.], start);
    assert_eq!(scene.missiles[&(43, start)].heading, fallback[0].rotation);
    scene.steer([1., 1.], start + Duration::from_secs(1));
    let dir = crate::motion_math::direction_towards([10., 10.], [14., 10.]);
    assert_eq!(
        scene.spell_target_facing([10., 10.], 1.),
        -(f32::from(dir) + 1.) * std::f32::consts::FRAC_PI_4
    );
    let delay = scene.missile_delay((43, start)).unwrap();
    assert!((delay - crate::projectile::arrival(distance)).abs() < 0.001);
    assert_eq!(scene.spell_numbers((43, start), &siege), [(42, 28, delay)]);
    scene
        .events
        .push((44, start, sandbox_net::combat::Event::Spell(siege)));
    scene.steer([1., 1.], start);
    scene.siege_tiles.clear();
    assert_eq!(scene.spell_target_facing([10., 10.], 1.), 1.);
    scene.steer([1., 1.], start + Duration::from_secs(1));
    assert!(scene.missiles[&(44, start)].lost);
    assert_eq!(scene.missile_delay((44, start)), None);
}
#[test]
fn area_hit_reaches_the_last_native_target() {
    let mut raw = vec![0; 1584];
    raw[140] = 1;
    raw[1120..1123].copy_from_slice(b"hit");
    let record = sandbox_data::magic::Definition {
        identity: 1000,
        level: 0,
        name: "Area".into(),
        raw,
    };
    let mut scene = Scene {
        magic: Some(std::sync::Arc::new(sandbox_data::magic::Catalog {
            records: [((1000, 0), record)].into(),
        })),
        ..Default::default()
    };
    let p = sandbox_net::combat::SpellEffect {
        actor: 100,
        position: [10, 10],
        source_position: None,
        skill: 1000,
        level: 0,
        targets: (1..=82).map(|id| (id, 10, 0)).collect(),
        raw: vec![],
    };
    let start = Instant::now();
    let numbers = scene.spell_numbers((1, start), &p);
    assert_eq!(numbers.last(), Some(&(82, 10, 0.)));
    scene
        .events
        .push((1, start, sandbox_net::combat::Event::Spell(p)));
    assert!(scene.visuals().iter().any(|v| v.actor == 82));
}
#[test]
fn final_partial_step_meets_its_impact_tick() {
    use std::time::Duration;
    let tile = [11., 10.];
    let mut shot = Track::new([10., 10.], tile);
    let distance = 32f32.hypot(16. + TARGET_HEIGHT);
    let hit = Duration::from_millis((crate::projectile::arrival(distance) * 1000.).round() as u64);
    let before = hit - Duration::from_millis(1);
    shot.advance(before, Some(tile));
    let offset = shot.draw_offset(before);
    let progress = crate::projectile::progress(distance, before.as_secs_f32()).unwrap();
    assert!(offset[0] < 32.);
    assert!((offset[0] - 32. * progress).abs() < 0.001);
    assert!(shot.landed.is_none());
    shot.advance(hit, Some(tile));
    assert!(shot.landed.is_some());
    assert_eq!(shot.draw_offset(hit), [32., 16.]);
}
#[test]
fn despawned_target_cannot_restart_a_flight() {
    let mut track = Track::new([10., 10.], [20., 20.]);
    track.advance(std::time::Duration::from_millis(33), None);
    track.advance(std::time::Duration::from_secs(1), Some([11., 11.]));
    assert!(track.lost && track.landed.is_none());
}

#[test]
fn moving_target_changes_heading_without_rewinding_or_reviving() {
    use std::time::Duration;
    let mut m = Track::new([10., 10.], [20., 10.]);
    m.advance(Duration::from_millis(99), Some([20., 10.]));
    let previous = (m.offset, m.heading);
    m.advance(Duration::from_millis(100), Some([10., 20.]));
    assert_eq!(m.offset, previous.0);
    assert_ne!(m.heading, previous.1);
    m.advance(Duration::from_millis(132), Some([10., 20.]));
    assert!(m.offset[0] < previous.0[0]);
    m.advance(Duration::from_secs(1), Some([10., 20.]));
    let arrived = m.landed.unwrap();
    m.advance(Duration::from_secs(2), Some([100., 100.]));
    assert_eq!(m.landed, Some(arrived));
    assert_eq!(m.offset, [-320., 210.]);
}
