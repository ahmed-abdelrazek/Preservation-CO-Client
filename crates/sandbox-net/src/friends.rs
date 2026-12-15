//! Friends (`1019`), Friend Info (`2033`), Trade Partners (`2046`), and Mentor state.
use crate::{Result, packet};
use std::collections::BTreeMap;

pub const MAX_FRIENDS: usize = 50;
pub const MAX_ENEMIES: usize = 50;
pub const MAX_PARTNERS: usize = 20;
pub const MAX_INFO_CACHE: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendEntry {
    pub identity: u32,
    pub name: String,
    pub online: bool,
    pub lookface: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendInfo {
    pub identity: u32,
    pub lookface: u32,
    pub level: u8,
    pub profession: u8,
    pub pk_points: i16,
    pub guild_id: u32,
    pub guild_rank: u8,
    pub mate: String,
    pub is_enemy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TradePartner {
    pub identity: u32,
    pub name: String,
    pub online: bool,
    pub hours_left: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentorEntry {
    pub identity: u32,
    pub name: String,
    pub online: bool,
    pub is_mentor: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendPacket {
    pub identity: u32,
    pub action: u8,
    pub online: bool,
    pub lookface: u32,
    pub extra: u32,
    pub name: String,
}

impl FriendPacket {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1019, 36)?;
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            action: bytes[8],
            online: bytes[9] != 0,
            lookface: packet::dword(bytes, 12)?,
            extra: packet::dword(bytes, 16)?,
            name: packet::text(packet::fixed(bytes, 20)?)?,
        })
    }

    pub fn encode(identity: u32, action: u8, name: &str) -> Result<Vec<u8>> {
        let mut bytes = vec![0_u8; 36];
        bytes[..2].copy_from_slice(&36_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1019_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&identity.to_le_bytes());
        bytes[8] = action;
        let gbk = packet::legacy(name)?;
        if gbk.len() > 15 {
            return Err("Friend name exceeds 15 bytes".into());
        }
        bytes[20..20 + gbk.len()].copy_from_slice(&gbk);
        Ok(bytes)
    }
}

impl FriendInfo {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 2033, 40)?;
        let syn_and_rank = packet::dword(bytes, 16)?;
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            lookface: packet::dword(bytes, 8)?,
            level: bytes[12],
            profession: bytes[13],
            pk_points: i16::from_le_bytes(
                bytes[14..16]
                    .try_into()
                    .map_err(|_| "Truncated friend PK field")?,
            ),
            guild_id: syn_and_rank & 0x00ff_ffff,
            guild_rank: (syn_and_rank >> 24) as u8,
            mate: packet::text(packet::fixed(bytes, 20)?)?,
            is_enemy: bytes[36] != 0,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TradeBuddyPacket {
    pub identity: u32,
    pub action: u8,
    pub online: bool,
    pub hours_left: u16,
    pub extra: u32,
    pub name: String,
}

impl TradeBuddyPacket {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 2046, 32)?;
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            action: bytes[8],
            online: bytes[9] != 0,
            hours_left: packet::word(bytes, 10)?,
            extra: packet::dword(bytes, 12)?,
            name: packet::text(packet::fixed(bytes, 16)?)?,
        })
    }

    pub fn encode(identity: u32, action: u8, name: &str) -> Result<Vec<u8>> {
        let mut bytes = vec![0_u8; 32];
        bytes[..2].copy_from_slice(&32_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&2046_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&identity.to_le_bytes());
        bytes[8] = action;
        let gbk = packet::legacy(name)?;
        if gbk.len() > 15 {
            return Err("Partner name exceeds 15 bytes".into());
        }
        bytes[16..16 + gbk.len()].copy_from_slice(&gbk);
        Ok(bytes)
    }
}

