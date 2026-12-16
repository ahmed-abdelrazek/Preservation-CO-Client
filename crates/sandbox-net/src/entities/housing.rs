impl super::Entities {
    pub(crate) fn attack_target(&self, map: u32, id: u32) -> bool {
        self.actor(id).is_some()
            || map == 1038
                && self
                    .npcs
                    .get(&id)
                    .and_then(super::NpcInfo::siege_health)
                    .is_some_and(|(hp, _)| hp > 0)
    }
    pub(crate) fn furniture_clear(&self, tile: [u16; 2]) -> bool {
        !self.npcs.values().any(|npc| [npc.x, npc.y] == tile)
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
        entities.remove(42);
        assert!(!entities.attack_target(1038, 42));
        raw[24] = 32;
        assert_eq!(super::NpcInfo::decode(&raw).unwrap().siege_health(), None);
    }
}
