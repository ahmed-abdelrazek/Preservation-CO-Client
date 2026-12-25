//! Guild status and member snapshots. Native client receiver: 0x4e6c39.
use crate::{Result, packet};
pub const MAX_GUILD_MEMBERS: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuildMember {
    pub name: String,
    pub level: u8,
    pub rank: u8,
    pub online: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guild {
    pub identity: u32,
    pub rank: u8,
    pub leader: String,
    pub name: Option<String>,
    pub fund: u64,
    pub donation: u32,
    pub members_count: u32,
    pub bulletin: String,
    pub allies: Vec<String>,
    pub enemies: Vec<String>,
    pub(crate) ally_ids: Vec<u32>,
    pub(crate) enemy_ids: Vec<u32>,
    pub members: Vec<GuildMember>,
    pub cursor: u32,
    pub raw: Vec<u8>,
}
impl Guild {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }
    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 1106, 37)?;
        if bytes.len() > 128 {
            return Err("Excessive guild status payload".into());
        }
        let leader = packet::decode_text(packet::fixed(bytes, 21)?, encoding)?;
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            rank: bytes[20],
            leader,
            name: None,
            fund: u64::from(packet::dword(bytes, 12)?),
            donation: packet::dword(bytes, 8)?,
            members_count: packet::dword(bytes, 16)?,
            bulletin: String::new(),
            allies: Vec::new(),
            enemies: Vec::new(),
            ally_ids: Vec::new(),
            enemy_ids: Vec::new(),
            members: Vec::new(),
            cursor: u32::MAX,
            raw: bytes.to_vec(),
        })
    }
    pub fn position(&self) -> String {
        if self.identity == 0 {
            return "--".into();
        }
        Self::rank_name(self.rank)
    }
    pub fn rank_name(value: u8) -> String {
        match value {
            100 => "Guild Leader".into(),
            90 => "Deputy Leader".into(),
            50 => "Member".into(),
            1 => "--".into(),
            rank => format!("Rank {rank}"),
        }
    }
}

/// Native `CMsgSyndicate` (type `1107`, 12+ bytes, `MsgServer.exe 0x4813ff`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyndicatePacket {
    pub action: u32,
    pub param: u32,
    pub name: Option<String>,
}

impl SyndicatePacket {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }

    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 1107, 12)?;
        let action = packet::dword(bytes, 4)?;
        let param = packet::dword(bytes, 8)?;
        let name = if bytes.len() >= 14 && bytes[12] >= 1 {
            let len = usize::from(bytes[13]);
            bytes
                .get(14..14 + len)
                .and_then(|raw| packet::decode_text(raw, encoding).ok())
                .filter(|s| !s.is_empty())
        } else {
            None
        };
        Ok(Self {
            action,
            param,
            name,
        })
    }

    pub fn encode(action: u32, param: u32, name: Option<&str>) -> Result<Vec<u8>> {
        Self::encode_with(action, param, name, crate::profile::TextEncoding::Gbk)
    }

    pub fn encode_with(
        action: u32,
        param: u32,
        name: Option<&str>,
        encoding: crate::profile::TextEncoding,
    ) -> Result<Vec<u8>> {
        let mut bytes = vec![0_u8; 12];
        bytes[2..4].copy_from_slice(&1107_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&action.to_le_bytes());
        bytes[8..12].copy_from_slice(&param.to_le_bytes());
        if let Some(name) = name {
            let max_name = match encoding {
                crate::profile::TextEncoding::Gbk => 15,
                crate::profile::TextEncoding::Utf8 => 63,
            };
            let encoded = packet::encode_short(name, max_name, encoding)?;
            bytes.push(1);
            bytes.push(encoded.len() as u8);
            bytes.extend_from_slice(&encoded);
        }
        let len = u16::try_from(bytes.len()).map_err(|_| "Syndicate packet too large")?;
        bytes[..2].copy_from_slice(&len.to_le_bytes());
        Ok(bytes)
    }
}
pub(crate) fn member_request(cursor: u32) -> Vec<u8> {
    let mut b = vec![12, 0, 247, 3, 0, 0, 0, 0, 11, 0, 0, 0];
    b[4..8].copy_from_slice(&cursor.to_le_bytes());
    b
}
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn member_page(bytes: &[u8]) -> Result<(u32, Vec<GuildMember>)> {
    member_page_with(bytes, crate::profile::TextEncoding::Gbk)
}
pub(crate) fn member_page_with(
    bytes: &[u8],
    encoding: crate::profile::TextEncoding,
) -> Result<(u32, Vec<GuildMember>)> {
    packet::sized(bytes, 1015, 12)?;
    let mut pos = 10;
    let mut rows = Vec::new();
    if bytes[8] != 11 || usize::from(bytes[9]) > MAX_GUILD_MEMBERS {
        return Err("Invalid guild member page".into());
    }
    let max_name = match encoding {
        crate::profile::TextEncoding::Gbk => 45,
        crate::profile::TextEncoding::Utf8 => 63,
    };
    for _ in 0..bytes[9] {
        let size = usize::from(*bytes.get(pos).ok_or("Missing member row")?);
        pos += 1;
        let row = packet::decode_text(
            bytes.get(pos..pos + size).ok_or("Short member row")?,
            encoding,
        )?;
        pos += size;
        let mut fields = row.split_ascii_whitespace();
        let (Some(name), Some(level), Some(online)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        if name.len() > max_name {
            continue;
        }
        let Ok(level) = level.parse() else { continue };
        rows.push(GuildMember {
            name: name.into(),
            level,
            rank: 0,
            online: online == "1",
        });
    }
    if pos + 2 != bytes.len() {
        return Err("Invalid member list length".into());
    }
    Ok((packet::dword(bytes, 4)?, rows))
}
#[cfg(test)]
#[path = "tests/guild.rs"]
mod tests;
