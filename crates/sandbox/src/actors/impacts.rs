//! Melee impacts on roles other than the hero. Conquer.exe 5065 `0x4be685`
//! gives the target's command a delayed `WeaponEffect.ini` spark and clip for a
//! hit (`WoundDelay`), a miss (`BlockDelay`) or a creature kill (`DieDelay`).
//! Arrows (kind 25) and blows on the hero carry neither.
use super::*;
use sandbox_data::{action_delay::DEFAULT_MS, weapon_action::resolve_weapon_action};

const CAPACITY: usize = 64;

#[derive(Clone, Debug)]
pub struct Impact {
    pub key: (u64, Instant),
    pub target: u32,
    /// Seconds from receipt to the blow.
    pub delay: f32,
    pub effect: Option<String>,
    pub sound: Option<String>,
}

impl Scene {
    pub fn impact(&self, key: (u64, Instant)) -> Option<&Impact> {
        self.impacts.iter().find(|impact| impact.key == key)
    }
    pub(super) fn intake_impacts(&mut self, hero_position: [f32; 2]) {
        let latest = self.events.iter().map(|e| e.0).max().unwrap_or(0);
        if latest < self.impacts_seen {
            self.impacts_seen = 0;
            self.impacts.clear();
        }
        let mut fresh: Vec<Impact> = self
            .events
            .iter()
            .filter(|(sequence, _, _)| *sequence > self.impacts_seen)
            .filter_map(|(sequence, received, event)| {
                let sandbox_net::combat::Event::Interaction(p) = event else {
                    return None;
                };
                self.blow((*sequence, *received), p, hero_position)
            })
            .collect();
        fresh.sort_by_key(|impact| impact.key.0);
        self.impacts_seen = self.impacts_seen.max(latest);
        self.impacts.extend(fresh);
        while self.impacts.len() > CAPACITY {
            self.impacts.pop_front();
        }
    }
    fn blow(
        &self,
        key: (u64, Instant),
        p: &sandbox_net::combat::Interaction,
        hero_position: [f32; 2],
    ) -> Option<Impact> {
        let hero = self.local_identity;
        let wounding = match p.kind {
            2 => true,
            14 if p.target < 1_000_000 => false,
            _ => return None,
        };
        if p.target == hero {
            return None;
        }
        let place = |id: u32| {
            if id == hero {
                Some((hero_position, 0))
            } else {
                self.records
                    .get(&id)
                    .map(|a| (a.position.map(f32::from), 0))
            }
        };
        let delays = self.delays_at(key.0 + 1, p.actor, place(p.actor), place(p.target));
        let delay_ms = delays.map_or(DEFAULT_MS, |d| match (wounding, p.value) {
            (false, _) => d.die,
            (true, 0) => d.block,
            (true, _) => d.wound,
        });
        let pair = self.attacker(p.actor).and_then(|facts| {
            let body_type = if (400_001..500_000).contains(&p.target) {
                self.records
                    .get(&p.target)
                    .and_then(|a| self.model(a))?
                    .body_type
            } else {
                0
            };
            let record = self.weapon_effects.as_ref()?.get(
                resolve_weapon_action(Some(facts.right), Some(facts.left)),
                body_type,
            )?;
            Some(if wounding && p.value > 0 {
                record.hit.clone()
            } else {
                record.blocked.clone()
            })
        });
        let pair = pair.unwrap_or_default();
        Some(Impact {
            key,
            target: p.target,
            delay: delay_ms as f32 / 1000.,
            effect: pair.effect,
            sound: pair.sound,
        })
    }
    /// Spark visuals that have not yet finished.
    pub(super) fn impact_visuals(&self, result: &mut Vec<Visual>) {
        for impact in &self.impacts {
            if let Some(name) = &impact.effect
                && impact.key.1.elapsed().as_secs_f32()
                    < impact.delay + self.effects.get(name).map_or(1., |effect| effect.duration)
            {
                result.push(Visual::role(
                    impact.target,
                    impact.key.1,
                    name.clone(),
                    impact.delay,
                    false,
                ));
            }
        }
    }
    /// Every spark and clip the table can name, so the first blow is not silent.
    pub(super) fn impact_assets(&self) -> impl Iterator<Item = &sandbox_data::weapon_effect::Pair> {
        self.weapon_effects
            .iter()
            .flat_map(|catalog| catalog.records())
            .flat_map(|record| [&record.hit, &record.blocked])
    }
}

#[cfg(test)]
#[path = "../tests/impacts.rs"]
mod tests;
