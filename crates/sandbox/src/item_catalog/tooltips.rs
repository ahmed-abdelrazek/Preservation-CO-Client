use super::*;
impl Catalog {
    pub fn offer_tooltip(
        &self,
        kind: u32,
        currency: u32,
        status: Option<&sandbox_net::state::Snapshot>,
    ) -> Vec<TooltipLine> {
        self.preview_tooltip(kind, Some(currency), status)
    }

    pub fn embedded_tooltip(
        &self,
        kind: u32,
        status: Option<&sandbox_net::state::Snapshot>,
    ) -> Vec<TooltipLine> {
        self.preview_tooltip(kind, None, status)
    }

    fn preview_tooltip(
        &self,
        kind: u32,
        currency: Option<u32>,
        status: Option<&sandbox_net::state::Snapshot>,
    ) -> Vec<TooltipLine> {
        let Some(meta) = self.items.get(&kind) else {
            return vec![TooltipLine {
                text: self.name(kind),
                color: [255, 210, 60],
            }];
        };
        // Display metadata only. This record never enters inventory or transport.
        let mut raw = [0_u8; 44];
        raw[..2].copy_from_slice(&44_u16.to_le_bytes());
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        raw[12..14].copy_from_slice(&meta.amount[0].to_le_bytes());
        raw[14..16].copy_from_slice(&meta.amount[1].to_le_bytes());
        raw[24..26].copy_from_slice(&meta.sockets);
        raw[28] = meta.plus;
        let Ok(item) = sandbox_net::packet::ItemInfo::decode(&raw) else {
            return Vec::new();
        };
        let mut lines = self.tooltip_options(&item, status, currency.is_some(), None);
        let Some(currency) = currency else {
            return lines;
        };
        let at = lines
            .iter()
            .position(|l| l.text == meta.description)
            .unwrap_or(lines.len());
        lines.insert(
            at,
            TooltipLine {
                text: format!(
                    "Price: {} {}",
                    crate::currency::text(if currency == 1 {
                        meta.cp_price
                    } else {
                        meta.price
                    }),
                    if currency == 1 { "CPs" } else { "silver" }
                ),
                color: [255, 255, 0],
            },
        );
        lines
    }
    pub fn sell_price(&self, item: &sandbox_net::packet::ItemInfo) -> Option<u64> {
        let price = self.items.get(&item.kind)?.price;
        let current = u64::from(u16::from_le_bytes([item.raw[12], item.raw[13]]));
        let maximum = u64::from(u16::from_le_bytes([item.raw[14], item.raw[15]]));
        // Native 0x4b2948: price scaled by current/maximum durability, then /3.
        Some(
            (u64::from(price) * current)
                .checked_div(maximum)
                .unwrap_or(0)
                / 3,
        )
    }
    /// The catalog name, if the item type is known.
    pub fn known_name(&self, id: u32) -> Option<String> {
        self.items.get(&id).map(|i| i.name.clone())
    }
    pub fn name(&self, id: u32) -> String {
        self.items
            .get(&id)
            .map(|i| i.name.clone())
            .unwrap_or_else(|| format!("Item {id}"))
    }
    #[cfg(any(test, feature = "dev-checks"))]
    pub fn display_report(&self, items: &[sandbox_net::packet::ItemInfo]) -> serde_json::Value {
        serde_json::json!(
            items
                .iter()
                .map(|item| {
                    let icon = self.icon_key(item.kind, item.color);
                    serde_json::json!({"kind":item.kind,"name":self.name(item.kind),
                "knownMetadata":self.items.contains_key(&item.kind),
                "iconPath":self.paths.get(&icon),"iconDecoded":self.icons.contains_key(&icon),
                "defaultInventoryIcon":!self.paths.contains_key(&icon),
                "defaultFloorIcon":self.floor_path(item.kind,item.color).ends_with("Default.dds"),
                "floorPath":self.floor_path(item.kind,item.color),
                "requiredClass":self.items.get(&item.kind).and_then(|meta|self.professions.get(&meta.requirements[0]))})
                })
                .collect::<Vec<_>>()
        )
    }
    pub fn recovery(&self, kind: u32) -> [u32; 2] {
        self.items.get(&kind).map_or([0; 2], |m| m.recovery)
    }
    pub fn drop_blocked_notice(
        &self,
        item: &sandbox_net::packet::ItemInfo,
    ) -> Option<&'static str> {
        if item.suspicious() {
            return Some(
                "The suspicious item was checked by system. It can't be discarded at the moment.",
            );
        }
        if item.locked() {
            return Some("Locked items cannot be discarded.");
        }
        let price = self.item_prices.items.get(&item.kind).copied().unwrap_or(0)
            + if item.raw[24] != 0 {
                self.item_prices
                    .hole
                    .get(&format!("gem1-{}", item.raw[24]))
                    .copied()
                    .unwrap_or(0)
            } else {
                0
            }
            + if item.raw[25] != 0 {
                self.item_prices
                    .hole
                    .get(&format!("gem2-{}", item.raw[25]))
                    .copied()
                    .unwrap_or(0)
            } else {
                0
            }
            + if item.raw[28] != 0 {
                self.item_prices
                    .plus
                    .get(&item.raw[28])
                    .copied()
                    .unwrap_or(0)
            } else {
                0
            }
            + if item.raw[29] > 0 {
                self.item_prices
                    .reduce_dmg
                    .get(&item.raw[29])
                    .copied()
                    .unwrap_or(0)
            } else {
                0
            };
        if price >= 1380 {
            return Some("This item can't be discarded.");
        }
        None
    }

    pub fn confirm_drop(&self, item: &sandbox_net::packet::ItemInfo) -> bool {
        // Conquer.exe 0x478203: only high-tier gems/equipment, 710xxx, specific special IDs,
        // upgraded/socketed/blessed/enchanted items, or monopoly items (flags & 1) confirm.
        if (700_000..=700_100).contains(&item.kind) && item.kind % 10 >= 2 {
            return true;
        }
        if item.kind / 100_000 <= 9 && item.kind % 10 >= 7 {
            return true;
        }
        if (710_000..=719_999).contains(&item.kind) {
            return true;
        }
        if matches!(
            item.kind,
            1_088_000 | 1_088_001 | 1_088_002 | 721_509
                ..=721_511 | 1_100_003 | 1_100_006 | 1_100_009
        ) {
            return true;
        }
        if item.raw[24] != 0
            || item.raw[25] != 0
            || item.raw[28] != 0
            || item.raw[29] != 0
            || item.raw[30] != 0
            || item.raw[32..36].iter().any(|&v| v != 0)
        {
            return true;
        }
        self.items
            .get(&item.kind)
            .is_some_and(|meta| meta.flags & 1 != 0)
    }
    pub fn tooltip(
        &self,
        item: &sandbox_net::packet::ItemInfo,
        status: Option<&sandbox_net::state::Snapshot>,
    ) -> Vec<TooltipLine> {
        self.tooltip_options(item, status, true, None)
    }

    pub fn tooltip_options(
        &self,
        item: &sandbox_net::packet::ItemInfo,
        status: Option<&sandbox_net::state::Snapshot>,
        show_durability: bool,
        remaining: Option<usize>,
    ) -> Vec<TooltipLine> {
        let mut lines = Vec::new();
        const WHITE: [u8; 3] = [255, 255, 255];
        const RED: [u8; 3] = [255, 0, 0];
        const SKY_BLUE: [u8; 3] = [140, 206, 253];
        const MINT_GREEN: [u8; 3] = [125, 249, 131];
        const PURPLE: [u8; 3] = [197, 1, 231];
        const ORANGE: [u8; 3] = [248, 116, 9];
        const ENCHANT_YELLOW: [u8; 3] = [243, 226, 80];
        let mut push = |text: String, color| lines.push(TooltipLine { text, color });
        let equipment = slot(item.kind) > 0;
        let (quality, title_color) =
            if item.kind / 100_000 < 10 && !(700_000..=800_000).contains(&item.kind) {
                match item.kind % 10 {
                    6 => ("Refined", [94, 135, 202]),
                    7 => ("Unique", [0, 255, 0]),
                    8 => ("Elite", [232, 4, 253]),
                    9 => ("Super", [235, 229, 127]),
                    _ => ("", WHITE),
                }
            } else {
                ("", WHITE)
            };
        let plus = item.raw[28];
        let upgrade = if plus > 0 {
            format!("(+{plus})")
        } else {
            String::new()
        };
        let subtype = self
            .items
            .get(&item.kind)
            .map(|m| m.subtype.trim())
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"))
            .map(|s| format!(" ({s})"))
            .unwrap_or_default();
        push(
            format!("{quality}{}{upgrade}{subtype}", self.name(item.kind)),
            title_color,
        );
        if item.suspicious() {
            push("Suspicious Item".into(), RED);
            push("Under system review.".into(), RED);
        }
        if let Some(meta) = self.items.get(&item.kind) {
            let req_color = |met: bool| if met { WHITE } else { RED };
            if meta.requirements[0] > 0 {
                let class = self
                    .professions
                    .get(&meta.requirements[0])
                    .map_or("Unknown", String::as_str);
                let met = status.is_none_or(|s| {
                    profession_meets(u32::from(s.character.profession), meta.requirements[0])
                });
                push(format!("Class: {class}"), req_color(met));
            }
            if meta.requirements[1] > 0 && equipment {
                let weapon_type = item.kind / 1000;
                let met = status.is_none_or(|s| {
                    let level = s
                        .proficiencies
                        .iter()
                        .find(|p| p.identity == weapon_type)
                        .map_or(0, |p| u32::from(p.level));
                    level >= meta.requirements[1]
                });
                let weapon = self
                    .weapon_skills
                    .get(&weapon_type)
                    .map(String::as_str)
                    .unwrap_or("");
                push(
                    format!("Weapon Skill: {weapon}Level {}", meta.requirements[1]),
                    req_color(met),
                );
            }
            if meta.level > 0 {
                let met = status.is_none_or(|s| u32::from(s.character.level) >= meta.level);
                push(format!("Level: {}", meta.level), req_color(met));
            }
            if meta.req_sex > 0 {
                let label = if meta.req_sex == 1 { "Male" } else { "Female" };
                let met = status.is_none_or(|s| {
                    let look = s.character.lookface;
                    let female =
                        matches!(look % 10_000, 2001 | 2002) || matches!(look % 1000, 1 | 2);
                    (meta.req_sex == 2 && female) || (meta.req_sex == 1 && !female)
                });
                push(format!("Sex: {label}"), req_color(met));
            }
            for (label, attr, value) in [
                ("Strength", 16, meta.requirements[2]),
                ("Agility", 17, meta.requirements[3]),
                ("Vitality", 15, meta.req_vitality),
                ("Spirit", 14, meta.req_spirit),
            ] {
                if value > 0 {
                    let met = status.is_none_or(|s| {
                        s.attributes.get(&attr).copied().unwrap_or(0) >= u64::from(value)
                    });
                    push(format!("{label}: {value}"), req_color(met));
                }
            }
            if equipment {
                if meta.combat[1] > 0 {
                    push(
                        format!("Attack: {}-{}", meta.combat[0], meta.combat[1]),
                        WHITE,
                    );
                }
                if meta.combat[2] > 0 {
                    push(format!("Defense: +{}", meta.combat[2]), WHITE);
                }
                if meta.combat[3] > 0 {
                    push(format!("Magic Atk: +{}", meta.combat[3]), SKY_BLUE);
                }
                if meta.combat[4] > 0 {
                    push(format!("Magic Def: +{}%", meta.combat[4]), SKY_BLUE);
                }
                if meta.handling[1] > 0 {
                    push(format!("Agility: +{}", meta.handling[1]), WHITE);
                }
            }
        }
        let sockets = [item.raw[24], item.raw[25]];
        let count = sockets.iter().filter(|g| **g != 0).count();
        if count > 0 {
            push(format!("Socket {count} gem(s)"), WHITE);
        }
        for (i, gem) in sockets.into_iter().enumerate().filter(|(_, g)| *g != 0) {
            push(
                format!("Socket Gem {}: {}", i + 1, gem_name(gem)),
                MINT_GREEN,
            );
            let strength = match gem % 10 {
                1 => 5,
                2 => 10,
                3 => 15,
                _ => 0,
            };
            if strength > 0 {
                if gem / 10 == 0 {
                    push(format!("Magic Atk +{strength}%"), MINT_GREEN);
                } else if gem / 10 == 1 {
                    push(format!("Attack +{strength}%"), MINT_GREEN);
                }
            }
        }
        if let Some(meta) = self.items.get(&item.kind) {
            if 400_000 < item.kind && item.kind < 600_000 && meta.handling[0] > 0 {
                // Native 0x471ae4..0x471aea divides 100000 by the interval.
                push(
                    format!("Attack Rate: {}", 100_000 / meta.handling[0]),
                    WHITE,
                );
            }
            for (label, value) in [("HP", meta.recovery[0]), ("Magic", meta.recovery[1])] {
                if value > 0 {
                    push(format!("{label}: +{value}"), WHITE);
                }
            }
        }
        let cur = u16::from_le_bytes([item.raw[12], item.raw[13]]);
        let max = u16::from_le_bytes([item.raw[14], item.raw[15]]);
        if show_durability && max != 0 {
            if (item.kind % 10_000_000) / 100_000 == 10 {
                push(format!("Amount: {cur}"), WHITE);
            } else {
                push(format!("Dura.: {}/{}", cur / 100, max / 100), WHITE);
            }
        }
        if equipment {
            if item.broken_equipment() && (1..=8).contains(&slot(item.kind)) {
                for line in [
                    "This item is damaged.",
                    "It will cost you 5 meteors",
                    "to repair it.",
                ] {
                    push(line.into(), RED);
                }
            }
            if item.locked() {
                for line in [
                    "This equipment is locked.",
                    "You can only trade it to",
                    "your trade partners.",
                ] {
                    push(line.into(), RED);
                }
            }
            if plus > 0
                && let Some(add) = self.additions.get(&(upgrade_key(item.kind), plus))
            {
                for (label, value) in [
                    ("Ph-Defense", add[2]),
                    ("Accuracy", add[5]),
                    ("Dodge", add[6]),
                    ("M-Damage", add[3]),
                    ("M-Defense", add[4]),
                    ("Ph-Damage", add[1]),
                    ("HP", add[0]),
                ] {
                    if value > 0 {
                        push(format!("{label}:+{value}"), PURPLE);
                    }
                }
            }
        }
        if let Some(count) = remaining
            && count > 0
        {
            push(
                format!("Remaining: {count}"),
                if count < 4 { RED } else { WHITE },
            );
        }
        if equipment {
            if item.raw[29] > 0 {
                push(format!("Damage -{}%", item.raw[29]), ORANGE);
            }
            if item.raw[30] > 0 {
                push(format!("Enchanted HP: {}", item.raw[30]), ENCHANT_YELLOW);
            }
        }
        if let Some(meta) = self.items.get(&item.kind)
            && !meta.description.trim().is_empty()
            && !meta.description.eq_ignore_ascii_case("none")
        {
            push(meta.description.clone(), WHITE);
        }
        if item.unlocking() {
            let date = status
                .and_then(|s| s.unlocking.get(&item.identity))
                .copied()
                .unwrap_or(0);
            if date > 0 {
                push(format!("{} will be", self.name(item.kind)), RED);
                push(
                    format!(
                        "unlocked on {},{},{}",
                        date / 10000,
                        date / 100 % 100,
                        date % 100
                    ),
                    RED,
                );
                push("(yy,mm,dd).".into(), RED);
            } else {
                push("Unlocking Item".into(), RED);
            }
        }
        lines
    }
}
