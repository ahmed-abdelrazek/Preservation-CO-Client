//! Original client 0x4aac39 components and 0x4b8028 peerage inputs.
use crate::{Result, packet, state::Snapshot};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nobility {
    pub identity: u32,
    pub donation: u64,
    pub bonus: u32,
    pub ranking: i32,
    pub raw: Vec<u8>,
}
impl Nobility {
    pub fn decode(bytes: &[u8]) -> Result<Option<Self>> {
        if bytes.len() < 24
            || bytes.len() > 512
            || packet::word(bytes, 2)? != 2064
            || usize::from(packet::word(bytes, 0)?) != bytes.len()
        {
            return Err("Invalid native nobility packet".into());
        }
        if packet::word(bytes, 4)? != 3 {
            return Ok(None);
        }
        // CMsgPeerage 0x4e2f20 registers its packed table at wire 16.
        if bytes[16] != 1 {
            return Err("Invalid native nobility string count".into());
        }
        let length = usize::from(bytes[17]);
        let end = 18 + length;
        if end > bytes.len() || ![0, 3, 7].contains(&(bytes.len() - end)) {
            return Err("Invalid native nobility string bounds".into());
        }
        let fields: Vec<_> = std::str::from_utf8(&bytes[18..end])?
            .split_ascii_whitespace()
            .collect();
        if fields.len() != 4 {
            return Err("Invalid native nobility fields".into());
        }
        let identity = fields[0].parse()?;
        let bonus = fields[2].parse()?;
        if identity != packet::dword(bytes, 8)? || ![0, 1, 3, 5, 7, 9, 12].contains(&bonus) {
            return Err("Invalid native nobility identity or bonus".into());
        }
        Ok(Some(Self {
            identity,
            donation: fields[1].parse()?,
            bonus,
            ranking: fields[3].parse()?,
            raw: bytes.to_vec(),
        }))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Components {
    pub level: u32,
    pub rebirth: u32,
    pub quality: u32,
    pub sockets: u32,
    pub gems: u32,
    pub upgrades: u32,
    pub other: u32,
}
impl Components {
    pub fn total(self) -> u32 {
        self.level
            + self.rebirth
            + self.quality
            + self.sockets
            + self.gems
            + self.upgrades
            + self.other
    }
}
pub fn calculate(state: &Snapshot) -> Components {
    let mut value = equipment(&state.items);
    value.level = u32::from(state.character.level);
    value.rebirth = state.attributes.get(&23).copied().unwrap_or(0).min(2) as u32 * 5;
    value.other = state.nobility.as_ref().map_or(0, |n| n.bonus);
    value
}
/// Item contributions only, safe to use for an inspected character.
pub fn equipment(items: &[packet::ItemInfo]) -> Components {
    let mut value = Components {
        level: 0,
        rebirth: 0,
        quality: 0,
        sockets: 0,
        gems: 0,
        upgrades: 0,
        other: 0,
    };
    // 0x4152cd: backsword (421xxx); sort 5: two-handed weapons/bows.
    let double = items
        .iter()
        .any(|i| i.slot == 4 && (i.kind / 1000 == 421 || i.kind / 100000 == 5));
    for item in items
        .iter()
        .filter(|i| (1..=8).contains(&i.slot) && i.slot != 7)
    {
        if item.slot == 5 && double
            || item.kind / 10000 == 105
            || u16::from_le_bytes([item.raw[12], item.raw[13]]) == 0
        {
            continue;
        }
        let multiplier = if item.slot == 4 && double { 2 } else { 1 };
        value.quality += match item.kind % 10 {
            6 => 1,
            7 => 2,
            8 => 3,
            9 => 4,
            _ => 0,
        } * multiplier;
        for gem in [item.raw[24], item.raw[25]] {
            value.sockets += u32::from(gem != 0) * multiplier;
            value.gems += u32::from(gem % 10 == 3) * multiplier;
        }
        value.upgrades += u32::from(item.raw[28]) * multiplier;
    }
    value
}
#[cfg(test)]
#[path = "tests/battle_power.rs"]
mod tests;
