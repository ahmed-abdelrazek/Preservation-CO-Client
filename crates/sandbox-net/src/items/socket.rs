use crate::{Result, packet::ItemInfo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Socket {
    equip: u32,
    gem: u32,
    slot: u8,
    original: [u8; 2],
    kind: u32,
    gem_kind: u32,
}
impl Socket {
    pub fn select(items: &[ItemInfo], equip: u32, gem: Option<u32>, slot: u8) -> Result<Self> {
        if !(1..=2).contains(&slot) {
            return Err("Choose socket 1 or 2.".into());
        }
        let find = |id| {
            items
                .iter()
                .find(|i| id != 0 && i.slot == 0 && i.identity == id)
        };
        let gear = find(equip).ok_or("Choose equipment in your inventory.")?;
        if gem.is_none() && gear.suspicious() {
            return Err("Gems cannot be removed from suspicious equipment.".into());
        }
        if !matches!(gear.kind / 100_000, 1 | 4 | 5 | 6 | 9) {
            return Err("Choose socketed equipment.".into());
        }
        let original = [gear.raw[24], gear.raw[25]];
        let value = original[usize::from(slot - 1)];
        let gem_kind = if let Some(id) = gem {
            let stone = find(id).ok_or("Select a gem in your inventory.")?;
            if stone.suspicious() {
                return Err("Suspicious gems cannot be socketed.".into());
            }
            if id == equip
                || !(700_001..=700_073).contains(&stone.kind)
                || !(1..=3).contains(&(stone.kind % 10))
            {
                return Err("Select a gem.".into());
            }
            if value != 255 {
                return Err("Choose an empty socket.".into());
            }
            stone.kind
        } else {
            if matches!(value, 0 | 255) {
                return Err("There is no gem in this socket.".into());
            }
            0
        };
        Ok(Self {
            equip,
            gem: gem.unwrap_or(0),
            slot,
            original,
            kind: gear.kind,
            gem_kind,
        })
    }
    pub fn slot(self) -> u8 {
        self.slot
    }
    pub fn removing(self) -> bool {
        self.gem == 0
    }
    pub(crate) fn batch(requests: &[Self], actor: u32, items: &[ItemInfo]) -> Result<Vec<Vec<u8>>> {
        match requests {
            [_] => {}
            [a, b]
                if !a.removing()
                    && !b.removing()
                    && a.slot == 1
                    && b.slot == 2
                    && a.equip == b.equip
                    && a.gem != b.gem => {}
            _ => return Err("Select distinct gems for the two sockets.".into()),
        }
        requests.iter().map(|r| r.packet(actor, items)).collect()
    }
    pub(crate) fn packet(self, actor: u32, items: &[ItemInfo]) -> Result<Vec<u8>> {
        let gem = (!self.removing()).then_some(self.gem);
        if actor == 0 || Self::select(items, self.equip, gem, self.slot)? != self {
            return Err("Inventory changed. Select the socket again.".into());
        }
        let mut b = vec![20, 0, 3, 4];
        for id in [actor, self.equip, self.gem] {
            b.extend(id.to_le_bytes())
        }
        b.extend(u16::from(self.slot).to_le_bytes());
        b.extend(u16::from(self.removing()).to_le_bytes());
        Ok(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bag() -> [ItemInfo; 2] {
        let mut gear = ItemInfo {
            identity: 2,
            kind: 480239,
            slot: 0,
            color: 0,
            mode: 1,
            raw: [0; 44],
        };
        gear.raw[24] = 13;
        gear.raw[25] = 255;
        let gem = ItemInfo {
            identity: 3,
            kind: 700013,
            raw: [0; 44],
            ..gear.clone()
        };
        [gear, gem]
    }
    #[test]
    fn two_gems_are_checked_before_either_is_queued() {
        let [mut gear, gem] = bag();
        gear.raw[24] = 255;
        let other = ItemInfo {
            identity: 4,
            ..gem.clone()
        };
        let items = [gear, gem, other];
        let first = Socket::select(&items, 2, Some(3), 1).unwrap();
        let second = Socket::select(&items, 2, Some(4), 2).unwrap();
        let duplicate = Socket::select(&items, 2, Some(3), 2).unwrap();
        assert!(Socket::batch(&[first, duplicate], 1, &items).is_err());
        assert!(Socket::batch(&[first, second], 1, &items[..2]).is_err());
        let sent = Socket::batch(&[first, second], 1, &items).unwrap();
        assert_eq!(
            (sent[0][12], sent[0][16], sent[1][12], sent[1][16]),
            (3, 1, 4, 2)
        );
    }
    #[test]
    fn suspicious_flags_are_independent_of_locks_and_checked_again_at_submit() {
        let mut items = bag();
        items[0].raw[38] = 3;
        let remove = Socket::select(&items, 2, None, 1).unwrap();
        let insert = Socket::select(&items, 2, Some(3), 2).unwrap();
        assert!(!items[0].suspicious());
        items[0].raw[37] = 1;
        items[1].raw[36] = 1;
        assert!(remove.packet(1, &items).is_err());
        assert!(insert.packet(1, &items).is_err());
    }
    #[test]
    fn gem_wire_and_slot_checks() {
        let b = bag();
        let select = |gem, slot| Socket::select(&b, 2, gem, slot);
        assert_eq!(
            select(Some(3), 2).unwrap().packet(1, &b).unwrap(),
            [20, 0, 3, 4, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 2, 0, 0, 0]
        );
        assert_eq!(
            select(None, 1).unwrap().packet(1, &b).unwrap(),
            [20, 0, 3, 4, 1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0]
        );
        for (gem, slot) in [(Some(3), 1), (None, 2), (Some(2), 2), (None, 0), (None, 3)] {
            assert!(select(gem, slot).is_err())
        }
    }
    #[test]
    fn pending_socket_confirmation_cannot_change_targets() {
        let mut b = bag();
        let insert = Socket::select(&b, 2, Some(3), 2).unwrap();
        let remove = Socket::select(&b, 2, None, 1).unwrap();
        b[1].slot = 1;
        assert!(insert.packet(1, &b).is_err());
        b[0].raw[24] = 12;
        assert!(remove.packet(1, &b).is_err());
    }
}
