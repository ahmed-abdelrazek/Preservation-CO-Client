//! Native 60-byte registration request and bounded server talk messages.
use crate::{Result, packet};

#[derive(Default)]
pub struct Credentials {
    pub identity: u32,
    pub ready: bool,
    pub pending: bool,
    pub account: [u8; 16],
    pub password: [u8; 16],
}
impl Drop for Credentials {
    fn drop(&mut self) {
        self.clear();
    }
}
impl Credentials {
    pub fn clear(&mut self) {
        self.account.fill(0);
        self.password.fill(0);
        self.ready = false;
        self.pending = false;
    }
    pub fn request(&mut self, name: &str, body: u16, profession: u16) -> Result<Vec<u8>> {
        if !self.ready || self.pending || self.identity == 0 {
            return Err("Server has not requested a new character".into());
        }
        if ![1003, 1004, 2001, 2002].contains(&body) || ![100, 10, 40, 20].contains(&profession) {
            return Err("Invalid original body/profession selection".into());
        }
        let name = packet::legacy(name)?;
        if name.is_empty() {
            return Err("Choose a character name".into());
        }
        let mut bytes = vec![0; 60];
        bytes[..2].copy_from_slice(&60_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1001_u16.to_le_bytes());
        bytes[4..20].copy_from_slice(&self.account);
        bytes[20..20 + name.len()].copy_from_slice(&name);
        bytes[36..52].copy_from_slice(&self.password);
        bytes[52..54].copy_from_slice(&body.to_le_bytes());
        bytes[54..56].copy_from_slice(&profession.to_le_bytes());
        bytes[56..60].copy_from_slice(&self.identity.to_le_bytes());
        self.pending = true;
        Ok(bytes)
    }
}
pub struct Talk {
    pub channel: u16,
    pub color: u32,
    pub sender: String,
    pub recipient: String,
    pub message: String,
    pub trailer: Vec<u8>,
}
impl Talk {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1004, 29)?;
        if bytes[24] != 4 {
            return Err("Unexpected native talk string count".into());
        }
        let mut offset = 25;
        let mut strings = Vec::new();
        for index in 0..4 {
            let length = usize::from(*bytes.get(offset).ok_or("Truncated talk string")?);
            if index < 3 && length > 15 {
                return Err("Native talk name exceeds 15 bytes".into());
            }
            offset += 1;
            let raw = bytes
                .get(offset..offset + length)
                .ok_or("Truncated talk text")?;
            if raw.contains(&0) {
                return Err("NUL in talk text".into());
            }
            strings.push(packet::text(raw)?);
            offset += length;
        }
        if ![0, 3].contains(&(bytes.len() - offset)) {
            return Err("Trailing native talk bytes".into());
        }
        Ok(Self {
            channel: packet::word(bytes, 8)?,
            color: packet::dword(bytes, 4)?,
            sender: strings.remove(0),
            recipient: strings.remove(0),
            message: strings.remove(1),
            trailer: bytes[offset..].to_vec(),
        })
    }
    pub fn system(&self) -> bool {
        self.sender == "SYSTEM" && self.recipient == "ALLUSERS"
    }
}
#[cfg(test)]
#[path = "tests/creation.rs"]
mod tests;
