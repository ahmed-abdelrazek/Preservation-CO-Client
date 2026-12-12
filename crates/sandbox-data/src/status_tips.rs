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

/// What the entry's numeric value means (the `Type=` key).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Remaining,
    Expiry,
    Count,
    Clickable,
}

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
mod tests {
    use super::*;
    const SAMPLE: &[u8] = b"//c\n[Place]\nRow=4\nCol=6\nPannelOffsetX=12\n\n[19]\nType=1\nName=Double~EXP\nNum=Remaining~time:~%02uHr\nPriorityLevel=3\nNote=Hi~there\nEffect=DblExpFlag\n\n[36]\nType=4\nName=~\nNum=~\nPriorityLevel=1\nNote=~\nIcon=KnightIcon_pm\n[bad]\nType=1\n[40]\nType=9\n";
    #[test]
    fn reads_layout_entries_and_tilde_spaces() {
        let t = StatusTips::parse(SAMPLE);
        assert_eq!((t.place.rows, t.place.columns), (4, 6));
        assert_eq!(t.place.offset, [12, 95]);
        assert_eq!(t.place.icon_width, 30);
        let tip = &t.tips[&19];
        assert_eq!(tip.name, "Double EXP");
        assert_eq!(tip.format, "Remaining time: %02uHr");
        assert_eq!(tip.note, "Hi there");
        assert_eq!(tip.effect.as_deref(), Some("DblExpFlag"));
        assert_eq!(tip.priority, 3);
        let knight = &t.tips[&36];
        assert_eq!(knight.kind, Kind::Clickable);
        assert!(knight.name.is_empty() && knight.note.is_empty());
        assert_eq!(knight.icon.as_deref(), Some("KnightIcon_pm"));
        assert_eq!(
            t.tips.len(),
            2,
            "non-numeric sections and bad types are skipped"
        );
    }
    #[test]
    fn malformed_input_falls_back_to_defaults() {
        let t = StatusTips::parse(b"[Place]\nRow=999999\nCol=abc\n\xff\xfe=\n");
        assert_eq!(t.place, Place::default());
        assert!(StatusTips::parse(&[]).tips.is_empty());
    }
}
