mod embed;
use crate::enums::world_ui::{Action, Panel};
use sandbox_net::packet::{self, ItemInfo};
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct CraftUiState {
    pub(super) embed: embed::Selection,
    pub improve_main: Option<u32>,
    pub improve_mat: Option<u32>,
    pub enchant_main: Option<u32>,
    pub enchant_gem: Option<u32>,
    pub fuse_items: Vec<u32>,
    pub fuse_preview: bool,
    pub fuse_npc: u32,
    pub compose_slots: [Option<u32>; 5],
    pub fuse_table: HashMap<u64, u32>,
}

pub fn parse_fuse_ini(bytes: &[u8]) -> HashMap<u64, u32> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return HashMap::new();
    };
    let mut table = HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with("//") {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=')
            && let (Ok(key), Ok(val)) = (k.trim().parse::<u64>(), v.trim().parse::<u32>())
        {
            table.insert(key, val);
        }
    }
    table
}

/// Native `Conquer.exe 0x4b2934` item sort/position category for fuse calculations.
fn item_sort(kind: u32) -> u32 {
    let head = kind / 100_000;
    match head {
        1 => match (kind / 1000) % 100 {
            11..=19 => 1,
            20..=21 => 2,
            30..=39 => 3,
            50..=59 => 6,
            60..=69 => 8,
            _ => 0,
        },
        4 => 4,
        5 => 4,
        6 => 4,
        9 => 5,
        _ => 0,
    }
}

pub fn is_equipment(kind: u32) -> bool {
    (100_000..1_000_000).contains(&kind) && !(700_000..800_000).contains(&kind)
}

pub use sandbox_net::items::is_gem;

pub fn is_compose_stone(kind: u32) -> bool {
    (730_001..=730_008).contains(&kind)
}

pub const IMPROVE_REPAIR_NOTICE: &str = "The item needs to be repaired before upgrading.";

pub fn is_improve_mat(kind: u32) -> bool {
    sandbox_net::items::improvement_level(kind).is_some()
}

/// Native `Conquer.exe 0x42dd4f`/`0x4b1e56` & `MsgServer.exe 0x451d66` (`CItem::IsNeedRepair`):
/// compares `cur_dur / 100 < max_dur / 100`.
pub fn needs_repair(item: &ItemInfo) -> bool {
    if !is_equipment(item.kind) {
        return false;
    }
    let cur = packet::word(&item.raw, 12).unwrap_or(0);
    let max = packet::word(&item.raw, 14).unwrap_or(0);
    (cur / 100) < (max / 100)
}

/// Native `Conquer.exe 0x4b2c03` (`FUN_004b2c03`) fuse.ini lookup key & score.
pub fn fuse_score(kind: u32, table: &HashMap<u64, u32>) -> u32 {
    let sort = item_sort(kind);
    let key = if (1..=8).contains(&sort) {
        let sub = if matches!(sort, 4 | 5) {
            kind % 1000
        } else {
            kind % 100
        };
        (u64::from(kind / 1000) + 10_000_000) * 100
            + u64::from((sub / 60) * 10)
            + u64::from(kind % 10)
    } else {
        (u64::from(kind) + 20_000_000) * 100
    };
    table.get(&key).copied().unwrap_or(0)
}

pub fn fuse_eligible(item: &ItemInfo, table: &HashMap<u64, u32>) -> bool {
    if item.slot != 0 || item.suspicious() {
        return false;
    }
    let plus = item.raw.get(28).copied().unwrap_or(0);
    if plus > 0 {
        return false;
    }
    let sort = item_sort(item.kind);
    if (1..=8).contains(&sort) && item.kind % 10 < 5 {
        let cur = packet::word(&item.raw, 12).unwrap_or(0);
        let max = packet::word(&item.raw, 14).unwrap_or(0);
        if cur < max / 2 {
            return false;
        }
    }
    fuse_score(item.kind, table) > 0
}

impl CraftUiState {
    pub fn clear_slots(&mut self) {
        self.embed = Default::default();
        self.improve_main = None;
        self.improve_mat = None;
        self.enchant_main = None;
        self.enchant_gem = None;
        self.fuse_items.clear();
        self.fuse_preview = false;
        self.compose_slots = [None; 5];
    }

    pub fn compose_gems(&self, owned: &[ItemInfo]) -> usize {
        self.compose_slots[0]
            .and_then(|id| owned.iter().find(|i| i.identity == id && i.slot == 0))
            .map_or(0, sandbox_net::items::composition::gem_slots)
    }
    fn limit_gems(&mut self, count: usize) {
        self.compose_slots[3 + count..].fill(None);
    }

