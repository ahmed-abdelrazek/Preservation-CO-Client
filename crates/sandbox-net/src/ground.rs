//! Native 20-byte MsgMapItem (1101), verified at client 0x4dce50 / 0x4dcfac.
use crate::{Result, packet};
/// Fields that identify the displayed drop, independent of the packet tail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub identity: u32,
    pub kind: u32,
    pub position: [u16; 2],
    pub color: u16,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub identity: u32,
    pub kind: u32,
    pub x: u16,
    pub y: u16,
    pub color: u16,
    pub action: u8,
    pub raw: [u8; 20],
}
impl Item {
    pub fn target(&self) -> Target {
        Target {
            identity: self.identity,
            kind: self.kind,
            position: [self.x, self.y],
            color: self.color,
        }
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1101, 20)?;
        if bytes.len() != 20 {
            return Err("Unexpected native ground-item size".into());
        }
        let item = Self {
            identity: packet::dword(bytes, 4)?,
            kind: packet::dword(bytes, 8)?,
            x: packet::word(bytes, 12)?,
            y: packet::word(bytes, 14)?,
            color: packet::word(bytes, 16)?,
            action: bytes[18],
            raw: bytes.try_into()?,
        };
        if item.identity == 0 || item.action == 1 && item.kind == 0 {
            return Err("Invalid ground-item identity/type".into());
        }
        Ok(item)
    }
    pub fn pickup(&self) -> Vec<u8> {
        let mut bytes = vec![0; 20];
        bytes[0] = 20;
        bytes[2..4].copy_from_slice(&1101_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.identity.to_le_bytes());
        bytes[12..14].copy_from_slice(&self.x.to_le_bytes());
        bytes[14..16].copy_from_slice(&self.y.to_le_bytes());
        bytes[18] = 3;
        bytes
    }
}
#[cfg(test)]
#[path = "tests/ground.rs"]
mod tests;
