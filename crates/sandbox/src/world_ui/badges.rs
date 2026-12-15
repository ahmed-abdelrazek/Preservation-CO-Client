use super::*;
impl View {
    pub(super) fn draw_badge(&self, image: &mut RgbaImage) {
        if let Some(status) = &self.status {
            let value = sandbox_net::battle_power::calculate(status)
                .total()
                .to_string();
            let glyphs: Vec<&RgbaImage> = value
                .bytes()
                .filter_map(|b| {
                    b.checked_sub(b'0')
                        .and_then(|i| self.count_b.get(usize::from(i))?.as_ref())
                })
                .collect();
            if glyphs.len() == value.len() && !glyphs.is_empty() {
                let spacing = -2.0_f32;
                let base_h = 28.0_f32;
                let raw_w: f32 = glyphs
                    .iter()
                    .map(|g| {
                        let aspect = if g.height() > 0 {
                            g.width() as f32 / g.height() as f32
                        } else {
                            0.72
                        };
                        base_h * aspect
                    })
                    .sum::<f32>()
                    + spacing * (glyphs.len().saturating_sub(1) as f32);
                let fit = if raw_w > 34.0 { 34.0 / raw_w } else { 1.0 };
                let target_h = (base_h * fit).max(12.0);
                let resized: Vec<RgbaImage> = glyphs
                    .into_iter()
                    .map(|g| {
                        let aspect = if g.height() > 0 {
                            g.width() as f32 / g.height() as f32
                        } else {
                            0.72
                        };
                        let w = (target_h * aspect).round().max(1.0) as u32;
                        let h = target_h.round() as u32;
                        image::imageops::resize(g, w, h, image::imageops::FilterType::Lanczos3)
                    })
                    .collect();
                let total_w = resized.iter().map(|g| g.width() as f32).sum::<f32>()
                    + spacing * (resized.len().saturating_sub(1) as f32);
                let mut x = (29.5 - total_w * 0.5).max(1.0);
                let y = (97.0 - target_h * 0.5).round() as i64;
                for g in resized {
                    image::imageops::overlay(image, &g, x.round() as i64, y);
                    x += g.width() as f32 + spacing;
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
                [(29.5 - width * 0.5).max(1.0), 84.5],
                25.0,
                [255; 3],
            );
        }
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
