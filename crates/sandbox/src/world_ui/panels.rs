use super::*;
impl View {
    pub(super) fn draw_panels(&mut self, image: &mut RgbaImage, character: &Character) {
        let shift = i64::from(self.height - 768);
        let mut equipment_background = None;
        if self.panel == Some(Panel::Status) {
            self.art(image, "Dialog6", 0, 0, 65);
            self.art(image, "Dialog7", 0, 40, 120);
            self.draw_badge(image);
            if self.details {
                self.art(image, "Dialog31", 0, 49, 314);
            }
            for (key, value) in [
                (
                    "132-1130",
                    self.status
                        .as_ref()
                        .map_or(character.name.clone(), |s| s.character.name.clone()),
                ),
                ("132-1131", self.value(13)),
                (
                    "132-1132",
                    self.status.as_ref().map_or_else(
                        || character.profession_name().to_owned(),
                        |s| {
                            self.professions
                                .get(&s.character.profession)
                                .cloned()
                                .unwrap_or_else(|| format!("{}", s.character.profession))
                        },
                    ),
                ),
                ("132-1133", self.value(6)),
                (
                    "132-1134",
                    self.status.as_ref().map_or_else(
                        || "--".into(),
                        |s| spouse_label(&s.character.mate).to_owned(),
                    ),
                ),
                (
                    "132-1135",
                    self.status
                        .as_ref()
                        .and_then(|s| s.guild.as_ref())
                        .filter(|g| g.identity != 0)
                        .map_or_else(
                            || "--".into(),
                            |g| {
                                g.name
                                    .clone()
                                    .unwrap_or_else(|| format!("Guild {}", g.identity))
                            },
                        ),
                ),
                (
                    "132-1136",
                    self.status
                        .as_ref()
                        .and_then(|s| s.guild.as_ref())
                        .map_or_else(|| "--".into(), |g| g.position()),
                ),
                ("132-1137", self.value(16)),
                ("132-1566", self.value(17)),
                ("132-1567", self.value(15)),
                ("132-1568", self.value(14)),
                ("132-1569", self.value(11)),
            ] {
                if self.details
                    && ["132-1137", "132-1566", "132-1567", "132-1568", "132-1569"].contains(&key)
                {
                    continue;
                }
                let r = self.rect(key);
                let width = match key {
                    "132-1137" | "132-1566" | "132-1567" | "132-1568" => 27.,
                    "132-1569" => 90.,
                    _ => r[2],
                };
                self.panel_value(
                    image,
                    &value,
                    [40.0 + r[0], 120.0 + r[1]],
                    width,
                    [255, 255, 255],
                );
            }
            if self.details {
                let combat = self.status.as_ref().and_then(|s| self.catalog.combat(s));
                for (index, key) in ["132-1152", "132-1153", "132-1154", "132-1155"]
                    .into_iter()
                    .enumerate()
                {
                    let r = self.rect(key);
                    self.panel_value(
                        image,
                        combat
                            .as_ref()
                            .map_or("--", |values| values[index].as_str()),
                        [40.0 + r[0], 120.0 + r[1]],
                        106.,
                        [255, 255, 255],
                    );
                }
            }
        }
        if self.panel == Some(Panel::Proficiencies) {
            self.art(image, "Dialog6", 0, 0, 65);
            self.art(image, "Dialog9", 0, 40, 120);
            self.draw_badge(image);
            for (i, p) in self
                .proficiency_group()
                .into_iter()
                .skip(self.weapons.page * 6)
                .take(6)
                .enumerate()
            {
                let key = format!("Weapon{}", p.identity);
                if let Some(icon) = self
                    .art
                    .get(&key)
                    .or_else(|| self.art.get("Weapon0"))
                    .and_then(|v| v.first())
                {
                    let icon = image::imageops::resize(
                        icon,
                        37,
                        37,
                        image::imageops::FilterType::Lanczos3,
                    );
                    image::imageops::overlay(image, &icon, 57, 187 + i as i64 * 38);
                }
                for (art, offset) in proficiency_marks(p.level) {
                    self.art(
                        image,
                        art,
                        0,
                        118 + offset[0],
                        188 + i as i64 * 38 + offset[1],
                    );
                }
            }
            // Only a click changes the shown weapon; the first one is the default.
            let chosen = self
                .selected_proficiency
                .and_then(|id| {
                    self.status
                        .as_ref()
                        .and_then(|s| s.proficiencies.iter().find(|p| p.identity == id))
                })
                .or_else(|| self.proficiency_group().first().copied());
            if let (Some(p), Some(status)) = (chosen, &self.status) {
                let name = self
                    .proficiency_names
                    .get(&p.identity)
                    .cloned()
                    .unwrap_or_else(|| format!("Weapon {}", p.identity));
                let required = self
                    .proficiency_exp
                    .get(&(p.level + 1))
                    .copied()
                    .filter(|n| *n > 0);
                let exp = format_proficiency_exp_line(p.experience, required);
                for (i, text) in [
                    format!("{name}: Level {}", p.level),
                    exp,
                    proficiency_hint(p.level, status.character.level),
                ]
                .iter()
                .enumerate()
                {
                    let mut line = RgbaImage::new(174, 18);
                    let size = if i == 2 {
                        proficiency_hint_size(&self.number_font, text)
                    } else {
                        12.
                    };
                    crate::labels::write_sized(
                        &mut line,
                        &self.number_font,
                        text,
                        [0., 0.],
                        size,
                        [255, 255, 255],
                    );
                    image::imageops::overlay(image, &line, 57, 129 + i as i64 * 18);
                }
            }
        }
        if self.panel == Some(Panel::Skills) {
            self.art(image, "Dialog6", 0, 0, 65);
            self.art(image, "Dialog9", 0, 40, 120);
            self.draw_badge(image);
            for (i, skill) in self
                .skill_group(self.skills.category)
                .into_iter()
                .skip(self.skills.page * 6)
                .take(6)
                .enumerate()
            {
                self.skill_icon(
                    image,
                    skill.identity,
                    [57., 187. + i as f32 * 38., 37., 37.],
                );
                for (art, offset) in proficiency_marks(skill.level) {
                    self.art(
                        image,
                        art,
                        0,
                        120 + offset[0],
                        188 + i as i64 * 38 + offset[1],
                    );
                }
            }
            // Only a click selects a skill; hovering shows its tooltip, not this box.
            if let Some(id) = self.viewed_skill.or(self.selected_skill) {
                for (i, text) in self.skill_text(id).iter().enumerate() {
                    // Native description stays in the panel's upper box.
                    let mut line = RgbaImage::new(174, 18);
                    crate::labels::write_sized(
                        &mut line,
                        &self.number_font,
                        text,
                        [0., 0.],
                        12.,
                        [255, 255, 255],
                    );
                    image::imageops::overlay(image, &line, 57, 129 + i as i64 * 18);
                }
            }
        }
        if self.panel == Some(Panel::Settings) {
            let top = 237 + shift / 2;
            // Insert the display controls above the original Help/Close footer.
            let (width, height) = self.art["Dialog10"][0].dimensions();
            self.slice(image, "Dialog10", 0, [0, 0, width, 240], [327, top]);
            for i in 0..DISPLAY_ROWS / 14 {
                self.slice(
                    image,
                    "Dialog10",
                    0,
                    [0, 224, width, 14],
                    [327, top + 240 + i64::from(i * 14)],
                );
            }
            self.slice(
                image,
                "Dialog10",
                0,
                [0, 240, width, height - 240],
                [327, top + 240 + i64::from(DISPLAY_ROWS)],
            );
            let hz = self
                .refresh_hz
                .map_or_else(|| "Display".to_owned(), |hz| format!("{hz} Hz"));
            let frames = self.preferences.frames;
            let value = format!("{} FPS", FPS_CAPS[frames.index]);
            let gold = [255, 222, 164];
            for (text, x, y, color) in [
                ("V-Sync", 383., 235., gold),
                (hz.as_str(), 469., 235., [255, 255, 255]),
                ("Unlimited", 585., 235., gold),
                ("FPS limit", 361., 264., gold),
                (
                    value.as_str(),
                    609.,
                    264.,
                    if frames.unlimited {
                        [154, 166, 174]
                    } else {
                        [255, 255, 255]
                    },
                ),
            ] {
                crate::labels::write(image, &self.font, text, [x, top as f32 + y], color);
            }
            // Reuse the center of the volume rail for the longer FPS track.
            for (offset, src, len) in [(0, 80, 46), (46, 104, 44), (90, 104, 44), (134, 126, 46)] {
                self.slice(
                    image,
                    "Dialog10",
                    0,
                    [src, 39, len, 12],
                    [FPS_TRACK_X as i64 + offset, top + 265],
                );
            }
            self.art(image, "Slider0", 0, frames.thumb() as i64, top + 253);
            // The 5065 MusicSwitch covers the S baked into Dialog10. Move
            // Sound six pixels into the blank space before its slider.
            self.slice(
                image,
                "Dialog10",
                0,
                [229, 36, 6, 16],
                [327 + 184, top + 36],
            );
            self.slice(
                image,
                "Dialog10",
                0,
                [184, 36, 45, 16],
                [327 + 190, top + 36],
            );
        }
        if self.panel == Some(Panel::Shortcuts) {
            let y = shift / 2;
            self.art(image, "Dialog32", 0, 312, 239 + y);
            for (i, name) in ["Inventory", "Status", "Equipment", "Options", "Walk / run"]
                .into_iter()
                .enumerate()
            {
                crate::labels::write(
                    image,
                    &self.font,
                    name,
                    [358.0, 315.0 + y as f32 + i as f32 * 30.0],
                    [255, 230, 100],
                );
                let value = if self.binding_edit == Some(i) {
                    "Press a letter".into()
                } else {
                    char::from(self.preferences.bindings[i]).to_string()
                };
                crate::labels::write(
                    image,
                    &self.font,
                    &value,
                    [456.0, 315.0 + y as f32 + i as f32 * 30.0],
                    [255, 255, 255],
                );
            }
        }
        if self.panel == Some(Panel::Equipment) {
            self.art(image, "Dialog6", 0, 0, 65);
            self.art(image, "Dialog16", 0, 40, 120);
            if self.status.as_ref().is_some_and(|s| {
                crate::item_catalog::offhand_visible(s.character.profession, &s.items)
            }) || self.status.is_none()
                && (character.weapons.len() > 1 || matches!(character.profession, Some(20 | 40)))
            {
                self.art(image, "Image160", 0, 96, 368);
            }
            self.draw_badge(image);
            if let Some(s) = &self.status {
                let rank = s.nobility.as_ref().map_or(0, |n| n.bonus);
                self.draw_noble_equipment(
                    image,
                    rank,
                    matches!(s.character.lookface % 10000, 2001 | 2002),
                );
            }
            equipment_background = Some(image.clone());
        }
        if let Some(Panel::Shop(id)) = self.panel {
            let cp = self.catalog.shops.get(&id).is_some_and(|s| s.currency == 1);
            self.art(image, if cp { "Dialog58" } else { "Dialog11" }, 0, 0, 65);
        }
        match self.panel {
            Some(Panel::Embed(_)) => self.art(image, "Dialog29", 0, 0, 65),
            Some(Panel::Improve) => self.art(image, "Dialog26", 0, 0, 65),
            Some(Panel::Enchant) => self.art(image, "Dialog55", 0, 0, 65),
            Some(Panel::CraftItems) => {
                self.art(image, "Dialog54", 0, 0, 65);
                if self.craft_ui.fuse_preview {
                    let prob = self
                        .status
                        .as_ref()
                        .map_or(0.0, |s| self.craft_ui.fuse_probability(&s.items));
                    crate::labels::write(
                        image,
                        &self.font,
                        &format!("Probability: {prob:.2}%"),
                        [24.0, 65.0 + 54.0],
                        [255, 255, 160],
                    );
                    crate::labels::write(
                        image,
                        &self.font,
                        "Level: 1",
                        [140.0, 65.0 + 54.0],
                        [255, 255, 255],
                    );
                }
            }
            Some(Panel::Compose) => {
                self.art(image, "Dialog51", 0, 0, 65);
                self.art(image, "Image510", 0, 136, 65 + 50);
                self.art(image, "Image510", 0, 136, 65 + 96);
                for i in 0..self.compose_gem_slots() {
                    self.art(image, "Image511", 0, 44 + 48 * i as i64, 65 + 134);
                }
            }
            _ => {}
        }
        if let Some(Panel::Warehouse(id)) = self.panel {
            if let Some(rows) = self.sash_rows(id) {
                self.art(image, "Dialog53", rows - 1, 0, 65);
            } else {
                self.art(image, "Dialog18", 0, 0, 65);
                crate::labels::write(
                    image,
                    &self.font,
                    &format!(
                        "{}{}",
                        crate::currency::text(&self.bank_amount),
                        if self.bank_focus { "|" } else { "" }
                    ),
                    [128.0, 152.0],
                    [255, 255, 255],
                );
                let w = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .filter(|w| w.npc == id);
                let pages = w.map_or(0, |w| w.items.len().div_ceil(20));
                crate::labels::write_sized(
                    image,
                    &self.font,
                    &(self.shop_page + 1).to_string(),
                    [10.0, 65.0 + 168.0],
                    12.0,
                    [255, 255, 255],
                );
                crate::labels::write_sized(
                    image,
                    &self.font,
                    &pages.to_string(),
                    [10.0, 65.0 + 324.0],
                    12.0,
                    [255, 255, 255],
                );
                if let Some(w) = w {
                    let balance = w
                        .balance
                        .map_or_else(|| "--".to_owned(), crate::currency::text);
                    crate::labels::write(
                        image,
                        &self.font,
                        &balance,
                        [130.0, 187.0],
                        [255, 255, 255],
                    );
                }
            }
        }
        if self.inventory {
            self.art(image, "Dialog12", 0, 754, 0);
            for (key, attribute) in [("153-1127", 4), ("153-1129", 30)] {
                let r = self.rect(key);
                self.panel_value(
                    image,
                    &balance_text(self.value(attribute)),
                    [754. + r[0], r[1]],
                    r[2],
                    [255; 3],
                );
            }
        }
        let mut slot_background = image.clone();
        if let Some(background) = equipment_background.take() {
            let left = image::imageops::crop_imm(&background, 0, 65, 272, 438);
            image::imageops::overlay(&mut slot_background, &*left, 0, 65);
        }
        if self.has_item_slots() {
            self.prepare_slots(&slot_background);
        }
    }
}
