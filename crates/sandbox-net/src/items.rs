//! Native 5065 item transactions (1009). These requests never mutate local items.
use crate::{Result, packet};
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

#[cfg(test)]
#[path = "tests/items.rs"]
mod tests;
