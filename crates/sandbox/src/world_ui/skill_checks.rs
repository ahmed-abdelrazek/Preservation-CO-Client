use super::*;
impl View {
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
}
