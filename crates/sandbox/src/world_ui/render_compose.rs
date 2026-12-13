use super::*;
impl View {
    pub fn render(&mut self, character: &Character) -> (&RgbaImage, u64) {
        if self
            .cache
            .as_ref()
            .is_none_or(|(revision, _)| *revision != self.revision)
        {
            let shift = i64::from(self.height - 768);
            let mut image = RgbaImage::new(1024, self.height);
            let mut pending_tooltip = None;
            let mut gpu_tooltip = None;
            let mut equipment_background = None;
            // Native 0x436338: orb backing, colored gauges, then the four
            // authored frame rectangles. Their alpha supplies the glass sheen.
            self.art(&mut image, "Progress45", 0, 0, 627 + shift);
            let capacities = self.display_capacities();
            let full_health = capacities[1] == Some(0);
            for (key, art, frame, x) in [
                (0, "Progress40", usize::from(full_health) * 2, 4_i64),
                (2, "Progress41", 0, 52_i64),
            ] {
                if key == 2 && full_health {
                    continue;
                }
                let maximum = capacities[key as usize / 2].or_else(|| {
                    (key == 0 && character.maximum_health > 0)
                        .then_some(u64::from(character.maximum_health))
                });
                if let Some(max) = maximum.filter(|v| *v > 0) {
                    let current = self
                        .status
                        .as_ref()
                        .and_then(|s| s.attributes.get(&key).copied())
                        .unwrap_or(u64::from(character.health));
                    let src = &self.art[art][frame];
                    if let Some([sx, sy, w, h]) = gauge_crop(src, current, max) {
                        let width = w.min(if key == 0 {
                            if full_health { 86 } else { 36 }
                        } else {
                            34
                        });
                        let crop = image::imageops::crop_imm(src, sx, sy, width, h);
                        image::imageops::overlay(
                            &mut image,
                            &crop.to_image(),
                            x,
                            681 + shift + i64::from(sy),
                        );
                    }
                }
            }
            if let Some(stamina) = self
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&9))
                .copied()
            {
                self.vertical(
                    &mut image,
                    ("Progress46", 0),
                    [8, 70],
                    [42, 685 + shift],
                    (stamina, 100),
                );
                if stamina > 100 {
                    self.vertical_top_down(
                        &mut image,
                        ("Progress47", 0),
                        [8, 35],
                        [42, 685 + shift],
                        (stamina - 100, 50),
                    );
                }
            }
            self.slice(
                &mut image,
                "Dialog4",
                0,
                [0, 112, 256, 144],
                [0, 624 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                0,
                [0, 0, 256, 54],
                [256, 715 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                1,
                [0, 0, 256, 54],
                [512, 715 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                1,
                [0, 64, 256, 54],
                [768, 715 + shift],
            );
            for frame in 0..4 {
                self.art(
                    &mut image,
                    "Dialog5",
                    frame,
                    82 + frame as i64 * 256,
                    695 + shift,
                );
            }
            if self.actions_open {
                self.art(&mut image, "Dialog22", 0, 283, 628 + shift);
            }
            if let Some(xp) = self
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&28))
                .copied()
            {
                self.vertical(
                    &mut image,
                    ("Progress42", 0),
                    [92, 92],
                    [0, 677 + shift],
                    (xp, 100),
                );
            }
            if let Some((current, maximum)) = self.experience_values().filter(|(_, m)| *m > 0) {
                let width = (u128::from(current.min(maximum)) * 398 / u128::from(maximum)) as u32;
                for y in 0..4_u32 {
                    let color = if y == 0 {
                        [241, 208, 110, 255]
                    } else if y < 3 {
                        [232, 163, 38, 255]
                    } else {
                        [171, 145, 108, 255]
                    };
                    for x in 0..width {
                        image.put_pixel(99 + x, 724 + self.height - 768 + y, image::Rgba(color));
                    }
                }
            }
            if self.panel == Some(Panel::Status) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog7", 0, 40, 120);
                self.draw_badge(&mut image);
                if self.details {
                    self.art(&mut image, "Dialog31", 0, 49, 314);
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
                        && ["132-1137", "132-1566", "132-1567", "132-1568", "132-1569"]
                            .contains(&key)
                    {
                        continue;
                    }
                    let r = self.rect(key);
                    crate::labels::write(
                        &mut image,
                        &self.font,
                        &value,
                        [40.0 + r[0], 120.0 + r[1]],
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
                        crate::labels::write(
                            &mut image,
                            &self.font,
                            combat
                                .as_ref()
                                .map_or("--", |values| values[index].as_str()),
                            [40.0 + r[0], 120.0 + r[1]],
                            [255, 255, 255],
                        );
                    }
                }
            }
            if self.panel == Some(Panel::Proficiencies) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog9", 0, 40, 120);
                self.draw_badge(&mut image);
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
                        image::imageops::overlay(&mut image, &icon, 57, 187 + i as i64 * 38);
                    }
                    for (art, offset) in proficiency_marks(p.level) {
                        self.art(
                            &mut image,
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
                if let Some(p) = chosen {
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
                        "Weapon proficiency can be increased.".to_owned(),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let mut line = RgbaImage::new(174, 18);
                        crate::labels::write_sized(
                            &mut line,
                            &self.number_font,
                            text,
                            [0., 0.],
                            12.,
                            [255, 255, 255],
                        );
                        image::imageops::overlay(&mut image, &line, 57, 129 + i as i64 * 18);
                    }
                }
            }
            if self.panel == Some(Panel::Skills) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog9", 0, 40, 120);
                self.draw_badge(&mut image);
                for (i, skill) in self
                    .skill_group(self.skills.category)
                    .into_iter()
                    .skip(self.skills.page * 6)
                    .take(6)
                    .enumerate()
                {
                    self.skill_icon(
                        &mut image,
                        skill.identity,
                        [57., 187. + i as f32 * 38., 37., 37.],
                    );
                    for (art, offset) in proficiency_marks(skill.level) {
                        self.art(
                            &mut image,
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
                        image::imageops::overlay(&mut image, &line, 57, 129 + i as i64 * 18);
                    }
                }
            }
            if self.panel == Some(Panel::Settings) {
                self.art(&mut image, "Dialog10", 0, 327, 237 + shift / 2);
            }
            if self.panel == Some(Panel::Shortcuts) {
                let y = shift / 2;
                self.art(&mut image, "Dialog32", 0, 312, 239 + y);
                for (i, name) in ["Inventory", "Status", "Equipment", "Options", "Walk / run"]
                    .into_iter()
                    .enumerate()
                {
                    crate::labels::write(
                        &mut image,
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
                        &mut image,
                        &self.font,
                        &value,
                        [456.0, 315.0 + y as f32 + i as f32 * 30.0],
                        [255, 255, 255],
                    );
                }
            }
            if self.panel == Some(Panel::Equipment) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog16", 0, 40, 120);
                if self.status.as_ref().is_some_and(|s| {
                    crate::item_catalog::offhand_visible(s.character.profession, &s.items)
                }) || self.status.is_none()
                    && (character.weapons.len() > 1
                        || matches!(character.profession, Some(20 | 40)))
                {
                    self.art(&mut image, "Image160", 0, 95, 369);
                }
                self.draw_badge(&mut image);
                equipment_background = Some(image.clone());
            }
            if let Some(Panel::Shop(id)) = self.panel {
                let cp = self.catalog.shops.get(&id).is_some_and(|s| s.currency == 1);
                self.art(
                    &mut image,
                    if cp { "Dialog58" } else { "Dialog11" },
                    0,
                    0,
                    65,
                );
            }
            if let Some(Panel::Warehouse(id)) = self.panel {
                self.art(&mut image, "Dialog18", 0, 0, 65);
                crate::labels::write(
                    &mut image,
                    &self.font,
                    &format!(
                        "{}{}",
                        crate::currency::text(&self.bank_amount),
                        if self.bank_focus { "|" } else { "" }
                    ),
                    [128.0, 152.0],
                    [255, 255, 255],
                );
                if let Some(w) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .filter(|w| w.npc == id)
                {
                    let balance = w
                        .balance
                        .map_or_else(|| "--".to_owned(), crate::currency::text);
                    crate::labels::write(
                        &mut image,
                        &self.font,
                        &balance,
                        [130.0, 187.0],
                        [255, 255, 255],
                    );
                }
            }
            if self.inventory {
                self.art(&mut image, "Dialog12", 0, 754, 0);
                crate::labels::write(
                    &mut image,
                    &self.font,
                    &balance_text(self.value(4)),
                    [874.0, 386.0],
                    [255, 255, 255],
                );
                crate::labels::write(
                    &mut image,
                    &self.font,
                    &balance_text(self.value(30)),
                    [874.0, 420.0],
                    [255, 255, 255],
                );
            }
            let mut slot_background = image.clone();
            if let Some(background) = equipment_background.take() {
                let left = image::imageops::crop_imm(&background, 0, 65, 272, 438);
                image::imageops::overlay(&mut slot_background, &*left, 0, 65);
            }
            if self.inventory || self.panel == Some(Panel::Equipment) {
                self.prepare_slots(&slot_background);
            }
            for (action, rect, art) in self.content_buttons() {
                if let Action::Social(social) = action {
                    self.art(
                        &mut image,
                        &format!("ButtonA{}", social.id()),
                        usize::from(self.pressed == Some(action)),
                        rect[0] as i64,
                        rect[1] as i64,
                    );
                }
                if let Action::Hotbar(index) = action {
                    match self.hotbar.slots[usize::from(index)] {
                        Some(crate::hotbar::Binding::Social(social)) => self.art(
                            &mut image,
                            &format!("ButtonA{}", social.id()),
                            0,
                            rect[0] as i64 + 3,
                            rect[1] as i64 + 5,
                        ),
                        Some(crate::hotbar::Binding::Consumable(kind)) => {
                            let color = self.bound_item(usize::from(index)).map_or(3, |i| i.color);
                            self.item_icon(&mut image, kind, color, rect);
                            let count = self.status.as_ref().map_or(0, |s| {
                                s.items
                                    .iter()
                                    .filter(|i| i.slot == 0 && i.kind == kind)
                                    .count()
                            });
                            crate::labels::write_sized(
                                &mut image,
                                &self.font,
                                &count.to_string(),
                                [rect[0] + 1., rect[1] + 1.],
                                12.,
                                [0, 0, 0],
                            );
                            crate::labels::write_sized(
                                &mut image,
                                &self.font,
                                &count.to_string(),
                                [rect[0], rect[1]],
                                12.0,
                                if count == 0 {
                                    [150, 150, 150]
                                } else {
                                    [255, 255, 255]
                                },
                            );
                        }
                        None => {}
                    }
                }
                if matches!(action, Action::CloseBattlePower | Action::BattleHelp) {
                    continue;
                }
                if let Action::Stored(id) = action
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .and_then(|w| w.items.iter().find(|i| i.identity == id))
                {
                    self.item_icon(&mut image, item.kind, item.color(), rect);
                }

                if let Action::Offer(id) = action {
                    self.item_icon(&mut image, id, 3, rect);
                }
                if (matches!(action,Action::Offer(id) if self.selected_offer==Some(id)))
                    || (matches!(action,Action::Stored(id) if self.selected_stored==Some(id)))
                {
                    selection_border(&mut image, rect);
                }
                if let Action::Item(id) = action
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == id))
                {
                    self.item_icon(&mut image, item.kind, item.color, rect);
                    if self
                        .selected_item
                        .is_some_and(|(selected, _)| selected == id)
                    {
                        selection_border(&mut image, rect);
                        for x in rect[0] as u32..(rect[0] + rect[2]) as u32 {
                            for y in [rect[1] as u32, (rect[1] + rect[3] - 1.0) as u32] {
                                if x < image.width() && y < image.height() {
                                    image.put_pixel(x, y, image::Rgba([255, 220, 70, 255]));
                                }
                            }
                        }
                    }
                }
                if art.is_empty() {
                    continue;
                }
                let selected = match action {
                    Action::ShopRepair => self.repair,
                    Action::RoleTab => self.panel == Some(Panel::Status),
                    Action::Equipment => self.panel == Some(Panel::Equipment),
                    Action::Proficiencies => self.panel == Some(Panel::Proficiencies),
                    Action::Skills => self.panel == Some(Panel::Skills),
                    Action::SkillCategory(category) => {
                        let tab = if self.panel == Some(Panel::Proficiencies) {
                            self.weapons
                        } else {
                            self.skills
                        };
                        tab.category == category
                    }
                    Action::Name => self.preferences.show_names,
                    Action::Counter => self.preferences.counter,
                    Action::WalkRunToggle => self.running,
                    Action::MinimapToggle => self.minimap_visible,
                    Action::InspectEquipment => self.inspect_mode,
                    Action::ScreenMoveToggle => self.screen_move,
                    _ => self.pressed == Some(action),
                };
                self.art(
                    &mut image,
                    art,
                    usize::from(selected),
                    rect[0] as i64,
                    rect[1] as i64,
                );
            }
            if self.panel == Some(Panel::Settings) {
                for (x, v) in [
                    (407.0, self.preferences.music),
                    (563.0, self.preferences.sound),
                ] {
                    self.art(
                        &mut image,
                        "Slider0",
                        0,
                        (x + 92.0 * v) as i64,
                        265 + shift / 2,
                    );
                }
            }
            if let Some(action) = self
                .hover
                .filter(|_| !self.drag.as_ref().is_some_and(|d| d.active))
                .filter(|action| self.tooltip_allowed(*action))
            {
                let xp_text = format!("XP: {} / 100", self.value(28));
                let stamina = self.value(9);
                let stamina_num = self
                    .status
                    .as_ref()
                    .and_then(|s| s.attributes.get(&9).copied())
                    .unwrap_or(0);
                let flags = self
                    .status
                    .as_ref()
                    .and_then(|s| s.attributes.get(&26).copied())
                    .unwrap_or(0);
                let stamina_max = if flags & (1_u64 << 33) != 0 || stamina_num > 100 {
                    150
                } else {
                    100
                };
                let stamina_text = format!("Stamina: {stamina} / {stamina_max}");
                let experience_text = self.experience_values().map_or_else(
                    || format!("EXP: {}", self.value(5)),
                    |(v, m)| format_level_exp_tooltip(v, m),
                );
                let gauge_text = if matches!(action, Action::Health | Action::Mana) {
                    let index = usize::from(action == Action::Mana);
                    let current = self
                        .status
                        .as_ref()
                        .and_then(|s| s.attributes.get(&[0, 2][index]))
                        .copied()
                        .unwrap_or(if index == 0 {
                            u64::from(character.health)
                        } else {
                            0
                        });
                    Some(format!(
                        "{}: {} / {}",
                        if index == 0 { "Health" } else { "Mana" },
                        current,
                        self.display_capacities()[index]
                            .map_or_else(|| "?".into(), |v| v.to_string())
                    ))
                } else {
                    None
                };
                let mut item_lines = if let Action::Hotbar(index) = action {
                    self.bound_item(usize::from(index))
                        .map(|i| self.catalog.tooltip(i))
                } else if let Action::Item(id) = action {
                    self.status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == id))
                        .map(|i| self.catalog.tooltip(i))
                } else if let Action::InspectedItem(id) = action {
                    self.status
                        .as_ref()
                        .and_then(|s| s.inspected_equipment.as_ref())
                        .and_then(|e| e.items.iter().find(|i| i.identity == id))
                        .map(|i| self.catalog.tooltip(i))
                } else if let Action::Offer(kind) = action {
                    let currency = if let Some(Panel::Shop(id)) = self.panel {
                        self.catalog.shops.get(&id).map_or(0, |s| s.currency)
                    } else {
                        0
                    };
                    Some(self.catalog.offer_tooltip(kind, currency))
                } else {
                    None
                };
                if let Action::Item(id) = action
                    && matches!(self.panel,Some(Panel::Shop(npc)) if self.catalog.shops.get(&npc).is_some_and(|s|s.currency==0))
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == id && i.slot == 0))
                    && let Some(price) = self.catalog.sell_price(item)
                    && let Some(lines) = &mut item_lines
                {
                    lines.push(crate::item_catalog::TooltipLine {
                        text: format!("Sell at: {}", crate::currency::text(price)),
                        color: [255, 255, 0],
                    });
                }
                let item_text = item_lines
                    .as_ref()
                    .and_then(|l| l.first())
                    .map(|l| l.text.clone());
                let offer_text = if let Action::Offer(id) = action {
                    self.catalog
                        .items
                        .get(&id)
                        .map(|i| {
                            let cp=matches!(self.panel,Some(Panel::Shop(shop)) if self.catalog.shops.get(&shop).is_some_and(|s|s.currency==1));
                            format!("{} - {} {}",i.name,crate::currency::text(if cp {i.cp_price}else{i.price}),if cp {"CPs"}else{"silver"})
                        })
                } else {
                    None
                };
                let stored_text = if let Action::Stored(id) = action {
                    self.status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .and_then(|w| w.items.iter().find(|i| i.identity == id))
                        .map(|i| self.catalog.name(i.kind))
                } else {
                    None
                };
                let allocation_text = match action {
                    Action::Allocate(index) => Some(format!(
                        "Allocate one {} point. {} available",
                        ["Strength", "Agility", "Vitality", "Spirit"][usize::from(index.min(3))],
                        self.available_points(),
                    )),
                    _ => None,
                };
                let text = match action {
                    // Original English string table (StrRes.ini): 10318 and 10324.
                    Action::Proficiencies => "Proficiency",
                    Action::Skills => "Skills",
                    Action::Proficiency(_)
                    | Action::SelectSkill(_)
                    | Action::SkillPage(_)
                    | Action::SkillTray
                    | Action::SkillCategory(_)
                    | Action::TrayPage(_)
                    | Action::TraySkill(_) => "",
                    Action::PurchaseAmount
                    | Action::PurchaseMore(_)
                    | Action::PurchaseConfirm
                    | Action::PurchaseCancel => "",
                    Action::Entry(entry) => entry.name(),
                    Action::ShopRepair => "Repair",
                    Action::ShopHelp => "Help",
                    Action::Actions => "Actions",
                    Action::CloseActions => "Close",
                    Action::Social(social) => social.name(),
                    Action::Hotbar(_) => item_text.as_deref().unwrap_or("Shortcut"),
                    Action::Stored(_) => stored_text.as_deref().unwrap_or("Stored item"),
                    Action::BankAmount => "Silver amount",
                    Action::DepositMoney => "Deposit silver",
                    Action::WithdrawMoney => "Withdraw silver",
                    Action::ClearChat => "Clear received messages",
                    Action::Shortcuts => "Keyboard shortcuts",
                    Action::Binding(_) => "Click, then press a letter to change this shortcut",
                    Action::ResetBindings => "Restore default shortcuts",
                    Action::Offer(_) => offer_text.as_deref().unwrap_or("Unknown offer"),
                    Action::ShopPrevious => "Previous page",
                    Action::ShopNext => "Next page",
                    Action::ConfirmDrop => "Drop this item on the ground",
                    Action::CancelDrop => "Keep this item",
                    Action::Inventory => "Inventory",
                    Action::Equipment => "Equipment",
                    Action::Item(_) => item_text.as_deref().unwrap_or("Item unavailable"),
                    Action::Allocate(_) => {
                        allocation_text.as_deref().unwrap_or("Allocate one point")
                    }
                    Action::BattlePower => "Battle power evaluation",
                    Action::BattleHelp => "Battle power help",
                    Action::Health | Action::Mana => gauge_text.as_deref().unwrap_or(""),
                    Action::Xp => xp_text.as_str(),
                    Action::Stamina => stamina_text.as_str(),
                    Action::Experience => experience_text.as_str(),
                    Action::Status => "Character status",
                    Action::Settings => "Options",
                    Action::Close | Action::CloseTop | Action::CloseBattlePower => "Close",
                    Action::RoleTab => "Character information",
                    Action::Details => "Detailed information",
                    Action::Base => "Basic information",
                    Action::Exit => "Exit game",
                    Action::Name => "Show character names",
                    Action::Counter => "Kill counter",
                    Action::Music => "Music volume",
                    Action::Sound => "Sound volume",
                    Action::Window800 => "800 x 600 window",
                    Action::Window1024 => "1024 x 768 window",
                    Action::Fullscreen | Action::FullscreenAlt => "Full screen",
                    Action::FullShadow => "Full shadows",
                    Action::SimpleShadow => "Simple shadows",
                    Action::Help => "Help",
                    Action::StatusIcon(_) => "",
                    Action::WalkRunToggle => "Switch between Walk and Run",
                    Action::MinimapToggle => "Show / Hide Minimap",
                    Action::InspectEquipment => "Inspect Equipment",
                    Action::ScreenMoveToggle => "Screen Movement",
                    Action::ChatSlider => "Adjust visible chat lines",
                    Action::CheckBroadcast => "Check Broadcast messages.",
                    Action::CloseBroadcast | Action::CloseInspect => "Close",
                    Action::PathFinding | Action::PathCategory(_) | Action::PathSub(_) => "",
                    Action::InspectedItem(_) => "Inspected equipment",
                    Action::Unavailable(name) => name,
                };
                'tooltip: {
                    let Some((_, rect, _)) = self
                        .buttons()
                        .into_iter()
                        .rev()
                        .find(|(a, _, _)| *a == action)
                    else {
                        break 'tooltip;
                    };
                    let item_tip = item_lines.is_some();
                    let lines = item_lines.unwrap_or_else(|| {
                        if let Action::StatusIcon(id) = action {
                            return self.status_icon_lines(id);
                        }
                        if let Some(id) = tooltip_skill_id(action, self.selected_skill) {
                            return self
                                .skill_text(id)
                                .into_iter()
                                .map(|text| crate::item_catalog::TooltipLine {
                                    text,
                                    color: [255, 255, 255],
                                })
                                .collect();
                        }
                        if let Some(mark) = self.path_mark_text(action) {
                            return mark
                                .lines()
                                .map(|line| crate::item_catalog::TooltipLine {
                                    text: line.to_owned(),
                                    color: [255, 255, 255],
                                })
                                .collect();
                        }
                        vec![crate::item_catalog::TooltipLine {
                            text: text.to_owned(),
                            color: [255, 255, 220],
                        }]
                    });
                    // A control without text has no tooltip, not an empty box.
                    let lines = visible_lines(lines);
                    if lines.is_empty() {
                        break 'tooltip;
                    }
                    let font =
                        if item_tip || tooltip_skill_id(action, self.selected_skill).is_some() {
                            &self.number_font
                        } else {
                            &self.font
                        };
                    // Status notes are long paragraphs; give them a wider box.
                    let wrap_width = if matches!(action, Action::StatusIcon(_)) {
                        300.0
                    } else {
                        240.0
                    };
                    let row_height = if matches!(action, Action::StatusIcon(_)) {
                        15u32
                    } else {
                        18
                    };
                    let mut wrapped = Vec::new();
                    for line in lines {
                        if let Some(rows) = crate::unicode_text::wrap(
                            &line.text,
                            wrap_width,
                            12.,
                            crate::unicode_text::Style::Sans,
                        ) {
                            wrapped.extend(rows.into_iter().map(|row| (row, line.color)));
                            continue;
                        }
                        let mut row = String::new();
                        for word in line.text.split_whitespace() {
                            let next = if row.is_empty() {
                                word.to_owned()
                            } else {
                                format!("{row} {word}")
                            };
                            let width = next
                                .chars()
                                .map(|c| font.metrics(c, 12.0).advance_width)
                                .sum::<f32>();
                            if width > wrap_width && !row.is_empty() {
                                wrapped.push((std::mem::take(&mut row), line.color));
                            }
                            if !row.is_empty() {
                                row.push(' ');
                            }
                            row.push_str(word);
                        }
                        if !row.is_empty() {
                            wrapped.push((row, line.color));
                        }
                    }
                    let text_x = if item_tip { 72.0 } else { 5.0 };
                    let width = (wrapped
                        .iter()
                        .map(|(l, _)| {
                            crate::unicode_text::width(l, 12., crate::unicode_text::Style::Sans)
                                .unwrap_or_else(|| {
                                    l.chars()
                                        .map(|c| font.metrics(c, 12.0).advance_width)
                                        .sum::<f32>()
                                })
                        })
                        .fold(0.0, f32::max)
                        + text_x
                        + 6.0)
                        .ceil() as u32;
                    let width = width.min(self.width).max(if item_tip { 160 } else { 1 });
                    let height = (wrapped.len() as u32 * row_height + 8)
                        .max(if item_tip { 72 } else { 1 })
                        .min(self.height - 8);
                    let rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
                    let [x, y] = self.tooltip_origin([width, height], rect);
                    let status_tip = matches!(action, Action::StatusIcon(_));
                    let mut tip = RgbaImage::from_pixel(
                        width,
                        height,
                        if status_tip {
                            image::Rgba([18, 18, 12, 185])
                        } else {
                            image::Rgba([28, 28, 28, 176])
                        },
                    );
                    if item_tip {
                        selection_border(&mut tip, [0., 0., width as f32, height as f32]);
                    } else if status_tip {
                        border_rgba(
                            &mut tip,
                            [0., 0., width as f32, height as f32],
                            image::Rgba([205, 205, 205, 255]),
                        );
                    }
                    let tip_item = match action {
                        Action::Item(id) => self
                            .status
                            .as_ref()
                            .and_then(|s| s.items.iter().find(|i| i.identity == id)),
                        Action::InspectedItem(id) => self
                            .status
                            .as_ref()
                            .and_then(|s| s.inspected_equipment.as_ref())
                            .and_then(|e| e.items.iter().find(|i| i.identity == id)),
                        Action::Hotbar(index) => self.bound_item(usize::from(index)),
                        _ => None,
                    };
                    if let Some(item) = tip_item {
                        self.item_icon(&mut tip, item.kind, item.color, [4.0, 5.0, 64.0, 64.0]);
                    } else if let Action::Offer(kind) = action {
                        self.item_icon(&mut tip, kind, 3, [4., 5., 64., 64.]);
                    }
                    for (i, (line, color)) in wrapped.iter().enumerate() {
                        if 4 + i as u32 * row_height + 14 > height {
                            break;
                        }
                        crate::labels::write_sized(
                            &mut tip,
                            font,
                            line,
                            [
                                crate::unicode_text::right_aligned_x(
                                    line,
                                    12.,
                                    crate::unicode_text::Style::Sans,
                                    text_x,
                                    width as f32 - text_x - 6.,
                                ),
                                4.0 + (i as u32 * row_height) as f32,
                            ],
                            12.0,
                            *color,
                        );
                    }
                    if self.gpu_pointer {
                        gpu_tooltip = Some((tip, rect));
                    } else {
                        pending_tooltip = Some((tip, x, y));
                    }
                }
            }
            let mut image = if self.width > 1024 {
                let mut wide = footer_backing(&image, self.width);
                let status = matches!(
                    self.panel,
                    Some(
                        Panel::Status
                            | Panel::Equipment
                            | Panel::Skills
                            | Panel::Proficiencies
                            | Panel::Shop(_)
                            | Panel::Warehouse(_)
                    )
                )
                .then(|| {
                    let width = self.left_panel_width();
                    let status = image::imageops::crop_imm(&image, 0, 65, width, 438).to_image();
                    for y in 65..503 {
                        for x in 0..width {
                            image.put_pixel(x, y, image::Rgba([0; 4]));
                        }
                    }
                    status
                });
                let inventory = self.inventory.then(|| {
                    let panel = image::imageops::crop_imm(&image, 754, 0, 270, 502).to_image();
                    for y in 0..502 {
                        for x in 754..1024 {
                            image.put_pixel(x, y, image::Rgba([0; 4]));
                        }
                    }
                    panel
                });
                image::imageops::overlay(&mut wide, &image, i64::from((self.width - 1024) / 2), 0);
                if let Some(panel) = inventory {
                    image::imageops::overlay(&mut wide, &panel, i64::from(self.width - 270), 0);
                }
                // The original left edge was clipped by the game window.
                // Reflect only the gold right rim about the orb's authored
                // center to close its missing left rim in the exposed gutter.
                let cap = exposed_gauge_rim(&self.art["Dialog4"][0]);
                image::imageops::overlay(
                    &mut wide,
                    &cap,
                    i64::from((self.width - 1024) / 2) - 6,
                    668 + i64::from(self.height - 768),
                );
                if let Some(status) = status {
                    image::imageops::overlay(&mut wide, &status, 0, 65);
                }
                wide
            } else {
                image
            };
            self.draw_chat(&mut image);
            self.draw_viewport_controls(&mut image);
            self.draw_skill_controls(&mut image);
            // Software portraits are evidence only; native redraws animate the
            // cached slot patches on the GPU without changing the HUD bitmap.
            if (self.panel == Some(Panel::Equipment) || self.inventory) && self.portrait.is_some() {
                for slot in &self.slot_frames {
                    image::imageops::overlay(
                        &mut image,
                        &slot.frames[0],
                        slot.rect[0] as i64
                            + if slot.rect[0] >= 754.0 {
                                i64::from(self.width - 1024)
                            } else {
                                0
                            },
                        slot.rect[1] as i64,
                    );
                }
            }
            if self.battle_power {
                self.draw_battle_power(&mut image);
            }
            if self.panel == Some(Panel::Equipment)
                && let Some(portrait) = &self.portrait
            {
                image::imageops::overlay(
                    &mut image,
                    portrait,
                    crate::paperdoll::ORIGIN[0],
                    crate::paperdoll::ORIGIN[1],
                );
            }
            self.underlay = Some(image.clone());
            let mut foreground = RgbaImage::new(self.width, self.height);
            let mut has_foreground = false;
            if self.purchase.is_some() {
                self.draw_purchase(&mut foreground);
                has_foreground = true;
            } else if self.drop_confirmation.is_some() {
                self.draw_drop(&mut foreground);
                has_foreground = true;
            } else if let Some((tip, x, y)) = pending_tooltip {
                image::imageops::overlay(&mut foreground, &tip, i64::from(x), i64::from(y));
                has_foreground = true;
            }
            self.foreground = has_foreground.then_some(foreground);
            // A modal confirmation replaces the tooltip, as in the baked chain.
            self.tooltip = if self.purchase.is_some() || self.drop_confirmation.is_some() {
                None
            } else {
                gpu_tooltip
            };

            if let Some(drag) = self.drag.as_ref().filter(|d| d.active && !self.gpu_pointer) {
                let image = self
                    .foreground
                    .get_or_insert_with(|| RgbaImage::new(self.width, self.height));
                if let DragSource::Shortcut {
                    binding: crate::hotbar::Binding::Social(social),
                    ..
                } = &drag.source
                {
                    if let Some(frames) = self.art.get(&format!("ButtonA{}", social.id())) {
                        image::imageops::overlay(
                            image,
                            &frames[0],
                            (self.cursor[0] - 17.0) as i64,
                            (self.cursor[1] - 17.0) as i64,
                        );
                    }
                } else if let Some(icon) = self.catalog.icons.get(
                    &self
                        .catalog
                        .icon_key(drag.source.icon().0, drag.source.icon().1),
                ) {
                    image::imageops::overlay(
                        image,
                        icon,
                        (self.cursor[0] - 20.0) as i64,
                        (self.cursor[1] - 20.0) as i64,
                    );
                }
            }
            if let Some(foreground) = &self.foreground {
                image::imageops::overlay(&mut image, foreground, 0, 0);
            }
            self.cache = Some((self.revision, image));
        }
        let (revision, image) = self.cache.as_ref().expect("HUD composed");
        (image, *revision)
    }
}
