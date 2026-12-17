use sandbox_net::combat::Event;
use std::time::Instant;

pub(super) struct Cue {
    pub due: Instant,
    pub path: String,
    pub target: Option<u32>,
    pub missile: Option<((u64, Instant), std::time::Duration)>,
}

pub(super) fn swing(event: &Event, hero: u32) -> Option<u32> {
    let attack = match event {
        Event::AttackStarted(p) if p.actor == hero => p,
        Event::Interaction(p) if p.actor != hero => p,
        _ => return None,
    };
    matches!(attack.kind, 2 | 25).then_some(attack.actor)
}

#[test]
fn swings_play_once_for_local_and_remote_attacks() {
    let packet = |actor, kind| sandbox_net::combat::Interaction {
        timestamp: 0,
        actor,
        target: 3,
        position: [0, 0],
        kind,
        value: 0,
        extra: 0,
        raw: vec![],
    };
    for kind in [2, 25] {
        assert_eq!(swing(&Event::AttackStarted(packet(1, kind)), 1), Some(1));
        assert_eq!(swing(&Event::Interaction(packet(1, kind)), 1), None);
        assert_eq!(swing(&Event::Interaction(packet(2, kind)), 1), Some(2));
    }
    assert_eq!(swing(&Event::Interaction(packet(2, 14)), 1), None);
}
use crate::actors::Scene;
use sandbox_net::combat::SpellEffect;
use std::time::Duration;
pub(super) const CAPACITY: usize = 128;

impl Cue {
    fn gain(&self, actors: &Scene, hero: u32, listener: [f32; 2]) -> Option<f32> {
        let Some(id) = self.target else {
            return Some(0.8);
        };
        if id == hero {
            return Some(0.8);
        }
        let tile = actors
            .records
            .get(&id)
            .map(|a| a.position)
            .or_else(|| actors.siege_tiles.get(&id).copied())?;
        Some(super::MovementAudio::remote_gain(
            listener,
            tile.map(f32::from),
            1.,
        ))
    }
}

fn queue(
    queue: &mut std::collections::VecDeque<Cue>,
    key: (u64, Instant),
    spell: &SpellEffect,
    actors: &Scene,
) {
    for (path, delay, offset) in actors.spell_sounds(spell) {
        let mut add = |target| {
            if queue.len() >= CAPACITY {
                queue.pop_front();
            }
            queue.push_back(Cue {
                target,
                path: path.clone(),
                due: key.1 + Duration::from_secs_f32(delay),
                missile: offset
                    .filter(|_| actors.tracked_missile(key))
                    .map(|s| (key, Duration::from_secs_f32(s))),
            });
        };
        if offset.is_some() {
            for &(id, _, _) in spell.targets.iter().take(SpellEffect::MAX_TARGETS) {
                add(Some(id));
            }
        } else {
            add(None);
        }
    }
}
impl super::MovementAudio {
    pub(super) fn queue_spell(&mut self, key: (u64, Instant), spell: &SpellEffect, actors: &Scene) {
        queue(&mut self.pending_sounds, key, spell, actors);
    }
    pub(super) fn play_spell_cues(&mut self, actors: &Scene, hero: u32, listener: [f32; 2]) {
        self.spell_voices.retain(|(voice, _)| !voice.empty());
        let mut waiting = std::collections::VecDeque::new();
        while let Some(cue) = self.pending_sounds.pop_front() {
            let due = if let Some((key, offset)) = cue.missile {
                if actors.missile_pending(key) {
                    waiting.push_back(cue);
                    continue;
                }
                let Some(delay) = actors.missile_delay(key) else {
                    continue;
                };
                key.1 + std::time::Duration::from_secs_f32(delay) + offset
            } else {
                cue.due
            };
            let now = std::time::Instant::now();
            if now < due {
                waiting.push_back(cue);
                continue;
            }
            if now.duration_since(due) > std::time::Duration::from_secs(2) {
                continue;
            }
            let Some(gain) = cue.gain(actors, hero, listener) else {
                continue;
            };
            if gain <= 0. {
                continue;
            }
            let path = cue.path;
            if let Some(clip) = actors.effect_sounds.get(&path) {
                if let Some(device) = &self.device {
                    let voice = rodio::Player::connect_new(device.mixer());
                    voice.set_volume(gain * self.volume);
                    voice.append(clip.clone());
                    if self.spell_voices.len() >= 32 {
                        self.spell_voices.pop_front();
                    }
                    self.spell_voices.push_back((voice, gain));
                }
            } else {
                waiting.push_back(Cue {
                    due,
                    path,
                    target: cue.target,
                    missile: None,
                });
            }
        }
        self.pending_sounds = waiting;
    }
}

#[test]
fn one_cast_and_independent_positional_impacts() {
    let mut raw = vec![0; 1584];
    raw[140] = 2;
    for (i, s) in [(856, b"cast"), (1184, b"slam"), (1508, b"bolt")] {
        raw[i..i + 4].copy_from_slice(s);
    }
    let d = sandbox_data::magic::Definition {
        identity: 1160,
        level: 0,
        name: "Bolt".into(),
        raw,
    };
    let mut actors = Scene::default();
    actors.magic = Some(std::sync::Arc::new(sandbox_data::magic::Catalog {
        records: [((1160, 0), d)].into(),
    }));
    actors.siege_tiles.insert(8, [15, 10]);
    let p = SpellEffect {
        actor: 1,
        skill: 1160,
        level: 0,
        position: [10, 10],
        source_position: Some([9, 9]),
        targets: vec![(7, 4, 0), (8, 9, 0)],
        raw: vec![],
    };
    let mut q = Default::default();
    queue(&mut q, (5, Instant::now()), &p, &actors);
    assert_eq!(q.len(), 3);
    assert_eq!(q[0].target, None);
    let listener = [10., 10.];
    assert!(q[1].gain(&actors, 7, listener).unwrap() > q[2].gain(&actors, 7, listener).unwrap());
    actors.siege_tiles.clear();
    assert!(q[2].gain(&actors, 7, listener).is_none());
}
