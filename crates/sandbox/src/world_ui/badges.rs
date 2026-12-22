use super::*;
use sandbox_net::battle_power::{Components, equipment_rows, item_points};

impl PowerPage {
    fn score(self, bp: Components) -> u32 {
        match self {
            Self::Quality => bp.quality,
            Self::Sockets => bp.sockets,
            Self::Gems => bp.gems,
            Self::Upgrades => bp.upgrades,
            Self::Other => bp.other,
        }
    }

    fn description(self, n: u32) -> String {
        match self {
            Self::Quality => {
                ["Normal", "Refined", "Unique", "Elite", "Super"][n.min(4) as usize].into()
            }
            Self::Sockets if n == 0 => "No Sockets".into(),
            Self::Sockets => format!("{n} Socket"),
            Self::Gems if n == 0 => "No Super Gems".into(),
            Self::Gems => format!("{n} Super Gem"),
            Self::Upgrades if n == 0 => "No Bonus".into(),
            Self::Upgrades | Self::Other => format!("+{n}"),
        }
    }
}

impl View {
    pub(super) fn over_power_panel(&self, p: [f32; 2]) -> bool {
        inside(p, [262., 95., 257., 408.])
            || self.power_page.is_some() && inside(p, [519., 95., 292., 440.])
    }

