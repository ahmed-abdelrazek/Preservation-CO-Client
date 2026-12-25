//! Local display metadata; never decides whether a server transaction succeeds.
use crate::assets::{Assets, Result};
use image::RgbaImage;
use sandbox_data::ini::SectionCatalog;
use std::collections::HashMap;
pub struct TooltipLine {
    pub text: String,
    pub color: [u8; 3],
}

pub struct Item {
    pub name: String,
    pub level: u32,
    pub price: u32,
    pub cp_price: u32,
    amount: [u16; 2],
    sockets: [u8; 2],
    plus: u8,
    pub subtype: String,
    pub description: String,
    requirements: [u32; 4],
    req_sex: u32,
    req_vitality: u32,
    req_spirit: u32,
    handling: [u32; 2],
    recovery: [u32; 2],
    flags: u32,
    combat: [u64; 5],
    /// `atk_range` (itemtype.dat column 31, cq_itemtype.atk_range).
    range: u16,
}
pub struct Shop {
    pub currency: u32,
    pub items: Vec<u32>,
}
#[derive(Default)]
pub struct ItemPrices {
    pub items: HashMap<u32, u32>,
    pub hole: HashMap<String, u32>,
    pub plus: HashMap<u8, u32>,
    pub reduce_dmg: HashMap<u8, u32>,
}

