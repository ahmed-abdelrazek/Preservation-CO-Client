use super::*;
impl State {
    pub fn initialize(&mut self, character: packet::UserInfo) -> Result<()> {
        self.level_up = false;
        self.xp_started = None;
        self.xp_active_started = None;
        self.xp_active_since = None;
        self.xp_clear_sent = false;
        self.xp_ko_count = 0;
        self.xp_ko_bonus = None;
        self.normal_ko_count = 0;
        self.status_icons.clear();
        self.training = Default::default();
        self.online_training_points = 0;
        self.system_notices.clear();
        self.gm_notice = None;
        self.system_notice_sequence = 0;
        self.proficiencies.clear();
        self.skills.clear();
        self.guild = None;
        self.guild_queries.clear();
        self.ground.clear();
        self.drops.clear();
        self.cues.clear();
        self.messages.clear();
        self.sent_chat.clear();
        self.broadcasts.clear();
        self.message_sequence = 0;
        self.warehouse = None;
        self.nobility = None;
        self.unlocking.clear();
        self.inspected_equipment = None;
        self.dead_since = None;
        self.ghost_sent = false;
        self.pending_form_cast = None;
        self.sent_form_cast = None;
        self.form_observed = None;
        self.form_cast = None;
        self.revive_started = None;
        self.weather = None;
        self.social.clear();
        self.scores_updated = None;
        self.team.clear();
        self.trade.clear();
        self.booth.clear();
        self.pk_mode = None;
        self.whispers.clear();
        self.board = Default::default();
        self.queue.clear();
        self.broadcast_rank = None;
        self.pending_prompt = None;
        self.open_dialog = None;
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
    pub(super) fn sync_nobility_icon(&mut self) {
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
    pub(crate) fn pk_mode(&self) -> u8 {
        self.pk_mode.unwrap_or(3)
    }
    pub fn set_pk_mode(&mut self, mode: u8) {
        if mode <= 3 && self.pk_mode != Some(mode) {
            self.pk_mode = Some(mode);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn set_open_dialog(&mut self, dialog: OpenDialog) {
        self.open_dialog = Some(dialog);
    }
    pub fn take_open_dialog(&mut self) -> Option<OpenDialog> {
        self.open_dialog.take()
    }
    pub(super) fn track_status_icon(&mut self, kind: u32) {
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
            gm_notice: self.gm_notice.clone(),
            xp_started: self.xp_started,
            xp_active_started: self.xp_active_started,
            xp_active_since: self.xp_active_since,
            xp_ko_count: self.xp_ko_count,
            xp_ko_bonus: self.xp_ko_bonus,
            normal_ko_count: self.normal_ko_count,
            form_cast: self.form_cast,
            form_observed: self.form_observed,
            revive_started: self.revive_started,
            proficiencies: self.proficiencies.values().cloned().collect(),
            skills: self.skills.values().cloned().collect(),
            guild: self.guild.clone(),
            ground: self.ground.values().cloned().collect(),
            drops: self.drops.iter().cloned().collect(),
            cues: self.cues.iter().copied().collect(),
            messages: self.messages.clone(),
            broadcasts: self.broadcasts.clone(),
            warehouse: self.warehouse.clone(),
            nobility: self.nobility.clone(),
            unlocking: self.unlocking.clone(),
            inspected_equipment: self.inspected_equipment.clone(),
            weather: self.weather,
            weather_packets: self.weather_packets,
            social: self.social.clone(),
            team: self.team.clone(),
            trade: self.trade.clone(),
            booth: self.booth.clone(),
            pk_mode: self.pk_mode(),
            whispers: self.whispers.clone(),
            board: self.board.clone(),
            queue: self.queue.clone(),
            broadcast_rank: self.broadcast_rank,
            blacklist: self.blacklist.clone(),
            pending_prompt: self.pending_prompt.clone(),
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
}