    pub(super) fn power_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let mut controls = Vec::new();
        if let Some(status) = &self.status {
            for (key, page) in [
                ("286-1466", PowerPage::Quality),
                ("286-1467", PowerPage::Sockets),
                ("286-1468", PowerPage::Gems),
                ("286-1469", PowerPage::Upgrades),
                ("286-1470", PowerPage::Other),
            ] {
                if page == PowerPage::Other && sandbox_net::battle_power::other_bonus(status) == 0 {
                    continue;
                }
                let mut r = self.rect(key);
                r[0] += 262.;
                r[1] += 95.;
                controls.push((Action::PowerDetails(page), r, "Button601"));
            }
        }
        if self.power_page.is_some() {
            controls.push((Action::PowerDetailsHelp, [569., 480., 63., 20.], "Button4"));
            controls.push((Action::ClosePowerDetails, [669., 480., 63., 20.], "Button3"));
        }
        controls
    }

    pub(super) fn panel_value(
        &self,
        image: &mut RgbaImage,
        text: &str,
        at: [f32; 2],
        width: f32,
        color: [u8; 3],
    ) {
        let measured = crate::labels::width_at(&self.number_font, text, 12.);
        let size = 12. * ((width - 2.) / measured.max(1.)).min(1.);
        crate::labels::write_sized(
            image,
            &self.number_font,
            text,
            [at[0], at[1] + 12. - size],
            size,
            color,
        );
    }

    fn draw_power_details(
        &self,
        image: &mut RgbaImage,
        page: PowerPage,
        status: &sandbox_net::state::Snapshot,
        bp: Components,
    ) {
        self.art(image, "Dialog61", 0, 519, 95);
        let rows = equipment_rows(&status.items);
        let rank = status.nobility.as_ref().map_or(0, |n| n.bonus);
        let share = status.social.guide.confirmed_share.unwrap_or(0);
        for (index, item) in rows.into_iter().enumerate() {
            let y = 95. + 45. * index as f32;
            let mut color = [255; 3];
            let (name, description, score) = if page == PowerPage::Other {
                if index == 0 && rank > 0 {
                    let female = matches!(status.character.lookface % 10000, 2001 | 2002);
                    if let Some(art) = Self::rank_art(rank, female) {
                        self.art(image, &format!("nob_{art}32"), 0, 546, 135);
                    }
                    let title = match rank {
                        12 if female => "Queen",
                        12 => "King",
                        9 => "Prince",
                        7 => "Duke",
                        5 => "Earl",
                        3 => "Baron",
                        1 => "Knight",
                        _ => "",
                    };
                    color = [255, 255, 128];
                    (title.to_owned(), page.description(rank), rank)
                } else if index == 1 && share > 0 {
                    ("Share Percentage".into(), String::new(), share)
                } else {
                    (String::new(), String::new(), 0)
                }
            } else if let Some(i) = item {
                self.item_icon(image, i.kind, i.color, [546., y + 40., 32., 32.]);
                let mut name = self.catalog.name(i.kind);
                let quality = (i.kind % 10).saturating_sub(5);
                if quality > 0 {
                    name = format!("{} {name}", PowerPage::Quality.description(quality));
                }
                if let Some(points) = item_points(i) {
                    let score = page.score(points);
                    // 0x4145ef uses the item's grade on all four equipment pages.
                    color = match points.quality {
                        _ if index == 5 && i.slot == 4 => [119; 3],
                        1 => [94, 135, 202],
                        2 => [0, 255, 0],
                        3 => [232, 4, 253],
                        4 => [235, 229, 127],
                        _ => [255; 3],
                    };
                    (name, page.description(score), score)
                } else {
                    color = [119; 3];
                    (name, "Damaged".into(), 0)
                }
            } else {
                ("No equipment".into(), "None".into(), 0)
            };
            self.panel_value(image, &name, [589., y + 52.], 100., color);
            if crate::labels::width_at(&self.number_font, &description, 12.) > 48.
                && let Some((first, last)) = description.rsplit_once(' ')
            {
                self.panel_value(image, first, [697., y + 46.], 46., color);
                self.panel_value(image, last, [697., y + 58.], 46., color);
            } else {
                self.panel_value(image, &description, [697., y + 55.], 46., color);
            }
            self.panel_value(image, &score.to_string(), [759., y + 55.], 29., [255; 3]);
        }
        self.panel_value(
            image,
            &page.score(bp).to_string(),
            [719., 450.],
            55.,
            [255; 3],
        );
    }
    pub(super) fn draw_badge(&self, image: &mut RgbaImage) {
        if let Some(status) = &self.status {
            self.draw_power_number(
                image,
                &self.status_digits,
                sandbox_net::battle_power::calculate(status)
                    .total()
                    .to_string(),
                [0., 65.],
            );
        }
    }
    pub(super) fn draw_power_number(
        &self,
        image: &mut RgbaImage,
        digits: &[Option<RgbaImage>; 10],
        value: String,
        offset: [f32; 2],
    ) {
        let glyphs = value
            .bytes()
            .filter_map(|b| digits.get(usize::from(b.checked_sub(b'0')?))?.as_ref());
        if !value.is_empty() && glyphs.clone().count() == value.len() {
            // Conquer 0x44a106: start at 37 - 7 * digit count, step 40 * 0.3.
            let mut center = offset[0] + 37. - 7. * value.len() as f32;
            for glyph in glyphs {
                image::imageops::overlay(
                    image,
                    glyph,
                    (center - 8.).round() as i64,
                    (offset[1] + 18.).round() as i64,
                );
                center += 12.;
            }
            return;
        }
        let width = value
            .chars()
            .map(|c| self.number_font.metrics(c, 25.0).advance_width)
            .sum::<f32>();
        crate::labels::write_sized(
            image,
            &self.number_font,
            &value,
            [offset[0] + (29.5 - width * 0.5).max(1.0), offset[1] + 19.5],
            25.0,
            [255; 3],
        );
    }
    pub(super) fn draw_battle_power(&self, image: &mut RgbaImage) {
        self.art(image, "Dialog60", 0, 262, 95);
        self.art(
            image,
            "Button4",
            usize::from(self.pressed == Some(Action::BattleHelp)),
            312,
            445,
        );
        if let Some(s) = &self.status {
            let bp = sandbox_net::battle_power::calculate(s);
            self.panel_value(
                image,
                &format!("Level {}", bp.level),
                [442., 143.],
                56.,
                [255; 3],
            );
            self.panel_value(
                image,
                &(bp.rebirth / 5).to_string(),
                [442., 179.],
                56.,
                [255; 3],
            );
            for (value, y) in [
                (bp.level, 48),
                (bp.rebirth, 84),
                (bp.quality, 120),
                (bp.sockets, 156),
                (bp.gems, 192),
                (bp.upgrades, 228),
                (bp.other, 264),
                (bp.total(), 310),
            ] {
                crate::labels::write(
                    image,
                    &self.number_font,
                    &value.to_string(),
                    [402.0, 95.0 + y as f32],
                    [255, 255, 255],
                );
            }
            if let Some(page) = self.power_page {
                self.draw_power_details(image, page, s, bp);
            }
        }
        for (action, rect, art) in self.power_buttons() {
            self.art(
                image,
                art,
                usize::from(self.pressed == Some(action)),
                rect[0] as i64,
                rect[1] as i64,
            );
        }
        self.art(
            image,
            "Button3",
            usize::from(self.pressed == Some(Action::CloseBattlePower)),
            412,
            445,
        );
    }
}
