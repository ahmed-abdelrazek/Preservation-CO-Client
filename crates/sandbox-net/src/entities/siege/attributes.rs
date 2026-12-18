use super::super::Entities;

impl Entities {
    // MsgServer sends the gate appearance and life in separate 1017 batches.
    // HP alone never determines whether a tile can be crossed.
    pub(crate) fn structure_on_map(&self, map: u32, id: u32) -> bool {
        self.npcs.get(&id).is_some_and(|npc| {
            npc.siege_health().is_some()
                && matches!((map, npc.kind), (1038, 10 | 26) | (1039, 21 | 22))
        })
    }
    pub(crate) fn structure_attributes(
        &mut self,
        packet: &[u8],
    ) -> crate::Result<Option<(u16, u16, u16)>> {
        let batch = crate::state::decode(packet)?;
        let Some(npc) = self.npcs.get_mut(&batch.identity) else {
            return Ok(None);
        };
        let Some((hp, max)) = npc.siege_hp.as_mut() else {
            return Ok(None);
        };
        let mut changed = false;
        let mut gate = None;
        for (kind, value) in batch.updates {
            match (kind, value) {
                (0, v) if v <= u64::from(*max) => {
                    let next = if v == 0 && matches!(npc.kind, 21 | 22) {
                        *max
                    } else {
                        v as u32
                    };
                    changed |= *hp != next || !npc.impacts.is_empty();
                    *hp = next;
                    npc.impacts.clear();
                }
                (12, face)
                    if npc.kind == 26
                        && matches!(
                            (npc.x, npc.y, face),
                            (163, 210, 241 | 251) | (223, 177, 277 | 287)
                        ) =>
                {
                    if let Some(left) = self
                        .left_gate
                        .as_mut()
                        .filter(|g| g.identity == batch.identity)
                    {
                        left.initial_closed = false;
                    }
                    changed |= npc.lookface != face as u16;
                    npc.lookface = face as u16;
                    gate = Some((npc.x, npc.y, npc.lookface));
                }
                _ => {}
            }
        }
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(gate)
    }
}

#[test]
fn structure_refresh_supersedes_flying_damage_and_respects_map() {
    for (kind, map) in [(10, 1038), (21, 1039), (22, 1039)] {
        let mut e = Entities::default();
        let mut raw = [0; 28];
        raw[..13].copy_from_slice(&[28, 0, 85, 4, 42, 0, 0, 0, 100, 0, 0, 0, 42]);
        raw[22] = kind;
        raw[24] = 17;
        e.world_npc(map, crate::packet::NpcInfo::decode(&raw).unwrap())
            .unwrap();
        assert!(e.structure_on_map(map, 42));
        let other_map = if map == 1038 { 1039 } else { 1038 };
        assert!(!e.structure_on_map(other_map, 42));
        e.npcs
            .get_mut(&42)
            .unwrap()
            .impacts
            .push_back(((1, std::time::Instant::now()), 20));
        let mut b = [0; 36];
        b[..9].copy_from_slice(&[36, 0, 249, 3, 42, 0, 0, 0, 1]);
        for (value, expected) in [
            (101, 62),
            (55, 55),
            (0, if kind == 10 { 0 } else { 100 }),
            (60, 60),
        ] {
            b[16] = value;
            assert_eq!(e.structure_attributes(&b).unwrap(), None);
            assert_eq!(e.npcs[&42].display_health(|_| true), Some((expected, 100)));
        }
        e.remove(42);
        assert!(!e.structure_on_map(map, 42));
    }
}

#[test]
fn live_gate_changes_update_collision_without_reentry() {
    for (x, y, closed, open) in [(163u16, 210u16, 241u16, 251u16), (223, 177, 277, 287)] {
        let mut e = Entities::default();
        let mut raw = [
            28, 0, 85, 4, 191, 154, 1, 0, 128, 150, 152, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 26, 0,
            21, 0, 0, 0,
        ];
        raw[16..18].copy_from_slice(&x.to_le_bytes());
        raw[18..20].copy_from_slice(&y.to_le_bytes());
        raw[20..22].copy_from_slice(&closed.to_le_bytes());
        e.world_npc(1038, crate::packet::NpcInfo::decode(&raw).unwrap())
            .unwrap();
        let update = |e: &mut Entities, kind: u8, v: u16| {
            let mut b = [0; 36];
            b[..13].copy_from_slice(&[36, 0, 249, 3, 191, 154, 1, 0, 1, 0, 0, 0, kind]);
            b[16..18].copy_from_slice(&v.to_le_bytes());
            e.structure_attributes(&b).unwrap()
        };
        let tile = if x == 163 { [165, 210] } else { [223, 178] };
        update(&mut e, 0, 0);
        assert!(e.gates(1038).blocks(tile));
        assert_eq!(update(&mut e, 12, open), Some((x, y, open)));
        update(&mut e, 0, 100);
        assert!(!e.gates(1038).blocks(tile));
        assert_eq!(e.npcs[&105151].siege_hp, Some((100, 10_000_000)));
        assert_eq!(e.npcs[&105151].raw, raw);
        assert_eq!(update(&mut e, 12, 999), None);
        update(&mut e, 12, closed);
        assert!(e.gates(1038).blocks(tile));
        e.remove(105151);
        assert_eq!(update(&mut e, 12, open), None);
    }
}
