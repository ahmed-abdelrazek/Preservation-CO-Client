use super::*;
impl View {
    pub fn rebuild(&mut self) {
        let w = self.background.width();
        let position = self.page.portrait.map_or(0, |(_, p)| p);
        let portrait = self.portrait.as_ref().map(|p| {
            (
                p.width(),
                p.height(),
                [
                    (position & 65535).min(w.saturating_sub(p.width() + 160)),
                    (position >> 16).min(80),
                ],
            )
        });
        let page = self.display_page();
        let plan = layout(&page, &self.input, w, portrait, self.local_page, |c| {
            self.font.metrics(c, 14.).advance_width
        });
        self.size = plan.size;
        self.pages = plan.pages;
        self.rows = plan.choices.iter().map(|(a, _, r)| (*a, *r)).collect();
        for (_, p, a) in &plan.text {
            if let Some(action) = a {
                self.rows
                    .push((*action, [p[0], p[1], w as f32 - p[0] - 18., 20.]));
            }
        }
        self.rows
            .push((Hit::Close, [w as f32 - 30., 10., 14., 14.]));
        self.hover = self
            .pointer
            .and_then(|(p, v)| hit(&self.rows, self.size, p, v));
        let mut background = RgbaImage::new(w, self.size.1);
        let edge = 12_u32.min(self.background.height() / 3);
        image::imageops::overlay(
            &mut background,
            &image::imageops::crop_imm(&self.background, 0, 0, w, edge).to_image(),
            0,
            0,
        );
        let middle = image::imageops::crop_imm(
            &self.background,
            0,
            edge,
            w,
            self.background.height() - edge * 2,
        )
        .to_image();
        let middle = image::imageops::resize(
            &middle,
            w,
            self.size.1 - edge * 2,
            image::imageops::FilterType::Nearest,
        );
        image::imageops::overlay(&mut background, &middle, 0, i64::from(edge));
        let bottom = image::imageops::crop_imm(
            &self.background,
            0,
            self.background.height() - edge,
            w,
            edge,
        )
        .to_image();
        image::imageops::overlay(&mut background, &bottom, 0, i64::from(self.size.1 - edge));
        self.image = image::imageops::resize(
            &background,
            w * 2,
            self.size.1 * 2,
            image::imageops::FilterType::Nearest,
        );
        if let (Some(p), Some((_, _, xy))) = (&self.portrait, portrait) {
            let p = image::imageops::resize(
                p,
                p.width() * 2,
                p.height() * 2,
                image::imageops::FilterType::Nearest,
            );
            image::imageops::overlay(
                &mut self.image,
                &p,
                i64::from(xy[0]) * 2,
                i64::from(xy[1]) * 2,
            );
        }
        for (s, p, a) in plan.text {
            let right = if a.is_none() { 42. } else { 18. };
            let p = [
                crate::unicode_text::right_aligned_x(
                    &s,
                    14.,
                    crate::unicode_text::Style::Sans,
                    p[0],
                    w as f32 - p[0] - right,
                ),
                p[1],
            ];
            paint(
                &mut self.image,
                &self.font,
                &s,
                p,
                text_color(a, self.hover),
            );
        }
        for (a, s, r) in plan.choices {
            for (i, line) in s.split('\n').enumerate() {
                paint(
                    &mut self.image,
                    &self.font,
                    line,
                    [
                        crate::unicode_text::right_aligned_x(
                            line,
                            14.,
                            crate::unicode_text::Style::Sans,
                            r[0],
                            r[2],
                        ),
                        r[1] + i as f32 * 20.,
                    ],
                    text_color(Some(a), self.hover),
                );
            }
        }
        let close = &self.close[usize::from(self.hover == Some(Hit::Close))];
        let close = image::imageops::resize(
            close,
            close.width() * 2,
            close.height() * 2,
            image::imageops::FilterType::Nearest,
        );
        image::imageops::overlay(&mut self.image, &close, i64::from(w - 30) * 2, 20);
        self.revision = self.revision.wrapping_add(1);
    }
}
