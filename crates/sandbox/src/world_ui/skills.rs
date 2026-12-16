use super::*;
impl View {
    /// Makes a usable skill the active one (closing the tray), or casts a
    /// self-target skill at once. Callers check `skill_enabled` first.
    pub(super) fn activate_skill(&mut self, id: u16) -> Option<Command> {
        sandbox_net::trace::line(format_args!(
            "skill activate id={id} xp_dismissed={} xp_ready={} open={}",
            self.xp_dismissed,
            self.status.as_ref().is_some_and(|s| s.xp_ready()),
            self.skills_open
        ));
        self.skills_open = false;
        let definition = self
            .status
            .as_ref()
            .and_then(|s| s.skills.iter().find(|s| s.identity == id))
            .and_then(|s| self.magic.records.get(&(u32::from(id), u32::from(s.level))));
        // Choosing a regular skill leaves the XP row (and any active XP skill) alone;
        // only picking an XP skill itself dismisses that row.
        if definition.is_some_and(|d| d.category() == 1) {
            self.xp_dismissed = true;
        }
        let immediate = definition.is_some_and(|d| d.category() == 1 && d.target_flags() & 2 != 0);
        if immediate {
            self.revision = self.revision.wrapping_add(1);
            return Some(Command::CastSelf(id));
        }
        self.selected_skill = Some(id);
        None
    }
    pub(super) fn proficiency_group(&self) -> Vec<&sandbox_net::combat::Proficiency> {
        self.status
            .as_ref()
            .into_iter()
            .flat_map(|s| s.proficiencies.iter())
            .filter(|p| match self.weapons.category {
                0 => p.identity / 100 == 4,
                1 => p.identity / 100 == 5,
                _ => ![4, 5].contains(&(p.identity / 100)),
            })
            .collect()
    }
    pub(super) fn footer_eligible(&self, id: u16) -> bool {
        self.status.as_ref().is_some_and(|s| {
            self.skill_selectable_for(s, id)
                && s.skills
                    .iter()
                    .find(|m| m.identity == id)
                    .and_then(|m| self.magic.records.get(&(u32::from(id), u32::from(m.level))))
                    .is_some_and(|d| d.category() != 1 || d.target_flags() & 2 == 0)
        })
    }
    pub fn skill_enabled(&self, id: u16) -> bool {
        self.status
            .as_ref()
            .is_some_and(|status| self.skill_enabled_for(status, id))
    }
    /// Usable now: selectable and the received MP/stamina cover the cost.
    pub fn skill_enabled_for(&self, status: &sandbox_net::state::Snapshot, id: u16) -> bool {
        self.skill_selectable_for(status, id) && self.skill_affordable(status, id)
    }
    /// Native 0x4c4c9e only refuses MP/stamina shortfalls when the skill is used, so a
    /// learned skill stays selectable (dark) while its resources are short.
    pub(super) fn skill_affordable(&self, status: &sandbox_net::state::Snapshot, id: u16) -> bool {
        let Some(definition) = status
            .skills
            .iter()
            .find(|s| s.identity == id)
            .and_then(|s| self.magic.records.get(&(u32::from(id), u32::from(s.level))))
        else {
            return false;
        };
        status
            .attributes
            .get(&2)
            .is_none_or(|mp| *mp >= u64::from(definition.number(44)))
            && status
                .attributes
                .get(&9)
                .is_none_or(|ep| *ep >= u64::from(definition.number(120)))
    }
    pub fn skill_selectable_for(&self, status: &sandbox_net::state::Snapshot, id: u16) -> bool {
        let Some(skill) = status.skills.iter().find(|s| s.identity == id) else {
            return false;
        };
        let Some(definition) = self
            .magic
            .records
            .get(&(u32::from(id), u32::from(skill.level)))
        else {
            return false;
        };
        if !definition.visible()
            || definition.target_flags() & 8 != 0
            || status
                .attributes
                .get(&26)
                .is_some_and(|flags| flags & 0x20 != 0)
            || status
                .attributes
                .get(&0)
                .copied()
                .unwrap_or(u64::from(status.character.health))
                == 0
            || sandbox_net::combat::validate_equipment(id, &status.items).is_err()
            || definition.category() == 1 && !status.xp_ready()
        {
            return false;
        }
        let subtype = definition.number(92);
        subtype == 0
            || status.items.iter().any(|i| {
                let family = i.kind % 1_000_000 / 1000;
                (if subtype == 900 {
                    i.slot == 5
                } else {
                    [4, 5].contains(&i.slot)
                }) && (family == subtype || subtype == 420 && family == 421)
            })
    }
    pub(super) fn skill_icon(&self, image: &mut RgbaImage, id: u16, rect: [f32; 4]) {
        let key = format!("@skill/{id}");
        if let Some(frames) = self
            .art
            .get(&key)
            .or_else(|| self.art.get("@skill/default"))
        {
            // Short MP/stamina does not darken the icon; only real unavailability does.
            let selectable = self
                .status
                .as_ref()
                .is_some_and(|s| self.skill_selectable_for(s, id));
            let frame = usize::from(!selectable);
            let Some(icon) = frames.get(frame).or_else(|| frames.first()) else {
                return;
            };
            let w = rect[2].round().max(1.) as u32;
            let h = rect[3].round().max(1.) as u32;
            let icon = image::imageops::resize(icon, w, h, image::imageops::FilterType::Lanczos3);
            image::imageops::overlay(image, &icon, rect[0].round() as i64, rect[1].round() as i64);
        }
    }
    pub(super) fn skill_text(&self, id: u16) -> Vec<String> {
        let Some(skill) = self
            .status
            .as_ref()
            .and_then(|s| s.skills.iter().find(|s| s.identity == id))
        else {
            return Vec::new();
        };
        let Some(definition) = self
            .magic
            .records
            .get(&(u32::from(id), u32::from(skill.level)))
        else {
            return Vec::new();
        };
        let experience = definition.number(80);
        if experience == 0 && skill.level == 0 {
            return vec![definition.name.clone(), definition.description()];
        }
        let level = if skill.level == 0 {
            "Elementary".into()
        } else {
            format!("Level {}", skill.level)
        };
        vec![
            format!("{}: {level}", definition.name),
            if experience > 0 {
                format_skill_exp_line(skill.experience, experience)
            } else {
                "EXP: --".into()
            },
            definition.description(),
        ]
    }
    pub(super) fn draw_skill_controls(&self, image: &mut RgbaImage) {
        for (action, rect, _) in self.tray_buttons() {
            let rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
            match action {
                Action::BoothClose => {
                    self.art(image, "XpSkillType2", 0, rect[0] as i64, rect[1] as i64)
                }
                Action::TraySkill(id) => self.skill_icon(image, id, rect),
                Action::TrayPage(_) => {
                    self.art(image, "Button204", 0, rect[0] as i64, rect[1] as i64)
                }
                _ => {}
            }
        }
        let wait_20s = self.status.as_ref().is_some_and(|s| {
            s.revive_started
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(20))
        });
        let blessed = self
            .status
            .as_ref()
            .is_some_and(sandbox_net::state::Snapshot::has_heaven_blessing);
        for (action, rect, _) in self.revive_buttons() {
            let rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
            let (key, enabled) = match action {
                Action::Revive => ("@skill/revive", !wait_20s),
                Action::ReviveHere => ("@skill/revive_here", !wait_20s && blessed),
                _ => continue,
            };
            if let Some(frames) = self.art.get(key) {
                let frame = &frames[usize::from(!enabled && frames.len() > 1)];
                image::imageops::overlay(image, frame, rect[0] as i64, rect[1] as i64);
            }
        }
        if let Some(id) = self.selected_skill
            && !self.dragging_footer_skill()
            && let Some((action, rect, _)) = self
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == Action::SkillTray)
        {
            let mut rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
            rect[1] -= 2.0;
            self.skill_icon(image, id, rect);
        }
    }
    pub(super) fn skill_group(&self, category: u8) -> Vec<&sandbox_net::combat::Skill> {
        self.status
            .as_ref()
            .into_iter()
            .flat_map(|s| s.skills.iter())
            .filter(|s| {
                self.magic
                    .records
                    .get(&(u32::from(s.identity), u32::from(s.level)))
                    .is_some_and(|d| d.visible() && d.category() == u32::from(category))
            })
            .collect()
    }
    pub(super) fn revive_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let is_ghost = self
            .status
            .as_ref()
            .and_then(|s| s.attributes.get(&26).copied())
            .is_some_and(|f| f & 0x400 != 0);
        if !is_ghost {
            return Vec::new();
        }
        let y = 595.0 + (self.height - 768) as f32;
        vec![
            (Action::Revive, [1024.0 - 100.0, y, 50.0, 50.0], ""),
            (Action::ReviveHere, [1024.0 - 50.0, y, 50.0, 50.0], ""),
        ]
    }
    pub(super) fn tray_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        if self.vending() {
            return vec![(
                Action::BoothClose,
                [self.width as f32 - 50., self.height as f32 - 173., 50., 50.],
                "",
            )];
        }
        if self
            .status
            .as_ref()
            .and_then(|s| s.attributes.get(&26).copied())
            .is_some_and(|f| f & 0x400 != 0)
        {
            return Vec::new();
        }
        let mut buttons = Vec::new();
        for (row, category) in [2_u8, 1, 0].into_iter().enumerate() {
            if category == 1 && self.xp_dismissed {
                continue;
            }
            if category != 1 && !self.skills_open {
                continue;
            }
            if category == 1 && self.status.as_ref().is_none_or(|s| !s.xp_ready()) {
                continue;
            }
            let skills = self.skill_group(category);
            let pages = skills.len().div_ceil(10).max(1);
            let page = self.tray_pages[usize::from(category)] % pages;
            let slice: Vec<_> = skills.into_iter().skip(page * 10).take(10).collect();
            let x = 1024. - slice.len() as f32 * 50.;
            let y = 545. + row as f32 * 50. + (self.height - 768) as f32;
            for (i, skill) in slice.into_iter().enumerate() {
                buttons.push((
                    Action::TraySkill(skill.identity),
                    [x + i as f32 * 50., y, 50., 50.],
                    "",
                ));
            }
            if pages > 1 {
                buttons.push((Action::TrayPage(category), [x - 18., y + 16., 18., 18.], ""));
            }
        }
        buttons
    }
    pub(super) fn check_spell_targets(&mut self) -> Result<()> {
        use sandbox_net::actors::{Actor, Spawn};
        let Some(s) = self.status.as_mut() else {
            return Err("Need fixture".into());
        };
        let skills = std::mem::take(&mut s.skills);
        s.skills = [1000, 1001, 1002, 1045, 1005, 1100, 1050]
            .map(|identity| sandbox_net::combat::Skill {
                identity,
                level: 0,
                experience: 0,
                raw: [0; 12],
            })
            .to_vec();
        let mut raw = vec![0; 92];
        raw[..5].copy_from_slice(&[92, 0, 246, 3, 42]);
        let mut target = Actor::new(Spawn::decode(&raw)?, std::time::Instant::now());
        target.position = [14, 20];
        let own = (1000001, [12, 21]);
        for skill in [1000, 1001, 1002] {
            if self.cast_target(skill, own, Some(&target), false, [13, 21])? != (42, [14, 20]) {
                return Err("Spell target".into());
            }
        }
        if self.cast_target(1045, own, None, false, [13, 21])? != (0, [13, 21])
            || self.cast_target(1005, own, None, true, own.1)? != own
        {
            return Err("Ground or self spell".into());
        }
        target.position = [22, 21];
        if self
            .cast_target(1000, own, Some(&target), false, own.1)
            .is_ok()
            || self.cast_target(1045, own, None, false, [22, 31]).is_err()
            || self.cast_target(1045, own, None, false, [23, 21]).is_ok()
            || self.cast_recovery(1045).as_millis() != 500
        {
            return Err("Spell range or recovery".into());
        }
        target.position = [14, 20];
        target.spawn.identity = 1000002;
        target.spawn.flags = 32;
        for skill in [1050, 1100] {
            if self
                .cast_target(skill, own, Some(&target), false, [13, 21])?
                .0
                != 1000002
            {
                return Err("Revival target".into());
            }
        }
        self.status.as_mut().unwrap().skills = skills;
        Ok(())
    }
    pub fn portrait_target(&self) -> Option<u32> {
        let Action::TeamWhisper(id) = self.hover? else {
            return None;
        };
        let s = self.status.as_ref()?;
        if self.modal()
            || self.inventory
            || s.inspected_equipment.is_some()
            || !s.team.other_member(s.character.identity, id)
        {
            return None;
        }
        let skill = self.selected_skill?;
        let learned = s.skills.iter().find(|x| x.identity == skill)?;
        let spell = self
            .magic
            .records
            .get(&(u32::from(skill), u32::from(learned.level)))?;
        (spell.sort() == 6 && spell.target_flags() & 1 != 0).then_some(id)
    }
    pub fn cast_recovery(&self, skill: u16) -> std::time::Duration {
        let ms = self
            .status
            .as_ref()
            .and_then(|s| s.skills.iter().find(|s| s.identity == skill))
            .and_then(|m| {
                self.magic
                    .records
                    .get(&(u32::from(skill), u32::from(m.level)))
            })
            .map_or(0, |d| u64::from(d.number(52)) + u64::from(d.number(136)));
        std::time::Duration::from_millis(ms)
    }
    pub fn cast_target(
        &self,
        skill: u16,
        own: (u32, [u16; 2]),
        actor: Option<&sandbox_net::actors::Actor>,
        hero_hover: bool,
        cursor: [u16; 2],
    ) -> Result<(u32, [u16; 2])> {
        let learned = self
            .status
            .as_ref()
            .and_then(|s| s.skills.iter().find(|s| s.identity == skill))
            .ok_or("Skill is not learned")?;
        let definition = self
            .magic
            .records
            .get(&(u32::from(skill), u32::from(learned.level)))
            .ok_or("Unsupported skill definition")?;
        let flags = definition.target_flags();
        // 0x478bb2 falls through to the actor picker for zero flags.
        if flags & 8 != 0 {
            return Err("Passive skill".into());
        }
        let check_range = |p: [u16; 2]| -> Result<()> {
            let distance = own.1[0].abs_diff(p[0]).max(own.1[1].abs_diff(p[1]));
            if u32::from(distance) > definition.number(68) {
                return Err("The target is not in range!".into());
            }
            Ok(())
        };
        if flags & 4 != 0 {
            check_range(cursor)?;
            return Ok((0, cursor));
        }
        if flags & 1 == 0 && flags & 2 != 0 {
            return Ok(own);
        }
        let (target, position) = if let Some(actor) = actor {
            let dead = actor.is_ghost()
                || actor.spawn.flags & 32 != 0
                || actor.motion == sandbox_net::actors::Motion::Dead;
            if matches!(skill, 1050 | 1100) {
                if !dead || !actor.spawn.human() {
                    return Err("Choose a fallen player.".into());
                }
            } else if dead || (definition.number(24) == 1 && !self.attack_target(actor)) {
                return Err("Choose an eligible target.".into());
            }
            check_range(actor.position)?;
            (actor.spawn.identity, actor.position)
        } else if flags & 1 != 0 && hero_hover {
            own
        } else {
            return Err("Choose a target for this skill".into());
        };
        Ok((
            target,
            if matches!(definition.sort(), 1 | 6) {
                position
            } else {
                cursor
            },
        ))
    }
}
