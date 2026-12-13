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
                Action::TraySkill(id) => self.skill_icon(image, id, rect),
                Action::TrayPage(_) => {
                    self.art(image, "Button204", 0, rect[0] as i64, rect[1] as i64)
                }
                _ => {}
            }
        }
        if let Some(id) = self.selected_skill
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
    pub(super) fn tray_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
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
    pub fn cast_target(
        &self,
        skill: u16,
        own: (u32, [u16; 2]),
        actor: Option<(u32, [u16; 2])>,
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
        // Original dispatcher 0x478bb2: ground, other actor, then self.
        if flags & 4 != 0 {
            return Ok((0, cursor));
        }
        let (target, position) = if flags & (1 | 8) != 0 {
            actor.ok_or("Choose a target for this skill")?
        } else if flags & 2 != 0 {
            return Ok(own);
        } else {
            return Err("This skill's activation path is not supported yet".into());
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
    pub fn load(assets: &mut Assets, prefs_path: PathBuf) -> Result<Self> {
        let status_tips = Arc::new(
            assets
                .read("ini/StatusTips.ini")
                .map(|bytes| sandbox_data::status_tips::StatusTips::parse(&bytes))
                .unwrap_or_default(),
        );
        let status_effects = Arc::new(sandbox_data::status_effect::Catalog::parse(
            &assets.read("ini/statuseffect.ini")?,
        )?);
        let catalog = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
        let mut art = HashMap::new();
        for social in sandbox_net::social::Social::ALL {
            let key = format!("ButtonA{}", social.id());
            let section = catalog
                .section(&key)
                .ok_or("Missing native action button")?;
            let frames = (0..2)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing action button frame")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            art.insert(key, frames);
        }
        for name in [
            "Button200",
            "Button201",
            "Button202",
            "Button490",
            "EmoneyShopON",
            "btn-dssy",
            "EquipTie_TieLockBtn",
            "Button110",
            "Button444",
            "Button203",
            "Button204",
            "Button90",
            "Button91",
            "Button92",
            "Button0",
            "Button7",
            "Dialog32",
            "Dialog9",
            "Button321",
            "Button180",
            "Button181",
            "Dialog11",
            "Dialog58",
            "VipInfoBG",
            "VipInfo1",
            "VipInfo2",
            "VipNO02",
            "VipNO05",
            "VipNO10",
            "VipNOMax",
            "ExeConfirm",
            "ExeCancel",
            "Dialog12",
            "Dialog16",
            "Dialog18",
            "Dialog15",
            "Dialog60",
            "Dialog22",
            "Dialog4",
            "Dialog5",
            "Dialog6",
            "Dialog7",
            "Dialog10",
            "Dialog31",
            "Button3",
            "Button4",
            "Button5",
            "Button9",
            "Button40",
            "Button41",
            "Button42",
            "Button43",
            "Button44",
            "Button45",
            "Button46",
            "Button47",
            "Button54",
            "Button50",
            "Button57",
            "Button510",
            "Button511",
            "Button512",
            "Button513",
            "Button514",
            "Button410",
            "Button412",
            "Button411",
            "Button71",
            "Button70",
            "Button72",
            "Button100",
            "Button101",
            "Button102",
            "Button103",
            "Button104",
            "Button105",
            "Button107",
            "Button108",
            "Check40",
            "Check43",
            "Check46",
            "Check61",
            "Check62",
            "Check63",
            "Check64",
            "Check65",
            "Check100",
            "Check101",
            "Progress40",
            "Progress41",
            "Progress42",
            "Progress46",
            "Progress47",
            "Progress45",
            "Slider0",
            "Image160",
            "Button120",
            "Button121",
            "EmoneyNavigation",
        ] {
            let s = catalog
                .section(name)
                .ok_or_else(|| format!("Missing HUD section {name}"))?;
            let count = s.first("FrameAmount").unwrap_or("0").parse::<usize>()?;
            if count == 0 || count > 16 {
                return Err("Invalid HUD art frame count".into());
            }
            let images = (0..count)
                .map(|i| assets.image(s.first(&format!("Frame{i}")).ok_or("Missing HUD image")?))
                .collect::<Result<Vec<_>>>()?;
            art.insert(name.to_owned(), images);
        }
        for section in catalog
            .sections()
            .iter()
            .filter(|s| s.name.starts_with("Weapon"))
        {
            let count = section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0)
                .min(16);
            let frames = (0..count)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing proficiency image")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            if !frames.is_empty() {
                art.insert(section.name.clone(), frames);
            }
        }
        let effects = SectionCatalog::parse(&assets.read("ani/effect.ani")?);
        for name in [
            "FireLight",
            "RedLight",
            "BlueLight",
            "RoyalBlueLight",
            "ItemUse",
        ] {
            let section = effects
                .section(name)
                .ok_or("Missing native quality animation")?;
            let count = if name == "ItemUse" { 9 } else { 8 };
            if section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                != Some(count)
            {
                return Err("Unexpected quality animation length".into());
            }
            art.insert(
                name.into(),
                (0..count)
                    .map(|i| {
                        assets.image(
                            section
                                .first(&format!("Frame{i}"))
                                .ok_or("Missing quality frame")?,
                        )
                    })
                    .collect::<Result<Vec<_>>>()?,
            );
        }
        // Optional 2D art used by left-edge chat controls, path finding and nobility icons.
        for name in [
            "ad_query",
            "path_auto",
            "path_title",
            "path_menutitle",
            "path_bottom",
            "path_target",
        ] {
            if let Some(section) = catalog.section(name)
                && let Ok(count) = section.first("FrameAmount").unwrap_or("0").parse::<usize>()
                && count > 0
                && let Ok(frames) = (0..count.min(16))
                    .map(|i| {
                        assets.image(
                            section
                                .first(&format!("Frame{i}"))
                                .ok_or("Missing HUD image")?,
                        )
                    })
                    .collect::<Result<Vec<_>>>()
            {
                art.insert(name.to_owned(), frames);
            }
        }
        // Extra-time blocks of the active XP status (Common.Ani XpBlock: green, blue, red).
        let common = SectionCatalog::parse(&assets.read("ani/Common.Ani")?);
        if let Some(section) = common.section("XpBlock")
            && section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                == Some(3)
        {
            let frames = (0..3)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing XP block frame")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            art.insert("XpBlock".into(), frames);
        }
        for name in [
            "KnightIcon_pm",
            "KnightIcon_xj",
            "KnightIcon_zj",
            "KnightIcon_bj",
            "KnightIcon_hj",
            "KnightIcon_gj",
            "KnightIcon_w",
            "KnightIcon_vw",
        ] {
            if let Some(section) = effects.section(name)
                && let Some(path) = section.first("Frame0")
                && let Ok(image) = assets.image(path)
            {
                art.insert(name.to_owned(), vec![image]);
            }
        }
        let map_destinations = assets
            .read("ini/MapDestination.dat")
            .ok()
            .and_then(|bytes| sandbox_data::map_destination::Catalog::parse(&bytes).ok())
            .unwrap_or_default();
        let mut preferences = if prefs_path.exists() {
            if std::fs::metadata(&prefs_path)?.len() > 4096 {
                return Err("Settings file exceeds limit".into());
            }
            let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&prefs_path)?)?;
            Preferences {
                bindings: serde_json::from_value(value["bindings"].clone()).unwrap_or(*b"ICEOR"),
                music: value["music"].as_f64().unwrap_or(1.0) as f32,
                sound: value["sound"].as_f64().unwrap_or(1.0) as f32,
                show_names: value["show_names"].as_bool().unwrap_or(true),
                counter: value["counter"].as_bool().unwrap_or(true),
            }
        } else {
            Preferences::default()
        };
        preferences.validate();
        let names = assets.read("ini/ProfessionalName.ini")?;
        let professions = std::str::from_utf8(&names)?
            .lines()
            .filter_map(|line| {
                let (id, name) = line.split_once(',')?;
                Some((id.trim().parse().ok()?, name.trim().to_owned()))
            })
            .collect();
        let magic = Arc::new(sandbox_data::magic::Catalog::parse(
            &assets.read("ini/MagicType.dat")?,
        )?);
        // A missing or damaged table only means every kill uses the native 200 ms fallback.
        let action_delay = Arc::new(
            assets
                .read("ini/ActionDelay.ini")
                .ok()
                .and_then(|bytes| sandbox_data::action_delay::Table::parse(&bytes).ok())
                .unwrap_or_default(),
        );
        let icons = SectionCatalog::parse(&assets.read("ani/Magic.Ani")?);
        if let Some(path) = icons.section("Magic0").and_then(|s| s.first("Frame0")) {
            let image = assets.image(path)?;
            art.insert(
                "@skill/default".into(),
                vec![
                    image::imageops::crop_imm(
                        &image,
                        0,
                        0,
                        50.min(image.width()),
                        50.min(image.height()),
                    )
                    .to_image(),
                ],
            );
        }
        for definition in magic.records.values() {
            let key = format!("@skill/{}", definition.identity);
            if art.contains_key(&key) {
                continue;
            }
            let name = format!(
                "{}SkillType{}",
                if definition.category() == 1 {
                    "Xp"
                } else {
                    "Magic"
                },
                definition.identity
            );
            if let Some(section) = icons.section(&name)
                && section.first("FrameAmount").unwrap_or("0") != "0"
                && let Some(path) = section.first("Frame0")
            {
                match assets.image(path) {
                    Ok(image) => {
                        let icon = image::imageops::crop_imm(
                            &image,
                            0,
                            0,
                            50.min(image.width()),
                            50.min(image.height()),
                        )
                        .to_image();
                        let mut disabled = icon.clone();
                        for p in disabled.pixels_mut() {
                            for channel in 0..3 {
                                p[channel] /= 2;
                            }
                        }
                        art.insert(key, vec![icon, disabled]);
                    }
                    Err(error) => {
                        eprintln!("Skill icon {} unavailable: {error}", definition.identity)
                    }
                }
            }
        }
        let count_b: [Option<RgbaImage>; 10] = std::array::from_fn(|d| {
            let path = format!("c3/effect/CountB/CountB{d}.dds");
            let raw = assets.image(&path).ok()?;
            let opaque = raw.pixels().all(|p| p[3] == 255);
            let keyed = if opaque {
                RgbaImage::from_fn(raw.width(), raw.height(), |x, y| {
                    let [r, g, b, _] = raw.get_pixel(x, y).0;
                    let lum = f32::from(r.max(g).max(b)) / 255.0;
                    let out_a = (255.0 * lum.powf(0.65)).round().clamp(0.0, 255.0) as u8;
                    image::Rgba([r, g, b, out_a])
                })
            } else {
                raw
            };
            Some(crate::renderer::crop_opaque(&keyed))
        });
        Ok(Self {
            proficiency_names: String::from_utf8_lossy(&assets.read("ini/WeaponSkillName.ini")?)
                .lines()
                .filter_map(|l| {
                    let (a, b) = l.split_once(',')?;
                    Some((a.trim().parse().ok()?, b.trim().to_owned()))
                })
                .collect(),
            proficiency_exp: String::from_utf8_lossy(&assets.read("ini/WeaponSkillLevelExp.ini")?)
                .lines()
                .filter_map(|l| {
                    let (a, b) = l.split_once(',')?;
                    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
                })
                .collect(),
            xp_dismissed: false,
            xp_row_logged: None,
            skills_open: false,
            skills: Browse {
                category: 2,
                page: 0,
            },
            skills_defaulted: false,
            weapons: Browse::default(),
            tray_pages: [0; 3],
            selected_skill: None,
            selected_proficiency: None,
            viewed_skill: None,
            magic,
            action_delay,
            hotbar: crate::hotbar::Bar::default(),
            activation: None,
            actions_open: false,
            last_item_click: None,
            experience: sandbox_data::experience::Table::parse(&assets.read("ini/LevExp.dat")?)?,
            portrait_key: String::new(),
            portrait: None,
            drag: None,
            cursor: [-1.0; 2],
            slot_key: String::new(),
            slot_revision: 0,
            slot_frames: Vec::new(),
            underlay: None,
            foreground: None,
            gpu_pointer: false,
            tooltip: None,
            battle_power: false,
            binding_edit: None,
            allocation: None,
            bag: crate::inventory_slots::Slots::default(),
            catalog: crate::item_catalog::Catalog::load(assets)?,
            inventory: false,
            selected_item: None,
            selected_offer: None,
            selected_stored: None,
            bank_amount: String::new(),
            bank_focus: false,
            chat_after: 0,
            chat_lines: 5,
            broadcasts_open: false,
            path_open: false,
            path_category: None,
            current_map: 1002,
            map_destinations,
            running: true,
            minimap_visible: true,
            inspect_mode: false,
            screen_move: false,
            local_notices: Vec::new(),
            local_notice_sequence: 0,
            notice_flash_tick: 0,
            notice_count: 0,
            shop_page: 0,
            repair: false,
            drop_confirmation: None,
            purchase: None,

            vitals: crate::vitals::Catalog::load(assets)?,
            width: 1024,
            height: 768,
            cp_shop_width: art["Dialog58"][0]
                .enumerate_pixels()
                .filter(|(_, _, p)| p[3] != 0)
                .map(|(x, _, _)| x + 1)
                .max()
                .unwrap_or(272)
                .clamp(272, 754),
            art,
            gui: SectionCatalog::parse(&assets.read("ini/GUI.ini")?),
            font: crate::labels::font()?,
            number_font: crate::labels::italic_font()?,
            count_b,
            professions,
            panel: None,
            preferences,
            prefs_path,
            status_effects,
            status_tips,
            status_tick: 0,
            status_epoch: std::time::Instant::now(),
            clock: Default::default(),
            status: None,
            pressed: None,
            hover: None,
            details: false,
            revision: 1,
            cache: None,
        })
    }
}
