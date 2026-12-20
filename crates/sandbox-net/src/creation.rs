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
        crate::crypto::wipe_bytes(&mut self.account);
        crate::crypto::wipe_bytes(&mut self.password);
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
    /// Server-supplied lookface at wire offset 20. Never assert a client-selected face on send.
    pub sender_lookface: u32,
    pub channel: u16,
    pub color: u32,
    pub sender: String,
    pub recipient: String,
    pub message: String,
    pub trailer: Vec<u8>,
}
pub(crate) fn chat_bytes(text: &str) -> Result<Vec<u8>> {
    let (bytes, _, failed) = encoding_rs::GBK.encode(text);
    if failed || bytes.iter().any(|b| *b < 32) {
        return Err("Chat must use printable characters supported by the server.".into());
    }
    Ok(bytes.into_owned())
}
/// Conquer 0x4c8cd6, publish action from 0x4aaf1e.
pub(crate) fn broadcast(message: &str) -> Result<Vec<u8>> {
    let text = chat_bytes(message)?;
    if text.is_empty() || text.len() > 80 {
        return Err("Broadcast requires 1 to 80 encoded bytes.".into());
    }
    let mut bytes = vec![0; 14];
    bytes[..2].copy_from_slice(&((16 + text.len()) as u16).to_le_bytes());
    bytes[2..4].copy_from_slice(&2050_u16.to_le_bytes());
    bytes[4] = 3;
    bytes[12] = 1;
    bytes[13] = text.len() as u8;
    bytes.extend(text);
    bytes.extend([0, 0]);
    Ok(bytes)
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
            sender_lookface: packet::dword(bytes, 20)?,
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

    pub fn encode(&self) -> Result<Vec<u8>> {
        let sender = packet::legacy(&self.sender)?;
        let recipient = packet::legacy(&self.recipient)?;
        let message = chat_bytes(&self.message)?;
        if sender.len() > 15 || recipient.len() > 15 {
            return Err("Chat name exceeds 15 bytes".into());
        }
        if message.len() > 255 {
            return Err("Chat message exceeds 255 bytes".into());
        }
        let mut bytes = vec![0_u8; 25];
        bytes[2..4].copy_from_slice(&1004_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.color.to_le_bytes());
        bytes[8..10].copy_from_slice(&self.channel.to_le_bytes());
        bytes[24] = 4;
        for part in [&sender[..], &recipient[..], b"", &message[..]] {
            bytes.push(part.len() as u8);
            bytes.extend_from_slice(part);
        }
        bytes.extend_from_slice(&[0_u8; 3]);
        let size = u16::try_from(bytes.len()).map_err(|_| "Chat packet too large")?;
        bytes[..2].copy_from_slice(&size.to_le_bytes());
        Ok(bytes)
    }
}
#[cfg(test)]
#[path = "tests/creation.rs"]
mod tests;
