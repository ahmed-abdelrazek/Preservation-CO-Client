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
#[path = "tests/action_delay.rs"]
mod tests;
