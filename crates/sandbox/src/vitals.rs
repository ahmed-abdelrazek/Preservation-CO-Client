//! Classic display capacities from received attributes and the 5065 item tables.
//! Explicit server maxima take precedence; this never changes character state.
use crate::assets::{Assets, Result};
use sandbox_net::state::Snapshot;
use std::collections::HashMap;

pub struct Catalog {
    items: HashMap<u32, [u64; 2]>,
    additions: HashMap<(u32, u8), u64>,
}
impl Catalog {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let mut bytes = assets.read("ini/itemtype.dat")?;
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("Item table exceeds limit".into());
        }
        sandbox_data::dat::decrypt(&mut bytes, 0);
        if !bytes.starts_with(b"Amount=") {
            return Err("Unrecognized 5065 item table".into());
        }
        let mut items = HashMap::new();
        for line in bytes.split(|b| *b == b'\n').skip(1) {
            let fields: Vec<_> = line
                .split(u8::is_ascii_whitespace)
                .filter(|f| !f.is_empty())
                .collect();
            if fields.is_empty() {
                continue;
            }
            if fields.len() < 21 {
                return Err("Truncated item stats".into());
            }
            let number = |i: usize| -> Result<u64> { Ok(std::str::from_utf8(fields[i])?.parse()?) };
            let id = u32::try_from(number(0)?)?;
            items.insert(id, [number(19)?, number(20)?]);
        }
        let bytes = assets.read("ini/ItemAdd.ini")?;
        if bytes.len() > 4 * 1024 * 1024 {
            return Err("Item addition table exceeds limit".into());
        }
        let mut additions = HashMap::new();
        for line in std::str::from_utf8(&bytes)?
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() != 10 {
                return Err("Invalid item addition row".into());
            }
            additions.insert((fields[0].parse()?, fields[1].parse()?), fields[2].parse()?);
        }
        Ok(Self { items, additions })
    }
    pub fn maxima(&self, status: &Snapshot) -> [Option<u64>; 2] {
        let calculated = self.calculate(status);
        [0, 1].map(|i| {
            status
                .attributes
                .get(&[1, 3][i])
                .copied()
                .or_else(|| calculated.map(|v| v[i]))
        })
    }
    fn calculate(&self, status: &Snapshot) -> Option<[u64; 2]> {
        let stat = |id| status.attributes.get(&id).copied();
        let mut value = base(stat(7)?, [stat(16)?, stat(17)?, stat(15)?, stat(14)?])?;
        // Native 0x4a8058 traverses all nine equipment positions. Gourds
        // contribute vitals even though battle power explicitly excludes slot 7.
        for item in status.items.iter().filter(|i| (1..=9).contains(&i.slot)) {
            if u16::from_le_bytes([item.raw[12], item.raw[13]]) == 0 {
                continue;
            }
            let bonus = self.items.get(&item.kind)?;
            value[0] = value[0]
                .checked_add(bonus[0])?
                .checked_add(u64::from(item.raw[30]))?;
            value[1] = value[1].checked_add(bonus[1])?;
            let plus = item.raw[28];
            if plus > 12 {
                return None;
            }
            if plus > 0 {
                let family = item.kind / 1000;
                // Authored weapon additions have no life bonus; their family
                // remapping is unrelated to this capacity calculation.
                if !(400..=699).contains(&family) {
                    value[0] =
                        value[0].checked_add(*self.additions.get(&(item.kind / 10 * 10, plus))?)?;
                }
            }
        }
        (value[0] <= u32::MAX as u64 && value[1] <= u32::MAX as u64).then_some(value)
    }
}
fn base(profession: u64, stats: [u64; 4]) -> Option<[u64; 2]> {
    if stats.iter().any(|s| *s > u16::MAX as u64) {
        return None;
    }
    let [strength, agility, vitality, spirit] = stats;
    let hp = 3 * (strength + agility + spirit) + 24 * vitality;
    let hp = if (10..=15).contains(&profession) {
        hp * [100, 105, 108, 110, 112, 115][(profession - 10) as usize] / 100
    } else {
        hp
    };
    let mp = 5 * spirit;
    let mp = match profession {
        132..=135 | 142..=145 => mp * [300, 400, 500, 600][(profession % 10 - 2) as usize] / 100,
        _ => mp,
    };
    matches!(profession,10..=15|20..=25|40..=45|100..=102|130..=135|140..=145).then_some([hp, mp])
}
#[cfg(test)]
#[path = "tests/vitals.rs"]
mod tests;
