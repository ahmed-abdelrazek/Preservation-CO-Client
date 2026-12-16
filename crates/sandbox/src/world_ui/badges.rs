use super::*;
impl View {
    pub(super) fn draw_badge(&self, image: &mut RgbaImage) {
        if let Some(status) = &self.status {
            self.draw_power_number(
                image,
                sandbox_net::battle_power::calculate(status)
                    .total()
                    .to_string(),
                [0., 65.],
            );
        }
    }
    pub(super) fn draw_power_number(&self, image: &mut RgbaImage, value: String, offset: [f32; 2]) {
        let glyphs: Vec<&RgbaImage> = value
            .bytes()
            .filter_map(|b| {
                b.checked_sub(b'0')
                    .and_then(|i| self.count_b.get(usize::from(i))?.as_ref())
            })
            .collect();
        if glyphs.len() == value.len() && !glyphs.is_empty() {
            // Conquer 0x44a106: start at 37 - 7 * digit count, step 40 * 0.3.
            let mut center = offset[0] + 37. - 7. * glyphs.len() as f32;
            for glyph in glyphs {
                let digit =
                    image::imageops::resize(glyph, 17, 24, image::imageops::FilterType::Lanczos3);
                image::imageops::overlay(
                    image,
                    &digit,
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
                    &self.font,
                    &value.to_string(),
                    [402.0, 95.0 + y as f32],
                    [255, 255, 255],
                );
            }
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
