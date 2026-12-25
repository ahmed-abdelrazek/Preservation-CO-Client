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
    pub rank: Option<u32>,
    pub gender: u32,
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
    pub minutes_left: u16,
    pub lookface: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentorEntry {
    pub identity: u32,
    pub name: String,
    pub online: bool,
    pub is_mentor: bool,
    pub lookface: u32,
    pub level: u8,
    pub profession: u8,
    pub pk: i16,
    pub spouse: String,
    pub date: u32,
    pub shared: u32,
    pub contribution: [u64; 3],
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
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }

    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 1019, 36)?;
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            action: bytes[8],
            online: bytes[9] != 0,
            lookface: packet::dword(bytes, 12)?,
            extra: packet::dword(bytes, 16)?,
            name: packet::decode_text(packet::fixed(bytes, 20)?, encoding)?,
        })
    }

    pub fn encode(identity: u32, action: u8, name: &str) -> Result<Vec<u8>> {
        Self::encode_with(identity, action, name, crate::profile::TextEncoding::Gbk)
    }

    pub fn encode_with(
        identity: u32,
        action: u8,
        name: &str,
        encoding: crate::profile::TextEncoding,
    ) -> Result<Vec<u8>> {
        let mut bytes = vec![0_u8; 36];
        bytes[..2].copy_from_slice(&36_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1019_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&identity.to_le_bytes());
        bytes[8] = action;
        let encoded = packet::encode_short(name, 15, encoding)?;
        bytes[20..20 + encoded.len()].copy_from_slice(&encoded);
        Ok(bytes)
    }
}

impl FriendInfo {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }

    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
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
            mate: packet::decode_text(packet::fixed(bytes, 20)?, encoding)?,
            is_enemy: bytes[36] != 0,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TradeBuddyPacket {
    pub identity: u32,
    pub action: u8,
    pub online: bool,
    pub minutes_left: u16,
    pub extra: u32,
    pub name: String,
}

impl TradeBuddyPacket {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }

    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 2046, 32)?;
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            action: bytes[8],
            online: bytes[9] != 0,
            minutes_left: packet::word(bytes, 10)?,
            extra: packet::dword(bytes, 12)?,
            name: packet::decode_text(packet::fixed(bytes, 16)?, encoding)?,
        })
    }

    pub fn encode(identity: u32, action: u8, name: &str) -> Result<Vec<u8>> {
        Self::encode_with(identity, action, name, crate::profile::TextEncoding::Gbk)
    }

    pub fn encode_with(
        identity: u32,
        action: u8,
        name: &str,
        encoding: crate::profile::TextEncoding,
    ) -> Result<Vec<u8>> {
        let mut bytes = vec![0_u8; 32];
        bytes[..2].copy_from_slice(&32_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&2046_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&identity.to_le_bytes());
        bytes[8] = action;
        let encoded = packet::encode_short(name, 15, encoding)?;
        bytes[16..16 + encoded.len()].copy_from_slice(&encoded);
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
        Self::request_with(name, crate::profile::TextEncoding::Gbk)
    }
    pub fn request_with(name: &str, encoding: crate::profile::TextEncoding) -> Result<Vec<u8>> {
        let max_name = match encoding {
            crate::profile::TextEncoding::Gbk => 15,
            crate::profile::TextEncoding::Utf8 => 63,
        };
        let name = packet::encode_short(name, max_name, encoding)?;
        if name.is_empty() || name.len() > max_name || name.contains(&0) {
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
    pub score_rows: Vec<String>,
    pub guild_names: BTreeMap<u32, String>,
    pub mentor_power: Option<(u32, u32)>,
    pub contribution: crate::nobility::Ranking,
    pub board_body: Option<crate::state::ChatMessage>,
    pub friends: BTreeMap<u32, FriendEntry>,
    pub enemies: BTreeMap<u32, FriendEntry>,
    pub partners_loaded: bool,
    pub partners: BTreeMap<u32, TradePartner>,
    pub mentors: Vec<MentorEntry>,
    pub guide: crate::state::mentor::Guide,
    pub info_cache: BTreeMap<u32, FriendInfo>,
    pub whisper_profiles: BTreeMap<String, WhisperProfile>,
}

impl SocialLists {
    pub fn clear(&mut self) {
        self.score_rows.clear();
        self.board_body = None;
        self.contribution = Default::default();
        self.friends.clear();
        self.enemies.clear();
        self.partners_loaded = false;
        self.partners.clear();
        self.mentors.clear();
        self.guide = Default::default();
        self.guild_names.clear();
        self.mentor_power = None;
        self.info_cache.clear();
        self.whisper_profiles.clear();
    }

    pub fn apply_friend(&mut self, pkt: FriendPacket) {
        let id = pkt.identity;
        let (list, max) = match pkt.action {
            11..=15 => (&mut self.friends, MAX_FRIENDS),
            16..=19 => (&mut self.enemies, MAX_ENEMIES),
            _ => return,
        };
        if id == 0 {
            return;
        }
        if matches!(pkt.action, 14 | 18) {
            list.remove(&id);
            self.info_cache.remove(&id);
            return;
        }
        let previous = list.get(&id);
        if previous.is_none() && list.len() >= max {
            return;
        }
        let name = if pkt.name.is_empty() {
            let Some(old) = previous else {
                return;
            };
            old.name.clone()
        } else {
            pkt.name
        };
        // 0x457d7c supplies the peerage and gender pair in the two extra words.
        let role = matches!(pkt.extra, 1 | 2)
            && (pkt.lookface == 0 || crate::nobility::RANKS.contains(&pkt.lookface));
        let rank = if role {
            Some(pkt.lookface)
        } else {
            previous.and_then(|v| v.rank)
        };
        let gender = if role {
            pkt.extra
        } else {
            previous.map_or(0, |v| v.gender)
        };
        let lookface = if pkt.lookface >= 1000 {
            pkt.lookface
        } else {
            previous.map_or(0, |v| v.lookface)
        };
        if !matches!(pkt.action, 12 | 16) {
            self.info_cache.remove(&id);
        }
        let online = match pkt.action {
            12 | 16 => true,
            13 | 17 => false,
            _ => pkt.online,
        };
        list.insert(
            id,
            FriendEntry {
                identity: id,
                name,
                online,
                lookface,
                rank,
                gender,
            },
        );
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
            8 => self.partners_loaded = true,
            2 | 3 | 7 => {
                if let Some(p) = self.partners.get_mut(&pkt.identity) {
                    if pkt.extra >= 10000 {
                        p.lookface = pkt.extra;
                    }
                    if pkt.action == 7 {
                        p.minutes_left = pkt.minutes_left;
                    } else {
                        p.online = pkt.action == 2;
                    }
                }
            }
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
                        minutes_left: pkt.minutes_left,
                        lookface: pkt.extra,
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
