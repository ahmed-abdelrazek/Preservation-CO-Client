use super::*;
impl View {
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
        let mut bytes = [0u8; 28];
        bytes[..8].copy_from_slice(&[28, 0, 85, 4, 43, 0, 0, 0]);
        for (at, value) in [
            (8, 10000u16),
            (12, 5237),
            (16, 14),
            (18, 20),
            (20, 437),
            (22, 22),
            (24, 17),
        ] {
            bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
        }
        let dummy = sandbox_net::packet::NpcInfo::decode(&bytes)?;
        if self.cast_target(1000, own, None, false, [13, 21], Some(&dummy))? != (43, [14, 20])
            || self
                .cast_target(1100, own, None, false, [13, 21], Some(&dummy))
                .is_ok()
        {
            return Err("Training target spell routing".into());
        }
        for (kind, sort) in [(10, 17), (26, 21)] {
            bytes[22] = kind;
            bytes[24] = sort;
            let mut structure = sandbox_net::packet::NpcInfo::decode(&bytes)?;
            if self.cast_target(1000, own, None, false, own.1, Some(&structure))? != (43, [14, 20])
                || self
                    .cast_target(1100, own, None, false, own.1, Some(&structure))
                    .is_ok()
            {
                return Err("Guild War target routing".into());
            }
            structure.siege_hp = Some((0, 10000));
            if self
                .cast_target(1000, own, None, false, own.1, Some(&structure))
                .is_ok()
            {
                return Err("Destroyed structure target".into());
            }
        }
        for skill in [1000, 1001, 1002] {
            if self.cast_target(skill, own, Some(&target), false, [13, 21], None)? != (42, [14, 20])
            {
                return Err("Spell target".into());
            }
        }
        if self.cast_target(1045, own, None, false, [13, 21], None)? != (0, [13, 21])
            || self.cast_target(1005, own, None, true, own.1, None)? != own
        {
            return Err("Ground or self spell".into());
        }
        target.position = [22, 21];
        if self
            .cast_target(1000, own, Some(&target), false, own.1, None)
            .is_ok()
            || self
                .cast_target(1045, own, None, false, [22, 31], None)
                .is_err()
            || self
                .cast_target(1045, own, None, false, [23, 21], None)
                .is_ok()
            || self.cast_recovery(1045).as_millis() != 500
        {
            return Err("Spell range or recovery".into());
        }
        target.position = [14, 20];
        target.spawn.identity = 1000002;
        target.spawn.flags = 32;
        for skill in [1050, 1100] {
            if self
                .cast_target(skill, own, Some(&target), false, [13, 21], None)?
                .0
                != 1000002
            {
                return Err("Revival target".into());
            }
        }
        self.status.as_mut().unwrap().skills = skills;
        Ok(())
    }

    pub fn export_skill_checks(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let status = self.status.clone();
        let panel = self.panel;
        self.inventory = false;
        self.panel = Some(Panel::Skills);
        self.skills_open = true;
        self.hover = None;
        self.selected_skill = self.skill_group(2).first().map(|s| s.identity);
        for width in [1024, 1366] {
            self.skills_open = true;
            self.xp_dismissed = false;
            self.set_viewport([width as f32, 768.]);
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("skills-{width}.png")))?;
            for (action, rect, _) in self.tray_buttons() {
                if !matches!(action, Action::TraySkill(_)) {
                    continue;
                }
                self.skills_open = true;
                self.xp_dismissed = false;
                let previous = self.selected_skill;
                let enabled = matches!(action, Action::TraySkill(id) if self.status.as_ref().is_some_and(|s| self.skill_selectable_for(s, id)));
                let placed = placed_rect(self.panel, self.inventory, self.width, action, rect);
                let p = [placed[0] + 25., placed[1] + 25.];
                if !self.contains(p, [width as f32, 768.]) {
                    return Err("Skill tray leaks world input".into());
                }
                self.pointer(p, [width as f32, 768.]);
                if self.hover != Some(action) {
                    return Err("Skill tray drawing and picking disagree".into());
                }
                self.press(p, [width as f32, 768.]);
                let command = self.release_at(false);
                if let Action::TraySkill(id) = action
                    && enabled
                    && ((if matches!(command, Command::CastSelf(_)) {
                        self.selected_skill != previous
                    } else {
                        self.selected_skill != Some(id)
                    }) || self.skills_open
                        || !self.tray_buttons().is_empty())
                {
                    return Err(
                        "Selecting a skill must update the footer and hide the trays".into(),
                    );
                }
                if self.hovered() {
                    return Err("Skill trays must retain the normal cursor".into());
                }
                if !enabled
                    && (self.selected_skill != previous || matches!(command, Command::Notice(_)))
                {
                    return Err("Disabled skill must be a silent no-op".into());
                }
            }
        }
        if let Some(mut fixture) = status.clone() {
            self.skills_open = true;
            *fixture.attributes.entry(26).or_default() |= 16;
            fixture.xp_started = Some(std::time::Instant::now());
            self.update(fixture);
            self.hover = None;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("skills-xp-ready-synthetic.png"))?;
            // Explicit synthetic timing images; the live countdown is GPU-only.
            let base = self.render(character).0.clone();
            for millis in [0, 10_000, 19_500] {
                let mut image = base.clone();
                if let Some((r, index)) = crate::xp_timer::bar(
                    std::time::Duration::from_millis(millis),
                    [self.width, self.height],
                ) {
                    for y in r[1] as u32..(r[1] + r[3]) as u32 {
                        for x in r[0] as u32..(r[0] + r[2]) as u32 {
                            image.put_pixel(x, y, image::Rgba(crate::xp_timer::palette(index)));
                        }
                    }
                }
                image.save(directory.join(format!("synthetic-xp-countdown-{millis}.png")))?;
            }
            // Explicit synthetic extra-time blocks (no packets): green/blue/red totals.
            if let Some(frames) = self.art.get("XpBlock").cloned() {
                let base = self.render(character).0.clone();
                for (extra, seconds) in [(1_u32, 0_u64), (2, 0), (3, 0), (3, 1)] {
                    let mut image = base.clone();
                    if let Some((frame, positions)) = crate::xp_timer::blocks(
                        extra,
                        std::time::Duration::from_secs(seconds),
                        [self.width, self.height],
                    ) {
                        for p in positions {
                            image::imageops::overlay(
                                &mut image,
                                &frames[frame],
                                p[0] as i64,
                                p[1] as i64,
                            );
                        }
                    }
                    image.save(
                        directory.join(format!("synthetic-xp-blocks-{extra}-{seconds}.png")),
                    )?;
                }
            }
            if !self.skill_group(1).is_empty()
                && !self
                    .tray_buttons()
                    .iter()
                    .any(|(_, rect, _)| rect[1] == 595.)
            {
                return Err("XP-ready tray missing".into());
            }
            self.skills_open = false;
            if !self.skill_group(1).is_empty()
                && !self
                    .tray_buttons()
                    .iter()
                    .any(|(_, rect, _)| rect[1] == 595.)
            {
                return Err("XP-ready tray should appear independently of ordinary trays".into());
            }
        }
        if let Some(mut fixture) = status.clone() {
            self.check_revive_controls(directory, character, fixture.clone())?;
            if let Some(skill) = fixture.skills.first().cloned() {
                self.selected_skill = Some(skill.identity);
                fixture.skills.retain(|s| s.identity != skill.identity);
                self.update(fixture.clone());
                if self.selected_skill.is_some() {
                    return Err("Removed skill remained selected".into());
                }
            }
            fixture.proficiencies = [
                (410_u32, 12_u16, 12345_u32),
                (480, 10, 9000),
                (510, 1, 100),
                (500, 15, 200),
            ]
            .into_iter()
            .map(|(id, level, exp)| {
                let mut raw = [0; 16];
                raw[..2].copy_from_slice(&16u16.to_le_bytes());
                raw[2..4].copy_from_slice(&1025u16.to_le_bytes());
                raw[4..8].copy_from_slice(&id.to_le_bytes());
                raw[8..10].copy_from_slice(&level.to_le_bytes());
                raw[12..16].copy_from_slice(&exp.to_le_bytes());
                sandbox_net::combat::Proficiency::decode(&raw)
            })
            .collect::<sandbox_net::Result<Vec<_>>>()?;
            self.update(fixture);
            self.panel = Some(Panel::Proficiencies);
            self.weapons.page = 0;
            for category in 0..3 {
                self.weapons.category = category;
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("synthetic-proficiencies-{category}.png")))?;
            }
        }
        self.status = status;
        self.panel = panel;
        self.skills_open = false;
        self.selected_skill = None;
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }

    fn check_revive_controls(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
        mut fixture: sandbox_net::state::Snapshot,
    ) -> Result<()> {
        use std::time::{Duration, Instant};
        self.panel = None;
        self.hover = None;
        self.skills_open = true;
        fixture.skills = vec![sandbox_net::combat::Skill {
            identity: 1000,
            level: 0,
            experience: 0,
            raw: [0; 12],
        }];
        fixture.attributes.insert(0, 100);
        fixture.attributes.insert(26, 0);
        fixture.attributes.insert(18, 0);
        fixture.character.lookface = 1003;
        if !self.skill_selectable_for(&fixture, 1000) {
            return Err("Expected usable Thunder before ghost transformation".into());
        }
        self.selected_skill = Some(1000);
        fixture.character.lookface = 980_001_003;
        self.update(fixture.clone());
        if self.selected_skill != Some(1000)
            || self.skill_selectable_for(&fixture, 1000)
            || !self.tray_buttons().is_empty()
            || !self.revive_buttons().is_empty()
        {
            return Err(
                "Ghost appearance alone must darken/suppress skills without clearing footer slot or starting revive"
                    .into(),
            );
        }
        fixture.attributes.insert(26, 0x400);
        fixture.attributes.insert(0, 0);
        let mut icons = Vec::new();
        let now = Instant::now();
        for (label, seconds, blessing) in [
            ("waiting-blessed", 1, 60),
            ("waiting", 1, 0),
            ("city", 21, 0),
            ("blessed", 21, 60),
            ("cleared", 21, 0),
            ("renewed", 21, 60),
        ] {
            fixture.revive_started = Some(now - Duration::from_secs(seconds));
            fixture.attributes.insert(18, blessing);
            fixture.status_icons.retain(|icon| icon.id != 18);
            if blessing > 0 {
                fixture.status_icons.push(sandbox_net::state::StatusIcon {
                    id: 18,
                    mode: 1,
                    seconds: blessing,
                    received: Instant::now(),
                });
            }
            self.update(fixture.clone());
            if self.status_cells().iter().any(|cell| cell.id == 18) != (blessing > 0) {
                return Err("Heaven Blessing icon did not follow the received status".into());
            }
            let image = self.gpu_layers(character).image;
            let pair = [100, 50].map(|offset| {
                image::imageops::crop_imm(
                    image,
                    image.width() - offset,
                    image.height() - 173,
                    50,
                    50,
                )
                .to_image()
            });
            image.save(directory.join(format!("synthetic-revive-{label}.png")))?;
            icons.push(pair);
        }
        let [waiting_blessed, waiting, city, blessed, cleared, renewed] = icons.as_slice() else {
            return Err("Missing revival fixture".into());
        };
        if waiting_blessed != waiting
            || waiting[0] == city[0]
            || waiting[1] != city[1]
            || city[0] != blessed[0]
            || city[1] == blessed[1]
            || cleared != city
            || renewed != blessed
        {
            return Err("Revive icons did not follow the timer and blessing independently".into());
        }
        let viewport = [self.width as f32, self.height as f32];
        for (offset, expected) in [(75., false), (25., true)] {
            let point = [viewport[0] - offset, viewport[1] - 148.];
            self.press(point, viewport);
            if !matches!(self.release_at(false), Command::Revive { here } if here == expected) {
                return Err("Revive button drawing and picking disagree".into());
            }
        }
        self.skills_open = false;
        self.hover = None;
        Ok(())
    }
}
