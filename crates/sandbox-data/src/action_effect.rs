//! `ini/Action3DEffect.ini`: the effect Conquer attaches to an equipped part when
//! a role starts an action. RoleView.dll 5065 `0x10002289` calls `0x10001f99` for
//! each part, which splits the part's item id into `look.type.suffix` and asks
//! GameData.dll `0x10001d49` for `look.action.type.suffix`.
//!
//! Rows whose action is `999` apply to every action: they are the permanent
//! super weapon glows, which are already drawn from the item itself, so they are
//! left out here.
use std::collections::HashMap;

const MAXIMUM_BYTES: usize = 1024 * 1024;
const ANY: u32 = 999;

#[derive(Clone, Debug, Default)]
pub struct Table {
    rows: HashMap<[u32; 4], String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect<'a> {
    /// Attach this `3DEffect.ini` section to the part and play it once.
    Play(&'a str),
    /// The row says `none`: drop the effects the part is still playing.
    Clear,
}

impl Table {
    pub fn parse(bytes: &[u8]) -> Self {
        if bytes.len() > MAXIMUM_BYTES {
            return Self::default();
        }
        let rows = String::from_utf8_lossy(bytes)
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once('=')?;
                let mut fields = key.trim().split('.').map(|f| f.parse::<u32>().ok());
                let key = [
                    fields.next()??,
                    fields.next()??,
                    fields.next()??,
                    fields.next()??,
                ];
                let value = value.trim();
                (fields.next().is_none() && key[1] != ANY && !value.is_empty())
                    .then(|| (key, value.to_owned()))
            })
            .collect();
        Self { rows }
    }

    /// The row for an equipped item on an action, trying the native wildcards.
    pub fn get(&self, item: u32, action: u32) -> Option<Effect<'_>> {
        let (look, kind, suffix) = (item / 1_000_000 % 1000, item / 1000 % 1000, item % 1000);
        [
            [look, action, kind, suffix],
            [ANY, action, kind, suffix],
            [ANY, action, ANY, suffix],
            [ANY, action, kind, ANY],
            [look, action, ANY, suffix],
            [look, action, kind, ANY],
        ]
        .iter()
        .find_map(|key| self.rows.get(key))
        .map(|name| {
            if name.eq_ignore_ascii_case("none") {
                Effect::Clear
            } else {
                Effect::Play(name)
            }
        })
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[cfg(test)]
#[path = "tests/action_effect.rs"]
mod tests;