    pub fn prune(&mut self, owned: &[ItemInfo]) {
        self.embed.prune(owned);
        let has = |id: u32| owned.iter().any(|i| i.identity == id && i.slot == 0);
        if self.improve_main.is_some_and(|id| !has(id)) {
            self.improve_main = None;
        }
        if self.improve_mat.is_some_and(|id| !has(id)) {
            self.improve_mat = None;
        }
        if self.enchant_main.is_some_and(|id| !has(id)) {
            self.enchant_main = None;
        }
        if self.enchant_gem.is_some_and(|id| !has(id)) {
            self.enchant_gem = None;
        }
        let before = self.fuse_items.len();
        self.fuse_items.retain(|id| {
            owned
                .iter()
                .any(|i| i.identity == *id && fuse_eligible(i, &self.fuse_table))
        });
        if self.fuse_items.len() != before {
            self.fuse_preview = false;
        }
        for slot in &mut self.compose_slots {
            if slot.is_some_and(|id| !has(id)) {
                *slot = None;
            }
        }
        if let Some(main) = self.compose_slots[0].and_then(|id| {
            owned.iter().find(|i| {
                i.identity == id && sandbox_net::items::composition::usable(i, true).is_ok()
            })
        }) {
            self.refresh_composition(main, owned);
        } else {
            self.compose_slots[0] = None;
            self.limit_gems(0);
        }
    }

    fn refresh_composition(&mut self, main: &ItemInfo, owned: &[ItemInfo]) {
        use sandbox_net::items::composition;
        self.limit_gems(composition::gem_slots(main));
        for slot in &mut self.compose_slots[3..] {
            if slot.is_some_and(|id| {
                !owned.iter().any(|i| {
                    i.identity == id
                        && i.slot == 0
                        && is_gem(i.kind)
                        && composition::usable(i, false).is_ok()
                })
            }) {
                *slot = None;
            }
        }
        for slot in &mut self.compose_slots[1..=2] {
            if let Some(id) = *slot
                && !owned.iter().any(|i| {
                    i.identity == id && i.slot == 0 && composition::validate_minor(main, i).is_ok()
                })
            {
                *slot = None;
            }
        }
    }

    pub fn slot_item_id(&self, panel: Panel, action: Action) -> Option<u32> {
        match (panel, action) {
            (Panel::Embed(_), Action::CraftMainSlot) => self.embed.gear,
            (Panel::Embed(_), Action::CraftGridSlot(i)) => {
                self.embed.gems.get(i).copied().flatten()
            }
            (Panel::Improve, Action::CraftMainSlot) => self.improve_main,
            (Panel::Improve, Action::CraftMatSlot) => self.improve_mat,
            (Panel::Enchant, Action::CraftMainSlot) => self.enchant_main,
            (Panel::Enchant, Action::CraftMatSlot) => self.enchant_gem,
            (Panel::CraftItems, Action::CraftGridSlot(i)) => self.fuse_items.get(i).copied(),
            (Panel::Compose, Action::CraftComposeSlot(i)) => {
                self.compose_slots.get(i).copied().flatten()
            }
            _ => None,
        }
    }

    pub fn click_slot(&mut self, panel: Panel, action: Action) -> bool {
        match (panel, action) {
            (Panel::Embed(_), _) => self.embed.click(action),
            (Panel::Improve, Action::CraftMainSlot) if self.improve_main.is_some() => {
                self.improve_main = None;
                true
            }
            (Panel::Improve, Action::CraftMatSlot) if self.improve_mat.is_some() => {
                self.improve_mat = None;
                true
            }
            (Panel::Enchant, Action::CraftMainSlot) if self.enchant_main.is_some() => {
                self.enchant_main = None;
                true
            }
            (Panel::Enchant, Action::CraftMatSlot) if self.enchant_gem.is_some() => {
                self.enchant_gem = None;
                true
            }
            (Panel::CraftItems, Action::CraftGridSlot(i))
                if !self.fuse_preview && i < self.fuse_items.len() =>
            {
                self.fuse_items.remove(i);
                true
            }
            (Panel::Compose, Action::CraftComposeSlot(i))
                if self.compose_slots.get(i).copied().flatten().is_some() =>
            {
                self.compose_slots[i] = None;
                if i == 0 {
                    self.compose_slots[3] = None;
                    self.compose_slots[4] = None;
                }
                true
            }
            _ => false,
        }
    }

