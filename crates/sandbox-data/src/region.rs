//! Native `ini/region.ini` (Conquer.exe 0x482579 / 0x48e18a / 0x48e20d):
//! map region rectangles, map-wide fallback names, and 3DEffect.ini banner names.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Region {
    pub map_id: u32,
    pub kind: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub name: String,
    pub effect: Option<String>,
}

impl Region {
    /// Native `0x48e18a` inclusive bounds check: `x <= px <= x + width` and `y <= py <= y + height`.
    #[must_use]
    pub const fn contains(&self, cell: [i32; 2]) -> bool {
        cell[0] >= self.x
            && cell[0] <= self.x.saturating_add(self.width)
            && cell[1] >= self.y
            && cell[1] <= self.y.saturating_add(self.height)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    entries: Vec<Region>,
}

impl Catalog {
    /// Parses `ini/region.ini` (13 whitespace-separated fields per line, bounded to 4096 entries).
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let mut entries = Vec::new();
        for raw in text.lines() {
            if entries.len() >= 4096 {
                break;
            }
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with("//") {
                continue;
            }
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 13 {
                continue;
            }
            let (Ok(map_id), Ok(kind), Ok(x), Ok(y), Ok(width), Ok(height)) = (
                fields[0].parse::<u32>(),
                fields[1].parse::<u32>(),
                fields[2].parse::<i32>(),
                fields[3].parse::<i32>(),
                fields[4].parse::<i32>(),
                fields[5].parse::<i32>(),
            ) else {
                continue;
            };
            let name = fields[6].to_owned();
            let effect = (!fields[7].eq_ignore_ascii_case("none")).then(|| fields[7].to_owned());
            entries.push(Region {
                map_id,
                kind,
                x,
                y,
                width,
                height,
                name,
                effect,
            });
        }
        Self { entries }
    }

    #[must_use]
    pub fn entries(&self) -> &[Region] {
        &self.entries
    }

    /// First matching type-4 sub-region containing `cell` on `map_id`.
    #[must_use]
    pub fn sub_region(&self, map_id: u32, cell: [i32; 2]) -> Option<&Region> {
        self.entries
            .iter()
            .find(|r| r.map_id == map_id && r.kind == 4 && r.contains(cell))
    }

    /// Map-wide type-5 default region for `map_id`.
    #[must_use]
    pub fn map_region(&self, map_id: u32) -> Option<&Region> {
        self.entries
            .iter()
            .find(|r| r.map_id == map_id && r.kind == 5)
    }
}

#[cfg(test)]
#[path = "tests/region.rs"]
mod tests;
