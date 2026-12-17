use super::super::Entities;

impl Entities {
    // MsgServer sends the gate appearance and life in separate 1017 batches.
    // HP alone never determines whether a tile can be crossed.
    pub(crate) fn gate_attributes(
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
        if (npc.kind, npc.sort) != (26, 21) {
            return Ok(None);
        }
        let mut changed = false;
        let mut gate = None;
        for (kind, value) in batch.updates {
            match (kind, value) {
                (0, v) if v <= u64::from(*max) => {
                    changed |= *hp != v as u32 || !npc.impacts.is_empty();
                    *hp = v as u32;
                    npc.impacts.clear();
                }
                (12, face)
                    if matches!(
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
            e.gate_attributes(&b).unwrap()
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
