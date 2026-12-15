//! Bounded passive guild status. Native client receiver: 0x4e6c39.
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
    pub members: Vec<GuildMember>,
    pub raw: Vec<u8>,
}
impl Guild {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1106, 37)?;
        if bytes.len() > 128 {
            return Err("Excessive guild status payload".into());
        }
        let leader = packet::text(packet::fixed(bytes, 21)?)?;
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
            members: Vec::new(),
            raw: bytes.to_vec(),
        })
    }
    pub fn position(&self) -> String {
        if self.identity == 0 {
            return "--".into();
        }
        match self.rank {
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
        packet::sized(bytes, 1107, 12)?;
        let action = packet::dword(bytes, 4)?;
        let param = packet::dword(bytes, 8)?;
        let name = if bytes.len() >= 14 && bytes[12] >= 1 {
            let len = usize::from(bytes[13]);
            bytes
                .get(14..14 + len)
                .and_then(|raw| packet::text(raw).ok())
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
        let mut bytes = vec![0_u8; 12];
        bytes[2..4].copy_from_slice(&1107_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&action.to_le_bytes());
        bytes[8..12].copy_from_slice(&param.to_le_bytes());
        if let Some(name) = name {
            let gbk = packet::legacy(name)?;
            if gbk.len() > 15 {
                return Err("Guild string exceeds 15 bytes".into());
            }
            bytes.push(1);
            bytes.push(gbk.len() as u8);
            bytes.extend_from_slice(&gbk);
        }
        let len = u16::try_from(bytes.len()).map_err(|_| "Syndicate packet too large")?;
        bytes[..2].copy_from_slice(&len.to_le_bytes());
        Ok(bytes)
    }
}
#[cfg(test)]
#[path = "tests/guild.rs"]
mod tests;
