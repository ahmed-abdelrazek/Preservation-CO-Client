//! Native MsgPlayer (1014), shared by players and creatures. No renderer state.
use crate::{Result, packet};
use std::{collections::BTreeMap, time::Instant};

/// Native transform ID encoded in `lookface / 10_000_000` (`MsgServer` 0x416dd7, `Conquer.exe` 0x4e7f2c).
pub const fn transform_id(lookface: u32) -> u32 {
    lookface / 10_000_000
}

/// True when the server carries Ghost status (`0x400`) or a native ghost transform (`98`/`99`).
pub const fn is_ghost(lookface: u32, flags: u64) -> bool {
    flags & 0x400 != 0 || matches!(lookface / 10_000_000, 98 | 99)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spawn {
    pub identity: u32,
    pub lookface: u32,
    pub flags: u64,
    pub guild: u32,
    pub rank: u8,
    pub equipment: [u32; 5], // garment, head, armor, main, off
    pub colors: [u16; 3],    // head, armor, off
    pub position: [u16; 2],
    pub hair: u16,
    pub facing: u8,
    pub action: u8,
    pub health: u32,
    pub level: u16,
    pub names: Vec<String>,
    pub raw: Vec<u8>,
}
impl Spawn {
    pub fn is_pet(&self) -> bool {
        (700_001..=799_999).contains(&self.identity)
    }
    // Conquer 0x4a734e, English StrRes 100028. Summons use owner rules.
    pub fn guard_click_blocked(&self, mode: u8, ctrl: bool) -> bool {
        !self.human() && !self.is_pet() && self.name().contains("Guard") && (mode != 0 || !ctrl)
    }

    // MsgServer 0x477dad sends 2035 to the summoner. Other viewers get 1014.
    pub(crate) fn local_pet(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 2035, 36)?;
        let identity = packet::dword(bytes, 4)?;
        if bytes.len() != 36 || !(700_001..=799_999).contains(&identity) {
            return Err("Invalid summoned pet packet".into());
        }
        let field = &bytes[20..36];
        let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
        let name = packet::decode_text(&field[..end], encoding)?;
        Ok(Self {
            identity,
            lookface: packet::dword(bytes, 8)?,
            position: [packet::word(bytes, 16)?, packet::word(bytes, 18)?],
            names: vec![name],
            raw: bytes.to_vec(),
            flags: 0,
            guild: 0,
            rank: 0,
            equipment: [0; 5],
            colors: [0; 3],
            hair: 0,
            facing: 0,
            action: 100,
            health: 0,
            level: 0,
        })
    }
    pub(crate) fn equipment_changed_from(&self, previous: &Self) -> bool {
        self.human()
            && self.identity == previous.identity
            && self.name() == previous.name()
            && (self.equipment != previous.equipment || self.colors != previous.colors)
    }
    pub fn human(&self) -> bool {
        self.identity >= 1_000_000 || (100_000 < self.identity && self.identity < 200_000)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, crate::profile::TextEncoding::Gbk)
    }
    pub fn decode_with(bytes: &[u8], encoding: crate::profile::TextEncoding) -> Result<Self> {
        packet::sized(bytes, 1014, 92)?;
        let count = usize::from(bytes[90]);
        if count > 4 {
            return Err("Excessive actor names".into());
        }
        let mut offset = 91;
        let mut names = Vec::new();
        for _ in 0..count {
            let length = usize::from(*bytes.get(offset).ok_or("Missing actor name length")?);
            offset += 1;
            let name = bytes
                .get(offset..offset + length)
                .ok_or("Truncated actor name")?;
            if name.contains(&0) {
                return Err("Invalid actor name".into());
            }
            names.push(packet::decode_text(name, encoding)?);
            offset += length;
        }
        // Native constructor allocates one byte beyond the packed-name table.
        if offset + 1 != bytes.len() {
            return Err("Unexpected actor spawn trailer".into());
        }
        let identity = packet::dword(bytes, 4)?;
        if identity == 0 {
            return Err("Invalid actor identity".into());
        }
        let guild = packet::dword(bytes, 20)?;
        Ok(Self {
            identity,
            lookface: packet::dword(bytes, 8)?,
            flags: u64::from_le_bytes(bytes[12..20].try_into()?),
            guild: guild & 0x00ff_ffff,
            rank: (guild >> 24) as u8,
            equipment: [24, 28, 32, 36, 40]
                .map(|o| packet::dword(bytes, o).expect("checked spawn prefix")),
            colors: [84, 86, 88].map(|o| packet::word(bytes, o).expect("checked spawn prefix")),
            position: [packet::word(bytes, 52)?, packet::word(bytes, 54)?],
            hair: packet::word(bytes, 56)?,
            facing: bytes[58] % 8,
            action: bytes[59],
            health: if identity < 1_000_000 {
                u32::from(packet::word(bytes, 48)?)
            } else {
                packet::dword(bytes, 48)?
            },
            level: packet::word(bytes, if identity < 1_000_000 { 50 } else { 62 })?,
            names,
            raw: bytes.to_vec(),
        })
    }
    // Conquer 0x4ea441 passes wire +68 to the role's peerage setter.
    pub fn noble_rank(&self) -> u32 {
        if self.identity < 1_000_000 {
            return 0;
        }
        packet::dword(&self.raw, 68)
            .ok()
            .filter(|r| crate::nobility::RANKS.contains(r))
            .unwrap_or(0)
    }
    pub fn name(&self) -> &str {
        self.names.first().map_or("", String::as_str)
    }
    pub const fn is_ghost(&self) -> bool {
        is_ghost(self.lookface, self.flags)
    }
}

