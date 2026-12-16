//! Native in-world exit art from Control.Ani; no OS dialog or Flash runtime.
use crate::{
    assets::{Assets, Result},
    frontend::{Action, Confirmation, Frontend, Page},
};
use image::{Pixel, Rgba, RgbaImage};
use sandbox_data::ini::SectionCatalog;

pub(crate) mod training;
pub fn bounds(f: &Frontend, viewport: [f32; 2]) -> [f32; 4] {
    if let Some(t) = training::PageInfo::current(f) {
        let [w, h] = t.size();
        let scale = (viewport[0] / 1024.).min(viewport[1] / 768.).min(1.);
        [
            (viewport[0] - w * scale) * 0.5,
            (viewport[1] - h * scale) * 0.5,
            w * scale,
            h * scale,
        ]
    } else {
        panel(viewport)
    }
}
const SIZE: [f32; 2] = [290.0, 110.0];
pub fn panel(viewport: [f32; 2]) -> [f32; 4] {
    let scale = (viewport[0] / 1024.0).min(viewport[1] / 768.0).max(0.0);
    let size = [SIZE[0] * scale, SIZE[1] * scale];
    [
        (viewport[0] - size[0]) * 0.5 + 28.0 * scale,
        (viewport[1] - size[1]) * 0.5 - 34.0 * scale,
        size[0],
        size[1],
    ]
}
fn buttons(f: &Frontend) -> Vec<(Action, [f32; 4])> {
    if f.confirmation == Some(Confirmation::Exit) {
        vec![
            (Action::OfflineTraining, [16.0, 72.0, 78.0, 25.0]),
            (Action::Logout, [108.0, 73.0, 58.0, 23.0]),
            (Action::DialogAccept, [180.0, 73.0, 40.0, 23.0]),
            (Action::DialogCancel, [234.0, 73.0, 40.0, 23.0]),
        ]
    } else {
        vec![(Action::Dismiss, [125.0, 72.0, 40.0, 23.0])]
    }
}

