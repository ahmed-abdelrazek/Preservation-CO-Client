//! Coalesced, server-owned local character values. Unknown native attributes survive.
use crate::{Result, packet};
use std::collections::BTreeMap;

/// Native level-up presentation (client 0x4a8902): StrRes 100035 on the system channel,
/// role effect "LevelUp" and "sound/levelup.wav".
pub const LEVEL_UP_MESSAGE: &str = "Congratulations! You've leveled up!";
pub const LEVEL_UP_EFFECT: &str = "LevelUp";
pub const LEVEL_UP_SOUND: &str = "sound/levelup.wav";
const DROP_CAPACITY: usize = 64;
const CUE_CAPACITY: usize = 8;

/// A server reply that the original client answers with a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceCue {
    /// `1009/28`: an owned item was enchanted with a gem.
    Enchanted,
    /// `1009/26`: three fireworks.
    Fireworks,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub sender_lookface: u32,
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
    pub personal: bool,
    pub color: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GmNotice {
    pub id: u64,
    pub sender: String,
    pub recipient: String,
    pub text: String,
    pub created: std::time::Instant,
    pub flash: bool,
    pub personal: bool,
    pub color: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectedEquipment {
    pub target: u32,
    pub target_name: String,
    pub items: Vec<packet::ItemInfo>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenDialog {
    Propose,
    Enchant,
    Fuse,
    Compose,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingPrompt {
    Guild { id: u32, name: String, invite: bool },
    Proposal { id: u32, name: String },
    Mentor { id: u32, name: String, action: u8 },
    FriendRequest { id: u32, name: String },
    PartnerRequest { id: u32, name: String },
    TeamInvite { id: u32, name: String },
    TeamApply { id: u32, name: String },
    TradeRequest { id: u32, name: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhisperThread {
    /// Last nonzero appearance received from this peer, independent of history eviction.
    pub lookface: u32,
    pub peer: String,
    pub messages: Vec<ChatMessage>,
    pub unread: u32,
}

#[derive(Clone)]
pub struct Snapshot {
    pub status_icons: Vec<StatusIcon>,
    pub online_training_points: u32,
    pub system_notices: Vec<SystemNotice>,
    pub gm_notice: Option<GmNotice>,
    /// Presentation clock only; expiry never changes received status flags.
    pub xp_active_started: Option<std::time::Instant>,
    /// When the active XP status began (native +0xfe4); unlike the display anchor above
    /// it never moves on kills. Only the extra-time blocks count from it.
    pub xp_active_since: Option<std::time::Instant>,
    pub xp_started: Option<std::time::Instant>,
    pub xp_ko_count: u32,
    pub xp_ko_bonus: Option<(u32, u32, std::time::Instant)>,
    pub normal_ko_count: u32,
    /// Confirmed local transformation skill, level and display start.
    pub form_cast: Option<(u16, u16, std::time::Instant)>,
    pub form_observed: Option<std::time::Instant>,
    pub revive_started: Option<std::time::Instant>,
    pub proficiencies: Vec<crate::combat::Proficiency>,
    pub skills: Vec<crate::combat::Skill>,
    pub guild: Option<crate::guild::Guild>,
    pub ground: Vec<crate::ground::Item>,
    /// Newly appeared floor items, oldest first, for one-shot drop cues.
    pub drops: Vec<(u64, std::time::Instant, crate::ground::Item)>,
    /// Recent server replies with a sound, oldest first.
    pub cues: Vec<(u64, std::time::Instant, ServiceCue)>,
    pub messages: Vec<ChatMessage>,
    pub broadcasts: Vec<ChatMessage>,
    pub warehouse: Option<crate::warehouse::Warehouse>,
    pub nobility: Option<crate::battle_power::Nobility>,
    pub unlocking: BTreeMap<u32, u32>,
    pub inspected_equipment: Option<InspectedEquipment>,
    pub weather: Option<packet::Weather>,
    /// Counts `1016` packets, so a repeat of the same one is still seen.
    pub weather_packets: u32,
    pub social: crate::friends::SocialLists,
    pub team: crate::team::TeamState,
    pub trade: crate::trade::TradeState,
    pub booth: crate::booth::BoothState,
    pub pk_mode: u8,
    pub board: crate::communication::Board,
    pub queue: Vec<crate::communication::QueuedBroadcast>,
    pub broadcast_rank: Option<(u64, u32)>,
    pub whispers: Vec<WhisperThread>,
    pub blacklist: Vec<String>,
    pub pending_prompt: Option<PendingPrompt>,
    pub revision: u64,
    pub appearance_revision: u64,
    pub character: packet::UserInfo,
    pub attributes: BTreeMap<u32, u64>,
    pub items: Vec<packet::ItemInfo>,
    pub attribute_trailer: Vec<u8>,
}
impl Snapshot {
    pub const REVIVE_DELAY: std::time::Duration = std::time::Duration::from_secs(20);

    pub fn revive_controls_visible(&self) -> bool {
        self.attributes.get(&26).is_some_and(|f| f & 0x400 != 0)
    }

    /// A ghost appearance alone does not start the revival clock.
    pub fn revive_ready_at(&self, now: std::time::Instant) -> bool {
        self.revive_controls_visible()
            && self
                .revive_started
                .is_some_and(|start| now.saturating_duration_since(start) >= Self::REVIVE_DELAY)
    }

    pub(crate) fn can_revive(&self, identity: u32, here: bool, now: std::time::Instant) -> bool {
        self.character.identity == identity
            && self.revive_ready_at(now)
            && (!here || self.has_heaven_blessing())
    }

    /// Appearance and status can arrive in separate 1017 batches.
    pub fn is_ghost(&self) -> bool {
        crate::actors::is_ghost(
            self.character.lookface,
            self.attributes.get(&26).copied().unwrap_or(0),
        )
    }

    pub fn active_form(&self) -> Option<u32> {
        let form = crate::actors::transform_id(self.character.lookface);
        (form != 0
            && !self.is_ghost()
            && self
                .attributes
                .get(&26)
                .is_none_or(|flags| flags & 0x20 == 0))
        .then_some(form)
    }

    /// Conquer 0x4aa500 gates the control independently of the displayed duration.
    pub fn restorable_form_at(&self, now: std::time::Instant) -> Option<u32> {
        let form = self.active_form()?;
        if let Some(start) = self.form_cast.map(|c| c.2).or(self.form_observed)
            && now.saturating_duration_since(start).as_secs() < 30
        {
            return None;
        }
        Some(form)
    }

    pub fn xp_ready(&self) -> bool {
        self.attributes
            .get(&26)
            .is_some_and(|flags| flags & 16 != 0)
            && self
                .xp_started
                .is_some_and(|start| start.elapsed() < std::time::Duration::from_secs(20))
    }

    /// Native `MsgServer.exe 0x453ee2` / `0x4540c6`: active when status bit
    /// `0x1000_0000` (`1 << 28`) or `1 << 33` is set, or Heaven Blessing attribute `18 > 0`.
    pub fn has_heaven_blessing(&self) -> bool {
        let flags = self.attributes.get(&26).copied().unwrap_or(0);
        flags & ((1_u64 << 28) | (1_u64 << 33)) != 0
            || self.attributes.get(&18).copied().unwrap_or(0) > 0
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
    pub(crate) encoding: crate::profile::TextEncoding,
    pub(crate) training: crate::session::training::Training,
    scores_updated: Option<std::time::Instant>,
    team_scan: Option<std::time::Instant>,
    team_requests: BTreeMap<(u32, u32), std::time::Instant>,
    status_icons: BTreeMap<u32, StatusIcon>,
    online_training_points: u32,
    system_notices: Vec<SystemNotice>,
    gm_notice: Option<GmNotice>,
    system_notice_sequence: u64,
    xp_active_started: Option<std::time::Instant>,
    xp_active_since: Option<std::time::Instant>,
    xp_started: Option<std::time::Instant>,
    xp_clear_sent: bool,
    xp_ko_count: u32,
    xp_ko_bonus: Option<(u32, u32, std::time::Instant)>,
    normal_ko_count: u32,
    dead_since: Option<std::time::Instant>,
    ghost_sent: bool,
    pending_form_cast: Option<(u16, u16, std::time::Instant)>,
    pub(crate) sent_form_cast: Option<(u16, u16, std::time::Instant)>,
    form_observed: Option<std::time::Instant>,
    pub(crate) form_skills: std::collections::HashSet<(u16, u16)>,
    form_cast: Option<(u16, u16, std::time::Instant)>,
    revive_started: Option<std::time::Instant>,
    open_dialog: Option<OpenDialog>,
    proficiencies: BTreeMap<u32, crate::combat::Proficiency>,
    skills: BTreeMap<u16, crate::combat::Skill>,
    guild: Option<crate::guild::Guild>,
    guild_queries: std::collections::BTreeSet<u32>,
    ground: BTreeMap<u32, crate::ground::Item>,
    drops: std::collections::VecDeque<(u64, std::time::Instant, crate::ground::Item)>,
    drop_sequence: u64,
    cues: std::collections::VecDeque<(u64, std::time::Instant, ServiceCue)>,
    cue_sequence: u64,
    messages: Vec<ChatMessage>,
    broadcasts: Vec<ChatMessage>,
    message_sequence: u64,
    sent_chat: Vec<(std::time::Instant, ChatMessage)>,
    warehouse: Option<crate::warehouse::Warehouse>,
    nobility: Option<crate::battle_power::Nobility>,
    unlocking: BTreeMap<u32, u32>,
    inspected_equipment: Option<InspectedEquipment>,
    pub weather: Option<packet::Weather>,
    /// Counts `1016` packets, so a repeat of the same one is still seen.
    pub weather_packets: u32,
    social: crate::friends::SocialLists,
    team: crate::team::TeamState,
    pub trade: crate::trade::TradeState,
    pub booth: crate::booth::BoothState,
    pk_mode: Option<u8>,
    board: crate::communication::Board,
    queue: Vec<crate::communication::QueuedBroadcast>,
    broadcast_rank: Option<(u64, u32)>,
    whispers: Vec<WhisperThread>,
    blacklist: Vec<String>,
    pending_prompt: Option<PendingPrompt>,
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
    pub(crate) fn life(&self) -> crate::movement::Life {
        crate::movement::Life::received(
            self.character.as_ref().map_or(0, |c| c.lookface),
            self.status_flags(),
        )
    }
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
    /// Native `Conquer.exe 0x4a8546`: 3,000 ms after entering dead status (`0x20`)
    /// without ghost (`0x400`), sends `1010` subtype `137` (`0x89` `actionGhost`).
    pub fn due_ghost_request(&mut self, now: std::time::Instant) -> Option<packet::Action> {
        let flags = self.status_flags();
        let character = self.character.as_ref()?;
        if flags & 0x20 == 0
            || crate::actors::is_ghost(character.lookface, flags)
            || self.ghost_sent
        {
            return None;
        }
        let dead_since = self.dead_since?;
        if now.saturating_duration_since(dead_since) < std::time::Duration::from_millis(3000) {
            return None;
        }
        let identity = character.identity;
        self.ghost_sent = true;
        Some(packet::Action {
            timestamp: 0,
            identity,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 137,
        })
    }
    /// Updates guild membership from `1106` and returns `Some(guild_id)` when the
    /// guild name is still unknown so the worker can query `1107` action `6` (`Conquer.exe 0x4c9da6`).
    pub fn guild(&mut self, mut guild: crate::guild::Guild) -> Option<u32> {
        if guild.identity == 0 {
            if self.guild.take().is_some() {
                self.revision = self.revision.wrapping_add(1);
            }
            return None;
        }
        if let Some(prev) = self.guild.as_ref().filter(|g| g.identity == guild.identity) {
            guild.bulletin.clone_from(&prev.bulletin);
            guild.members.clone_from(&prev.members);
            guild.allies.clone_from(&prev.allies);
            guild.enemies.clone_from(&prev.enemies);
            guild.ally_ids.clone_from(&prev.ally_ids);
            guild.enemy_ids.clone_from(&prev.enemy_ids);
            guild.cursor = prev.cursor;
        }
        if guild.name.is_none() {
            guild.name = self
                .social
                .guild_names
                .get(&guild.identity)
                .cloned()
                .or_else(|| {
                    self.guild
                        .as_ref()
                        .filter(|previous| previous.identity == guild.identity)
                        .and_then(|previous| previous.name.clone())
                });
        }
        // Spawns, friend profiles and membership may all precede the same
        // 1015 reply. Keep a slot for the hero even at the peer query cap.
        let id = guild.identity;
        let joining = self.guild.as_ref().is_none_or(|g| g.identity != id);
        let query = (guild.name.is_none()
            && !self.guild_queries.contains(&id)
            && (self.request_guild_name(id) || joining))
            .then_some(id);
        if self.guild.as_ref() != Some(&guild) {
            self.guild = Some(guild);
            self.revision = self.revision.wrapping_add(1);
        }
        query
    }
    /// Caches a server-supplied guild name (`1015` subtype `3`/`21`/`22`,
    /// `MsgServer.exe 0x481491 -> 0x47620d`) and updates the active hero guild.
    pub fn guild_name(&mut self, guild_id: u32, name: String) {
        if guild_id == 0 || name.is_empty() {
            return;
        }
        if (self.social.guild_names.len() < 256 || self.social.guild_names.contains_key(&guild_id))
            && self.social.guild_names.get(&guild_id) != Some(&name)
        {
            self.social.guild_names.insert(guild_id, name.clone());
            if self
                .guild
                .as_ref()
                .is_some_and(|g| g.ally_ids.contains(&guild_id) || g.enemy_ids.contains(&guild_id))
            {
                self.refresh_guild_relations();
            }
            self.revision = self.revision.wrapping_add(1);
        }
        if let Some(guild) = &mut self.guild
            && guild.identity == guild_id
            && guild.name.as_deref() != Some(name.as_str())
        {
            guild.name = Some(name);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn request_guild_name(&mut self, id: u32) -> bool {
        id != 0
            && !self.social.guild_names.contains_key(&id)
            && self.guild_queries.len() < 256
            && self.guild_queries.insert(id)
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
                if !self.ground.contains_key(&item.identity) {
                    if self.drops.len() >= DROP_CAPACITY {
                        self.drops.pop_front();
                    }
                    self.drop_sequence += 1;
                    self.drops.push_back((
                        self.drop_sequence,
                        std::time::Instant::now(),
                        item.clone(),
                    ));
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

mod attributes;
mod character;
mod chat;
mod combat_updates;
mod equipment;
pub mod mentor;
mod social;
mod storage;
#[cfg(test)]
#[path = "tests/state.rs"]
mod tests;
