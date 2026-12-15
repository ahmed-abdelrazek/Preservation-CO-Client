use super::*;
pub(super) fn text_color(action: Option<Hit>, hover: Option<Hit>) -> [u8; 3] {
    match action {
        None => [255, 255, 0],
        Some(a) if hover == Some(a) => [255, 0, 0],
        _ => [255, 255, 255],
    }
}
pub(super) fn paint(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    text: &str,
    origin: [f32; 2],
    color: [u8; 3],
) {
    if crate::unicode_text::draw(
        image,
        [origin[0] * 2., origin[1] * 2.],
        28.,
        text,
        [color[0], color[1], color[2], 255],
        crate::unicode_text::Style::Sans,
    ) {
        return;
    }
    let mut pen = origin[0] * 2.0;
    for c in text.chars() {
        let (m, mask) = font.rasterize(c, 28.0);
        for y in 0..m.height {
            for x in 0..m.width {
                let px = pen.round() as i32 + m.xmin + x as i32;
                let py = (origin[1] * 2.0) as i32 + 28 - m.ymin - m.height as i32 + y as i32;
                if px >= 0
                    && py >= 0
                    && px < (image.width() - 10) as i32
                    && py < image.height() as i32
                {
                    image.get_pixel_mut(px as u32, py as u32).blend(&Rgba([
                        color[0],
                        color[1],
                        color[2],
                        mask[y * m.width + x],
                    ]));
                }
            }
        }
        pen += m.advance_width;
    }
}

pub(super) fn wrap(text: &str, width: f32, measure: impl Fn(char) -> f32) -> Vec<String> {
    if let Some(lines) =
        crate::unicode_text::wrap(text, width, 14., crate::unicode_text::Style::Sans)
    {
        return lines;
    }
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        let mut used = 0.0;
        for word in paragraph.split_whitespace() {
            let length: f32 = word.chars().map(&measure).sum();
            let space = if line.is_empty() { 0.0 } else { measure(' ') };
            if !line.is_empty() && used + space + length > width {
                lines.push(std::mem::take(&mut line));
                used = 0.0;
            }
            if !line.is_empty() {
                line.push(' ');
                used += measure(' ');
            }
            for c in word.chars() {
                let advance = measure(c);
                if !line.is_empty() && used + advance > width {
                    lines.push(std::mem::take(&mut line));
                    used = 0.0;
                }
                line.push(c);
                used += advance;
            }
        }
        lines.push(line);
    }
    lines
}