pub struct Catalog {
    professions: HashMap<u32, String>,
    weapon_skills: HashMap<u32, String>,
    floor_paths: HashMap<u32, String>,
    additions: HashMap<(u32, u8), [u64; 7]>,
    pub item_prices: ItemPrices,
    pub items: HashMap<u32, Item>,
    pub shops: HashMap<u32, Shop>,
    paths: HashMap<u32, String>,
    pub icons: HashMap<u32, RgbaImage>,
}
impl Catalog {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let profession_bytes = assets.read("ini/ProfessionalName.ini")?;
        if profession_bytes.len() > 64 * 1024 {
            return Err("Profession names exceed limit".into());
        }
        let professions = std::str::from_utf8(&profession_bytes)?
            .lines()
            .filter_map(|line| {
                let (id, name) = line.trim().split_once(',')?;
                Some((id.parse().ok()?, name.trim().to_owned()))
            })
            .collect();
        let weapon_skill_bytes = assets.read("ini/WeaponSkillName.ini")?;
        let weapon_skills = String::from_utf8_lossy(&weapon_skill_bytes)
            .lines()
            .filter_map(|line| {
                let (id, name) = line.trim().split_once(',')?;
                Some((id.parse().ok()?, name.trim().to_owned()))
            })
            .collect();
        let mut bytes = assets.read("ini/itemtype.dat")?;
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("Item display table exceeds limit".into());
        }
        sandbox_data::dat::decrypt(&mut bytes, 0);
        if !bytes.starts_with(b"Amount=") {
            return Err("Unrecognized item display table".into());
        }
        let mut items = HashMap::new();
        for line in bytes.split(|b| *b == b'\n').skip(1) {
            let f: Vec<_> = line
                .split(u8::is_ascii_whitespace)
                .filter(|f| !f.is_empty())
                .collect();
            if f.is_empty() {
                continue;
            }
            if f.len() < 38 {
                return Err("Truncated item display metadata".into());
            }
            let number = |i: usize| -> Result<u32> { Ok(std::str::from_utf8(f[i])?.parse()?) };
            items.insert(
                number(0)?,
                Item {
                    name: sandbox_net::packet::text(f[1])?,
                    level: number(4)?,
                    price: number(12)?,
                    cp_price: number(36)?,
                    amount: [number(21)?.try_into()?, number(22)?.try_into()?],
                    sockets: [number(24)?.try_into()?, number(25)?.try_into()?],
                    plus: number(28)?.try_into()?,
                    requirements: [number(2)?, number(3)?, number(6)?, number(7)?],
                    req_sex: number(5)?,
                    req_vitality: number(8)?,
                    req_spirit: number(9)?,
                    handling: [number(32)?, number(17)?],
                    recovery: [number(19)?, number(20)?],
                    flags: number(10)?,
                    combat: [
                        u64::from(number(15)?),
                        u64::from(number(14)?),
                        u64::from(number(16)?),
                        u64::from(number(29)?),
                        u64::from(number(30)?),
                    ],
                    subtype: if f.len() >= 39 {
                        sandbox_net::packet::text(f[37])?.replace('~', " ")
                    } else {
                        String::new()
                    },
                    description: sandbox_net::packet::text(f[f.len() - 1])?.replace('~', " "),
                    range: number(31)?.try_into().unwrap_or(1),
                },
            );
        }
        let ini = SectionCatalog::parse(&assets.read("ani/ItemMinIcon.Ani")?);
        let mut paths: HashMap<u32, String> = ini
            .sections()
            .iter()
            .filter_map(|s| {
                Some((
                    s.name.strip_prefix("Item")?.parse().ok()?,
                    s.first("Frame0")?.to_owned(),
                ))
            })
            .collect();
        let floor = SectionCatalog::parse(&assets.read("ani/MapItemIcon.Ani")?);
        let mut floor_paths: HashMap<u32, String> = floor
            .sections()
            .iter()
            .filter_map(|s| Some((s.name.parse().ok()?, s.first("Frame0")?.to_owned())))
            .collect();
        // The supplied native server has this scroll, absent from the English
        // installation's table. Its original server ANI binds it to 1060100.
        // Use the English corpus's registered 1060100 art, not Default.dds.
        // These are display-only compatibility records; no item is granted.
        items.entry(1060039).or_insert_with(|| Item {
            name: "VoidTeleportScroll".into(),
            level: 0,
            price: 0,
            cp_price: 0,
            amount: [0; 2],
            sockets: [0; 2],
            plus: 0,
            subtype: "Scroll".into(),
            description: "Teleports to the Serpent hunting area bridge (535,558).".into(),
            requirements: [0; 4],
            req_sex: 0,
            req_vitality: 0,
            req_spirit: 0,
            handling: [0; 2],
            recovery: [0; 2],
            flags: 0,
            combat: [0; 5],
            range: 1,
        });
        for map in [&mut paths, &mut floor_paths] {
            if let Some(path) = map.get(&1060100).cloned() {
                map.entry(1060039).or_insert(path);
            }
        }
        // Two broken stock floor registrations. Keep corrections outside the
        // frozen source files; the inventory art for BlueCrane is intact.
        if assets.image("data/MapItemIcon/410285.dds").is_ok() {
            floor_paths.insert(410318, "data/MapItemIcon/410285.dds".into());
        }
        if let Some(path) = paths.get(&723466)
            && assets.image(path).is_ok()
        {
            floor_paths.insert(723466, path.clone());
        }
        // Server-only CP cards: verified native SQL names/requirements. Their
        // art is absent from both supplied ANI catalogs and client archives;
        // never substitute an unrelated item while claiming native parity.
        for (id, name) in [(2100096, "LargeCPCard"), (2100097, "SmallCPCard")] {
            items.entry(id).or_insert_with(|| Item {
                name: name.into(),
                level: 0,
                price: 0,
                cp_price: 0,
                amount: [0, 0],
                sockets: [0; 2],
                plus: 0,
                subtype: String::new(),
                description: "CP card supplied by the server.".into(),
                requirements: [0; 4],
                req_sex: 0,
                req_vitality: 0,
                req_spirit: 0,
                handling: [0; 2],
                recovery: [0; 2],
                flags: 0,
                combat: [0; 5],
                range: 1,
            });
        }
        let ini = SectionCatalog::parse(&assets.read("ini/Shop.dat")?);
        let count: usize = ini
            .section("Header")
            .and_then(|s| s.first("Amount"))
            .ok_or("Missing shop count")?
            .parse()?;
        if count > 1024 {
            return Err("Excessive shops".into());
        }
        let mut shops = HashMap::new();
        for i in 0..count {
            let s = ini.section(&format!("Shop{i}")).ok_or("Missing shop")?;
            let n: usize = s
                .first("ItemAmount")
                .ok_or("Missing shop item count")?
                .parse()?;
            if n > 512 {
                return Err("Excessive shop offers".into());
            }
            let ids = (0..n)
                .map(|j| -> Result<u32> {
                    Ok(s.first(&format!("Item{j}"))
                        .ok_or("Missing shop offer")?
                        .parse()?)
                })
                .collect::<Result<Vec<_>>>()?;
            shops.insert(
                s.first("ID").ok_or("Missing shop ID")?.parse()?,
                Shop {
                    currency: s.first("MoneyType").unwrap_or("0").parse()?,
                    items: ids,
                },
            );
        }
        // Supplemental Job Center PromoMerchant (id=4999, map 1004 at 50,48) CP shop
        // and fallback CP display prices matching the server-lab cq_itemtype values.
        shops.entry(4999).or_insert_with(|| Shop {
            currency: 1,
            items: vec![
                1072031, 1072050, 1080001, 1088001, 721080, 1088000, 721258, 721259,
            ],
        });
        for (id, cp) in [
            (1072031, 250),
            (1072050, 300),
            (1080001, 600),
            (721080, 1500),
            (721258, 135),
        ] {
            if let Some(item) = items.get_mut(&id)
                && item.cp_price == 0
            {
                item.cp_price = cp;
            }
        }
        let mut additions = HashMap::new();
        let addition_bytes = assets.read("ini/ItemAdd.ini")?;
        if addition_bytes.len() > 4 * 1024 * 1024 {
            return Err("Item upgrade stats exceed limit".into());
        }
        for line in std::str::from_utf8(&addition_bytes)?
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() != 10 {
                return Err("Invalid item upgrade stats".into());
            }
            additions.insert(
                (fields[0].parse()?, fields[1].parse()?),
                [
                    fields[2].parse()?,
                    fields[3].parse()?,
                    fields[5].parse()?,
                    fields[6].parse()?,
                    fields[7].parse()?,
                    fields[8].parse()?,
                    fields[9].parse()?,
                ],
            );
        }
        if additions.values().flatten().any(|v| *v > u32::MAX as u64) {
            return Err("Item upgrade stat exceeds native field domain".into());
        }
        let mut item_prices = ItemPrices::default();
        if let Ok(price_bytes) = assets.read("ini/itemprice.ini") {
            let mut section = "";
            for line in std::str::from_utf8(&price_bytes)
                .unwrap_or("")
                .lines()
                .map(str::trim)
            {
                if line.starts_with('[') && line.ends_with(']') {
                    section = &line[1..line.len() - 1];
                } else if let Some((k, v)) = line.split_once('=')
                    && let Ok(val) = v.trim().parse::<u32>()
                {
                    let key = k.trim();
                    match section {
                        "Item" => {
                            if let Ok(id) = key.parse::<u32>() {
                                item_prices.items.insert(id, val);
                            }
                        }
                        "hole" => {
                            item_prices.hole.insert(key.to_owned(), val);
                        }
                        "plus" => {
                            if let Some(p) =
                                key.strip_prefix('+').and_then(|s| s.parse::<u8>().ok())
                            {
                                item_prices.plus.insert(p, val);
                            }
                        }
                        "reduce_dmg" => {
                            if let Ok(r) = key.parse::<u8>() {
                                item_prices.reduce_dmg.insert(r, val);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(Self {
            professions,
            weapon_skills,
            floor_paths,
            additions,
            item_prices,
            items,
            shops,
            paths,
            icons: HashMap::new(),
        })
    }
    pub fn floor_path(&self, kind: u32, color: u16) -> String {
        let colored =
            if (1..=9).contains(&color) && matches!(kind / 1000, 111..=119 | 130..=139 | 900) {
                u32::from(color) * 1_000_000 + kind
            } else {
                kind
            };
        self.floor_paths
            .get(&colored)
            .or_else(|| {
                kind.checked_add(3_000_000)
                    .and_then(|key| self.floor_paths.get(&key))
            })
            .or_else(|| self.floor_paths.get(&kind))
            .cloned()
            .unwrap_or_else(|| "data/MapItemIcon/Default.dds".into())
    }
    pub fn combat(&self, status: &sandbox_net::state::Snapshot) -> Option<[String; 4]> {
        // Native 0x44e0b2 and 0x4a7f7f/0x4a7fcf/0x4a801f.
        // These are display estimates. Damage remains the server's decision.
        let strength = *status.attributes.get(&16)?;
        if strength > u16::MAX as u64 {
            return None;
        }
        let mut stats = [strength, strength, 0, 0, 0];
        let mut dragon = 0;
        let mut phoenix = 0;
        for item in status.items.iter().filter(|i| (1..=9).contains(&i.slot)) {
            if u16::from_le_bytes([item.raw[12], item.raw[13]]) == 0 {
                continue;
            }
            let base = &self.items.get(&item.kind)?.combat;
            for i in 0..5 {
                stats[i] += if item.slot == 5 && i < 2 {
                    base[i] / 2
                } else {
                    base[i]
                };
            }
            if item.slot == 9 || item.slot == 7 {
                continue;
            }
            let plus = item.raw[28];
            if plus > 12 {
                return None;
            }
            if plus > 0 {
                let key = upgrade_key(item.kind);
                let addition = self.additions.get(&(key, plus))?;
                stats[0] += addition[1];
                stats[1] += addition[1];
                stats[2] += addition[2];
                stats[3] += addition[3];
                stats[4] += addition[4];
            }
            for gem in [item.raw[24], item.raw[25]] {
                match gem {
                    1..=3 => phoenix += u64::from(gem) * 5,
                    11..=13 => dragon += u64::from(gem - 10) * 5,
                    _ => {}
                }
            }
        }
        Some([
            format!(
                "{}-{}",
                stats[0] * (100 + dragon) / 100,
                stats[1] * (100 + dragon) / 100
            ),
            stats[2].to_string(),
            (stats[3] * (100 + phoenix) / 100).to_string(),
            stats[4].to_string(),
        ])
    }
    /// Reach in cells for chasing a target with the equipped main-hand weapon.
    ///
    /// Bows (500xxx) use the item table's `atk_range` (8..25 in the supplied
    /// table). Every other weapon stays adjacent: melee data is 1, and the native
    /// server's size terms (virtual +0x18c, unresolved) are not modelled. The
    /// server validates every shot.
    pub fn attack_reach(&self, items: &[sandbox_net::packet::ItemInfo]) -> u16 {
        items
            .iter()
            .find(|i| i.slot == 4 && i.kind / 1000 == 500)
            .and_then(|i| self.items.get(&i.kind))
            .map_or(1, |item| item.range.max(1))
    }
    pub fn icon_key(&self, kind: u32, color: u16) -> u32 {
        if matches!(kind / 1000, 111..=119 | 130..=139 | 900) {
            let colored =
                u32::from(if (1..=9).contains(&color) { color } else { 3 }) * 1_000_000 + kind;
            if self.paths.contains_key(&colored) {
                return colored;
            }
        }
        if self.paths.contains_key(&kind) {
            return kind;
        }
        if let Some(normal) = kind.checked_add(3_000_000)
            && self.paths.contains_key(&normal)
        {
            return normal;
        }
        kind
    }
    pub fn prepare(&mut self, assets: &mut Assets, ids: impl IntoIterator<Item = u32>) {
        self.prepare_colored(assets, ids.into_iter().map(|id| (id, 3)));
    }
    pub fn prepare_colored(
        &mut self,
        assets: &mut Assets,
        ids: impl IntoIterator<Item = (u32, u16)>,
    ) {
        for (kind, color) in ids {
            let id = self.icon_key(kind, color);
            if self.icons.contains_key(&id) {
                continue;
            }
            let path = self
                .paths
                .get(&id)
                .map(String::as_str)
                .unwrap_or("data/ItemMinIcon/Default.dds");
            if let Ok(image) = assets.image(path) {
                self.icons.insert(id, image);
            }
        }
    }
}
/// Slot inference is an offered UI action; the server still validates all requirements.
pub fn slot(kind: u32) -> u32 {
    match kind / 1000 {
        111..=119 | 123 | 141..=149 => 1,
        120 | 121 => 2,
        130..=139 => 3,
        150..=152 => 6,
        160 => 8,
        181..=199 => 9,
        900 => 5,
        400..=699 => 4,
        2100 if !matches!(kind, 2100096 | 2100097) => 7,
        _ if kind / 10000 == 105 => 5,
        _ => 0,
    }
}
pub fn offhand_visible(profession: u8, items: &[sandbox_net::packet::ItemInfo]) -> bool {
    if items.iter().any(|i| i.slot == 5) {
        return true;
    }
    matches!(profession,11..=15|21..=25|40..=45)
}
pub fn equip_slot(
    kind: u32,
    profession: u8,
    items: &[sandbox_net::packet::ItemInfo],
    requested: Option<u8>,
) -> Result<u32> {
    let normal = slot(kind);
    let can_offhand = match profession {
        11..=15 => (400..=499).contains(&(kind / 1000)) && kind / 1000 != 421,
        21..=25 => kind / 1000 == 900,
        40..=45 => kind / 10000 == 105,
        _ => false,
    };
    let target = match requested {
        Some(5) if can_offhand => 5,
        Some(5) => return Err("This item does not fit that equipment slot".into()),
        Some(target) if u32::from(target) == normal => u32::from(target),
        Some(_) => return Err("This item does not fit that equipment slot".into()),
        None if normal == 5 && !can_offhand => {
            return Err("This item does not fit that equipment slot".into());
        }
        None => normal,
    };
    let _ = items;
    Ok(target)
}

pub fn profession_meets(player: u32, required: u32) -> bool {
    if required == 0 {
        return true;
    }
    let required_family = (required % 1000) / 10;
    let player_family = (player % 1000) / 10;
    let family_ok = if required_family == 19 {
        player_family >= 10
    } else {
        player_family == required_family
    };
    family_ok && (player % 10) >= (required % 10)
}

/// Native `Conquer.exe 0x4b138b` / `MsgServer.exe 0x462063`: reborn characters at
/// level 70+ bypass class, proficiency and stat checks for items with `req_level <= 70`.
pub fn reborn_bypass(status: &sandbox_net::state::Snapshot, req_level: u32) -> bool {
    status.attributes.get(&23).copied().unwrap_or(0) > 0
        && status.character.level >= 70
        && req_level <= 70
}

pub fn sex_meets(lookface: u32, req_sex: u32) -> bool {
    if req_sex == 0 {
        return true;
    }
    let female = matches!(lookface % 10_000, 2001 | 2002) || matches!(lookface % 1000, 1 | 2);
    (req_sex == 2 && female) || (req_sex == 1 && !female)
}

impl Catalog {
    /// Client-side pre-check matching `Conquer.exe 0x4b138b` (`TryItem`) before sending `1009/4`.
    pub fn check_equip(
        &self,
        item: &sandbox_net::packet::ItemInfo,
        status: &sandbox_net::state::Snapshot,
        requested: Option<u8>,
    ) -> Result<u32> {
        if item.suspicious() {
            return Err("Suspicious items cannot be used, equipped or discarded.".into());
        }
        let target = equip_slot(
            item.kind,
            status.character.profession,
            &status.items,
            requested,
        )?;
        let Some(meta) = self.items.get(&item.kind) else {
            return Ok(target);
        };
        if meta.level > 0 && u32::from(status.character.level) < meta.level {
            return Err("Your level is too low for this item.".into());
        }
        if !sex_meets(status.character.lookface, meta.req_sex) {
            return Err("Your character sex cannot use this item.".into());
        }
        let bypass = reborn_bypass(status, meta.level);
        if target == 0 {
            if !bypass
                && meta.requirements[0] > 0
                && !profession_meets(u32::from(status.character.profession), meta.requirements[0])
            {
                return Err("Your class cannot use this item.".into());
            }
            return Ok(0);
        }
        if item.kind / 1000 == 900 && status.character.profession / 10 >= 10 {
            return Err("Taoists cannot equip shields.".into());
        }
        let flying = status.attributes.get(&26).copied().unwrap_or(0) & 0x0800_0000 != 0;
        if flying && matches!(target, 4 | 5) && item.kind / 1000 != 500 && item.kind / 10_000 != 105
        {
            return Err("Only bows and arrows can be equipped while flying.".into());
        }
        if !bypass {
            if meta.requirements[0] > 0
                && !profession_meets(u32::from(status.character.profession), meta.requirements[0])
            {
                return Err("Your class cannot equip this item.".into());
            }
            let weapon_type = item.kind / 1000;
            if meta.requirements[1] > 0 && (400..=699).contains(&weapon_type) {
                let prof_level = status
                    .proficiencies
                    .iter()
                    .find(|p| p.identity == weapon_type)
                    .map_or(0, |p| u32::from(p.level));
                if prof_level < meta.requirements[1] {
                    return Err("Your weapon skill level is too low.".into());
                }
            }
            for (label, attr, required) in [
                ("Strength", 16, meta.requirements[2]),
                ("Agility", 17, meta.requirements[3]),
                ("Vitality", 15, meta.req_vitality),
                ("Spirit", 14, meta.req_spirit),
            ] {
                if required > 0
                    && status.attributes.get(&attr).copied().unwrap_or(0) < u64::from(required)
                {
                    return Err(format!("Not enough {label} to equip this item.").into());
                }
            }
        }
        Ok(target)
    }
}

mod tooltips;
use properties::*;
mod properties;
#[cfg(test)]
#[path = "tests/item_catalog.rs"]
mod tests;
