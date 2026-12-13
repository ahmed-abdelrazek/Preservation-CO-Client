//! Coalesced, server-owned local character values. Unknown native attributes survive.
use crate::{Result, packet};
use std::collections::BTreeMap;

/// Native level-up presentation (client 0x4a8902): StrRes 100035 on the system channel,
/// role effect "LevelUp" and "sound/levelup.wav".
pub const LEVEL_UP_MESSAGE: &str = "Congratulations! You've leveled up!";
pub const LEVEL_UP_EFFECT: &str = "LevelUp";
pub const LEVEL_UP_SOUND: &str = "sound/levelup.wav";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub id: u64,
    pub channel: u16,
    pub color: u32,
    pub sender: String,
    pub recipient: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemNotice {
    pub id: u64,
    pub text: String,
    pub created: std::time::Instant,
    pub flash_until: Option<std::time::Instant>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectedEquipment {
    pub target: u32,
    pub target_name: String,
    pub items: Vec<packet::ItemInfo>,
}

#[derive(Clone)]
pub struct Snapshot {
    pub status_icons: Vec<StatusIcon>,
    pub online_training_points: u32,
    pub system_notices: Vec<SystemNotice>,
    /// Presentation clock only; expiry never changes received status flags.
    pub xp_active_started: Option<std::time::Instant>,
    /// When the active XP status began (native +0xfe4); unlike the display anchor above
    /// it never moves on kills. Only the extra-time blocks count from it.
    pub xp_active_since: Option<std::time::Instant>,
    pub xp_started: Option<std::time::Instant>,
    pub xp_ko_count: u32,
    pub xp_ko_bonus: Option<(u32, u32, std::time::Instant)>,
    pub normal_ko_count: u32,
    pub proficiencies: Vec<crate::combat::Proficiency>,
    pub skills: Vec<crate::combat::Skill>,
    pub guild: Option<crate::guild::Guild>,
    pub ground: Vec<crate::ground::Item>,
    pub messages: Vec<ChatMessage>,
    pub broadcasts: Vec<ChatMessage>,
    pub warehouse: Option<crate::warehouse::Warehouse>,
    pub nobility: Option<crate::battle_power::Nobility>,
    pub inspected_equipment: Option<InspectedEquipment>,
    pub revision: u64,
    pub appearance_revision: u64,
    pub character: packet::UserInfo,
    pub attributes: BTreeMap<u32, u64>,
    pub items: Vec<packet::ItemInfo>,
    pub attribute_trailer: Vec<u8>,
}
impl Snapshot {
    pub fn xp_ready(&self) -> bool {
        self.attributes
            .get(&26)
            .is_some_and(|flags| flags & 16 != 0)
            && self
                .xp_started
                .is_some_and(|start| start.elapsed() < std::time::Duration::from_secs(20))
    }
}
/// One StatusTips.ini entry fed by a server attribute (UserAttribMgr, native
/// Conquer.exe 0x4e80c8 -> 0x4ced67). `seconds` counts from `received`
/// (native stores time() at receipt, 0x4cdb16); never from the host calendar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatusIcon {
    pub id: u32,
    /// Native display mode: 1 = expiry date, 2 = time remaining.
    pub mode: u8,
    pub seconds: u64,
    pub received: std::time::Instant,
}
impl StatusIcon {
    /// Whole seconds left, never below zero.
    pub fn remaining(&self, now: std::time::Instant) -> u64 {
        self.seconds
            .saturating_sub(now.saturating_duration_since(self.received).as_secs())
    }
}
/// Lucky status flags that keep the icon alive without a timer (0x4e8026 case 0x1a).
const LUCKY_FLAGS: u64 = 0xC000_0000;
#[derive(Default)]
pub struct State {
    status_icons: BTreeMap<u32, StatusIcon>,
    online_training_points: u32,
    system_notices: Vec<SystemNotice>,
    system_notice_sequence: u64,
    xp_active_started: Option<std::time::Instant>,
    xp_active_since: Option<std::time::Instant>,
    xp_started: Option<std::time::Instant>,
    xp_clear_sent: bool,
    xp_ko_count: u32,
    xp_ko_bonus: Option<(u32, u32, std::time::Instant)>,
    normal_ko_count: u32,
    proficiencies: BTreeMap<u32, crate::combat::Proficiency>,
    skills: BTreeMap<u16, crate::combat::Skill>,
    guild: Option<crate::guild::Guild>,
    ground: BTreeMap<u32, crate::ground::Item>,
    messages: Vec<ChatMessage>,
    broadcasts: Vec<ChatMessage>,
    message_sequence: u64,
    warehouse: Option<crate::warehouse::Warehouse>,
    nobility: Option<crate::battle_power::Nobility>,
    inspected_equipment: Option<InspectedEquipment>,
    revision: u64,
    appearance_revision: u64,
    character: Option<packet::UserInfo>,
    attributes: BTreeMap<u32, u64>,
    items: BTreeMap<u32, packet::ItemInfo>,
    attribute_trailer: Vec<u8>,
    /// Set when the server raised the character's level; drained by the session worker.
    level_up: bool,
}
impl State {
    pub fn status_flags(&self) -> u64 {
        self.attributes.get(&26).copied().unwrap_or(0)
    }
    pub fn expire_xp(&mut self, now: std::time::Instant) -> Option<packet::Action> {
        if self.xp_clear_sent
            || now.saturating_duration_since(self.xp_started?) < std::time::Duration::from_secs(20)
        {
            return None;
        }
        let identity = self.character.as_ref()?.identity;
        self.xp_clear_sent = true;
        self.xp_started = None;
        self.attributes.insert(28, 0);
        self.revision = self.revision.wrapping_add(1);
        Some(packet::Action {
            timestamp: 0,
            identity,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 93,
        })
    }
    pub fn guild(&mut self, mut guild: crate::guild::Guild) {
        if let Some(previous) = &self.guild
            && previous.identity == guild.identity
        {
            guild.name = previous.name.clone();
        }
        if self.guild.as_ref() != Some(&guild) {
            self.guild = Some(guild);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn ground(&mut self, item: crate::ground::Item) -> Result<()> {
        match item.action {
            1 => {
                if self.ground.get(&item.identity) == Some(&item) {
                    return Ok(());
                }
                if self.ground.len() >= 1024 && !self.ground.contains_key(&item.identity) {
                    // Over the visibility bound: ignore the extra item rather than end the session.
                    return Ok(());
                }
                self.ground.insert(item.identity, item);
                self.revision = self.revision.wrapping_add(1);
            }
            2 if self.ground.remove(&item.identity).is_some() => {
                self.revision = self.revision.wrapping_add(1)
            }
            _ => {}
        }
        Ok(())
    }
    /// Native `Conquer.exe 0x488258` -> `0x482396` removes floor items once they
    /// leave the hero's 18-cell range (`>= 19` cells on either axis).
    pub fn prune_ground_out_of_range(&mut self, hero: [u16; 2]) {
        if hero[0] == 0 || hero[1] == 0 {
            return;
        }
        let before = self.ground.len();
        self.ground.retain(|_, item| {
            hero[0].abs_diff(item.x) < crate::entities::OUT_OF_RANGE_DISTANCE
                && hero[1].abs_diff(item.y) < crate::entities::OUT_OF_RANGE_DISTANCE
        });
        if self.ground.len() != before {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    /// Native Conquer.exe CGameMsg (0x47d43b / 0x47c29f / 0x47ac60): 3 top-left
    /// system slots with 15s lifetime; repeating an active notice flashes it
    /// red/black for 3s instead of adding a duplicate entry.
    pub fn push_system_notice_at(&mut self, text: String, now: std::time::Instant) -> Result<()> {
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        self.system_notices.retain(|n| {
            now.saturating_duration_since(n.created) < std::time::Duration::from_secs(15)
        });
        if let Some(existing) = self.system_notices.iter_mut().find(|n| n.text == text) {
            existing.created = now;
            existing.flash_until = Some(now + std::time::Duration::from_secs(3));
            self.revision = self.revision.wrapping_add(1);
            return Ok(());
        }
        self.system_notice_sequence = self.system_notice_sequence.wrapping_add(1);
        if self.system_notices.len() >= 3 {
            self.system_notices.remove(0);
        }
        self.system_notices.push(SystemNotice {
            id: self.system_notice_sequence,
            text,
            created: now,
            flash_until: None,
        });
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn push_system_notice(&mut self, text: String) -> Result<()> {
        self.push_system_notice_at(text, std::time::Instant::now())
    }
    pub fn talk(&mut self, talk: crate::creation::Talk) -> Result<()> {
        let text = talk.message.replace('~', " ");
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        if talk.channel == 2005 {
            return self.push_system_notice(text);
        }
        self.message_sequence = self.message_sequence.wrapping_add(1);
        let msg = ChatMessage {
            id: self.message_sequence,
            channel: talk.channel,
            color: talk.color,
            sender: talk.sender,
            recipient: talk.recipient,
            text,
        };
        if talk.channel == 2500 {
            if self.broadcasts.len() >= 32 {
                self.broadcasts.remove(0);
            }
            self.broadcasts.push(msg.clone());
        }
        if self.messages.len() >= 32 {
            self.messages.remove(0);
        }
        self.messages.push(msg);
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn message(&mut self, text: String) -> Result<()> {
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        self.message_sequence = self.message_sequence.wrapping_add(1);
        if self.messages.len() >= 32 {
            self.messages.remove(0);
        }
        self.messages.push(ChatMessage {
            id: self.message_sequence,
            channel: 2005,
            color: 0xffff_ff00,
            sender: String::new(),
            recipient: String::new(),
            text,
        });
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn storage_begin(&mut self, npc: u32) {
        self.warehouse = Some(crate::warehouse::Warehouse {
            npc,
            ..Default::default()
        });
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn storage_clear(&mut self) {
        if !self.ground.is_empty() {
            self.ground.clear();
            self.revision = self.revision.wrapping_add(1);
        }
        if self.warehouse.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn storage(&mut self, bytes: &[u8]) -> Result<()> {
        if let Some(w) = &mut self.warehouse
            && w.receive(bytes)?
        {
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    /// Only server acknowledgements change ownership or equipment positions.
    pub fn item_action(&mut self, action: crate::items::Action) -> Result<()> {
        match action.kind {
            9 => {
                if let Some(w) = &mut self.warehouse
                    && w.npc == action.identity
                {
                    w.balance = Some(action.parameter);
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            3 => {
                if let Some(item) = self.items.remove(&action.identity) {
                    self.revision = self.revision.wrapping_add(1);
                    if [1, 3, 4, 5, 9].contains(&item.slot) {
                        self.appearance_revision = self.appearance_revision.wrapping_add(1);
                    }
                }
            }
            5 | 6 => {
                // Both acknowledgements name an equipment slot in the parameter;
                // kind 6 looks the item up by it, so slot 0 would match any
                // unequipped bag item.
                let named = u8::try_from(action.parameter)?;
                if !(1..=9).contains(&named) {
                    return Err("Invalid acknowledged equipment slot".into());
                }
                let slot = if action.kind == 6 { 0 } else { named };
                let item = if action.kind == 6 {
                    self.items
                        .values()
                        .find(|i| u32::from(i.slot) == action.parameter)
                        .cloned()
                } else {
                    self.items.get(&action.identity).cloned()
                };
                if let Some(mut item) = item {
                    item.slot = slot;
                    item.raw[18] = slot;
                    item.mode = 3;
                    item.raw[16] = 3;
                    self.item(item)?;
                }
            }
            17 | 25 => {
                if action.parameter > u16::MAX as u32 {
                    return Err("Invalid durability update".into());
                }
                let item = if action.kind == 17 {
                    self.items
                        .values_mut()
                        .find(|i| u32::from(i.slot) == action.identity && i.slot != 0)
                } else {
                    self.items.get_mut(&action.identity)
                };
                if let Some(item) = item
                    && packet::word(&item.raw, 12)? != action.parameter as u16
                {
                    item.raw[12..14].copy_from_slice(&(action.parameter as u16).to_le_bytes());
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            18 => {
                if let Some(id) = self
                    .items
                    .values()
                    .find(|i| u32::from(i.slot) == action.parameter && i.slot != 0)
                    .map(|i| i.identity)
                {
                    self.items.remove(&id);
                    self.revision = self.revision.wrapping_add(1);
                    self.appearance_revision = self.appearance_revision.wrapping_add(1);
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn initialize(&mut self, character: packet::UserInfo) -> Result<()> {
        self.xp_started = None;
        self.xp_active_started = None;
        self.xp_active_since = None;
        self.xp_clear_sent = false;
        self.xp_ko_count = 0;
        self.xp_ko_bonus = None;
        self.normal_ko_count = 0;
        self.status_icons.clear();
        self.online_training_points = 0;
        self.system_notices.clear();
        self.system_notice_sequence = 0;
        self.proficiencies.clear();
        self.skills.clear();
        self.guild = None;
        self.ground.clear();
        self.messages.clear();
        self.broadcasts.clear();
        self.message_sequence = 0;
        self.warehouse = None;
        self.nobility = None;
        self.inspected_equipment = None;
        let raw = &character.raw;
        if raw.len() < 71 {
            return Err("Truncated initial character fields".into());
        }
        self.attributes.clear();
        for (key, offset) in [
            (0, 60),
            (2, 62),
            (6, 64),
            (11, 58),
            (14, 56),
            (15, 54),
            (16, 50),
            (17, 52),
            (27, 12),
        ] {
            self.attributes
                .insert(key, u64::from(packet::word(raw, offset)?));
        }
        for (key, offset) in [(4, 14), (12, 8), (30, 18)] {
            self.attributes
                .insert(key, u64::from(packet::dword(raw, offset)?));
        }
        self.attributes
            .insert(5, u64::from_le_bytes(raw[22..30].try_into()?));
        for (key, offset) in [(7, 67), (13, 66), (23, 69)] {
            self.attributes.insert(key, u64::from(raw[offset]));
        }
        self.character = Some(character);
        self.sync_nobility_icon();
        self.revision = self.revision.wrapping_add(1);
        self.appearance_revision = self.appearance_revision.wrapping_add(1);
        Ok(())
    }
    /// Native Conquer.exe 0x4ab2dd / StatusTips.ini [36..=43]: shows the nobility
    /// icon at level 70+ or when peerage donation/bonus is nonzero.
    fn sync_nobility_icon(&mut self) {
        for id in 36..=43 {
            self.status_icons.remove(&id);
        }
        let level = self.character.as_ref().map_or(0, |c| c.level);
        let lookface = self.character.as_ref().map_or(0, |c| c.lookface);
        let active = level >= 70
            || self
                .nobility
                .as_ref()
                .is_some_and(|n| n.bonus > 0 || n.donation > 0);
        if !active {
            return;
        }
        let female = [2001, 2002].contains(&(lookface % 10000));
        let bonus = self.nobility.as_ref().map_or(0, |n| n.bonus);
        let id = match bonus {
            12 => {
                if female {
                    43
                } else {
                    42
                }
            }
            9 => 41,
            7 => 40,
            5 => 39,
            3 => 38,
            1 => 37,
            _ => 36,
        };
        self.status_icons.insert(
            id,
            StatusIcon {
                id,
                mode: 4,
                seconds: 0,
                received: std::time::Instant::now(),
            },
        );
    }
    /// True once after the server raised the level (never set locally).
    pub fn take_level_up(&mut self) -> bool {
        std::mem::take(&mut self.level_up)
    }
    fn track_status_icon(&mut self, kind: u32) {
        let value = self.attributes.get(&kind).copied().unwrap_or(0);
        let now = std::time::Instant::now();
        match kind {
            // 18 heaven blessing (date), 19 double EXP and 21 curse (time left).
            18 | 19 | 21 => {
                if value == 0 {
                    self.status_icons.remove(&kind);
                } else {
                    self.status_icons.insert(
                        kind,
                        StatusIcon {
                            id: kind,
                            mode: if kind == 18 { 1 } else { 2 },
                            seconds: value.min(u64::from(u32::MAX)),
                            received: now,
                        },
                    );
                }
            }
            // 29 lucky time is milliseconds; the lucky status flags also show it.
            26 | 29 => {
                let milliseconds = self.attributes.get(&29).copied().unwrap_or(0);
                if milliseconds != 0 || self.status_flags() & LUCKY_FLAGS != 0 {
                    let received = match self.status_icons.get(&29) {
                        Some(old) if kind == 26 => old.received,
                        _ => now,
                    };
                    let seconds = if kind == 26 && self.status_icons.contains_key(&29) {
                        self.status_icons[&29].seconds
                    } else {
                        milliseconds / 1000
                    };
                    self.status_icons.insert(
                        29,
                        StatusIcon {
                            id: 29,
                            mode: 2,
                            seconds,
                            received,
                        },
                    );
                } else {
                    self.status_icons.remove(&29);
                }
            }
            _ => {}
        }
    }
    pub fn snapshot(&self) -> Option<Snapshot> {
        Some(Snapshot {
            status_icons: self.status_icons.values().copied().collect(),
            online_training_points: self.online_training_points,
            system_notices: self.system_notices.clone(),
            xp_started: self.xp_started,
            xp_active_started: self.xp_active_started,
            xp_active_since: self.xp_active_since,
            xp_ko_count: self.xp_ko_count,
            xp_ko_bonus: self.xp_ko_bonus,
            normal_ko_count: self.normal_ko_count,
            proficiencies: self.proficiencies.values().cloned().collect(),
            skills: self.skills.values().cloned().collect(),
            guild: self.guild.clone(),
            ground: self.ground.values().cloned().collect(),
            messages: self.messages.clone(),
            broadcasts: self.broadcasts.clone(),
            warehouse: self.warehouse.clone(),
            nobility: self.nobility.clone(),
            inspected_equipment: self.inspected_equipment.clone(),
            revision: self.revision,
            appearance_revision: self.appearance_revision,
            character: self.character.clone()?,
            attributes: self.attributes.clone(),
            items: self.items.values().cloned().collect(),
            attribute_trailer: self.attribute_trailer.clone(),
        })
    }
    pub fn snapshot_since(&self, revision: Option<u64>) -> Option<Snapshot> {
        if revision == Some(self.revision) {
            None
        } else {
            self.snapshot()
        }
    }
    pub fn skill(&mut self, skill: crate::combat::Skill) -> Result<()> {
        if self.skills.len() >= 256 && !self.skills.contains_key(&skill.identity) {
            return Err("Too many learned skills".into());
        }
        if self.skills.get(&skill.identity) != Some(&skill) {
            self.skills.insert(skill.identity, skill);
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn proficiency(&mut self, p: crate::combat::Proficiency) -> Result<()> {
        if self.proficiencies.len() >= 128 && !self.proficiencies.contains_key(&p.identity) {
            return Err("Too many proficiencies".into());
        }
        if self.proficiencies.get(&p.identity) != Some(&p) {
            self.proficiencies.insert(p.identity, p);
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    /// Applies native `1104` (`CMsgFlushExp`) experience updates to existing
    /// weapon proficiencies (`action == 0`) or skills (`action == 1`).
    pub fn flush_exp(&mut self, flush: crate::combat::FlushExp) {
        let changed = match flush.action {
            0 => self
                .proficiencies
                .get_mut(&u32::from(flush.identity))
                .is_some_and(|p| {
                    if p.experience == flush.experience {
                        false
                    } else {
                        p.experience = flush.experience;
                        true
                    }
                }),
            1 => self.skills.get_mut(&flush.identity).is_some_and(|s| {
                if s.experience == flush.experience {
                    false
                } else {
                    s.experience = flush.experience;
                    true
                }
            }),
            _ => false,
        };
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn forget(&mut self, action: packet::Action) {
        if self
            .character
            .as_ref()
            .is_none_or(|c| c.identity != action.identity)
        {
            return;
        }
        let changed = match action.subtype {
            109 => u16::try_from(action.data)
                .ok()
                .is_some_and(|id| self.skills.remove(&id).is_some()),
            110 => self.proficiencies.remove(&action.data).is_some(),
            _ => false,
        };
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn combat(&mut self, p: &crate::combat::Interaction) {
        self.combat_at(p, std::time::Instant::now());
    }
    /// Native Conquer.exe 0x4be685 (kind 14, hero kills a creature) calls 0x4a8e8c,
    /// which moves the active-XP display anchor forward by 800 ms (status 0x40000) or
    /// 1000 ms (0x800000) and clamps it to the current time, so a kill refills the bar
    /// by that amount up to a full window. Presentation only: the server still owns
    /// the buff and its removal.
    fn combat_at(&mut self, p: &crate::combat::Interaction, now: std::time::Instant) {
        if p.kind == 14
            && self
                .character
                .as_ref()
                .is_some_and(|c| c.identity == p.actor)
            && ((400_001..500_000).contains(&p.target) || (500_001..600_000).contains(&p.target))
        {
            if self.status_flags() & 0x840000 != 0 {
                let server_ko = p.value >> 16;
                self.xp_ko_count = if server_ko > 0 {
                    server_ko.max(self.xp_ko_count.saturating_add(1))
                } else {
                    self.xp_ko_count.saturating_add(1)
                };
                self.revision = self.revision.wrapping_add(1);
                if let Some(start) = self.xp_active_started {
                    let extension = match self.status_flags() {
                        f if f & 0x40000 != 0 => 800,
                        f if f & 0x800000 != 0 => 1000,
                        _ => 0,
                    };
                    let moved = (start + std::time::Duration::from_millis(extension)).min(now);
                    if extension != 0 && moved != start {
                        self.xp_active_started = Some(moved);
                    }
                }
            } else {
                self.normal_ko_count = self.normal_ko_count.saturating_add(1);
                self.revision = self.revision.wrapping_add(1);
            }
        }
        if p.kind == 14
            && self
                .character
                .as_ref()
                .is_some_and(|c| c.identity == p.target)
        {
            self.attributes.insert(0, 0);
            if let Some(character) = &mut self.character {
                character.health = 0;
                character.raw[60..62].fill(0);
            }
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn nobility(&mut self, bytes: &[u8]) -> Result<()> {
        if let Some(n) = crate::battle_power::Nobility::decode(bytes)?
            && self
                .character
                .as_ref()
                .is_some_and(|c| c.identity == n.identity)
            && self.nobility.as_ref() != Some(&n)
        {
            self.nobility = Some(n);
            self.sync_nobility_icon();
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn begin_inspect_equipment(&mut self, target: u32, target_name: String) {
        self.inspected_equipment = Some(InspectedEquipment {
            target,
            target_name,
            items: Vec::new(),
        });
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn inspected_item(&mut self, item: packet::ItemInfo) {
        if item.mode != 4 || item.identity == 0 || item.kind == 0 {
            return;
        }
        let Some(panel) = &mut self.inspected_equipment else {
            return;
        };
        if let Some(existing) = panel
            .items
            .iter_mut()
            .find(|old| old.identity == item.identity)
        {
            if existing.raw == item.raw {
                return;
            }
            *existing = item;
        } else if panel.items.len() < 32 {
            panel.items.push(item);
        } else {
            return;
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn clear_inspected_equipment(&mut self) {
        if self.inspected_equipment.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn item(&mut self, item: packet::ItemInfo) -> Result<()> {
        if ![1, 3].contains(&item.mode) {
            return Ok(());
        }
        if item.identity == 0
            || item.kind == 0
            || self.items.len() >= 512 && !self.items.contains_key(&item.identity)
        {
            return Err("Invalid or excessive local inventory".into());
        }
        if self
            .items
            .get(&item.identity)
            .is_some_and(|old| old.raw == item.raw)
        {
            return Ok(());
        }
        let visible = |slot: u8| [1, 3, 4, 5, 9].contains(&slot);
        let appearance = self
            .items
            .get(&item.identity)
            .map_or(visible(item.slot), |old| {
                (visible(old.slot) || visible(item.slot))
                    && (old.kind, old.slot, old.color) != (item.kind, item.slot, item.color)
            });
        if item.slot != 0 {
            for old in self
                .items
                .values_mut()
                .filter(|old| old.identity != item.identity && old.slot == item.slot)
            {
                old.slot = 0;
                old.raw[18] = 0;
            }
        }
        self.items.insert(item.identity, item);
        self.revision = self.revision.wrapping_add(1);
        if appearance {
            self.appearance_revision = self.appearance_revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn receive(&mut self, bytes: &[u8]) -> Result<()> {
        let Batch {
            identity,
            updates,
            trailer,
        } = decode(bytes)?;
        if self
            .character
            .as_ref()
            .is_none_or(|c| c.identity != identity)
        {
            return Ok(());
        }
        // Validate a complete batch before changing any state.
        for (kind, value) in &updates {
            let limit = match kind {
                7 | 13 | 23 => u8::MAX as u64,
                27 => u16::MAX as u64,
                12 => u32::MAX as u64,
                _ => u64::MAX,
            };
            if *value > limit {
                return Err("Native appearance attribute outside field width".into());
            }
        }
        let additions = updates
            .iter()
            .filter(|(kind, _)| !self.attributes.contains_key(kind))
            .map(|(k, _)| *k)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        if self.attributes.len() + additions > 128 {
            return Err("Excessive distinct character attributes".into());
        }
        self.attribute_trailer = trailer;
        for (kind, value) in updates {
            if kind == 32 {
                // Native Conquer.exe 0x4e7f2c case 0x20: 0 starts Online Training,
                // repeated 3 increments points by 10, 5 removes the status.
                self.attributes.insert(32, value);
                match value {
                    0 => {
                        self.online_training_points = 0;
                        self.status_icons.insert(
                            32,
                            StatusIcon {
                                id: 32,
                                mode: 4,
                                seconds: 0,
                                received: std::time::Instant::now(),
                            },
                        );
                    }
                    3 => {
                        self.online_training_points =
                            self.online_training_points.saturating_add(10);
                        self.status_icons.entry(32).or_insert(StatusIcon {
                            id: 32,
                            mode: 4,
                            seconds: 0,
                            received: std::time::Instant::now(),
                        });
                    }
                    5 => {
                        self.status_icons.remove(&32);
                        self.online_training_points = 0;
                    }
                    _ => {}
                }
                self.revision = self.revision.wrapping_add(1);
                continue;
            }
            if self.attributes.get(&kind) == Some(&value) {
                continue;
            }
            if kind == 26 {
                let previous_flags = self.status_flags();
                if (previous_flags & 0x400) != (value & 0x400) {
                    self.appearance_revision = self.appearance_revision.wrapping_add(1);
                }
                let mask = 0x840000;
                let previous = previous_flags & mask;
                let current = value & mask;
                if current == 0 {
                    self.xp_active_started = None;
                    self.xp_active_since = None;
                    if self.xp_ko_count > 0 {
                        let old_normal = self.normal_ko_count;
                        let added = self.xp_ko_count;
                        self.normal_ko_count = old_normal.saturating_add(added);
                        self.xp_ko_bonus = Some((old_normal, added, std::time::Instant::now()));
                    }
                    self.xp_ko_count = 0;
                } else if previous != current {
                    let now = std::time::Instant::now();
                    self.xp_active_started = Some(now);
                    self.xp_active_since = Some(now);
                    if previous == 0 {
                        self.xp_ko_count = 0;
                        self.xp_ko_bonus = None;
                    }
                }
                let was_ready = self.attributes.get(&26).is_some_and(|old| old & 16 != 0);
                let ready = value & 16 != 0;
                if was_ready && !ready {
                    // Conquer.exe 0x4a9066 / 0x4a8d31: clearing 0x10 resets Progress42.
                    self.attributes.insert(28, 0);
                }
                if !ready || !was_ready {
                    self.xp_started = ready.then(std::time::Instant::now);
                    self.xp_clear_sent = false;
                }
            }
            self.attributes.insert(kind, value);
            self.track_status_icon(kind);
            self.revision = self.revision.wrapping_add(1);
            if [7, 12, 27].contains(&kind) {
                self.appearance_revision = self.appearance_revision.wrapping_add(1);
            }
            if kind == 13 {
                let known = self.character.as_ref().map_or(0, |c| c.level);
                // Only a rise above a known level counts; the first value is just state.
                if known != 0 && value > u64::from(known) && value <= u64::from(u8::MAX) {
                    self.level_up = true;
                }
            }
            let c = self.character.as_mut().expect("checked local character");
            match kind {
                0 => c.health = value.min(u16::MAX as u64) as u16,
                7 => c.profession = value as u8,
                12 => c.lookface = value as u32,
                13 => c.level = value as u8,
                27 => c.hair = value as u16,
                _ => {}
            }
            if [12, 13].contains(&kind) {
                self.sync_nobility_icon();
            }
        }
        Ok(())
    }
}
pub struct Batch {
    pub identity: u32,
    pub updates: Vec<(u32, u64)>,
    pub trailer: Vec<u8>,
}
pub fn decode(bytes: &[u8]) -> Result<Batch> {
    packet::sized(bytes, 1017, 24)?;
    let count = packet::dword(bytes, 8)? as usize;
    if !(1..=84).contains(&count) || ![12 + 12 * count, 24 + 12 * count].contains(&bytes.len()) {
        return Err(format!(
            "Invalid native attribute batch length ({} bytes, {count} entries)",
            bytes.len()
        )
        .into());
    }
    let mut updates = Vec::with_capacity(count);
    for index in 0..count {
        let offset = 12 + 12 * index;
        updates.push((
            packet::dword(bytes, offset)?,
            u64::from_le_bytes(bytes[offset + 4..offset + 12].try_into()?),
        ));
    }
    Ok(Batch {
        identity: packet::dword(bytes, 4)?,
        updates,
        trailer: bytes[12 + 12 * count..].to_vec(),
    })
}
#[cfg(test)]
#[path = "tests/state.rs"]
mod tests;
