use super::*;
impl Engine {
    pub(super) fn new() -> Self {
        let mut fonts = FontSystem::new();
        fonts
            .db_mut()
            .load_font_data(crate::labels::CHAT_FONT.to_vec());
        if let Some(bytes) = EMOJI_FONT.get() {
            fonts.db_mut().load_font_data(bytes.clone());
        }
        Self {
            fonts,
            swash: SwashCache::new(),
            cache: VecDeque::new(),
            bytes: 0,
            draws: 0,
        }
    }
    pub(super) fn buffer(
        &mut self,
        text: &str,
        size: f32,
        style: Style,
        width: Option<f32>,
    ) -> Buffer {
        self.buffer_colored(text, size, style, width, &[])
    }
    pub(super) fn buffer_colored(
        &mut self,
        text: &str,
        size: f32,
        style: Style,
        width: Option<f32>,
        colors: &[(usize, [u8; 4])],
    ) -> Buffer {
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, size * 1.4));
        buffer.set_size(width, None);
        buffer.set_wrap(if width.is_some() {
            Wrap::WordOrGlyph
        } else {
            Wrap::None
        });
        let attrs = match style {
            Style::Mono => Attrs::new().family(Family::Monospace),
            Style::Sans => Attrs::new().family(Family::SansSerif),
            Style::Chat => Attrs::new()
                .family(Family::Name("Vazirmatn"))
                .weight(cosmic_text::Weight(500)),
        };
        if EMOJI_FONT.get().is_some() || !colors.is_empty() {
            buffer.set_rich_text(
                text.grapheme_indices(true).map(|(index, g)| {
                    let emoji = EMOJI_FONT.get().is_some()
                        && !g.contains('\u{fe0e}')
                        && (g.chars().any(|c| !c.is_ascii() && c.is_emoji_char())
                            || g.contains('\u{20e3}'));
                    let mut attr = if emoji {
                        attrs
                            .clone()
                            .family(Family::Name("Noto Color Emoji"))
                            .weight(cosmic_text::Weight::NORMAL)
                    } else {
                        attrs.clone()
                    };
                    if let Some((_, c)) = colors.iter().find(|(end, _)| index < *end) {
                        attr = attr.color(Color::rgba(c[0], c[1], c[2], c[3]));
                    }
                    (g, attr)
                }),
                &attrs,
                Shaping::Advanced,
                Some(Align::Left),
            );
        } else {
            buffer.set_text(text, &attrs, Shaping::Advanced, Some(Align::Left));
        }
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }
    pub(super) fn raster(
        &mut self,
        text: &str,
        size: f32,
        color: [u8; 4],
        style: Style,
    ) -> Option<Arc<Raster>> {
        self.raster_colored(text, size, color, style, &[])
    }
    pub(super) fn raster_colored(
        &mut self,
        text: &str,
        size: f32,
        color: [u8; 4],
        style: Style,
        colors: &[(usize, [u8; 4])],
    ) -> Option<Arc<Raster>> {
        if text.len() > 8192 || !(1.0..=96.0).contains(&size) || text.contains(['\n', '\r']) {
            return None;
        }
        let key = Key {
            text: text.into(),
            size: size.to_bits(),
            color,
            style,
            colors: colors.to_vec(),
        };
        if let Some(i) = self.cache.iter().position(|(k, _)| *k == key) {
            let entry = self.cache.remove(i)?;
            let result = entry.1.clone();
            self.cache.push_back(entry);
            return Some(result);
        }
        let mut buffer = self.buffer_colored(text, size, style, None, colors);
        let width = buffer.layout_runs().map(|r| r.line_w).fold(0.0, f32::max);
        if width > 8192.0 {
            return None;
        }
        let baseline = buffer.layout_runs().next().map_or(size, |r| r.line_y);
        let mut image = RgbaImage::new(
            width.ceil() as u32 + 2 * PAD as u32 + 2,
            (size * 2.).ceil() as u32 + 2 * PAD as u32,
        );
        let mut carets = Vec::new();
        for i in text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain(std::iter::once(text.len()))
        {
            if let Some((x, _)) = buffer.cursor_position(&Cursor::new(0, i)) {
                carets.push((i, x));
            }
        }
        let rtl = buffer.is_rtl(0).unwrap_or(false);
        let glyphs = buffer.layout_runs().map(|r| r.glyphs.len()).sum();
        let missing = buffer
            .layout_runs()
            .flat_map(|r| r.glyphs)
            .filter(|g| g.glyph_id == 0)
            .count();
        buffer.draw(
            &mut self.fonts,
            &mut self.swash,
            Color::rgba(color[0], color[1], color[2], color[3]),
            |x, y, w, h, c| {
                for yy in 0..h {
                    for xx in 0..w {
                        let px = i64::from(x) + i64::from(xx) + PAD;
                        let py =
                            i64::from(y) + i64::from(yy) + PAD + (size - baseline).round() as i64;
                        if px >= 0
                            && py >= 0
                            && px < i64::from(image.width())
                            && py < i64::from(image.height())
                        {
                            image.get_pixel_mut(px as u32, py as u32).blend(&Rgba([
                                c.r(),
                                c.g(),
                                c.b(),
                                c.a(),
                            ]));
                        }
                    }
                }
            },
        );
        self.draws += 1;
        if self.draws.is_multiple_of(256) {
            self.swash = SwashCache::new();
        }
        let shadow = RgbaImage::from_fn(image.width(), image.height(), |x, y| {
            Rgba([0, 0, 0, image.get_pixel(x, y)[3]])
        });
        let result = Arc::new(Raster {
            image,
            shadow,
            width,
            carets,
            rtl,
            glyphs,
            missing,
        });
        while self.cache.len() >= 128
            || self.bytes + result.image.as_raw().len() * 2 > 16 * 1024 * 1024
        {
            let (_, old) = self.cache.pop_front()?;
            self.bytes -= old.image.as_raw().len() * 2;
        }
        self.bytes += result.image.as_raw().len() * 2;
        self.cache.push_back((key, result.clone()));
        Some(result)
    }
}
