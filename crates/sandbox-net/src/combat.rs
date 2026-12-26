//! Native combat messages. Requests never choose damage or grant learned skills.
use crate::{Result, packet};
/// Native Conquer 0x4a3891: Cyclone shortens locomotion frames;
/// the listed attack states use two thirds of the authored attack interval.
pub fn locomotion_duration(base: std::time::Duration, flags: u64) -> std::time::Duration {
    if flags & 0x800000 != 0 {
        base / 2
    } else {
        base
    }
}
pub fn attack_accelerated(flags: u64) -> bool {
    flags & (0x200000 | 0x40000 | 0x800000) != 0
}
pub fn attack_duration(base: std::time::Duration, flags: u64) -> std::time::Duration {
    if attack_accelerated(flags) {
        base.mul_f64(2. / 3.)
    } else {
        base
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Repeat {
    pub target: u32,
    pub epoch: u64,
    pub map: u32,
    pub reach: u16,
    pub interval: std::time::Duration,
    pub last_sent: std::time::Instant,
    pub next: std::time::Instant,
}
impl Repeat {
    pub fn due(&mut self, now: std::time::Instant) -> bool {
        if now < self.next {
            return false;
        }
        self.last_sent = now;
        self.next = now + self.interval;
        true
    }
    /// Evaluates whether the next repeated attack is due under `flags` (e.g.
    /// Cyclone `0x800000` / Superman `0x40000`) so activating an XP buff mid-chain
    /// immediately shortens the pending interval.
    pub fn due_with(&mut self, now: std::time::Instant, flags: u64) -> bool {
        let effective = attack_duration(self.interval, flags);
        // Retime an unfinished swing on both gain and loss. An elapsed
        // deadline stays due even if the buff expired during a stall.
        if now < self.next {
            self.next = self.last_sent + effective;
        }
        if now < self.next {
            return false;
        }
        self.last_sent = now;
        self.next = now + effective;
        true
    }
}
pub fn validate_equipment(skill: u16, items: &[packet::ItemInfo]) -> Result<()> {
    if [1115, 2000].contains(&skill) {
        let weapon = |slot| {
            items
                .iter()
                .find(|i| i.slot == slot)
                .map(|i| i.kind % 1_000_000)
                .filter(|kind| (400_000..700_000).contains(kind))
                .map(|kind| kind / 1000)
        };
        if weapon(4).is_none() || weapon(4) != weapon(5) {
            return Err("This skill requires two weapons of the same type.".into());
        }
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proficiency {
    pub identity: u32,
    pub level: u16,
    pub experience: u32,
    pub raw: [u8; 16],
}
impl Proficiency {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1025, 16)?;
        let raw = bytes
            .try_into()
            .map_err(|_| "Unexpected native proficiency length")?;
        let identity = packet::dword(bytes, 4)?;
        let level = packet::word(bytes, 8)?;
        if identity > 999 || level > 20 {
            return Err("Unsupported weapon proficiency".into());
        }
        Ok(Self {
            identity,
            level,
            experience: packet::dword(bytes, 12)?,
            raw,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skill {
    pub identity: u16,
    pub level: u16,
    pub experience: u32,
    pub raw: [u8; 12],
}
impl Skill {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1103, 12)?;
        let raw = bytes
            .try_into()
            .map_err(|_| "Unexpected native skill size")?;
        let identity = packet::word(bytes, 8)?;
        if identity == 0 {
            return Err("Invalid learned skill".into());
        }
        Ok(Self {
            identity,
            level: packet::word(bytes, 10)?,
            experience: packet::dword(bytes, 4)?,
            raw,
        })
    }
}

/// Native `1104` (`CMsgFlushExp`): updates an existing weapon proficiency or skill's
/// accumulated experience without changing its level (`MsgServer 0x47d779`, `Conquer 0x4e739b`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlushExp {
    pub experience: u32,
    pub identity: u16,
    pub action: u8,
    pub raw: [u8; 12],
}
impl FlushExp {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1104, 12)?;
        let raw: [u8; 12] = bytes
            .try_into()
            .map_err(|_| "Unexpected native flush experience size")?;
        let identity = packet::word(bytes, 8)?;
        // WeaponSkillName.ini lists Boxing as 000. Magic IDs still start above zero.
        if identity == 0 && bytes[10] != 0 {
            return Err("Invalid flush experience target".into());
        }
        Ok(Self {
            experience: packet::dword(bytes, 4)?,
            identity,
            action: bytes[10],
            raw,
        })
    }
}
pub use crate::enums::combat::Event;
impl Event {
    /// Match a normal shot to the last write or result for this actor and
    /// target. A spell or a different target cannot consume the pending shot.
    pub fn previous_bow<'a>(
        events: impl DoubleEndedIterator<Item = &'a (u64, std::time::Instant, Event)>,
        actor: u32,
        target: u32,
    ) -> Option<&'a (u64, std::time::Instant, Event)> {
        events.rev().find(|(_, _, event)| {
            matches!(event, Self::AttackStarted(p) | Self::Interaction(p)
                if p.actor == actor && p.kind == 25 && p.target == target)
        })
    }

    /// Successful local writes and otherwise unanimated server repeats.
    pub fn hero_swing(&self, identity: u32) -> Option<&Interaction> {
        match self {
            Self::AttackStarted(p) if p.actor == identity => Some(p),
            Self::Interaction(p) if p.actor == identity && p.server_swing => Some(p),
            _ => None,
        }
    }

    pub(crate) fn sent(bytes: &[u8], local_identity: Option<u32>) -> Result<Option<Self>> {
        match packet::word(bytes, 2)? {
            1022 if matches!(packet::word(bytes, 20)?, 2 | 25) => {
                Ok(Some(Self::AttackStarted(Interaction::decode(bytes)?)))
            }
            1022 if packet::word(bytes, 20)? == 21 => Ok(unstamp_cast(bytes).map(
                |(actor, skill, level)| Self::CastStarted {
                    actor,
                    skill,
                    level,
                },
            )),
            1101 => {
                let request = crate::ground::Item::decode(bytes)?;
                Ok(local_identity
                    .filter(|id| *id != 0)
                    .filter(|_| request.action == 3)
                    .map(|actor| Self::PickupStarted {
                        actor,
                        position: [request.x, request.y],
                    }))
            }
            _ => Ok(None),
        }
    }
}
#[derive(Clone, Debug)]
pub struct RoleEffect {
    pub actor: u32,
    pub command: u8,
    pub names: Vec<String>,
    pub raw: Vec<u8>,
}
impl RoleEffect {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }
    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 1015, 12)?;
        let count = usize::from(bytes[9]);
        if count > 8 {
            return Err("Excessive effect strings".into());
        }
        let mut offset = 10;
        let mut names = Vec::new();
        for _ in 0..count {
            let length = usize::from(*bytes.get(offset).ok_or("Missing effect string length")?);
            offset += 1;
            let text = bytes
                .get(offset..offset + length)
                .ok_or("Truncated effect string")?;
            if text.contains(&0) {
                return Err("NUL in effect name".into());
            }
            names.push(packet::decode_text(text, encoding)?);
            offset += length;
        }
        if offset + 2 != bytes.len() {
            return Err("Invalid native string allocation tail".into());
        }
        Ok(Self {
            actor: packet::dword(bytes, 4)?,
            command: bytes[8],
            names,
            raw: bytes.to_vec(),
        })
    }
}
/// Client-side 0x4d5cf4 cycle. This is never encoded in packet 1022.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Swing {
    #[default]
    First,
    Second,
    Third,
    Fourth,
}
impl Swing {
    pub const WINDOW: std::time::Duration = std::time::Duration::from_secs(10);

