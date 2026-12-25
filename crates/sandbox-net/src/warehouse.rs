//! Native package requests and bounded storage lists. No optimistic transfers.
use crate::{Result, packet};
#[derive(Clone, Debug)]
pub struct Item {
    pub identity: u32,
    pub kind: u32,
    pub raw: Vec<u8>,
}
impl Item {
    // Native 0x4e293a passes wire byte 39 (row byte 23) to the color setter.
    pub fn color(&self) -> u16 {
        u16::from(self.raw.get(23).copied().unwrap_or(3))
    }
    /// Projects a 24-byte `MsgPackage` row into a 1008 `ItemInfo` for tooltip and icon display.
    pub fn preview(&self) -> packet::ItemInfo {
        let mut raw = [0_u8; 44];
        raw[..2].copy_from_slice(&44_u16.to_le_bytes());
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[4..8].copy_from_slice(&self.identity.to_le_bytes());
        raw[8..12].copy_from_slice(&self.kind.to_le_bytes());
        raw[16] = self.raw.get(8).copied().unwrap_or(0);
        raw[24] = self.raw.get(9).copied().unwrap_or(0);
        raw[25] = self.raw.get(10).copied().unwrap_or(0);
        raw[26] = self.raw.get(11).copied().unwrap_or(0);
        raw[27] = self.raw.get(12).copied().unwrap_or(0);
        raw[28] = self.raw.get(13).copied().unwrap_or(0);
        raw[29] = self.raw.get(14).copied().unwrap_or(0);
        raw[30] = self.raw.get(16).copied().unwrap_or(0);
        let color = self.color();
        raw[40..42].copy_from_slice(&color.to_le_bytes());
        packet::ItemInfo {
            identity: self.identity,
            kind: self.kind,
            mode: raw[16],
            slot: 0,
            color,
            raw,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Warehouse {
    pub npc: u32,
    pub sash_slots: Option<usize>,
    pub items: Vec<Item>,
    pub balance: Option<u32>,
    pub ready: bool,
    pub raw: Vec<u8>,
}
pub fn sash_capacity(kind: u32) -> Option<usize> {
    match kind {
        1100003 | 1100006 | 1100009 => Some((kind % 10) as usize),
        _ => None,
    }
}
pub(crate) fn sash_request(uid: u32, action: u8, item: u32) -> Result<Vec<u8>> {
    let mut bytes = request(uid, action, item)?;
    bytes[9] = 30;
    Ok(bytes)
}
pub(crate) fn balance_request(npc: u32) -> Vec<u8> {
    crate::items::Action {
        identity: npc,
        parameter: 0,
        kind: 9,
        timestamp: 0,
    }
    .encode()
}
pub fn request(npc: u32, action: u8, item: u32) -> Result<Vec<u8>> {
    if npc == 0 || action > 2 || (action == 0 && item != 0) || (action != 0 && item == 0) {
        return Err("Invalid warehouse request".into());
    }
    // Original client 0x4e28e0 always allocates 40 bytes, including query/remove.
    let mut bytes = vec![0; 40];
    bytes[..2].copy_from_slice(&40_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1102_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&npc.to_le_bytes());
    bytes[8] = action;
    bytes[9] = 10;
    bytes[12..16].copy_from_slice(&item.to_le_bytes());
    Ok(bytes)
}
impl Warehouse {
    pub fn receive(&mut self, bytes: &[u8]) -> Result<bool> {
        packet::sized(bytes, 1102, 16)?;
        // MsgServer dispatches sash requests on type 30 but can reply with
        // type zero. Match the open container before applying any rows.
        if packet::dword(bytes, 4)? != self.npc
            || (self.sash_slots.is_some() && !matches!(bytes[9], 0 | 30))
            || (self.sash_slots.is_none() && bytes[9] == 30)
        {
            return Ok(false);
        }
        let action = bytes[8];
        let mut next = self.clone();
        if action == 2 {
            if ![16, 40].contains(&bytes.len()) {
                return Err("Invalid warehouse removal size".into());
            }
            let id = packet::dword(bytes, 12)?;
            next.items.retain(|i| i.identity != id);
        } else if action <= 1 {
            let count = usize::from(packet::word(bytes, 12)?);
            // Constructor 0x484f0b stores a payload length. The base writer
            // adds the four-byte wire header: 16 + 24 bytes per row.
            if count > 42 || bytes.len() != 16 + 24 * count {
                return Err("Invalid native warehouse list length".into());
            }
            if action == 0 {
                next.items.clear();
            }
            if action == 1 && count != 1 {
                return Err("Invalid warehouse insertion count".into());
            }
            for index in 0..count {
                let offset = 16 + 24 * index;
                let row = bytes
                    .get(offset..offset + 24)
                    .ok_or("Truncated storage row")?;
                let id = packet::dword(row, 0)?;
                let kind = packet::dword(row, 4)?;
                if id == 0 || kind == 0 || next.items.iter().any(|i| i.identity == id) {
                    return Err("Invalid or duplicate storage item".into());
                }
                next.items.push(Item {
                    identity: id,
                    kind,
                    raw: row.to_vec(),
                });
            }
            if next.items.len() > self.sash_slots.unwrap_or(80) {
                return Err("Warehouse item limit exceeded".into());
            }
            next.ready = true;
        } else {
            return Ok(false);
        }
        next.raw = bytes.to_vec();
        *self = next;
        Ok(true)
    }
}
#[cfg(test)]
#[path = "tests/warehouse.rs"]
mod tests;
