use super::*;
impl State {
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
    pub(super) fn combat_at(&mut self, p: &crate::combat::Interaction, now: std::time::Instant) {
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
        if p.kind != 14 {
            return;
        }
        // A confirmed death can reach teammates without a final HP attribute update.
        self.team_vitals(p.target, &[(0, 0)]);
        if self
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
        if crate::packet::word(bytes, 4)? != 3 {
            if self
                .social
                .contribution
                .receive_with(bytes, self.encoding)?
            {
                if crate::packet::word(bytes, 4)? == 1 {
                    self.push_system_notice("Donation received.".into())?;
                }
                self.revision = self.revision.wrapping_add(1);
            }
            return Ok(());
        }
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
}
