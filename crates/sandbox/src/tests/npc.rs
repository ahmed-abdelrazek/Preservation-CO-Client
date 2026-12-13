use super::*;

fn npc(identity: u32, appearance: u16) -> NpcInfo {
    let mut raw = vec![0; 20];
    raw[..2].copy_from_slice(&20_u16.to_le_bytes());
    raw[2..4].copy_from_slice(&2030_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&identity.to_le_bytes());
    let mut npc = NpcInfo::decode(&raw).unwrap();
    npc.lookface = appearance * 10;
    npc
}

#[test]
fn full_cache_frees_appearances_no_visible_npc_uses() {
    let mut scene = Scene::default();
    scene.failed.extend(0..256);
    scene.records.insert(1, npc(1, 7));
    scene.records.insert(2, npc(2, 300));
    scene.evict_unneeded();
    assert_eq!(scene.failed, HashSet::from([7]));
    // Below the cap nothing is evicted, so remembered failures stay quiet.
    scene.failed.extend([9, 10]);
    scene.evict_unneeded();
    assert_eq!(scene.failed.len(), 3);
}
