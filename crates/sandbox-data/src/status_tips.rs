//! Reader for the native `ini/StatusTips.ini` status-icon definitions
//! (Conquer.exe UserAttribMgr constructor, 0x4cded8).
use crate::ini::SectionCatalog;
use std::collections::BTreeMap;

const MAX_ENTRIES: usize = 256;

/// `[Place]` layout. Defaults are the values the original documents in the file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Place {
    pub rows: u32,
    pub columns: u32,
    pub icon_width: u32,
    pub icon_height: u32,
    pub offset: [i32; 2],
    pub bare: u32,
    pub expand_ms: u32,
}
impl Default for Place {
    fn default() -> Self {
        Self {
            rows: 5,
            columns: 5,
            icon_width: 30,
            icon_height: 30,
            offset: [30, 95],
            bare: 5,
            expand_ms: 20_000,
        }
    }
}

pub use crate::enums::status_tips::Kind;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tip {
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    /// printf-style format for the value line; empty when the file has none.
    pub format: String,
    pub priority: i32,
    pub note: String,
    /// 3D effect (3DEffect.ini name); wins over `icon`, as documented in the file.
    pub effect: Option<String>,
    /// 2D art name (ani/effect.ani).
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct StatusTips {
    pub place: Place,
    pub tips: BTreeMap<u32, Tip>,
}

/// The file writes spaces as `~`; a lone `~` means "empty".
fn text(value: &str) -> String {
    let value = value.replace('~', " ");
    if value.trim().is_empty() {
        String::new()
    } else {
        value
    }
}

impl StatusTips {
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Self {
        let catalog = SectionCatalog::parse(bytes);
        let mut out = Self::default();
        for section in catalog.sections() {
            if section.name.eq_ignore_ascii_case("Place") {
                let number = |key: &str, default: u32, max: u32| {
                    section
                        .first(key)
                        .and_then(|v| v.parse::<u32>().ok())
                        .filter(|v| *v <= max)
                        .unwrap_or(default)
                };
                let d = Place::default();
                out.place = Place {
                    rows: number("Row", d.rows, 16).max(1),
                    columns: number("Col", d.columns, 16).max(1),
                    icon_width: number("IconWidth", d.icon_width, 256).max(1),
                    icon_height: number("IconHeight", d.icon_height, 256).max(1),
                    offset: [
                        number("PannelOffsetX", 30, 4096) as i32,
                        number("PannelOffsetY", 95, 4096) as i32,
                    ],
                    bare: number("Bare", d.bare, 256),
                    expand_ms: number("ExpendTime", d.expand_ms, 600_000),
                };
                continue;
            }
            let Ok(id) = section.name.parse::<u32>() else {
                continue;
            };
            if out.tips.len() >= MAX_ENTRIES {
                break;
            }
            let kind = match section.first("Type").and_then(|v| v.parse::<u32>().ok()) {
                Some(1) => Kind::Remaining,
                Some(2) => Kind::Expiry,
                Some(3) => Kind::Count,
                Some(4) => Kind::Clickable,
                _ => continue,
            };
            let optional = |key: &str| section.first(key).map(text).filter(|v| !v.is_empty());
            out.tips.insert(
                id,
                Tip {
                    id,
                    kind,
                    name: text(section.first("Name").unwrap_or("")),
                    format: text(section.first("Num").unwrap_or("")),
                    priority: section
                        .first("PriorityLevel")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0),
                    note: text(section.first("Note").unwrap_or("")),
                    effect: optional("Effect"),
                    icon: optional("Icon"),
                },
            );
        }
        out
    }
}

#[cfg(test)]
#[path = "tests/status_tips.rs"]
mod tests;
