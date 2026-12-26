use crate::{chase::Target, combat::Event};
mod attributes;

impl super::NpcInfo {
    pub(crate) fn guild_pole(&self, map: u32) -> bool {
        (map, self.kind, self.sort, self.x, self.y) == (1038, 10, 17, 84, 99)
    }
    /// Visual target only. Keep the 1109 anchor for reach and server requests.
    pub fn combat_aim(&self) -> [u16; 2] {
        match (self.kind, self.x, self.y, self.lookface) {
            (26, 163, 210, 241) => [165, 210],
            (26, 163, 210, 251) => [163, 209],
            (26, 223, 177, 277) => [223, 178],
            (26, 223, 177, 287) => [223, 177],
            _ => [self.x, self.y],
        }
    }
}
pub(super) struct LeftGate {
    identity: u32,
    initial_closed: bool,
}
impl super::Entities {
    pub(crate) fn displaced_guild(&self, map: u32, next: &super::NpcInfo) -> Option<String> {
        if !next.guild_pole(map) {
            return None;
        }
        let old = self.npcs.get(&next.identity)?;
        let owner = old.name.as_ref()?;
        let replacement = next.name.as_ref()?;
        (old.guild_pole(map)
            && !owner.is_empty()
            && !replacement.is_empty()
            && owner != replacement)
            .then(|| owner.clone())
    }
    pub(crate) fn gate_face(&self, id: u32) -> Option<u16> {
        self.npcs
            .get(&id)
            .filter(|n| n.kind == 26 && n.siege_health().is_some())
            .map(|n| n.lookface)
    }
    // The supplied server starts LeftGateClosed with base 24 but sends 251.
    // Preserve the wire bytes. Use closed terrain for picking and movement.
    // See docs/dec17-gates-trials.md for the observed crossing and limits.
    pub(crate) fn world_npc(&mut self, map: u32, mut npc: super::NpcInfo) -> crate::Result<()> {
        if map == 1039
            && matches!(npc.kind, 21 | 22)
            && npc.sort == 17
            && let Some((0, max)) = npc.siege_hp
        {
            npc.siege_hp = Some((max, max));
        }
        if map == 1038
            && (npc.kind, npc.sort, npc.x, npc.y) == (26, 21, 163, 210)
            && let Some((life, 10_000_000)) = npc.siege_health()
        {
            let prior = self
                .left_gate
                .as_ref()
                .filter(|g| g.identity == npc.identity);
            let initial_closed =
                npc.lookface == 251 && life > 100 && prior.is_none_or(|g| g.initial_closed);
            self.left_gate = Some(LeftGate {
                identity: npc.identity,
                initial_closed,
            });
            if initial_closed {
                npc.lookface = 241;
            }
        }
        self.upsert(npc)
    }
    pub(crate) fn attack_reach(&self, map: u32, target: u32, reach: u16) -> u16 {
        // A gate is wider than one cell. MsgServer accepted melee at
        // (166,211) and (165,211) against the anchor at (163,210).
        if map == 1038
            && self.npcs.get(&target).is_some_and(|n| {
                n.kind == 26
                    && n.siege_health().is_some()
                    && matches!((n.x, n.y), (163, 210) | (223, 177))
            })
        {
            reach.max(3)
        } else {
            reach
        }
    }
    pub(crate) fn gates(&self, map: u32) -> crate::pathing::Gates {
        crate::pathing::Gates::visible(map, self.npcs.values())
    }
    // Repairs delete and recreate a gate. A replacement may arrive before
    // the previous identity's despawn. Never carry its damage to the new ID.
    pub(super) fn retire_replaced_gate(&mut self, npc: &super::NpcInfo) {
        if npc.kind == 26
            && npc.siege_health().is_some()
            && matches!((npc.x, npc.y), (163, 210) | (223, 177))
        {
            self.npcs.retain(|&id, old| {
                id == npc.identity
                    || old.kind != 26
                    || old.siege_health().is_none()
                    || (old.x, old.y) != (npc.x, npc.y)
            });
        }
    }
    pub(super) fn target_position(&self, target: u32, fallback: [u16; 2]) -> Option<[u16; 2]> {
        if let Some(a) = self.actors.get(&target) {
            Some(a.position)
        } else if target != 0 && target == self.local_identity && self.local_position != [0, 0] {
            Some(self.local_position)
        } else if let Some(n) = self.npcs.get(&target).filter(|n| n.siege_hp.is_some()) {
            Some(n.combat_aim())
        } else if fallback != [0, 0] {
            Some(fallback)
        } else {
            None
        }
    }
    // PK mode and pet status can change during a chase or repeated attack.
    pub(crate) fn target_mode_permitted(&self, map: u32, id: u32, mode: u8) -> bool {
        if let Some(actor) = self.actor(id) {
            return actor.creature_attack_permitted(mode);
        }
        map != 1038
            || self
                .npcs
                .get(&id)
                .is_none_or(|npc| npc.combat_object(map, mode))
    }
    pub(crate) fn attack_target(&self, map: u32, id: u32) -> bool {
        self.combat_target(map, id).is_some_and(|t| t.alive)
    }
    // A queued cast can outlive a despawn, a kill or a gate replacement.
    // Ground and self casts do not require a visible remote role.
    pub(crate) fn spell_target(&self, map: u32, hero: u32, id: u32, skill: u16) -> bool {
        let revive = matches!(skill, 1050 | 1100);
        if id == 0 || id == hero {
            return !revive;
        }
        if let Some(a) = self.actor(id) {
            let dead = a.is_ghost()
                || a.motion == crate::actors::Motion::Dead
                || a.spawn.flags & 0x20 != 0;
            // Visible players can have unknown HP. Use their explicit life state.
            if a.spawn.human() {
                return dead == revive;
            }
        }
        !revive && self.attack_target(map, id)
    }
    pub(crate) fn combat_target(&self, map: u32, id: u32) -> Option<Target> {
        if let Some(actor) = self.actor(id) {
            if actor.local_pet {
                return None;
            }
            return Some(Target {
                position: actor.position,
                aim: actor.position,
                alive: actor.motion != crate::actors::Motion::Dead
                    && !actor.is_ghost()
                    && actor.spawn.flags & 0x20 == 0
                    // Other players can spawn without HP. A projected hit
                    // against that unknown value also leaves it at zero.
                    && (id >= 1_000_000
                        || actor
                            .attributes
                            .get(&0)
                            .copied()
                            .unwrap_or(u64::from(actor.spawn.health))
                            > 0),
            });
        }
        let n = self.npcs.get(&id)?;
        let (hp, _) = n.siege_health()?;
        (match n.kind {
            21 | 22 => map == 1039,
            _ => map == 1038,
        })
        .then_some(Target {
            position: [n.x, n.y],
            aim: n.combat_aim(),
            alive: hp > 0,
        })
    }
    pub(crate) fn training_stake(&self, map: u32, target: u32) -> bool {
        self.npcs
            .get(&target)
            .is_some_and(|npc| npc.kind == 21 && npc.training_target(map))
    }
    pub(super) fn siege_damage(&mut self, map: u32, event: &Event, now: std::time::Instant) {
        let key = (self.event_sequence.wrapping_add(1), now);
        let mut hit = |id: u32, value: u32| {
            let Some(npc) = self.npcs.get_mut(&id) else {
                return;
            };
            let training = npc.training_target(map);
            if let Some((hp, max)) = npc.siege_hp.as_mut() {
                let before = *hp;
                *hp = before.saturating_sub(value);
                // Training objects refill in place. Never carry excess damage
                // into the next bar or apply this rule to guild structures.
                if training && *hp == 0 {
                    *hp = *max;
                }
                let delta = i64::from(before) - i64::from(*hp);
                if delta != 0 && matches!(event, Event::Spell(_)) {
                    if npc.impacts.len() >= 64 {
                        npc.impacts.pop_front();
                    }
                    npc.impacts.push_back((key, delta));
                }
            }
        };
        match event {
            Event::Interaction(p) if matches!(p.kind, 2 | 25) => hit(p.target, p.value),
            Event::Interaction(p) if p.kind == 14 && map == 1039 => {
                if let Some(npc) = self.npcs.get_mut(&p.target)
                    && npc.training_target(map)
                    && let Some((hp, max)) = npc.siege_hp.as_mut()
                {
                    *hp = *max;
                }
            }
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
fn left_gate_startup_collision_and_subsequent_openings() {
    let raw = [
        28, 0, 85, 4, 185, 154, 1, 0, 128, 150, 152, 0, 128, 150, 152, 0, 163, 0, 210, 0, 251, 0,
        26, 0, 21, 0, 0, 0,
    ];
    let gate = super::NpcInfo::decode(&raw).unwrap();
    let id = gate.identity;
    let mut e = super::Entities::default();
    e.world_npc(1002, gate.clone()).unwrap();
    assert_eq!(e.npcs[&id].lookface, 251);
    e.clear();
    e.world_npc(1038, gate.clone()).unwrap();
    assert_eq!(e.npcs[&id].raw, raw);
    assert_eq!(e.npcs[&id].lookface, 241);
    assert_eq!(e.attack_reach(1038, id, 1), 3);
    assert_eq!(e.attack_reach(1038, id, 12), 12);
    assert_eq!(e.attack_reach(1002, id, 1), 1);
    assert_eq!(e.attack_reach(1038, id + 1, 1), 1);
    let mut partial = raw;
    partial[12..16].copy_from_slice(&9_999_955u32.to_le_bytes());
    e.clear();
    e.world_npc(1038, super::NpcInfo::decode(&partial).unwrap())
        .unwrap();
    for x in 164..=166 {
        assert!(e.gates(1038).blocks([x, 210]));
    }
    let mut damaged = raw;
    damaged[12..16].copy_from_slice(&100u32.to_le_bytes());
    e.world_npc(1038, super::NpcInfo::decode(&damaged).unwrap())
        .unwrap();
    assert!(!e.gates(1038).blocks([166, 210]));
    let mut closed = raw;
    closed[20] = 241;
    e.world_npc(1038, super::NpcInfo::decode(&closed).unwrap())
        .unwrap();
    assert!(e.gates(1038).blocks([165, 210]));
    e.world_npc(1038, gate.clone()).unwrap();
    assert!(!e.gates(1038).blocks([165, 210]));
    e.remove(id);
    e.world_npc(1038, gate).unwrap();
    assert!(!e.gates(1038).blocks([165, 210]));
}
#[test]
fn repair_replaces_the_gate_without_retargeting_old_attacks() {
    let mut entities = super::Entities::default();
    let gate = |id: u8, x: u8, hp: u8| {
        let mut b = [0; 28];
        b[..8].copy_from_slice(&[28, 0, 85, 4, id, 0, 0, 0]);
        b[8] = 100;
        b[12] = hp;
        b[16] = x;
        b[18] = if x == 163 { 210 } else { 177 };
        b[22] = 26;
        b[24] = 21;
        super::NpcInfo::decode(&b).unwrap()
    };
    for mode in 0..4 {
        assert_eq!(
            gate(40, 163, 1).combat_object(1038, mode),
            matches!(mode, 0 | 2)
        );
        assert!(!gate(40, 163, 0).combat_object(1038, mode));
        assert!(!gate(40, 163, 1).combat_object(1039, mode));
    }
    entities.upsert(gate(40, 163, 1)).unwrap();
    entities.upsert(gate(41, 223, 99)).unwrap();
    entities.upsert(gate(42, 163, 100)).unwrap();
    assert!(entities.combat_target(1038, 40).is_none());
    entities.remove(40);
    assert_eq!(entities.npcs[&42].siege_health(), Some((100, 100)));
    assert!(entities.attack_target(1038, 41));
    for mode in 0..=3 {
        assert_eq!(
            entities.target_mode_permitted(1038, 41, mode),
            matches!(mode, 0 | 2)
        );
        assert!(entities.target_mode_permitted(1038, 0, mode));
        assert!(entities.target_mode_permitted(1039, 41, mode));
    }
}
#[test]
fn only_a_known_pole_owner_change_identifies_the_displaced_guild() {
    let mut entities = super::Entities::default();
    let mut pole = super::NpcInfo::fixture(104803, 84, 99, 1137, 10);
    pole.sort = 17;
    pole.name = Some("LabAlpha".into());
    assert_eq!(entities.displaced_guild(1038, &pole), None);
    entities.upsert(pole.clone()).unwrap();
    assert_eq!(entities.displaced_guild(1038, &pole), None);
    pole.name = None;
    assert_eq!(entities.displaced_guild(1038, &pole), None);
    pole.name = Some("LabBeta".into());
    assert_eq!(entities.displaced_guild(1002, &pole), None);
    assert_eq!(
        entities.displaced_guild(1038, &pole).as_deref(),
        Some("LabAlpha")
    );
    entities.upsert(pole.clone()).unwrap();
    assert_eq!(entities.displaced_guild(1038, &pole), None);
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
                swing: Default::default(),
                server_swing: false,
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
#[test]
fn training_targets_refill_without_losing_visibility_or_missile_timing() {
    let mut entities = super::Entities::default();
    for (kind, look) in [(21u16, 1507u16), (22, 437)] {
        let mut bytes = [0u8; 28];
        bytes[..8].copy_from_slice(&[28, 0, 85, 4, 42, 0, 0, 0]);
        for (offset, value) in [
            (8, 10000u16),
            (12, 5237),
            (16, 462),
            (18, 512),
            (20, look),
            (22, kind),
            (24, 17),
        ] {
            bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        }
        let npc = super::NpcInfo::decode(&bytes).unwrap();
        assert!(npc.training_target(1039));
        entities.world_npc(1039, npc).unwrap();
        assert_eq!(entities.training_stake(1039, 42), kind == 21);
        assert!(!entities.training_stake(1038, 42));
        assert!(!entities.attack_target(1038, 42));
        assert_eq!(
            entities.combat_target(1039, 42).unwrap().position,
            [462, 512]
        );
        entities.combat_on_map(
            1039,
            Event::Spell(crate::combat::SpellEffect {
                actor: 123,
                skill: 1000,
                level: 0,
                position: [462, 512],
                source_position: None,
                targets: vec![(42, 5237, 0)],
                raw: vec![],
            }),
        );
        assert!(entities.attack_target(1039, 42));
        assert!(entities.spell_target(1039, 1, 42, 1000));
        let (seq, start, _) = entities.events.back().unwrap();
        let key = (*seq, *start);
        let target = &entities.npcs[&42];
        assert_eq!(target.display_health(|k| k == key), Some((5237, 10000)));
        assert_eq!(target.display_health(|_| false), Some((10000, 10000)));
        let mut p =
            crate::combat::Interaction::decode(&crate::combat::attack(1, 42, [462, 511]).unwrap())
                .unwrap();
        for (action, damage, expected) in [(2, 11000, 10000), (14, 1, 10000), (25, 250, 9750)] {
            p.kind = action;
            p.value = damage;
            entities.combat_on_map(1039, Event::Interaction(p.clone()));
            assert_eq!(entities.npcs[&42].siege_health(), Some((expected, 10000)));
        }
        bytes[12..14].fill(0);
        entities
            .world_npc(1039, super::NpcInfo::decode(&bytes).unwrap())
            .unwrap();
        assert_eq!(entities.npcs[&42].siege_health(), Some((10000, 10000)));
        assert_eq!(&entities.npcs[&42].raw[12..16], &[0; 4]);
        bytes[12..14].copy_from_slice(&3000u16.to_le_bytes());
        entities
            .upsert(super::NpcInfo::decode(&bytes).unwrap())
            .unwrap();
        assert!(entities.attack_target(1039, 42));
        assert!(entities.spell_target(1039, 1, 42, 1000));
        assert!(!entities.spell_target(1038, 1, 42, 1000));
        assert!(!entities.spell_target(1039, 1, 42, 1050));
        assert_eq!(
            entities.npcs[&42].display_health(|_| true),
            Some((3000, 10000))
        );
        entities.remove(42);
        assert!(!entities.attack_target(1039, 42));
        bytes[24] = 32;
        assert!(
            !super::NpcInfo::decode(&bytes)
                .unwrap()
                .training_target(1039)
        );
    }
}
#[test]
fn refresh_keeps_death_and_fade_clocks_until_respawn() {
    let mut world = super::Entities::default();
    let id = 400_050;
    let mut spawn = crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap();
    spawn.flags = 0x820;
    spawn.health = 0;
    world.spawn(spawn.clone()).unwrap();
    let start = world.actor(id).unwrap().changed;
    spawn.position = [41, 42];
    world.spawn(spawn.clone()).unwrap();
    let refreshed = world.actor(id).unwrap();
    assert_eq!(refreshed.position, [41, 42]);
    assert_eq!(refreshed.changed, start);
    assert_eq!(refreshed.fade_started, Some(start));
    assert!(!world.spell_target(1002, 1, id, 1050));
    spawn.flags = 0;
    spawn.health = 100;
    world.spawn(spawn).unwrap();
    assert!(world.actor(id).unwrap().fade_started.is_none());
    assert!(world.spell_target(1002, 1, id, 1000));
}
#[test]
fn player_attacks_and_spells_follow_visible_life_state() {
    let mut world = super::Entities::default();
    let id = 1_000_005;
    let mut spawn = crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap();
    spawn.health = 0;
    for flags in [0, 0x20, 0x400, 0] {
        spawn.flags = flags;
        world.spawn(spawn.clone()).unwrap();
        for skill in [1050, 1100] {
            assert_eq!(world.spell_target(1002, 1, id, skill), flags != 0);
            assert!(!world.spell_target(1002, 1, 0, skill));
        }
        assert_eq!(world.spell_target(1002, 1, id, 1005), flags == 0);
        assert_eq!(world.attack_target(1002, id), flags == 0);
        assert!(world.spell_target(1002, 1, 0, 1115));
        assert!(!world.spell_target(1002, 1, id + 1, 1000));
    }
}
