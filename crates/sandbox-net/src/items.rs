//! Native 5065 item transactions (1009). These requests never mutate local items.
use crate::{Result, packet};
pub mod composition;

/// Supported 5065 gem families and their three grades.
pub fn is_gem(kind: u32) -> bool {
    (700_001..=700_073).contains(&kind) && matches!(kind % 10, 1..=3)
}
#[test]
fn gem_families_exclude_grade_gaps_and_stones() {
    for family in 0..8 {
        for grade in 0..10 {
            assert_eq!(
                is_gem(700_000 + family * 10 + grade),
                (1..=3).contains(&grade)
            );
        }
    }
    assert!(!is_gem(700_081));
    assert!(!is_gem(730_001));
}
/// Native Shopping Mall catalog, opened without contacting a world NPC.
pub const MALL_ID: u32 = 2888;
/// Original 0x4bbf7d writes the purchase count at wire offset 20.
pub fn buy(shop: u32, item: u32, quantity: u32) -> Result<Vec<u8>> {
    if !(1..=40).contains(&quantity) {
        return Err("Invalid purchase quantity".into());
    }
    let mut bytes = Action {
        identity: shop,
        parameter: item,
        kind: 1,
        timestamp: 0,
    }
    .encode();
    bytes[20..24].copy_from_slice(&quantity.to_le_bytes());
    Ok(bytes)
}

/// Native `1009/19` (`MsgServer 0x467b25`): improve equipment quality with a DragonBall (`1088000`).
pub fn improve_quality(equip_id: u32, db_id: u32) -> Vec<u8> {
    Action {
        identity: equip_id,
        parameter: db_id,
        kind: 19,
        timestamp: 0,
    }
    .encode()
}

/// Native `1009/20` (`MsgServer 0x468c22`): upgrade equipment level with a Meteor (`1088001` / `1088002`).
pub fn upgrade_level(equip_id: u32, meteor_id: u32) -> Vec<u8> {
    Action {
        identity: equip_id,
        parameter: meteor_id,
        kind: 20,
        timestamp: 0,
    }
    .encode()
}

/// Native `1009/28` (`MsgServer 0x46c7af`): enchant equipment HP with a gem (`700001..=700073`).
pub fn enchant(equip_id: u32, gem_id: u32) -> Vec<u8> {
    Action {
        identity: equip_id,
        parameter: gem_id,
        kind: 28,
        timestamp: 0,
    }
    .encode()
}

/// Native `1028` (`0x0404` `CMsgFuse`, `MsgServer 0x486556 -> 0x46c2d0`): craft +1 stone at WuxingOven.
/// Wire layout: `[size: u16, 1028u16, npc_id: u32, fuse_type: u16 (0), count: u16, items: [u32; count]]`.
pub fn fuse_items(npc_id: u32, items: &[u32]) -> Result<Vec<u8>> {
    if items.is_empty() || items.len() > 20 {
        return Err("Select 1 to 20 items to craft".into());
    }
    if items
        .iter()
        .enumerate()
        .any(|(i, id)| *id == 0 || items[..i].contains(id))
    {
        return Err("Select distinct items in your inventory.".into());
    }
    let size = 12 + items.len() * 4;
    let mut bytes = vec![0u8; size];
    bytes[..2].copy_from_slice(&(size as u16).to_le_bytes());
    bytes[2..4].copy_from_slice(&1028_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&npc_id.to_le_bytes());
    bytes[8..10].copy_from_slice(&0_u16.to_le_bytes());
    bytes[10..12].copy_from_slice(&(items.len() as u16).to_le_bytes());
    for (idx, id) in items.iter().enumerate() {
        let off = 12 + idx * 4;
        bytes[off..off + 4].copy_from_slice(&id.to_le_bytes());
    }
    Ok(bytes)
}