/// MsgName 1015/26. The server appends a profile to the requested name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhisperProfile {
    pub identity: u32,
    pub level: u8,
    pub battle_power: u32,
    pub guild: String,
    pub secondary: String,
    pub spouse: String,
    pub rank: i32,
    pub gender: i32,
}
impl WhisperProfile {
    pub fn request(name: &str) -> Result<Vec<u8>> {
        let name = packet::legacy(name)?;
        if name.is_empty() || name.len() > 15 || name.contains(&0) {
            return Err("Invalid whisper recipient".into());
        }
        let size = 13 + name.len();
        let mut b = vec![0; size];
        b[..2].copy_from_slice(&(size as u16).to_le_bytes());
        b[2..4].copy_from_slice(&1015u16.to_le_bytes());
        b[8..11].copy_from_slice(&[26, 1, name.len() as u8]);
        b[11..size - 2].copy_from_slice(&name);
        Ok(b)
    }
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let mut fields = text.split_ascii_whitespace();
        let identity = fields.next()?.parse().ok()?;
        if identity == 0 {
            return None;
        }
        let level = fields.next()?.parse().ok()?;
        let battle_power = fields.next()?.parse().ok()?;
        let guild = fields.next()?.strip_prefix('#')?.replace('~', " ");
        let secondary = fields.next()?.strip_prefix('#')?.replace('~', " ");
        let rest: Vec<_> = fields.collect();
        let (spouse, rank, gender) = match rest.as_slice() {
            [spouse, rank, gender] => (*spouse, *rank, *gender),
            [rank, gender] => ("", *rank, *gender),
            _ => return None,
        };
        Some(Self {
            identity,
            level,
            battle_power,
            guild,
            secondary,
            spouse: spouse.into(),
            rank: rank.parse().ok()?,
            gender: gender.parse().ok()?,
        })
    }
}
#[derive(Clone, Debug, Default)]
pub struct SocialLists {
    pub friends: BTreeMap<u32, FriendEntry>,
    pub enemies: BTreeMap<u32, FriendEntry>,
    pub partners: BTreeMap<u32, TradePartner>,
    pub mentors: Vec<MentorEntry>,
    pub info_cache: BTreeMap<u32, FriendInfo>,
    pub whisper_profiles: BTreeMap<String, WhisperProfile>,
}

impl SocialLists {
    pub fn clear(&mut self) {
        self.friends.clear();
        self.enemies.clear();
        self.partners.clear();
        self.mentors.clear();
        self.info_cache.clear();
        self.whisper_profiles.clear();
    }

    pub fn apply_friend(&mut self, pkt: FriendPacket) {
        match pkt.action {
            11 | 12 | 13 | 15 => {
                if !self.friends.contains_key(&pkt.identity) && self.friends.len() >= MAX_FRIENDS {
                    return;
                }
                let online = match pkt.action {
                    12 | 15 => true,
                    13 => false,
                    _ => pkt.online,
                };
                self.friends.insert(
                    pkt.identity,
                    FriendEntry {
                        identity: pkt.identity,
                        name: pkt.name,
                        online,
                        lookface: pkt.lookface,
                    },
                );
            }
            14 => {
                self.friends.remove(&pkt.identity);
            }
            16 | 17 | 19 => {
                if !self.enemies.contains_key(&pkt.identity) && self.enemies.len() >= MAX_ENEMIES {
                    return;
                }
                let online = match pkt.action {
                    16 | 19 => true,
                    17 => false,
                    _ => pkt.online,
                };
                self.enemies.insert(
                    pkt.identity,
                    FriendEntry {
                        identity: pkt.identity,
                        name: pkt.name,
                        online,
                        lookface: pkt.lookface,
                    },
                );
            }
            18 => {
                self.enemies.remove(&pkt.identity);
            }
            _ => {}
        }
    }

    pub fn apply_friend_info(&mut self, info: FriendInfo) {
        if !self.info_cache.contains_key(&info.identity)
            && self.info_cache.len() >= MAX_INFO_CACHE
            && let Some(&oldest) = self.info_cache.keys().next()
        {
            self.info_cache.remove(&oldest);
        }
        self.info_cache.insert(info.identity, info);
    }

    pub fn apply_trade_buddy(&mut self, pkt: TradeBuddyPacket) {
        match pkt.action {
            4 => {
                self.partners.remove(&pkt.identity);
            }
            5 => {
                if !self.partners.contains_key(&pkt.identity) && self.partners.len() >= MAX_PARTNERS
                {
                    return;
                }
                self.partners.insert(
                    pkt.identity,
                    TradePartner {
                        identity: pkt.identity,
                        name: pkt.name,
                        online: pkt.online,
                        hours_left: pkt.hours_left,
                    },
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "tests/social_windows.rs"]
mod tests;
