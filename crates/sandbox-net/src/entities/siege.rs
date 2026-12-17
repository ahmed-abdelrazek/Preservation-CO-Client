use crate::{chase::Target, combat::Event};
impl super::Entities {
    pub(super) fn target_position(&self, target: u32, fallback: [u16; 2]) -> Option<[u16; 2]> {
        if let Some(a) = self.actors.get(&target) {
            Some(a.position)
        } else if target != 0 && target == self.local_identity && self.local_position != [0, 0] {
            Some(self.local_position)
        } else if let Some(n) = self.npcs.get(&target).filter(|n| n.siege_hp.is_some()) {
            Some([n.x, n.y])
        } else if fallback != [0, 0] {
            Some(fallback)
        } else {
            None
        }
    }
    pub(crate) fn attack_target(&self, map: u32, id: u32) -> bool {
        self.combat_target(map, id).is_some_and(|t| t.alive)
    }
    pub(crate) fn combat_target(&self, map: u32, id: u32) -> Option<Target> {
        if let Some(actor) = self.actor(id) {
            return Some(Target {
                position: actor.position,
                alive: actor.motion != crate::actors::Motion::Dead
                    && !actor.is_ghost()
                    && actor.spawn.flags & 0x20 == 0
                    && actor
                        .attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(actor.spawn.health))
                        > 0,
            });
        }
        let n = self.npcs.get(&id)?;
        let (hp, _) = n.siege_health()?;
        (map == 1038).then_some(Target {
            position: [n.x, n.y],
            alive: hp > 0,
        })
    }
    pub(super) fn siege_damage(&mut self, event: &Event) {
        let mut hit = |id: u32, value: u32| {
            if let Some((hp, _)) = self.npcs.get_mut(&id).and_then(|n| n.siege_hp.as_mut()) {
                *hp = hp.saturating_sub(value);
            }
        };
        match event {
            Event::Interaction(p) if matches!(p.kind, 2 | 25) => hit(p.target, p.value),
            Event::Spell(p) if !self.heal_skills.contains(&p.skill) => {
                for &(id, value, _) in &p.targets {
                    hit(id, value);
                }
            }
            _ => {}
        }
    }
}
#[test]
fn siege_npc_is_targetable_only_while_visible_on_the_war_map() {
    let mut entities = super::Entities::default();
    for (kind, sort, max) in [(10, 17, 20_000_000u32), (26, 21, 10_000_000)] {
        let mut raw = vec![0; 28];
        raw[..8].copy_from_slice(&[28, 0, 85, 4, 42, 0, 0, 0]);
        raw[8..12].copy_from_slice(&max.to_le_bytes());
        raw[12..16].copy_from_slice(&max.to_le_bytes());
        raw[22] = kind;
        raw[24] = sort;
        let npc = super::NpcInfo::decode(&raw).unwrap();
        assert_eq!(npc.siege_health(), Some((max, max)));
        entities.upsert(npc).unwrap();
        assert!(entities.attack_target(1038, 42));
        assert!(!entities.attack_target(1002, 42));
        let hit = |value| {
            Event::Interaction(crate::combat::Interaction {
                actor: 101,
                target: 42,
                position: [0, 0],
                timestamp: 0,
                kind: 2,
                value,
                extra: 0,
                raw: vec![],
            })
        };
        for _ in 0..3 {
            entities.combat(hit(28));
        }
        assert_eq!(entities.npcs[&42].siege_health(), Some((max - 84, max)));
        assert_eq!(entities.npcs[&42].raw, raw);
        entities.combat(hit(u32::MAX));
        assert!(!entities.attack_target(1038, 42));
        entities
            .upsert(super::NpcInfo::decode(&raw).unwrap())
            .unwrap();
        assert!(entities.attack_target(1038, 42));
        entities.remove(42);
        assert!(!entities.attack_target(1038, 42));
        raw[24] = 32;
        assert_eq!(super::NpcInfo::decode(&raw).unwrap().siege_health(), None);
    }
}