/// Native `2036` (`CMsgDataArray`, `MsgServer 0x48223f` action `0`): compose +N equipment.
/// Wire layout: `[size: u16, 2036u16, action: u8 (0), count: u8, pad: u16 (0), items: [u32; count]]`.
pub fn compose_items(items: &[u32]) -> Result<Vec<u8>> {
    if !(3..=5).contains(&items.len()) {
        return Err("Select main item and 2 to 4 bonus items".into());
    }
    if items
        .iter()
        .enumerate()
        .any(|(i, id)| *id == 0 || items[..i].contains(id))
    {
        return Err("Select distinct items in your inventory.".into());
    }
    let size = 8 + items.len() * 4;
    let mut bytes = vec![0u8; size];
    bytes[..2].copy_from_slice(&(size as u16).to_le_bytes());
    bytes[2..4].copy_from_slice(&2036_u16.to_le_bytes());
    bytes[4] = 0;
    bytes[5] = items.len() as u8;
    for (idx, id) in items.iter().enumerate() {
        let off = 8 + idx * 4;
        bytes[off..off + 4].copy_from_slice(&id.to_le_bytes());
    }
    Ok(bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub identity: u32,
    pub parameter: u32,
    pub kind: u16,
    pub timestamp: u32,
}
/// MsgItem's coordinate overload writes Y at 8 and X at 10 (client 0x4bbff1).
/// MsgAction jump/portal coordinate packing is a different wire context.
pub fn drop_position(x: u16, y: u16) -> u32 {
    u32::from(y) | (u32::from(x) << 16)
}
pub(crate) fn silver_drop(
    amount: u32,
    balance: u64,
    position: u32,
    origin: [u16; 2],
) -> Result<Vec<u8>> {
    if amount < 100 || u64::from(amount) > balance || amount > i32::MAX as u32 {
        return Err("Invalid silver amount".into());
    }
    if ((position >> 16) as u16).abs_diff(origin[0]) > 1
        || (position as u16).abs_diff(origin[1]) > 1
    {
        return Err("Drop location changed".into());
    }
    Ok(Action {
        identity: amount,
        parameter: position,
        kind: 12,
        timestamp: 0,
    }
    .encode())
}
/// The two Improve actions consume different materials (MsgServer 0x467b25, 0x468c22).
pub fn improvement_level(kind: u32) -> Option<bool> {
    match kind {
        1_088_000 => Some(false),
        1_088_001 | 1_088_002 => Some(true),
        _ => None,
    }
}
pub fn has_repair_meteors(items: &[packet::ItemInfo]) -> bool {
    items
        .iter()
        .filter(|i| i.slot == 0 && i.kind == 1_088_001)
        .take(5)
        .count()
        == 5
}

pub fn repair(item: &packet::ItemInfo) -> Result<Vec<u8>> {
    let current = packet::word(&item.raw, 12)?;
    let maximum = packet::word(&item.raw, 14)?;
    if item.slot != 0
        || maximum == 0
        || current >= maximum
        || !(100_000..1_000_000).contains(&item.kind)
    {
        return Err("Select damaged equipment in your inventory".into());
    }
    Ok(Action {
        identity: item.identity,
        parameter: 0,
        kind: 14,
        timestamp: 0,
    }
    .encode())
}
pub fn check_unequip(item: &packet::ItemInfo, owned: &[packet::ItemInfo]) -> Result<()> {
    if owned.iter().filter(|i| i.slot == 0).count() >= 40 {
        return Err("Your inventory is full".into());
    }
    if item.slot == 4 && owned.iter().any(|i| i.slot == 5) {
        return Err("Unequip the off-hand weapon or arrows first".into());
    }
    Ok(())
}
/// Original 0x4b0c40 searches the surrounding nine cells, checking walkability,
/// existing floor items and actors. The caller supplies those world predicates.
pub fn drop_tile(origin: [u16; 2], mut legal: impl FnMut([u16; 2]) -> bool) -> Option<[u16; 2]> {
    for [dx, dy] in [
        [0, 0],
        [1, 1],
        [-1, -1],
        [0, 1],
        [1, 0],
        [1, -1],
        [-1, 1],
        [-1, 0],
        [0, -1],
    ] {
        let x = i32::from(origin[0]) + dx;
        let y = i32::from(origin[1]) + dy;
        if let Ok(x) = u16::try_from(x)
            && let Ok(y) = u16::try_from(y)
            && legal([x, y])
        {
            return Some([x, y]);
        }
    }
    None
}
/// Choose among legal cells in the owner's requested 3x3 drop neighborhood.
/// The caller supplies a fresh presentation seed; the server validates the request.
pub fn drop_tile_random(
    origin: [u16; 2],
    seed: u64,
    mut legal: impl FnMut([u16; 2]) -> bool,
) -> Option<[u16; 2]> {
    let mut cells = Vec::with_capacity(9);
    for dx in -1..=1 {
        for dy in -1..=1 {
            if let (Ok(x), Ok(y)) = (
                u16::try_from(i32::from(origin[0]) + dx),
                u16::try_from(i32::from(origin[1]) + dy),
            ) && legal([x, y])
            {
                cells.push([x, y]);
            }
        }
    }
    if cells.is_empty() {
        None
    } else {
        Some(cells[(seed % cells.len() as u64) as usize])
    }
}
impl Action {
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = vec![0; 24];
        bytes[..2].copy_from_slice(&24_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1009_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.identity.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.parameter.to_le_bytes());
        bytes[12..14].copy_from_slice(&self.kind.to_le_bytes());
        bytes[16..20].copy_from_slice(&self.timestamp.to_le_bytes());
        bytes
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1009, 24)?;
        if bytes.len() != 24 {
            return Err("Non-native item action size".into());
        }
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            parameter: packet::dword(bytes, 8)?,
            kind: packet::word(bytes, 12)?,
            timestamp: packet::dword(bytes, 16)?,
        })
    }
}

/// Native client 0x4de33b: Strength, Agility, Vitality, Spirit at wire 4..8.
pub fn allocate(points: [u8; 4], available: u64) -> Result<Vec<u8>> {
    let total: u64 = points.iter().map(|p| u64::from(*p)).sum();
    if total == 0 || total > available {
        return Err("Not enough unallocated attribute points".into());
    }
    let mut bytes = vec![8, 0, 0, 4];
    bytes.extend_from_slice(&points);
    Ok(bytes)
}

mod socket;
pub use socket::Socket;
#[cfg(test)]
#[path = "tests/items.rs"]
mod tests;