pub use crate::enums::actors::Motion;
#[derive(Clone, Debug)]
pub struct Actor {
    pub local_pet: bool,
    pub team_leader: u32,
    pub team_size: u32,
    pub hawk: String,
    pub nobility: u32,
    pub spawn: Spawn,
    pub position: [u16; 2],
    pub from: [u16; 2],
    pub facing: u16,
    pub motion: Motion,
    pub changed: Instant,
    /// Last observed swing in this life. Steps can overwrite `changed`.
    pub last_swing: Option<Instant>,
    pub swing: crate::combat::Swing,
    /// First observation during the current uninterrupted visibility interval.
    pub visible_since: Instant,
    // Movement overwrites changed, but delayed hits can outlive a revival.
    revived_at: Option<Instant>,
    pub fade_started: Option<Instant>,
    pub sequence: u64,
    // Actual (clamped) HP changes keyed to the bounded combat history.
    spell_changes: std::collections::VecDeque<((u64, Instant), i64)>,
    pub max_health: u32,
    pub attributes: BTreeMap<u32, u64>,
    pub attribute_trailer: Vec<u8>,
}
impl Actor {
    pub(crate) fn interrupt_sit(&mut self, now: Instant) {
        if !self.is_ghost()
            && self.spawn.flags & 0x20 == 0
            && let Motion::Social(data) = self.motion
            && data & 0xffff == crate::social::Social::Sit.id()
        {
            self.motion = Motion::Idle;
            self.changed = now;
            self.sequence = self.sequence.wrapping_add(1);
        }
    }
    // The owner of another player's pet isn't sent in 1014. MsgServer
    // 0x425a8e checks that owner's team membership when settling the attack.
    pub fn creature_attack_permitted(&self, mode: u8) -> bool {
        !self.local_pet
            && !self.spawn.guard_click_blocked(mode, true)
            && (!self.spawn.is_pet()
                || match mode {
                    0 | 2 => true,
                    3 => self.spawn.flags & 0xc001 != 0,
                    _ => false,
                })
    }
    /// MsgPlayer byte 60 initializes the count. MsgUserAttrib 23 supersedes it.
    pub fn second_rebirth(&self) -> bool {
        self.spawn.human()
            && self
                .attributes
                .get(&23)
                .copied()
                .or_else(|| self.spawn.raw.get(60).copied().map(u64::from))
                == Some(2)
    }
    pub const fn is_ghost(&self) -> bool {
        self.spawn.is_ghost()
    }
    pub fn new(spawn: Spawn, now: Instant) -> Self {
        Self {
            local_pet: false,
            team_leader: 0,
            team_size: 0,
            hawk: String::new(),
            nobility: spawn.noble_rank(),
            position: spawn.position,
            from: spawn.position,
            facing: u16::from(spawn.facing),
            motion: if spawn.is_ghost() {
                Motion::Idle
            } else if spawn.flags & 0x20 != 0 {
                Motion::Dead
            } else if spawn.action == 100 {
                Motion::Idle
            } else {
                Motion::Social(u32::from(spawn.action))
            },
            changed: now,
            last_swing: None,
            swing: Default::default(),
            visible_since: now,
            revived_at: None,
            fade_started: (spawn.flags & 0x800 != 0).then_some(now),
            sequence: 0,
            spell_changes: Default::default(),
            max_health: spawn.health,
            attributes: BTreeMap::new(),
            attribute_trailer: Vec::new(),
            spawn,
        }
    }
    pub(crate) fn refresh_presentation(&mut self, previous: &Self) {
        self.visible_since = previous.visible_since;
        if self.spawn.identity == previous.spawn.identity
            && self.motion != Motion::Dead
            && previous.motion != Motion::Dead
            && !self.is_ghost()
            && !previous.is_ghost()
        {
            self.last_swing = previous.last_swing;
            self.swing = previous.swing;
        }
        if self.spawn.identity >= 1_000_000
            && self.spawn.identity == previous.spawn.identity
            && self.motion != Motion::Dead
            && !self.is_ghost()
        {
            self.revived_at = if previous.motion == Motion::Dead || previous.is_ghost() {
                Some(self.changed)
            } else {
                previous.revived_at
            };
        }
        if self.spawn.lookface != previous.spawn.lookface
            || self.spawn.level != previous.spawn.level
        {
            if self.spawn.human() {
                self.max_health = self.max_health.max(previous.max_health);
            }
            return;
        }
        self.max_health = self.max_health.max(previous.max_health);
        // Refreshing a visible role is not another death or fade onset.
        if self.fade_started.is_some() && previous.fade_started.is_some() {
            self.fade_started = previous.fade_started;
        }
        if self.motion == Motion::Dead && previous.motion == Motion::Dead {
            self.changed = previous.changed;
            self.sequence = previous.sequence;
        }
    }
    // A repeated 1014 can match the old spawn bytes after intervening 1005
    // movement or 1105 damage. Compare the live creature as well.
    pub(crate) fn matches_spawn(&self, spawn: &Spawn) -> bool {
        self.spawn == *spawn
            && (spawn.human()
                || self.position == spawn.position
                    && self
                        .attributes
                        .get(&0)
                        .is_none_or(|&hp| hp == u64::from(spawn.health))
                    && self.spell_changes.is_empty())
    }
    pub(crate) fn reset_spell_changes(&mut self) {
        self.spell_changes.clear();
    }
    pub(crate) fn apply_spell_health(&mut self, key: (u64, Instant), value: u32, heal: bool) {
        // A 1105 heal reports spell power, not the resulting HP. A player
        // with no observed health must not acquire a bar from that value.
        if heal && self.spawn.identity >= 1_000_000 && self.max_health == 0 {
            return;
        }
        let hp = self
            .attributes
            .get(&0)
            .copied()
            .unwrap_or(u64::from(self.spawn.health));
        let next = if heal {
            let sum = hp.saturating_add(u64::from(value));
            if self.max_health > 0 {
                sum.min(u64::from(self.max_health))
            } else {
                sum
            }
        } else {
            hp.saturating_sub(u64::from(value))
        };
        self.attributes.insert(0, next);
        if next != hp
            && let Ok(delta) = i64::try_from(i128::from(hp) - i128::from(next))
        {
            if self.spell_changes.len() >= 64 {
                self.spell_changes.pop_front();
            }
            self.spell_changes.push_back((key, delta));
        }
    }
    pub fn displayed_health(&self, pending: impl Fn((u64, Instant)) -> bool) -> u64 {
        if self.motion == Motion::Dead || self.is_ghost() {
            return 0;
        }
        let hp = self
            .attributes
            .get(&0)
            .copied()
            .unwrap_or(u64::from(self.spawn.health));
        let delta = self
            .spell_changes
            .iter()
            .filter(|(key, _)| pending(*key))
            .map(|(_, v)| i128::from(*v))
            .sum::<i128>();
        let shown = (i128::from(hp) + delta).clamp(0, i128::from(u64::MAX)) as u64;
        if self.max_health > 0 {
            shown.min(hp.max(u64::from(self.max_health)))
        } else {
            shown
        }
    }