    pub fn next(self, gap: Option<std::time::Duration>) -> Self {
        if gap.is_none_or(|elapsed| elapsed >= Self::WINDOW) {
            return Self::First;
        }
        match self {
            Self::First => Self::Second,
            Self::Second => Self::Third,
            Self::Third => Self::Fourth,
            Self::Fourth => Self::First,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Interaction {
    /// Resolved once on intake so queued poses and sounds agree.
    pub swing: Swing,
    /// A server repeat needs its own pose and sound, without another write.
    pub server_swing: bool,
    pub timestamp: u32,
    pub actor: u32,
    pub target: u32,
    pub position: [u16; 2],
    pub kind: u16,
    pub value: u32,
    pub extra: u32,
    pub raw: Vec<u8>,
}
impl Interaction {
    pub fn damaging_hit(&self) -> bool {
        matches!(self.kind, 2 | 25) && self.actor != self.target && self.value > 0
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1022, 32)?;
        if bytes.len() != 32 {
            return Err("Unexpected native interaction size".into());
        }
        Ok(Self {
            swing: Swing::First,
            server_swing: false,
            timestamp: packet::dword(bytes, 4)?,
            actor: packet::dword(bytes, 8)?,
            target: packet::dword(bytes, 12)?,
            position: [packet::word(bytes, 16)?, packet::word(bytes, 18)?],
            kind: packet::word(bytes, 20)?,
            value: packet::dword(bytes, 24)?,
            extra: packet::dword(bytes, 28)?,
            raw: bytes.to_vec(),
        })
    }
}
pub fn attack(actor: u32, target: u32, position: [u16; 2]) -> Result<Vec<u8>> {
    if actor == 0 || target == 0 || actor == target {
        return Err("Invalid attack target".into());
    }
    let mut bytes = vec![0; 32];
    bytes[..2].copy_from_slice(&32_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1022_u16.to_le_bytes());
    bytes[8..12].copy_from_slice(&actor.to_le_bytes());
    bytes[12..16].copy_from_slice(&target.to_le_bytes());
    bytes[16..18].copy_from_slice(&position[0].to_le_bytes());
    bytes[18..20].copy_from_slice(&position[1].to_le_bytes());
    bytes[20..22].copy_from_slice(&2_u16.to_le_bytes());
    Ok(bytes)
}
pub fn shoot(actor: u32, target: u32, position: [u16; 2]) -> Result<Vec<u8>> {
    let mut bytes = attack(actor, target, position)?;
    bytes[20..22].copy_from_slice(&25_u16.to_le_bytes());
    Ok(bytes)
}
/// Prepare plaintext magic fields; the network worker stamps/obfuscates at send.
pub fn cast(
    actor: u32,
    target: u32,
    position: [u16; 2],
    skill: u16,
    level: u16,
) -> Result<Vec<u8>> {
    if actor == 0 || skill == 0 || level > 255 {
        return Err("Invalid native spell request".into());
    }
    let mut bytes = attack(
        actor,
        if target == 0 || target == actor {
            u32::MAX
        } else {
            target
        },
        position,
    )?;
    bytes[12..16].copy_from_slice(&target.to_le_bytes());
    bytes[20..22].copy_from_slice(&21_u16.to_le_bytes());
    bytes[24..26].copy_from_slice(&skill.to_le_bytes());
    bytes[26..28].copy_from_slice(&level.to_le_bytes());
    Ok(bytes)
}
/// Recovers `(actor, skill, level)` from a stamped kind-21 request, inverting
/// `stamp_request` (the rotation/xor/offset obfuscation of the magic fields).
fn unstamp_cast(bytes: &[u8]) -> Option<(u32, u16, u16)> {
    let request = Interaction::decode(bytes).ok()?;
    let actor = request.actor;
    let timestamp = request.timestamp;
    let stored = request.value as u16;
    let skill = (stored ^ actor as u16 ^ 0x915d)
        .rotate_left(3)
        .wrapping_add(0x14be);
    let mut level = (request.value >> 16) as u16 ^ 0x3721;
    // `stamp_request` tests this list against the already obfuscated field.
    if matches!(stored, 1000..=1002 | 1030 | 1125 | 1150 | 1160 | 1165) {
        level ^= 0x6279;
    }
    let level = level.wrapping_sub((timestamp as u16 & 255) << 8);
    (actor != 0 && skill != 0 && level <= 255).then_some((actor, skill, level))
}
pub fn stamp_request(bytes: &mut [u8], timestamp: u32) -> Result<()> {
    let request = Interaction::decode(bytes)?;
    bytes[4..8].copy_from_slice(&timestamp.to_le_bytes());
    if request.kind == 21 {
        let actor = request.actor;
        let magic =
            (request.value as u16).wrapping_sub(0x14be).rotate_right(3) ^ actor as u16 ^ 0x915d;
        let target = (request.target.wrapping_sub(0x8b90b51a) ^ actor ^ 0x5f2d2463).rotate_left(13);
        let x = request.position[0].wrapping_sub(0xdd12).rotate_right(1) ^ actor as u16 ^ 0x2ed6;
        let y = request.position[1].wrapping_sub(0x76de).rotate_right(5) ^ actor as u16 ^ 0xb99b;
        let mut level =
            ((request.value >> 16) as u16).wrapping_add((timestamp as u16 & 255) << 8) ^ 0x3721;
        if matches!(magic, 1000..=1002 | 1030 | 1125 | 1150 | 1160 | 1165) {
            level ^= 0x6279;
        }
        bytes[12..16].copy_from_slice(&target.to_le_bytes());
        bytes[16..18].copy_from_slice(&x.to_le_bytes());
        bytes[18..20].copy_from_slice(&y.to_le_bytes());
        bytes[24..26].copy_from_slice(&magic.to_le_bytes());
        bytes[26..28].copy_from_slice(&level.to_le_bytes());
    }
    Ok(())
}
#[derive(Clone, Debug)]
pub struct SpellEffect {
    /// Worker-captured caster location; not an extra wire field.
    pub source_position: Option<[u16; 2]>,
    pub actor: u32,
    pub position: [u16; 2],
    pub skill: u16,
    pub level: u16,
    pub targets: Vec<(u32, u32, u32)>,
    pub raw: Vec<u8>,
}
impl SpellEffect {
    pub fn hits(&self, identity: u32) -> bool {
        self.actor != identity && self.targets.iter().any(|t| t.0 == identity && t.1 > 0)
    }
    /// 1105 has a 32-byte fixed portion and 12 bytes per target.
    pub const MAX_TARGETS: usize = 82;
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1105, 32)?;
        let count = usize::from(bytes[16]);
        if count > Self::MAX_TARGETS || bytes.len() != 32 + 12 * count {
            return Err("Invalid native spell target count/tail".into());
        }
        let mut targets = Vec::with_capacity(count);
        for i in 0..count {
            let o = 20 + i * 12;
            targets.push((
                packet::dword(bytes, o)?,
                packet::dword(bytes, o + 4)?,
                packet::dword(bytes, o + 8)?,
            ));
        }
        Ok(Self {
            actor: packet::dword(bytes, 4)?,
            position: [packet::word(bytes, 8)?, packet::word(bytes, 10)?],
            source_position: None,
            skill: packet::word(bytes, 12)?,
            level: packet::word(bytes, 14)?,
            targets,
            raw: bytes.to_vec(),
        })
    }
}
#[cfg(test)]
#[path = "tests/combat.rs"]
mod tests;
