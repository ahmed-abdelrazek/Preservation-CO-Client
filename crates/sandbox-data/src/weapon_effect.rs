//! `ini/WeaponEffect.ini`: the spark and clip a melee blow leaves on its target.
//! Conquer.exe 5065 `0x4be685` reads the record through RoleData slot `+0x7c`,
//! keyed by `0x4b52f7`: the attacker's weapon action, plus `BodyType * 1000`
//! for a monster target. A hit uses the `Hit` pair, a miss or kill the `Blk`
//! pair. No record means no spark and no clip.
use crate::{
    audio::normalize_content_key,
    ini::{IniSection, SectionCatalog},
};
use std::collections::HashMap;

const MAXIMUM_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Pair {
    pub effect: Option<String>,
    pub sound: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Record {
    pub hit: Pair,
    pub blocked: Pair,
}

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    records: HashMap<u32, Record>,
}

impl Catalog {
    pub fn parse(bytes: &[u8]) -> Self {
        if bytes.len() > MAXIMUM_BYTES {
            return Self::default();
        }
        let records = SectionCatalog::parse(bytes)
            .sections()
            .iter()
            .filter_map(|section| {
                let key = section.name.trim().parse().ok()?;
                Some((
                    key,
                    Record {
                        hit: pair(section, "HitEffect", "HitSound"),
                        blocked: pair(section, "BlkEffect", "BlkSound"),
                    },
                ))
            })
            .collect();
        Self { records }
    }
    /// The native key for an attacker's weapon action and the target's `BodyType`.
    pub fn get(&self, weapon_action: u32, body_type: u32) -> Option<&Record> {
        self.records
            .get(&body_type.checked_mul(1000)?.checked_add(weapon_action)?)
    }
    pub fn records(&self) -> impl Iterator<Item = &Record> {
        self.records.values()
    }
    pub fn len(&self) -> usize {
        self.records.len()
    }
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

fn pair(section: &IniSection, effect: &str, sound: &str) -> Pair {
    let value = |name| {
        section.first(name).map(str::trim).filter(|v| {
            !v.is_empty() && !v.eq_ignore_ascii_case("none") && !v.eq_ignore_ascii_case("null")
        })
    };
    Pair {
        effect: value(effect).map(str::to_owned),
        sound: value(sound).and_then(normalize_content_key),
    }
}

#[cfg(test)]
#[path = "tests/weapon_effect.rs"]
mod tests;
