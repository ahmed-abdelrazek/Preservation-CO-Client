// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::{assets::Result, character::Character};
use image::{Pixel, Rgba, RgbaImage};
use std::sync::{Arc, OnceLock};

const FONT_SIZE: f32 = 12.0;
const GUILD_COLOUR: [u8; 3] = [255, 255, 0];
const RANK_COLOUR: [u8; 3] = [145, 185, 255];

type CachedFont = OnceLock<std::result::Result<Arc<fontdue::Font>, String>>;
fn cached_font(
    cache: &CachedFont,
    load: impl FnOnce() -> Result<fontdue::Font>,
) -> Result<Arc<fontdue::Font>> {
    cache
        .get_or_init(|| load().map(Arc::new).map_err(|e| e.to_string()))
        .clone()
        .map_err(Into::into)
}
pub(crate) fn font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        system_font(&[fontdb::Family::Name("Arial"), fontdb::Family::SansSerif])
    })
}
pub(crate) fn serif_font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        system_font(&[
            fontdb::Family::Name("Times New Roman"),
            fontdb::Family::Name("Georgia"),
            fontdb::Family::Serif,
            fontdb::Family::SansSerif,
        ])
    })
}
pub(crate) fn monospace_font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        system_font(&[
            fontdb::Family::Name("Courier New"),
            fontdb::Family::Monospace,
        ])
    })
}
pub(crate) const CHAT_FONT: &[u8] = include_bytes!("../fonts/vazirmatn/Vazirmatn-Medium.ttf");
pub(crate) fn chat_row_font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        Ok(fontdue::Font::from_bytes(
            CHAT_FONT,
            fontdue::FontSettings::default(),
        )?)
    })
}
pub(crate) fn write_chat(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    text: &str,
    origin: [f32; 2],
    size: f32,
    color: [u8; 3],
) {
    if !crate::unicode_text::draw_spans(
        image,
        origin,
        size,
        &[(text, color)],
        crate::unicode_text::Style::Chat,
    ) {
        write_sized(image, font, text, origin, size, color);
    }
}
fn system_font(families: &[fontdb::Family<'_>]) -> Result<fontdue::Font> {
    system_font_style(families, fontdb::Style::Normal)
}
pub(crate) fn italic_font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        system_font_style(
            &[fontdb::Family::Name("Arial"), fontdb::Family::SansSerif],
            fontdb::Style::Italic,
        )
    })
}
fn system_font_style(
    families: &[fontdb::Family<'_>],
    style: fontdb::Style,
) -> Result<fontdue::Font> {
    system_font_weight(families, style, fontdb::Weight::NORMAL)
}
fn system_font_weight(
    families: &[fontdb::Family<'_>],
    style: fontdb::Style,
    weight: fontdb::Weight,
) -> Result<fontdue::Font> {
    let mut database = fontdb::Database::new();
    database.load_system_fonts();
    let Some(id) = database.query(&fontdb::Query {
        families,
        style,
        weight,
        ..Default::default()
    }) else {
        // Minimal Linux images may have no installed fonts at all.
        return Ok(fontdue::Font::from_bytes(
            CHAT_FONT,
            fontdue::FontSettings::default(),
        )?);
    };
    Ok(database
        .with_face_data(id, |bytes, index| {
            fontdue::Font::from_bytes(
                bytes,
                fontdue::FontSettings {
                    collection_index: index,
                    ..Default::default()
                },
            )
        })
        .ok_or("Font unavailable")??)
}

pub(crate) fn width_at(font: &fontdue::Font, text: &str, size: f32) -> f32 {
    if let Some(width) = crate::unicode_text::width(text, size, crate::unicode_text::Style::Sans) {
        return width;
    }
    text.chars()
        .map(|c| font.metrics(c, size).advance_width)
        .sum()
}
/// A logical length in physical pixels for a label rasterized at `scale`.
fn px(value: f32, scale: f32) -> u32 {
    (value * scale).round() as u32
}
fn fill(
    image: &mut RgbaImage,
    x: std::ops::Range<u32>,
    y: std::ops::Range<u32>,
    scale: f32,
    color: Rgba<u8>,
) {
    for y in px(y.start as f32, scale)..px(y.end as f32, scale) {
        for x in px(x.start as f32, scale)..px(x.end as f32, scale) {
            if x < image.width() && y < image.height() {
                image.put_pixel(x, y, color);
            }
        }
    }
}

fn text(image: &mut RgbaImage, font: &fontdue::Font, spans: &[(&str, [u8; 3])], origin: [f32; 2]) {
    text_sized(image, font, spans, origin, FONT_SIZE);
}
fn text_sized(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    spans: &[(&str, [u8; 3])],
    origin: [f32; 2],
    size: f32,
) {
    if crate::unicode_text::draw_spans(image, origin, size, spans, crate::unicode_text::Style::Sans)
    {
        return;
    }
    for shadow in [true, false] {
        let mut cursor = origin[0].round();
        for &(text, colour) in spans {
            let colour = if shadow {
                if colour[0] < 32 && colour[1] < 32 && colour[2] < 32 {
                    [170, 170, 170]
                } else {
                    [0, 0, 0]
                }
            } else {
                colour
            };
            let offset = i32::from(shadow);
            for character in text.chars() {
                let (metrics, bitmap) = font.rasterize(character, size);
                for row in 0..metrics.height {
                    for column in 0..metrics.width {
                        let x = cursor.round() as i32 + metrics.xmin + column as i32 + offset;
                        let y = origin[1].round() as i32 + size.round() as i32
                            - metrics.ymin
                            - metrics.height as i32
                            + row as i32
                            + offset;
                        if x < 0 || y < 0 || x >= image.width() as i32 || y >= image.height() as i32
                        {
                            continue;
                        }
                        let alpha = bitmap[row * metrics.width + column];
                        let source = Rgba([colour[0], colour[1], colour[2], alpha]);
                        image.get_pixel_mut(x as u32, y as u32).blend(&source);
                    }
                }
                cursor += metrics.advance_width;
            }
        }
    }
}
pub(crate) fn write(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    value: &str,
    origin: [f32; 2],
    color: [u8; 3],
) {
    text(image, font, &[(value, color)], origin);
}
pub(crate) fn write_sized(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    value: &str,
    origin: [f32; 2],
    size: f32,
    color: [u8; 3],
) {
    text_sized(image, font, &[(value, color)], origin, size);
}

pub fn player_name_width(name: &str) -> Result<f32> {
    Ok(width_at(font()?.as_ref(), name, FONT_SIZE))
}
// A GBK guild name can contain Han characters missing from the English
// client's default face. Keep the normal player-name font for hover alignment.
fn guild_font(primary: &Arc<fontdue::Font>, guild: &str) -> Arc<fontdue::Font> {
    static HAN: CachedFont = OnceLock::new();
    if !crate::unicode_text::applies(guild)
        && guild.chars().any(|c| {
            matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
                && primary.lookup_glyph_index(c) == 0
        })
        && let Ok(font) = cached_font(&HAN, || {
            system_font(&[
                fontdb::Family::Name("Microsoft YaHei"),
                fontdb::Family::Name("SimSun"),
                fontdb::Family::Name("Noto Sans CJK SC"),
                fontdb::Family::Name("WenQuanYi Zen Hei"),
            ])
        })
        && guild.chars().all(|c| font.lookup_glyph_index(c) != 0)
    {
        return font;
    }
    primary.clone()
}

pub fn with_guild(
    base: RgbaImage,
    guild: &str,
    rank: &str,
    hover_name: Option<&str>,
    scale: f32,
) -> Result<RgbaImage> {
    let scale = scale.clamp(1., 4.);
    let size = FONT_SIZE * scale;
    let primary = font()?;
    let font = guild_font(&primary, guild);
    let lift = 16.;
    let rank = if guild.is_empty() || hover_name.is_some() {
        ""
    } else {
        rank
    };
    let mut image = RgbaImage::new(base.width(), base.height() + px(lift, scale));
    image::imageops::overlay(&mut image, &base, 0, i64::from(px(lift, scale)));
    let separator = if rank.is_empty() { "" } else { " " };
    let width = width_at(&font, guild, size)
        + width_at(&font, separator, size)
        + width_at(&font, rank, size);
    text_sized(
        &mut image,
        &font,
        &[
            (guild, GUILD_COLOUR),
            (separator, GUILD_COLOUR),
            (rank, RANK_COLOUR),
        ],
        [
            (256. * scale - hover_name.map_or(width, |name| width_at(&primary, name, size))) * 0.5,
            0.,
        ],
        size,
    );
    Ok(image)
}

pub fn hero_label(
    character: &Character,
    scale: f32,
    hover: bool,
    color: [u8; 3],
) -> Result<RgbaImage> {
    let scale = scale.clamp(1.0, 4.0);
    let size = FONT_SIZE * scale;
    let font = font()?;
    let mut image = RgbaImage::new(px(256., scale), px(27., scale));
    text_sized(
        &mut image,
        &font,
        &[(&character.name, color)],
        [
            (256.0 * scale - width_at(&font, &character.name, size)) * 0.5,
            0.0,
        ],
        size,
    );
    let finish = |image| {
        with_guild(
            image,
            &character.guild,
            &character.guild_rank,
            hover.then_some(character.name.as_str()),
            scale,
        )
    };
    if character.maximum_health == 0 || character.health == 0 {
        return finish(image);
    }
    fill(&mut image, 102..154, 15..21, scale, Rgba([0, 0, 0, 255]));
    let fraction =
        character.health as f32 / character.maximum_health.max(character.health).max(1) as f32;
    let filled_width = (50.0 * fraction).round() as u32;
    fill(
        &mut image,
        103..103 + filled_width,
        16..20,
        scale,
        Rgba([34, 190, 62, 255]),
    );
    finish(image)
}

pub fn build_banner(server: &str) -> Result<RgbaImage> {
    status_banner(&crate::world_info::line(server, None, None, None, None))
}
pub fn status_banner(banner: &str) -> Result<RgbaImage> {
    status_banner_scaled(banner, 1.0)
}
/// The banner rasterized at `scale` physical pixels per logical pixel, so a
/// 125% display gets native-resolution glyphs instead of a stretched bitmap.
pub fn status_banner_scaled(banner: &str, scale: f32) -> Result<RgbaImage> {
    let font = italic_font()?;
    let scale = scale.clamp(1.0, 4.0);
    let size = FONT_SIZE * scale;
    let measured = crate::unicode_text::width(banner, size, crate::unicode_text::Style::Sans)
        .unwrap_or_else(|| {
            banner
                .chars()
                .map(|c| font.metrics(c, size).advance_width)
                .sum()
        });
    let mut image = RgbaImage::new(
        measured.ceil() as u32 + (2.0 * scale).ceil() as u32,
        (16.0 * scale).ceil() as u32,
    );
    text_sized(
        &mut image,
        &font,
        &[(banner, GUILD_COLOUR)],
        [0.0, 0.0],
        size,
    );
    Ok(image)
}

/// Floor-item name, yellow (0xffff00) as drawn by native 0x493a94.
pub fn ground_name_scaled(name: &str, scale: f32) -> Result<RgbaImage> {
    let scale = scale.clamp(1.0, 4.0);
    let size = FONT_SIZE * scale;
    let font = font()?;
    let mut image = RgbaImage::new(px(256.0, scale), px(18.0, scale));
    text_sized(
        &mut image,
        &font,
        &[(name, [255, 255, 0])],
        [(256.0 * scale - width_at(&font, name, size)) * 0.5, 0.0],
        size,
    );
    Ok(image)
}
pub fn npc_name_scaled(name: &str, scale: f32, fixed: bool) -> Result<RgbaImage> {
    let scale = scale.clamp(1.0, 4.0);
    let size = FONT_SIZE * scale;
    let font = font()?;
    let mut image = RgbaImage::new(px(256.0, scale), px(18.0, scale));
    text_sized(
        &mut image,
        &font,
        &[(name, if fixed { [0, 255, 0] } else { [70, 220, 70] })],
        [(256.0 * scale - width_at(&font, name, size)) * 0.5, 0.0],
        size,
    );
    Ok(image)
}
/// Native Conquer.exe 0x4b5d53 monster & player name color rules.
pub fn actor_name_color(
    identity: u32,
    level: u16,
    flags: u64,
    hero_level: u8,
    blink_on: bool,
) -> [u8; 3] {
    if identity < 1_000_000 {
        let hero = u16::from(hero_level);
        if level >= hero + 5 {
            [0, 0, 0]
        } else if level > hero {
            [255, 0, 0]
        } else if level + 5 > hero {
            [255, 255, 255]
        } else {
            [0, 255, 0]
        }
    } else {
        player_name_color(flags, blink_on)
    }
}

pub fn name_blink_on(time: f32) -> bool {
    (time * 5.0) as u32 & 1 == 1
}

pub fn player_name_color(flags: u64, blink_on: bool) -> [u8; 3] {
    // Conquer.exe 0x4b5d53 applies blue after choosing the base PK color.
    if flags & 1 != 0 && blink_on {
        [0, 0, 255]
    } else if flags & 0x8000 != 0 {
        [0, 0, 0]
    } else if flags & 0x4000 != 0 {
        [255, 0, 0]
    } else {
        [255, 255, 255]
    }
}
pub fn actor_name_scaled(
    name: &str,
    health: u64,
    maximum: u32,
    color: [u8; 3],
    scale: f32,
    creature: bool,
) -> Result<RgbaImage> {
    let scale = scale.clamp(1.0, 4.0);
    let size = FONT_SIZE * scale;
    let font = font()?;
    let mut image = RgbaImage::new(px(256.0, scale), px(34.0, scale));
    text_sized(
        &mut image,
        &font,
        &[(name, color)],
        [(256. * scale - width_at(&font, name, size)) * 0.5, 0.],
        size,
    );
    if creature {
        creature_bar(&mut image, health, maximum, scale);
    } else {
        actor_bar(&mut image, health, maximum, scale);
    }
    Ok(image)
}

fn creature_bar(image: &mut RgbaImage, health: u64, maximum: u32, scale: f32) {
    if health == 0 {
        return;
    }
    // Conquer 0x4b5a69 truncates before scaling. Bound the fill when the
    // server exceeds Monster.dat MaxLife (e.g. Cuckoo, 5000 vs 799).
    let capacity = u64::from(maximum);
    let filled = if capacity == 0 || health >= capacity {
        50
    } else {
        (health * 50 / capacity) as u32
    };
    fill(image, 103..153, 21..25, scale, Rgba([127, 127, 127, 85]));
    fill(
        image,
        103..103 + filled,
        21..25,
        scale,
        Rgba([184, 3, 3, 255]),
    );
}

fn actor_bar(image: &mut RgbaImage, health: u64, maximum: u32, scale: f32) {
    // The initial spawn is already an HP observation. No later attribute
    // update is needed to show its bar. Unknown capacities stay unknown;
    // an alive actor with missing catalog metadata has an unquantified full bar.
    if health > 0 {
        fill(image, 102..154, 20..26, scale, Rgba([0, 0, 0, 255]));
        let filled = if maximum == 0 {
            50
        } else {
            (50. * (health as f64 / f64::from(maximum)).clamp(0., 1.)).round() as u32
        };
        fill(
            image,
            103..103 + filled,
            21..25,
            scale,
            Rgba([230, 0, 0, 255]),
        );
    }
}

#[cfg(test)]
#[path = "tests/labels.rs"]
mod tests;