/// Renders 2 `58x23` Logout button frames (normal, clicked) by 3-slicing the
/// native `Button0` (`OkBtn.dds` / `OkBtnClick.dds`) borders and gradient,
/// then drawing `"Logout"` directly with the serif font to match `OK`/`Cancel`.
fn build_logout_frames(ok_frames: &[RgbaImage], font: &fontdue::Font) -> Vec<RgbaImage> {
    const W: u32 = 58;
    const SIZE: f32 = 13.0;
    let glyphs: Vec<(fontdue::Metrics, Vec<u8>)> =
        "Logout".chars().map(|c| font.rasterize(c, SIZE)).collect();
    let mut advance = 0.0_f32;
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    for (m, _) in &glyphs {
        if m.width > 0 && m.height > 0 {
            let x0 = advance + m.xmin as f32;
            let x1 = x0 + m.width as f32;
            let y1 = -(m.ymin as f32);
            let y0 = y1 - m.height as f32;
            min_x = min_x.min(x0);
            max_x = max_x.max(x1);
            min_y = min_y.min(y0);
            max_y = max_y.max(y1);
        }
        advance += m.advance_width;
    }
    let text_w = if max_x > min_x {
        max_x - min_x
    } else {
        advance
    };
    let text_h = if max_y > min_y { max_y - min_y } else { SIZE };
    ok_frames
        .iter()
        .take(2)
        .enumerate()
        .map(|(idx, src)| {
            let pressed = idx == 1;
            let mut max_x = 0_u32;
            let mut max_y = 0_u32;
            for y in 0..src.height() {
                for x in 0..src.width() {
                    if src.get_pixel(x, y)[3] > 0 {
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
            let src_w = (max_x + 1).max(2);
            let h = (max_y + 1).max(1);
            let left = 8_u32.min(src_w / 2);
            let right = 9_u32.min(src_w.saturating_sub(left));
            let span = W.saturating_sub(left + right);
            let mut img = RgbaImage::new(W, h);
            for y in 0..h {
                for x in 0..left {
                    img.put_pixel(x, y, *src.get_pixel(x, y));
                }
                for x in 0..right {
                    img.put_pixel(W - right + x, y, *src.get_pixel(src_w - right + x, y));
                }
                let p_left = src.get_pixel(left.saturating_sub(1), y).0;
                let p_right = src.get_pixel(src_w - right, y).0;
                for i in 0..span {
                    let t = if span <= 1 {
                        0.0
                    } else {
                        i as f32 / (span - 1) as f32
                    };
                    let px = Rgba([
                        (p_left[0] as f32 + (p_right[0] as f32 - p_left[0] as f32) * t).round()
                            as u8,
                        (p_left[1] as f32 + (p_right[1] as f32 - p_left[1] as f32) * t).round()
                            as u8,
                        (p_left[2] as f32 + (p_right[2] as f32 - p_left[2] as f32) * t).round()
                            as u8,
                        (p_left[3] as f32 + (p_right[3] as f32 - p_left[3] as f32) * t).round()
                            as u8,
                    ]);
                    img.put_pixel(left + i, y, px);
                }
            }
            let shift = i32::from(pressed);
            let origin_x = ((W as f32 - text_w) * 0.5 - min_x).round() as i32 + shift;
            let baseline_y = ((h as f32 - text_h) * 0.5 - min_y).round() as i32 + 1 + shift;
            let fg = if pressed {
                [216_u8, 188, 136]
            } else {
                [238_u8, 214, 164]
            };
            for (pass_offset, color) in [(1_i32, [0_u8, 0, 0]), (0_i32, fg)] {
                let mut cursor = origin_x as f32;
                for (m, mask) in &glyphs {
                    for gy in 0..m.height {
                        for gx in 0..m.width {
                            let px = cursor.round() as i32 + m.xmin + gx as i32 + pass_offset;
                            let py =
                                baseline_y - m.ymin - m.height as i32 + gy as i32 + pass_offset;
                            if (left..W - right).contains(&(px as u32))
                                && (0..h as i32).contains(&py)
                            {
                                let alpha = mask[gy * m.width + gx];
                                if alpha > 0 {
                                    let pixel = img.get_pixel_mut(px as u32, py as u32);
                                    let base_alpha = pixel[3];
                                    pixel.blend(&Rgba([color[0], color[1], color[2], alpha]));
                                    // Source-over cannot reduce opacity, even with rounding.
                                    pixel[3] = pixel[3].max(base_alpha);
                                }
                            }
                        }
                    }
                    cursor += m.advance_width;
                }
            }
            img
        })
        .collect()
}
fn button_frame_index(f: &Frontend, action: Action) -> usize {
    usize::from(f.pressed == Some(action))
}
pub fn hit(f: &Frontend, cursor: [f32; 2], viewport: [f32; 2]) -> Option<Action> {
    if f.page != Page::World || !f.has_modal() || viewport[0] <= 0.0 || viewport[1] <= 0.0 {
        return None;
    }
    let p = bounds(f, viewport);
    let t = training::PageInfo::current(f);
    let size = t.as_ref().map_or(SIZE, |v| v.size());
    let point = [
        (cursor[0] - p[0]) * size[0] / p[2],
        (cursor[1] - p[1]) * size[1] / p[3],
    ];
    if let Some(t) = t {
        return t.hit(point);
    }
    buttons(f)
        .into_iter()
        .find(|(_, r)| {
            point[0] >= r[0] && point[1] >= r[1] && point[0] < r[0] + r[2] && point[1] < r[1] + r[3]
        })
        .map(|(a, _)| a)
}
pub struct View {
    training: training::Art,
    background: RgbaImage,
    buttons: Vec<Vec<RgbaImage>>,
    font: std::sync::Arc<fontdue::Font>,
    cache: Option<(u64, RgbaImage)>,
}
impl View {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let catalog = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
        let mut load = |name: &str| -> Result<Vec<RgbaImage>> {
            let section = catalog
                .section(name)
                .ok_or("Missing world dialog art section")?;
            let count: usize = section
                .first("FrameAmount")
                .ok_or("Missing world dialog frame count")?
                .parse()?;
            if !(1..=3).contains(&count) {
                return Err("Invalid world dialog frame count".into());
            }
            (0..count)
                .map(|i| {
                    let image = assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing world dialog image")?,
                    )?;
                    if image.width() > 1024 || image.height() > 1024 {
                        return Err("Oversized world dialog image".into());
                    }
                    Ok(image)
                })
                .collect()
        };
        let background = load("Dialog15")?.remove(0);
        let mut buttons: Vec<Vec<RgbaImage>> = ["Exercise", "Button0", "Button7"]
            .into_iter()
            .map(&mut load)
            .collect::<Result<_>>()?;
        let button_font = crate::labels::serif_font().or_else(|_| crate::labels::font())?;
        buttons.push(build_logout_frames(&buttons[1], &button_font));
        Ok(Self {
            training: training::Art::load(load)?,
            background,
            buttons,
            font: crate::labels::italic_font()?,
            cache: None,
        })
    }
    pub fn render(&mut self, f: &Frontend) -> Option<(&RgbaImage, u64)> {
        if f.page != Page::World || !f.has_modal() {
            return None;
        }
        if self
            .cache
            .as_ref()
            .is_none_or(|(rev, _)| *rev != f.revision)
        {
            if let Some(t) = training::PageInfo::current(f) {
                self.cache = Some((f.revision, self.training.render(t, f, &self.font)));
                return self.cache.as_ref().map(|(rev, img)| (img, *rev));
            }
            let mut image = RgbaImage::new(SIZE[0] as u32, SIZE[1] as u32);
            image::imageops::overlay(&mut image, &self.background, 0, 0);
            let text = f.modal_message().unwrap_or_default();
            if let Some(lines) =
                crate::unicode_text::wrap(&text, 270., 12., crate::unicode_text::Style::Sans)
            {
                let mut label = RgbaImage::new(image.width(), 65);
                for (i, line) in lines.iter().take(3).enumerate() {
                    let x = crate::unicode_text::right_aligned_x(
                        line,
                        12.,
                        crate::unicode_text::Style::Sans,
                        10.,
                        270.,
                    );
                    if !crate::unicode_text::draw(
                        &mut label,
                        [x, 14. + i as f32 * 15.],
                        12.,
                        line,
                        [255, 255, 0, 255],
                        crate::unicode_text::Style::Sans,
                    ) {
                        crate::labels::write_sized(
                            &mut label,
                            &self.font,
                            line,
                            [x, 14. + i as f32 * 15.],
                            12.,
                            [255, 255, 0],
                        );
                    }
                }
                image::imageops::overlay(&mut image, &label, 0, 0);
            } else {
                let mut pen = [10.0, 14.0];
                for word in text.split_whitespace() {
                    let width: f32 = word
                        .chars()
                        .map(|c| self.font.metrics(c, 12.0).advance_width)
                        .sum();
                    if pen[0] + width > 280.0 {
                        pen = [10.0, pen[1] + 15.0]
                    }
                    for c in word.chars().chain(std::iter::once(' ')) {
                        let (m, mask) = self.font.rasterize(c, 12.0);
                        for y in 0..m.height {
                            for x in 0..m.width {
                                let px = pen[0].round() as i32 + m.xmin + x as i32;
                                let py = pen[1] as i32 + 12 - m.ymin - m.height as i32 + y as i32;
                                if px >= 0 && py >= 0 && px < image.width() as i32 && py < 65 {
                                    image.get_pixel_mut(px as u32, py as u32).blend(&Rgba([
                                        255,
                                        255,
                                        0,
                                        mask[y * m.width + x],
                                    ]));
                                }
                            }
                        }
                        pen[0] += m.advance_width;
                    }
                }
            }
            for (action, rect) in buttons(f) {
                let i = match action {
                    Action::OfflineTraining => 0,
                    Action::DialogCancel => 2,
                    Action::Logout => 3,
                    _ => 1,
                };
                let state = button_frame_index(f, action);
                let frame = &self.buttons[i][state];
                image::imageops::overlay(&mut image, frame, rect[0] as i64, rect[1] as i64);
            }
            self.cache = Some((f.revision, image));
        }
        self.cache
            .as_ref()
            .map(|(revision, image)| (image, *revision))
    }
}

#[cfg(test)]
#[path = "tests/world_dialog.rs"]
mod tests;