    pub fn assign_drop(
        &mut self,
        panel: Panel,
        target: Action,
        item: &ItemInfo,
        owned: &[ItemInfo],
    ) -> Result<bool, &'static str> {
        if item.slot != 0 {
            return Ok(false);
        }
        if item.suspicious() && (!matches!(panel, Panel::Embed(_)) || is_gem(item.kind)) {
            return Err("Suspicious items cannot be used for crafting.");
        }
        if let (Panel::Compose, Action::CraftComposeSlot(index)) = (panel, target) {
            sandbox_net::items::composition::usable(item, index == 0)?;
        }
        match (panel, target) {
            (Panel::Embed(_), _) => self.embed.assign(target, item, owned),
            (Panel::Improve, Action::CraftMainSlot) if is_equipment(item.kind) => {
                if needs_repair(item) {
                    return Err(IMPROVE_REPAIR_NOTICE);
                }
                self.improve_main = Some(item.identity);
                Ok(true)
            }
            (Panel::Improve, Action::CraftMatSlot) if is_improve_mat(item.kind) => {
                self.improve_mat = Some(item.identity);
                Ok(true)
            }
            (Panel::Enchant, Action::CraftMainSlot)
                if sandbox_net::items::composition::enchantable(item.kind) =>
            {
                self.enchant_main = Some(item.identity);
                Ok(true)
            }
            (Panel::Enchant, Action::CraftMatSlot) if is_gem(item.kind) => {
                self.enchant_gem = Some(item.identity);
                Ok(true)
            }
            (Panel::CraftItems, Action::CraftGridSlot(_))
                if !self.fuse_preview
                    && self.fuse_items.len() < 20
                    && !self.fuse_items.contains(&item.identity)
                    && fuse_eligible(item, &self.fuse_table) =>
            {
                self.fuse_items.push(item.identity);
                Ok(true)
            }
            (Panel::Compose, Action::CraftComposeSlot(0))
                if is_equipment(item.kind)
                    && !self.compose_slots.contains(&Some(item.identity)) =>
            {
                self.compose_slots[0] = Some(item.identity);
                self.refresh_composition(item, owned);
                Ok(true)
            }
            (Panel::Compose, Action::CraftComposeSlot(i @ 1..=2))
                if (is_equipment(item.kind) || is_compose_stone(item.kind))
                    && !self.compose_slots.contains(&Some(item.identity)) =>
            {
                if let Some(main) = self.compose_slots[0]
                    .and_then(|id| owned.iter().find(|i| i.identity == id && i.slot == 0))
                {
                    sandbox_net::items::composition::validate_minor(main, item)?;
                }
                self.compose_slots[i] = Some(item.identity);
                Ok(true)
            }
            (Panel::Compose, Action::CraftComposeSlot(i @ 3..=4))
                if i < 3 + self.compose_gems(owned)
                    && is_gem(item.kind)
                    && !self.compose_slots.contains(&Some(item.identity)) =>
            {
                self.compose_slots[i] = Some(item.identity);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    pub fn right_click_assign(
        &mut self,
        panel: Panel,
        item: &ItemInfo,
        owned: &[ItemInfo],
    ) -> Result<bool, &'static str> {
        if item.slot != 0 {
            return Ok(false);
        }
        if item.suspicious() && (!matches!(panel, Panel::Embed(_)) || is_gem(item.kind)) {
            return Err("Suspicious items cannot be used for crafting.");
        }
        match panel {
            Panel::Embed(_) => {
                let target = if is_gem(item.kind) {
                    let i = (0..2)
                        .find(|&i| self.embed.sockets[i] == 255 && self.embed.gems[i].is_none())
                        .ok_or("Choose equipment with an empty socket.")?;
                    Action::CraftGridSlot(i)
                } else {
                    Action::CraftMainSlot
                };
                self.embed.assign(target, item, owned)
            }
            Panel::Improve => {
                if is_equipment(item.kind) {
                    if needs_repair(item) {
                        return Err(IMPROVE_REPAIR_NOTICE);
                    }
                    self.improve_main = Some(item.identity);
                    Ok(true)
                } else if is_improve_mat(item.kind) {
                    self.improve_mat = Some(item.identity);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            Panel::Enchant => {
                if sandbox_net::items::composition::enchantable(item.kind) {
                    self.enchant_main = Some(item.identity);
                    Ok(true)
                } else if is_gem(item.kind) {
                    self.enchant_gem = Some(item.identity);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            Panel::CraftItems => {
                if !self.fuse_preview
                    && self.fuse_items.len() < 20
                    && !self.fuse_items.contains(&item.identity)
                    && fuse_eligible(item, &self.fuse_table)
                {
                    self.fuse_items.push(item.identity);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            Panel::Compose => {
                if self.compose_slots.contains(&Some(item.identity)) {
                    return Ok(false);
                }
                let index = if self.compose_slots[0].is_none() && is_equipment(item.kind) {
                    Some(0)
                } else if is_equipment(item.kind) || is_compose_stone(item.kind) {
                    (1..=2).find(|&i| self.compose_slots[i].is_none())
                } else if is_gem(item.kind) {
                    (3..3 + self.compose_gems(owned)).find(|&i| self.compose_slots[i].is_none())
                } else {
                    None
                };
                let Some(index) = index else { return Ok(false) };
                self.assign_drop(panel, Action::CraftComposeSlot(index), item, owned)
            }
            _ => Ok(false),
        }
    }

    pub fn fuse_probability(&self, owned: &[ItemInfo]) -> f32 {
        let sum: u32 = self
            .fuse_items
            .iter()
            .filter_map(|id| owned.iter().find(|i| i.identity == *id))
            .map(|item| fuse_score(item.kind, &self.fuse_table))
            .sum();
        (sum as f32 * 0.01).min(100.0)
    }
}
