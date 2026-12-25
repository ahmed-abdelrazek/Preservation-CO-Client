//! Native 60-byte registration request and bounded server talk messages.
use crate::profile::TextEncoding;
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
        self.request_with(name, body, profession, TextEncoding::Gbk)
    }
    pub fn request_with(
        &mut self,
        name: &str,
        body: u16,
        profession: u16,
        encoding: TextEncoding,
    ) -> Result<Vec<u8>> {
        if !self.ready || self.pending || self.identity == 0 {
            return Err("Server has not requested a new character".into());
        }
        if ![1003, 1004, 2001, 2002].contains(&body) || ![100, 10, 40, 20].contains(&profession) {
            return Err("Invalid original body/profession selection".into());
        }
        let name = packet::encode_short(name, 15, encoding)?;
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
#[allow(dead_code)]
pub(crate) fn chat_bytes(text: &str) -> Result<Vec<u8>> {
    chat_bytes_with(text, TextEncoding::Gbk)
}
pub(crate) fn chat_bytes_with(text: &str, encoding: TextEncoding) -> Result<Vec<u8>> {
    match encoding {
        TextEncoding::Gbk => {
            let (bytes, _, failed) = encoding_rs::GBK.encode(text);
            if failed || bytes.iter().any(|b| *b < 32) {
                return Err("Chat must use printable characters supported by the server.".into());
            }
            Ok(bytes.into_owned())
        }
        TextEncoding::Utf8 => {
            if text.chars().any(char::is_control) {
                return Err("Chat must use printable characters supported by the server.".into());
            }
            Ok(text.as_bytes().to_vec())
        }
    }
}
/// Conquer 0x4c8cd6, publish action from 0x4aaf1e.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn broadcast(message: &str) -> Result<Vec<u8>> {
    broadcast_with(message, TextEncoding::Gbk)
}
pub(crate) fn broadcast_with(message: &str, encoding: TextEncoding) -> Result<Vec<u8>> {
    let text = chat_bytes_with(message, encoding)?;
    let max_bytes = match encoding {
        TextEncoding::Gbk => 80,
        TextEncoding::Utf8 => 240,
    };
    if text.is_empty() || text.len() > max_bytes {
        return Err(format!("Broadcast requires 1 to {max_bytes} encoded bytes.").into());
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
        Self::decode_with(bytes, TextEncoding::Gbk)
    }
    pub fn decode_with(bytes: &[u8], encoding: TextEncoding) -> Result<Self> {
        packet::sized(bytes, 1004, 29)?;
        if bytes[24] != 4 {
            return Err("Unexpected native talk string count".into());
        }
        let max_name = match encoding {
            TextEncoding::Gbk => 15,
            TextEncoding::Utf8 => 63,
        };
        let mut offset = 25;
        let mut strings = Vec::new();
        for index in 0..4 {
            let length = usize::from(*bytes.get(offset).ok_or("Truncated talk string")?);
            if index < 3 && length > max_name {
                return Err("Native talk name exceeds byte limit".into());
            }
            offset += 1;
            let raw = bytes
                .get(offset..offset + length)
                .ok_or("Truncated talk text")?;
            if raw.contains(&0) {
                return Err("NUL in talk text".into());
            }
            strings.push(packet::decode_text(raw, encoding)?);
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
        self.encode_with(TextEncoding::Gbk)
    }
    pub fn encode_with(&self, encoding: TextEncoding) -> Result<Vec<u8>> {
        let max_name = match encoding {
            TextEncoding::Gbk => 15,
            TextEncoding::Utf8 => 63,
        };
        let sender = packet::encode_short(&self.sender, max_name, encoding)?;
        let recipient = packet::encode_short(&self.recipient, max_name, encoding)?;
        let message = chat_bytes_with(&self.message, encoding)?;
        if sender.len() > max_name || recipient.len() > max_name {
            return Err("Chat name exceeds byte limit".into());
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
