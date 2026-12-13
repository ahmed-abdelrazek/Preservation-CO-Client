//! Native `ini/MapDestination.dat` (Conquer.exe 0x4b369d): seeded 128-byte
//! XOR key (`0x2537`) and indexed rotation around an INI table of map categories
//! and path-finding targets.
use crate::{ContentError, ini::SectionCatalog};
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, ContentError>;

fn invalid(detail: impl Into<String>) -> ContentError {
    ContentError::InvalidData {
        context: "MapDestination.dat",
        detail: detail.into(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Destination {
    pub section: String,
    pub id: u32,
    pub map_id: u32,
    pub parent_id: u32,
    pub npc_id: u32,
    pub position: Option<[u16; 2]>,
    pub radius: u16,
    pub title: String,
    pub mark: String,
}

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    entries: Vec<Destination>,
    children_by_parent: BTreeMap<u32, Vec<usize>>,
}

fn clean_text(value: &str) -> String {
    value.replace('~', " ").replace("\\b", "\n")
}

impl Catalog {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() || bytes.len() > 2 * 1024 * 1024 {
            return Err(invalid("Invalid MapDestination.dat size"));
        }
        let plain = crate::experience::decrypt_seeded(bytes, 0x2537);
        Ok(Self::from_ini(&plain))
    }

    #[must_use]
    pub fn from_ini(bytes: &[u8]) -> Self {
        let catalog = SectionCatalog::parse(bytes);
        let mut entries = Vec::new();
        let mut children_by_parent: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for section in catalog.sections() {
            if entries.len() >= 4096 {
                break;
            }
            let number = |key: &str| {
                section
                    .first(key)
                    .and_then(|v| v.trim().parse::<u32>().ok())
                    .unwrap_or(0)
            };
            let title = clean_text(section.first("title").unwrap_or(""));
            if title.is_empty() {
                continue;
            }
            let posx = section
                .first("posx")
                .and_then(|v| v.trim().parse::<u16>().ok());
            let posy = section
                .first("posy")
                .and_then(|v| v.trim().parse::<u16>().ok());
            let position = match (posx, posy) {
                (Some(x), Some(y)) if x > 0 || y > 0 => Some([x, y]),
                _ => None,
            };
            let entry = Destination {
                section: section.name.clone(),
                id: number("id"),
                map_id: number("mapid"),
                parent_id: number("parentid"),
                npc_id: number("npcid"),
                position,
                radius: number("radius").min(u32::from(u16::MAX)) as u16,
                title,
                mark: clean_text(section.first("mark").unwrap_or("")),
            };
            let index = entries.len();
            if entry.parent_id != 0 {
                children_by_parent
                    .entry(entry.parent_id)
                    .or_default()
                    .push(index);
            }
            entries.push(entry);
        }
        Self {
            entries,
            children_by_parent,
        }
    }

    #[must_use]
    pub fn entries(&self) -> &[Destination] {
        &self.entries
    }

    /// Top-level categories and direct destinations for `map_id` (`parentid == 0`).
    #[must_use]
    pub fn categories_for_map(&self, map_id: u32) -> Vec<&Destination> {
        self.entries
            .iter()
            .filter(|e| e.map_id == map_id && e.parent_id == 0)
            .collect()
    }

    /// Sub-destinations grouped under a category `parent_id`.
    #[must_use]
    pub fn children(&self, parent_id: u32) -> Vec<&Destination> {
        if parent_id == 0 {
            return Vec::new();
        }
        self.children_by_parent
            .get(&parent_id)
            .into_iter()
            .flat_map(|indices| indices.iter().filter_map(|&i| self.entries.get(i)))
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/map_destination.rs"]
mod tests;
