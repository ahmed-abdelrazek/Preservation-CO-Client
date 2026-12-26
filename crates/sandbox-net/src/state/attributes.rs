use super::*;
impl State {
    pub(crate) fn observe_spell(&mut self, spell: &crate::combat::SpellEffect) {
        if self
            .character
            .as_ref()
            .is_some_and(|c| c.identity == spell.actor)
        {
            let cast = (spell.skill, spell.level, std::time::Instant::now());
            // Cyclone can be renewed without a status edge. Only a confirmed
            // self-cast refreshes the HUD clocks. Server flags still own expiry.
            if spell.skill == 1110
                && self.status_flags() & 0x800000 != 0
                && spell.targets.iter().any(|t| t.0 == spell.actor)
            {
                self.xp_active_started = Some(cast.2);
                self.xp_active_since = Some(cast.2);
                self.revision = self.revision.wrapping_add(1);
            }
            // Only sort 19 starts the native clock. A passive proc must not
            // displace a pending cast between its write and the look update.
            if !self.form_skills.contains(&(spell.skill, spell.level)) {
                return;
            }
            if self
                .character
                .as_ref()
                .is_some_and(|c| !matches!(crate::actors::transform_id(c.lookface), 0 | 98 | 99))
            {
                self.form_cast = Some(cast);
                self.revision = self.revision.wrapping_add(1);
            }
            self.sent_form_cast = None;
            self.pending_form_cast = Some(cast);
        }
    }

    pub(super) fn team_vitals(&mut self, identity: u32, updates: &[(u32, u64)]) {
        if let Some(m) = self
            .team
            .members
            .iter_mut()
            .find(|m| m.identity == identity)
        {
            let before = (m.hp, m.max_hp);
            for &(kind, value) in updates {
                let value = value.min(u64::from(u16::MAX)) as u16;
                match kind {
                    0 => m.hp = value,
                    1 => m.max_hp = value,
                    _ => {}
                }
            }
            if before != (m.hp, m.max_hp) {
                self.revision = self.revision.wrapping_add(1);
            }
        }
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
            self.team_vitals(identity, &updates);
            return Ok(());
        }
        // Validate a complete batch before changing any state.
        for (kind, value) in &updates {
            let limit = match kind {
                7 | 13 | 23 => u8::MAX as u64,
                27 => u16::MAX as u64,
                37 if (*value as i64) >= 0 => i32::MAX as u64,
                12 => u32::MAX as u64,
                _ => u64::MAX,
            };
            if *value > limit {
                return Err("Native attribute outside field width".into());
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
        self.team_vitals(identity, &updates);
        self.attribute_trailer = trailer;
        // MsgServer 0x4291f5 sends the same attribute twice. The first
        // entry grants the share, the second supplies the tooltip's master.
        if let [(37, share), tail @ ..] = updates.as_slice() {
            let master = match tail.first() {
                Some((37, power)) if (*power as i64) > 0 => Some(*power as u32),
                _ => None,
            };
            self.receive_power_share((*share as i64).max(0) as u32, master)?;
        }
        for (kind, value) in updates {
            if kind == 37 {
                continue;
            }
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
            // Conquer 0x4ced67 -> 0x4cdb16 records a fresh receipt time
            // even when a timed status repeats its previous duration.
            let refresh_timer = matches!(kind, 18 | 19 | 21) && value != 0;
            if !refresh_timer && self.attributes.get(&kind) == Some(&value) {
                continue;
            }
            if kind == 26 {
                let now = std::time::Instant::now();
                let previous_flags = self.status_flags();
                if (previous_flags & 0x400) != (value & 0x400) {
                    self.appearance_revision = self.appearance_revision.wrapping_add(1);
                }
                if value & 0x20 == 0 {
                    self.dead_since = None;
                    self.ghost_sent = false;
                } else if previous_flags & 0x20 == 0 && value & 0x400 == 0 {
                    self.dead_since = Some(now);
                    self.ghost_sent = false;
                }
                if value & 0x400 == 0 {
                    self.revive_started = None;
                } else if previous_flags & 0x400 == 0 {
                    self.revive_started = Some(now);
                    self.dead_since = None;
                    self.ghost_sent = true;
                    let _ = self.push_system_notice_at(
                        "You have to wait for 20 seconds to revive!".into(),
                        now,
                    );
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
                12 => {
                    let form = crate::actors::transform_id(value as u32);
                    if form != crate::actors::transform_id(c.lookface) {
                        // MsgServer 0x477592 can omit 1105 for a zero target.
                        // Anchor that fallback to the confirmed appearance.
                        let now = std::time::Instant::now();
                        self.form_observed = (!matches!(form, 0 | 98 | 99)).then_some(now);
                        let sent = self.sent_form_cast.take();
                        let received = self.pending_form_cast.take();
                        self.form_cast = self.form_observed.and_then(|_| {
                            sent.or(received)
                                .filter(|(_, _, at)| {
                                    now.saturating_duration_since(*at).as_secs() < 5
                                })
                                .map(|(id, level, at)| {
                                    (id, level, if sent.is_some() { now } else { at })
                                })
                        });
                    }
                    c.lookface = value as u32;
                }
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
