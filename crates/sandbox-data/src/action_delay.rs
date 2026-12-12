//! `ini/ActionDelay.ini`: the delays the native client applies to a creature's reaction
//! after an attacker's swing (Conquer.exe 0x4be685 through 0x4b5351 and the RoleData
//! query 0x78): `WoundDelay` for a hit, `BlockDelay` for a miss and `DieDelay` for a kill.
//!
//! Section names are the decimal key built by 0x4b5351:
//! `((body + distance * 10 + relative * 100) * 1000 + weapon) * 1000 + action`, where
//! `body` is the attacker's `lookface % 10`, `distance` its Chebyshev distance to the
//! victim, `relative` the victim direction relative to the attacker's facing, `weapon`
//! the role view's weapon code (single weapon classes 410..580 and 0, plus 6xx/7xx for
//! two-weapon combinations) and `action` the attacker's current action (401..403).
use crate::ini::SectionCatalog;
use std::collections::{HashMap, HashSet};

/// Largest accepted file; the supplied table is about 100 KiB.
const MAXIMUM_BYTES: usize = 2 * 1024 * 1024;
/// Native fallback when no record matches (0x4be685 uses 200 ms).
pub const DEFAULT_MS: u32 = 200;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Delays {
    pub wound: u32,
    pub block: u32,
    pub die: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Table {
    entries: HashMap<u64, Delays>,
    /// `(body + distance * 10 + relative * 100, action)` pairs that have any two-weapon
    /// (6xx/7xx) entry; the weapon-pair code itself is not decoded.
    paired: HashSet<(u32, u32)>,
}

impl Table {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAXIMUM_BYTES {
            return Err("ActionDelay.ini exceeds the size limit".into());
        }
        let catalog = SectionCatalog::parse(bytes);
        let mut entries = HashMap::new();
        let mut paired = HashSet::new();
        for section in catalog.sections() {
            let Ok(key) = section.name.trim().parse::<u64>() else {
                continue;
            };
            let number = |name: &str| -> Result<u32, String> {
                section
                    .first(name)
                    .ok_or_else(|| format!("ActionDelay {key} lacks {name}"))?
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| format!("ActionDelay {key} has an invalid {name}"))
            };
            let delays = Delays {
                wound: number("WoundDelay")?,
                block: number("BlockDelay")?,
                die: number("DieDelay")?,
            };
            if delays.wound.max(delays.block).max(delays.die) > 60_000 {
                return Err(format!("ActionDelay {key} exceeds the delay limit"));
            }
            let (weapon, action, selector) = (
                (key / 1000 % 1000) as u32,
                (key % 1000) as u32,
                (key / 1_000_000) as u32,
            );
            if weapon >= 600 {
                paired.insert((selector, action));
            }
            entries.insert(key, delays);
        }
        if entries.len() > 100_000 {
            return Err("ActionDelay.ini has too many records".into());
        }
        Ok(Self { entries, paired })
    }
    /// The native 0x4b5351 key.
    pub fn key(body: u32, distance: u32, relative: u32, weapon: u32, action: u32) -> u64 {
        let selector =
            u64::from(body % 10) + (u64::from(distance % 10) + u64::from(relative % 8) * 10) * 10;
        (selector * 1000 + u64::from(weapon % 1000)) * 1000 + u64::from(action % 1000)
    }
    pub fn get(&self, key: u64) -> Option<Delays> {
        self.entries.get(&key).copied()
    }
    /// Delays for an attacker facing its victim with a single weapon class (or none: 0).
    pub fn single(&self, body: u32, distance: u32, weapon: u32, action: u32) -> Option<Delays> {
        self.get(Self::key(body, distance, 0, weapon, action))
    }
    /// Delays for an attacker wielding two weapons: whether any two-weapon record exists
    /// for the selector (the pair code is not decoded, so the first match is returned).
    pub fn dual(&self, body: u32, distance: u32, action: u32) -> Option<Delays> {
        let selector = (Self::key(body, distance, 0, 0, 0) / 1_000_000) as u32;
        self.paired
            .contains(&(selector, action % 1000))
            .then(|| {
                self.entries
                    .iter()
                    .find(|(key, _)| {
                        (*key / 1_000_000) as u32 == selector
                            && *key / 1000 % 1000 >= 600
                            && *key % 1000 == u64::from(action % 1000)
                    })
                    .map(|(_, delays)| *delays)
            })
            .flatten()
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = b"[11000401]\nWoundDelay=50\nBlockDelay=60\nDieDelay=300\n\n\
[22420402]\nWoundDelay=51\nBlockDelay=61\nDieDelay=310\n\n\
[32500403]\nWoundDelay=52\nBlockDelay=62\nDieDelay=320\n\n\
[11611401]\nWoundDelay=53\nBlockDelay=63\nDieDelay=330\n";

    #[test]
    fn native_keys_are_built_from_body_distance_relative_weapon_and_action() {
        assert_eq!(Table::key(1, 1, 0, 0, 401), 11_000_401);
        assert_eq!(Table::key(1002, 2, 0, 420, 402), 22_420_402);
        // The digits wrap modulo ten like the native expression.
        assert_eq!(Table::key(2012, 12, 0, 500, 403), 22_500_403);
        // The relative direction occupies the hundreds digit of the selector.
        assert_eq!(Table::key(1, 1, 3, 0, 401), 311_000_401);
    }

    #[test]
    fn records_parse_by_key_and_missing_ones_stay_absent() {
        let table = Table::parse(SAMPLE).unwrap();
        assert_eq!(table.len(), 4);
        let delays = table.single(1, 1, 0, 401).unwrap();
        assert_eq!((delays.wound, delays.block, delays.die), (50, 60, 300));
        assert_eq!(table.single(2, 2, 420, 402).unwrap().die, 310);
        assert_eq!(table.single(2, 3, 500, 403).unwrap().die, 320);
        // A different distance, weapon class or action has no record.
        assert!(table.single(1, 3, 0, 401).is_none());
        assert!(table.single(1, 1, 420, 401).is_none());
        assert!(table.single(1, 1, 0, 404).is_none());
        assert!(table.single(5, 1, 0, 401).is_none());
        // Two-weapon records answer `dual` for their selector and action only.
        assert_eq!(table.dual(1, 1, 401).unwrap().die, 330);
        assert!(table.dual(1, 1, 402).is_none());
        assert!(table.dual(2, 2, 402).is_none());
    }

    #[test]
    fn malformed_or_oversized_tables_are_rejected() {
        assert!(Table::parse(b"[11000401]\nWoundDelay=50\nBlockDelay=60\n").is_err());
        assert!(Table::parse(b"[11000401]\nWoundDelay=x\nBlockDelay=60\nDieDelay=1\n").is_err());
        assert!(
            Table::parse(b"[11000401]\nWoundDelay=70000\nBlockDelay=60\nDieDelay=1\n").is_err()
        );
        assert!(Table::parse(&vec![b'a'; 3 * 1024 * 1024]).is_err());
        // Non-numeric sections are ignored; an empty file is an empty table.
        assert!(Table::parse(b"[Header]\nAmount=0\n").unwrap().is_empty());
    }
}