    /// Conquer 0x4b7305 starts the visual fade on status mask 0x800;
    /// 0x4a42e3 reduces mesh alpha by 0.00026666667 per millisecond.
    pub fn opacity(&self, now: Instant) -> f32 {
        self.fade_started.map_or(1., |start| {
            (1. - now.saturating_duration_since(start).as_secs_f32() / 3.75).clamp(0., 1.)
        })
    }
    pub fn status_flags(&mut self, flags: u64, now: Instant) {
        self.update_form(flags, self.spawn.lookface, now);
    }
    pub fn can_react(&self, received: Instant) -> bool {
        self.motion != Motion::Dead
            && !self.is_ghost()
            && self.revived_at.is_none_or(|at| received > at)
    }
    pub(crate) fn update_form(&mut self, flags: u64, lookface: u32, now: Instant) {
        let was_dead = self.spawn.flags & 0x20 != 0;
        let was_ghost = self.is_ghost();
        self.spawn.lookface = lookface;
        self.spawn.flags = flags;
        if was_dead != (flags & 0x20 != 0) || was_ghost != self.is_ghost() {
            self.last_swing = None;
            self.reset_spell_changes();
        }
        if !self.is_ghost()
            && flags & 0x20 == 0
            && (was_ghost || was_dead && self.motion == Motion::Dead)
        {
            self.motion = Motion::Revive;
            self.revived_at = Some(now);
            self.fade_started = None;
            self.changed = now;
            self.sequence = self.sequence.wrapping_add(1);
        }
        if flags & 0x800 != 0 {
            self.fade_started.get_or_insert(now);
        }
        if self.is_ghost() {
            if self.motion == Motion::Dead {
                self.motion = Motion::Idle;
                self.changed = now;
                self.sequence = self.sequence.wrapping_add(1);
            }
        } else if flags & 0x20 != 0 && self.motion != Motion::Dead {
            self.motion = Motion::Dead;
            self.changed = now;
            self.sequence = self.sequence.wrapping_add(1);
        }
    }
    pub fn walk(&mut self, bytes: &[u8], now: Instant) -> Result<()> {
        packet::sized(bytes, 1005, 12)?;
        if bytes.len() != 12 {
            return Err("Unexpected native walk size".into());
        }
        if self.motion == Motion::Dead && !self.is_ghost() {
            return Ok(());
        }
        let facing = bytes[8] % 8;
        let delta = crate::movement::DIRECTIONS[usize::from(facing)];
        let next = [
            i32::from(self.position[0]) + delta[0],
            i32::from(self.position[1]) + delta[1],
        ];
        // A step off the coordinate grid means our tracked position drifted;
        // ignore it and wait for the next spawn/jump instead of ending the
        // whole session over a cosmetic movement packet.
        let (Ok(x), Ok(y)) = (u16::try_from(next[0]), u16::try_from(next[1])) else {
            return Ok(());
        };
        let position = [x, y];
        self.from = self.position;
        self.position = position;
        self.facing = u16::from(facing);
        self.motion = Motion::Walk(bytes[9] != 0);
        self.changed = now;
        self.sequence = self.sequence.wrapping_add(1);
        Ok(())
    }
    pub fn action(&mut self, action: packet::Action, now: Instant) {
        if self.motion == Motion::Dead && !self.is_ghost() && !matches!(action.subtype, 74 | 108) {
            return;
        }
        match action.subtype {
            79 => {
                if action.facing <= 7 {
                    self.facing = action.facing;
                }
                // Facing alone must not replay the one-shot revival clip.
                if matches!(self.motion, Motion::Social(_) | Motion::Revive) {
                    return;
                }
            }
            81 => self.motion = Motion::Social(action.data),
            133 => {
                self.from = self.position;
                self.position = [action.data as u16, (action.data >> 16) as u16];
                self.facing = action.facing % 8;
                self.motion = Motion::Jump;
            }
            74 | 108 => {
                self.position = [action.x, action.y];
                self.from = self.position;
                if self.motion == Motion::Dead {
                    return;
                }
                self.motion = Motion::Idle;
            }
            _ => return,
        }
        self.changed = now;
        self.sequence = self.sequence.wrapping_add(1);
    }
}

#[cfg(test)]
#[path = "tests/actors.rs"]
pub(crate) mod tests;
