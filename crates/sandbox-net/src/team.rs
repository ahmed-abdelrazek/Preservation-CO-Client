//! Native Team (`1023` `CMsgTeam` and `1026` `CMsgTeamMember`).
use crate::{Result, packet};

pub fn auto_invite_packet(enabled: bool) -> Vec<u8> {
    let mut b = vec![0; 20];
    b[..4].copy_from_slice(&[20, 0, 0xfd, 7]);
    b[8] = u8::from(enabled);
    b
}

pub const MAX_TEAM_MEMBERS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamPacket {
    pub action: u32,
    pub player_id: u32,
}

impl TeamPacket {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1023, 12)?;
        Ok(Self {
            action: packet::dword(bytes, 4)?,
            player_id: packet::dword(bytes, 8)?,
        })
    }

    pub fn encode(action: u32, player_id: u32) -> Vec<u8> {
        let mut bytes = vec![0_u8; 12];
        bytes[..2].copy_from_slice(&12_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1023_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&action.to_le_bytes());
        bytes[8..12].copy_from_slice(&player_id.to_le_bytes());
        bytes
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamMember {
    pub name: String,
    pub identity: u32,
    pub lookface: u32,
    pub max_hp: u16,
    pub hp: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamMemberPacket {
    pub action: u8,
    pub members: Vec<TeamMember>,
}

impl TeamMemberPacket {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }

    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 1026, 8)?;
        let action = bytes[4];
        let count = usize::from(bytes[5]);
        if count > MAX_TEAM_MEMBERS {
            return Err("Excessive team member count".into());
        }
        let expected = 8 + count * 28;
        if bytes.len() < expected {
            return Err("Truncated team member list".into());
        }
        let mut members = Vec::with_capacity(count);
        for i in 0..count {
            let base = 8 + i * 28;
            let name = packet::decode_text(packet::fixed(bytes, base)?, encoding)?;
            let identity = packet::dword(bytes, base + 16)?;
            let lookface = packet::dword(bytes, base + 20)?;
            let max_hp = packet::word(bytes, base + 24)?;
            let hp = packet::word(bytes, base + 26)?;
            members.push(TeamMember {
                name,
                identity,
                lookface,
                max_hp,
                hp,
            });
        }
        Ok(Self { action, members })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamLocation {
    pub identity: u32,
    pub tile: [u16; 2],
    pub received: std::time::Instant,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamState {
    pub members: Vec<TeamMember>,
    pub leader_id: Option<u32>,
    pub auto_join: bool,
    pub auto_invite: bool,
    pub forbid_join: bool,
    pub close_money: bool,
    pub close_item: bool,
    pub captain_location: Option<TeamLocation>,
    pub member_location: Option<TeamLocation>,
}

impl TeamState {
    pub fn clear(&mut self) {
        *self = Self {
            auto_join: self.auto_join,
            ..Self::default()
        };
    }

    pub fn other_member(&self, hero: u32, id: u32) -> bool {
        id != 0 && id != hero && self.members.iter().any(|m| m.identity == id)
    }
    pub(crate) fn clear_locations(&mut self) {
        self.member_location = None;
        self.captain_location = None;
    }
    pub(crate) fn locate(&mut self, hero: u32, map: u32, action: packet::Action) -> bool {
        let id = if action.subtype == 101 {
            action.identity
        } else {
            action.data
        };
        if !self.other_member(hero, id) {
            return false;
        }
        let location = TeamLocation {
            identity: id,
            tile: [action.x, action.y],
            received: std::time::Instant::now(),
        };
        match action.subtype {
            101 if self.leader_id == Some(id) => {
                self.captain_location = (action.data == map).then_some(location)
            }
            106 if action.identity == id || action.identity == hero => {
                self.member_location = Some(location)
            }
            _ => return false,
        }
        true
    }
    pub fn in_team(&self) -> bool {
        self.leader_id.is_some() || !self.members.is_empty()
    }

    pub fn is_leader(&self, hero_id: u32) -> bool {
        self.leader_id
            .or_else(|| self.members.first().map(|m| m.identity))
            == Some(hero_id)
    }

    pub fn apply_team_packet(&mut self, pkt: &TeamPacket, hero_id: u32) {
        match pkt.action {
            0 => {
                self.clear();
                self.leader_id = Some(hero_id);
                // MsgServer 0x45c1df initializes +0x24 to the action-12 value.
                self.close_item = true;
            }
            2 | 6 => {
                // Leave / Dismiss.
                if pkt.player_id == 0
                    || pkt.player_id == hero_id
                    || pkt.action == 6
                    || self.leader_id == Some(pkt.player_id)
                {
                    self.clear();
                } else {
                    self.members.retain(|m| m.identity != pkt.player_id);
                }
            }
            7 => {
                if pkt.player_id == hero_id {
                    self.clear();
                } else {
                    self.members.retain(|m| m.identity != pkt.player_id);
                }
            }
            8 => self.forbid_join = true,
            9 => self.forbid_join = false,
            10 => self.close_money = true,
            11 => self.close_money = false,
            12 => self.close_item = true,
            13 => self.close_item = false,
            _ => {}
        }
    }

    pub fn apply_members(&mut self, pkt: TeamMemberPacket) {
        match pkt.action {
            0 => {
                for member in pkt.members {
                    if member.identity == 0 {
                        continue;
                    }
                    if let Some(existing) = self
                        .members
                        .iter_mut()
                        .find(|m| m.identity == member.identity)
                    {
                        *existing = member;
                    } else if self.members.len() < MAX_TEAM_MEMBERS {
                        if self.members.is_empty() && self.leader_id.is_none() {
                            self.leader_id = Some(member.identity);
                        }
                        if self.leader_id == Some(member.identity) {
                            self.members.insert(0, member);
                        } else {
                            self.members.push(member);
                        }
                    }
                }
            }
            1 => {
                for member in pkt.members {
                    self.members.retain(|m| m.identity != member.identity);
                }
                if self
                    .leader_id
                    .is_some_and(|id| !self.members.iter().any(|m| m.identity == id))
                {
                    self.clear();
                }
            }
            _ => {}
        }
    }
}
