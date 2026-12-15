//! Extract bitmap assets only. Never execute SWF scripts or a Flash runtime.
use crate::Result;
use flate2::read::ZlibDecoder;
use image::{Rgba, RgbaImage};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::{Cursor, Read},
    path::Path,
};

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        b.get(at..at + 2).ok_or("Truncated SWF u16")?.try_into()?,
    ))
}
fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(at..at + 4).ok_or("Truncated SWF u32")?.try_into()?,
    ))
}
fn inflate(bytes: &[u8], expected: usize) -> Result<Vec<u8>> {
    if expected > 64 * 1024 * 1024 {
        return Err("SWF expansion exceeds bound".into());
    }
    let mut output = Vec::new();
    ZlibDecoder::new(bytes)
        .take(expected as u64 + 1)
        .read_to_end(&mut output)?;
    if output.len() != expected {
        return Err("SWF expansion length mismatch".into());
    }
    Ok(output)
}
fn body(bytes: &[u8]) -> Result<Vec<u8>> {
    if bytes.len() < 8 || bytes.len() > 32 * 1024 * 1024 {
        return Err("Invalid SWF size".into());
    }
    let length = (u32_at(bytes, 4)? as usize)
        .checked_sub(8)
        .ok_or("Invalid SWF declared size")?;
    if length > 32 * 1024 * 1024 {
        return Err("SWF exceeds extraction bound".into());
    }
    match &bytes[..3] {
        b"CWS" => inflate(&bytes[8..], length),
        b"FWS" if bytes.len() == length + 8 => Ok(bytes[8..].to_vec()),
        _ => Err("Unsupported or truncated SWF container".into()),
    }
}
fn rect_length(bytes: &[u8]) -> Result<usize> {
    let bits = usize::from(*bytes.first().ok_or("Missing SWF rectangle")? >> 3);
    let length = (5 + 4 * bits).div_ceil(8);
    if bytes.len() < length {
        return Err("Truncated SWF rectangle".into());
    }
    Ok(length)
}
struct Bits<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl Bits<'_> {
    fn read(&mut self, count: usize) -> Result<u32> {
        if count > 32 || self.at + count > self.bytes.len() * 8 {
            return Err("Truncated SWF bit field".into());
        }
        let mut value = 0;
        for _ in 0..count {
            value = (value << 1) | u32::from((self.bytes[self.at / 8] >> (7 - self.at % 8)) & 1);
            self.at += 1;
        }
        Ok(value)
    }
}
fn matrix_length(bytes: &[u8]) -> Result<usize> {
    let mut b = Bits { bytes, at: 0 };
    for _ in 0..2 {
        if b.read(1)? != 0 {
            let n = b.read(5)? as usize;
            b.read(n)?;
            b.read(n)?;
        }
    }
    let n = b.read(5)? as usize;
    b.read(n)?;
    b.read(n)?;
    Ok(b.at.div_ceil(8))
}
fn font_codes(tag: &[u8]) -> Result<(u16, Vec<char>)> {
    let flags = *tag.get(2).ok_or("Missing SWF font flags")?;
    let name_len = usize::from(*tag.get(4).ok_or("Missing SWF font name")?);
    let count = usize::from(u16_at(tag, 5 + name_len)?);
    if count == 0 {
        return Ok((u16_at(tag, 0)?, Vec::new()));
    }
    let base = 7 + name_len;
    let stride = if flags & 8 != 0 { 4 } else { 2 };
    let offset = if stride == 4 {
        u32_at(tag, base + count * stride)? as usize
    } else {
        usize::from(u16_at(tag, base + count * stride)?)
    };
    let codes = base.checked_add(offset).ok_or("Invalid SWF font offset")?;
    let mut chars = Vec::new();
    for i in 0..count {
        let code = if flags & 4 != 0 {
            u32::from(u16_at(tag, codes + i * 2)?)
        } else {
            u32::from(*tag.get(codes + i).ok_or("Truncated SWF font codes")?)
        };
        chars.push(char::from_u32(code).unwrap_or('\u{fffd}'));
    }
    Ok((u16_at(tag, 0)?, chars))
}
fn static_text(tag: &[u8], alpha: bool, fonts: &BTreeMap<u16, Vec<char>>) -> Result<String> {
    let mut at = 2 + rect_length(tag.get(2..).ok_or("Missing SWF text bounds")?)?;
    at += matrix_length(tag.get(at..).ok_or("Missing SWF text matrix")?)?;
    let glyph_bits = usize::from(*tag.get(at).ok_or("Missing SWF glyph width")?);
    let advance_bits = usize::from(*tag.get(at + 1).ok_or("Missing SWF advance width")?);
    at += 2;
    let mut font = 0;
    let mut text = String::new();
    loop {
        let flags = *tag.get(at).ok_or("Truncated SWF text record")?;
        at += 1;
        if flags == 0 {
            break;
        }
        if flags & 8 != 0 {
            font = u16_at(tag, at)?;
            at += 2;
        }
        if flags & 4 != 0 {
            at += if alpha { 4 } else { 3 };
        }
        if flags & 1 != 0 {
            at += 2;
        }
        if flags & 2 != 0 {
            at += 2;
        }
        if flags & 8 != 0 {
            at += 2;
        }
        let count = usize::from(*tag.get(at).ok_or("Missing SWF glyph count")?);
        at += 1;
        let mut bits = Bits {
            bytes: tag.get(at..).ok_or("Missing SWF glyphs")?,
            at: 0,
        };
        for _ in 0..count {
            let index = bits.read(glyph_bits)? as usize;
            bits.read(advance_bits)?;
            if let Some(c) = fonts.get(&font).and_then(|chars| chars.get(index)) {
                text.push(*c);
            }
        }
        at += bits.at.div_ceil(8);
    }
    Ok(text)
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba<u8> {
    let unmul = |v: u8| {
        if a == 0 {
            0
        } else {
            ((u32::from(v) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8
        }
    };
    Rgba([unmul(r), unmul(g), unmul(b), a])
}
fn encoded_image(bytes: &[u8]) -> Result<RgbaImage> {
    let bytes = bytes.strip_prefix(&[0xff, 0xd9]).unwrap_or(bytes);
    let mut normalized = Vec::with_capacity(bytes.len());
    if bytes.starts_with(&[0xff, 0xd8]) {
        normalized.extend_from_slice(&bytes[..2]);
        let mut at = 2;
        while at < bytes.len() {
            if bytes.get(at..at + 2) == Some(&[0xff, 0xd8]) {
                at += 2;
                continue;
            }
            if bytes.get(at..at + 4) == Some(&[0xff, 0xd9, 0xff, 0xd8]) {
                at += 4;
                continue;
            }
            let marker = *bytes.get(at + 1).ok_or("Truncated JPEG marker")?;
            if bytes[at] != 0xff || marker == 0xda || marker == 0xd9 {
                normalized.extend_from_slice(&bytes[at..]);
                break;
            }
            let length = usize::from(u16::from_be_bytes(
                bytes
                    .get(at + 2..at + 4)
                    .ok_or("Truncated JPEG segment")?
                    .try_into()?,
            ));
            if length < 2 {
                return Err("Invalid JPEG segment size".into());
            }
            let end = at.checked_add(2 + length).ok_or("JPEG size overflow")?;
            normalized.extend_from_slice(bytes.get(at..end).ok_or("Truncated JPEG segment body")?);
            at = end;
        }
    } else {
        normalized.extend_from_slice(bytes);
    }
    let mut reader = image::ImageReader::new(Cursor::new(normalized)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    Ok(reader.decode()?.into_rgba8())
}
fn bitmap(kind: u16, b: &[u8]) -> Result<RgbaImage> {
    if kind == 21 {
        return encoded_image(b.get(2..).ok_or("Missing SWF image")?);
    }
    if kind == 35 {
        let split = 6usize
            .checked_add(u32_at(b, 2)? as usize)
            .ok_or("JPEG alpha offset overflow")?;
        let mut image = encoded_image(b.get(6..split).ok_or("Truncated SWF JPEG")?)?;
        let alpha = inflate(
            b.get(split..).ok_or("Missing SWF alpha")?,
            image.width() as usize * image.height() as usize,
        )?;
        for (p, a) in image.pixels_mut().zip(alpha) {
            p[3] = a;
        }
        return Ok(image);
    }
    let format = *b.get(2).ok_or("Missing SWF bitmap format")?;
    let (width, height) = (u32::from(u16_at(b, 3)?), u32::from(u16_at(b, 5)?));
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err("Invalid SWF bitmap dimensions".into());
    }
    let mut image = RgbaImage::new(width, height);
    match format {
        5 => {
            let bytes = inflate(
                b.get(7..).ok_or("Truncated SWF bitmap")?,
                width as usize * height as usize * 4,
            )?;
            for (p, b) in image.pixels_mut().zip(bytes.as_chunks::<4>().0.iter()) {
                *p = if kind == 36 {
                    rgba(b[1], b[2], b[3], b[0])
                } else {
                    Rgba([b[1], b[2], b[3], 255])
                };
            }
        }
        3 => {
            let colors = usize::from(*b.get(7).ok_or("Missing SWF palette count")?) + 1;
            let stride = if kind == 36 { 4 } else { 3 };
            let row = (width as usize).div_ceil(4) * 4;
            let bytes = inflate(
                b.get(8..).ok_or("Missing SWF palette")?,
                colors * stride + row * height as usize,
            )?;
            for (x, y, p) in image.enumerate_pixels_mut() {
                let index = usize::from(bytes[colors * stride + y as usize * row + x as usize]);
                if index >= colors {
                    return Err("Invalid SWF palette index".into());
                }
                let b = &bytes[index * stride..(index + 1) * stride];
                *p = if kind == 36 {
                    rgba(b[0], b[1], b[2], b[3])
                } else {
                    Rgba([b[0], b[1], b[2], 255])
                };
            }
        }
        _ => return Err("Unsupported SWF bitmap format".into()),
    }
    Ok(image)
}
fn extract(bytes: &[u8], wanted: Option<u16>) -> Result<(Option<RgbaImage>, Option<String>)> {
    let body = body(bytes)?;
    let mut at = rect_length(&body)? + 4;
    if at > body.len() {
        return Err("Truncated SWF frame header".into());
    }
    let mut best: Option<RgbaImage> = None;
    let mut label = None;
    let mut fonts = BTreeMap::new();
    let mut count = 0;
    while at < body.len() {
        count += 1;
        if count > 100000 {
            return Err("SWF tag count exceeds bound".into());
        }
        let header = u16_at(&body, at)?;
        at += 2;
        let kind = header >> 6;
        let length = if header & 63 == 63 {
            let n = u32_at(&body, at)? as usize;
            at += 4;
            n
        } else {
            usize::from(header & 63)
        };
        let end = at.checked_add(length).ok_or("SWF tag length overflow")?;
        let tag = body.get(at..end).ok_or("Truncated SWF tag")?;
        at = end;
        if kind == 0 {
            break;
        }
        if kind == 48 || kind == 75 {
            let (id, codes) = font_codes(tag)?;
            fonts.insert(id, codes);
        }
        if kind == 11 || kind == 33 {
            let text = static_text(tag, kind == 33, &fonts)?;
            let text = text.trim();
            if label.is_none()
                && (3..=40).contains(&text.len())
                && text.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
            {
                label = Some(text.to_owned());
            }
        }
        if [20, 21, 35, 36].contains(&kind) && (wanted.is_none() || wanted == Some(u16_at(tag, 0)?))
        {
            let image = bitmap(kind, tag)?;
            if best
                .as_ref()
                .is_none_or(|b| image.width() * image.height() > b.width() * b.height())
            {
                best = Some(image);
            }
        }
        if kind == 37 && tag.len() > 4 {
            let flags = 2 + rect_length(&tag[2..])?;
            if tag.get(flags).is_some_and(|b| b & 0x80 != 0) && tag.last() == Some(&0) {
                let tail = &tag[..tag.len() - 1];
                if let Some(start) = tail.iter().rposition(|b| *b == 0)
                    && let Ok(text) = std::str::from_utf8(&tail[start + 1..])
                    && !text.is_empty()
                    && text.len() < 80
                    && text.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ')
                {
                    label = Some(text.to_owned());
                }
            }
        }
    }
    Ok((best, label))
}

pub use export::run;
mod export;
#[cfg(test)]
#[path = "tests/ui_assets.rs"]
mod tests;
