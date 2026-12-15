//! Native composition from original bitmap resources; no SWF runtime.
use crate::{
    assets::{Assets, Result},
    frontend::{Action, Field, Frontend, PROFESSIONS, Page},
};
use image::{Rgba, RgbaImage};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
const GOLD: [u8; 4] = [207, 184, 105, 255];
const INK: [u8; 4] = [36, 27, 17, 255];
#[derive(Clone, Copy, Debug)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);
impl Rect {
    fn contains(self, p: [f32; 2]) -> bool {
        p[0] >= self.0 && p[1] >= self.1 && p[0] < self.0 + self.2 && p[1] < self.1 + self.3
    }
}
pub struct Widget {
    pub rect: Rect,
    pub action: Action,
    pub label: String,
    pub selected: bool,
    pub enabled: bool,
}
// Integer alpha composition, with direct copy for opaque pixels and rows.
fn blit(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32) {
    let clip = Rect(0.0, 0.0, dst.width() as f32, dst.height() as f32);
    blit_in(dst, src, x, y, clip);
}
fn blit_in(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32, clip: Rect) {
    for sy in 0..src.height() as i32 {
        let dy = y + sy;
        if dy < 0
            || dy >= dst.height() as i32
            || dy < clip.1 as i32
            || dy >= (clip.1 + clip.3) as i32
        {
            continue;
        }
        let start = 0.max(-x).max(clip.0 as i32 - x);
        let end = (src.width() as i32)
            .min(dst.width() as i32 - x)
            .min((clip.0 + clip.2) as i32 - x);
        if start >= end {
            continue;
        }
        let s = &src.as_raw()[((sy * src.width() as i32 + start) * 4) as usize
            ..((sy * src.width() as i32 + end) * 4) as usize];
        let begin = ((dy * dst.width() as i32 + x + start) * 4) as usize;
        let d = &mut dst.as_mut()[begin..begin + s.len()];
        for (a, b) in d
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(s.as_chunks::<4>().0.iter())
        {
            match b[3] {
                0 => {}
                255 => a.copy_from_slice(b),
                alpha => {
                    let k = u32::from(alpha);
                    for c in 0..3 {
                        a[c] =
                            ((u32::from(b[c]) * k + u32::from(a[c]) * (255 - k) + 127) / 255) as u8;
                    }
                    a[3] = 255;
                }
            }
        }
    }
}
fn fill(image: &mut RgbaImage, r: Rect, c: [u8; 4]) {
    for y in r.1.max(0.0) as u32..((r.1 + r.3).max(0.0) as u32).min(image.height()) {
        for x in r.0.max(0.0) as u32..((r.0 + r.2).max(0.0) as u32).min(image.width()) {
            let p = image.get_pixel_mut(x, y);
            if c[3] == 255 {
                *p = Rgba(c)
            } else {
                let a = u32::from(c[3]);
                for n in 0..3 {
                    p[n] = ((u32::from(c[n]) * a + u32::from(p[n]) * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }
}
fn frame(image: &mut RgbaImage, r: Rect, c: [u8; 4]) {
    for side in [
        Rect(r.0, r.1, r.2, 1.0),
        Rect(r.0, r.1 + r.3 - 1.0, r.2, 1.0),
        Rect(r.0, r.1, 1.0, r.3),
        Rect(r.0 + r.2 - 1.0, r.1, 1.0, r.3),
    ] {
        fill(image, side, c)
    }
}
type GlyphCache = std::cell::RefCell<HashMap<(char, u32), (fontdue::Metrics, Vec<u8>)>>;
struct Font {
    font: std::sync::Arc<fontdue::Font>,
    style: crate::unicode_text::Style,
    glyphs: GlyphCache,
}
impl Font {
    fn width(&self, s: &str, size: f32) -> f32 {
        if let Some(width) = crate::unicode_text::width(s, size, self.style) {
            return width;
        }
        s.chars()
            .map(|c| self.font.metrics(c, size).advance_width)
            .sum()
    }
    fn draw(&self, image: &mut RgbaImage, p: [f32; 2], size: f32, s: &str, color: [u8; 4]) {
        if crate::unicode_text::draw(image, p, size, s, color, self.style) {
            return;
        }
        let mut x = p[0];
        let mut cache = self.glyphs.borrow_mut();
        for c in s.chars() {
            let (m, b) = cache
                .entry((c, size.to_bits()))
                .or_insert_with(|| self.font.rasterize(c, size));
            for y in 0..m.height {
                for col in 0..m.width {
                    let px = x.round() as i32 + m.xmin + col as i32;
                    let py = p[1] as i32 + size as i32 - m.ymin - m.height as i32 + y as i32;
                    if px >= 0 && py >= 0 && px < image.width() as i32 && py < image.height() as i32
                    {
                        let coverage = if color == [0, 0, 0, 255] {
                            if b[y * m.width + col] >= 64 { 255 } else { 0 }
                        } else {
                            b[y * m.width + col]
                        };
                        let a = u32::from(coverage) * u32::from(color[3]) / 255;
                        let dest = image.get_pixel_mut(px as u32, py as u32);
                        for n in 0..3 {
                            dest[n] =
                                ((u32::from(color[n]) * a + u32::from(dest[n]) * (255 - a) + 127)
                                    / 255) as u8;
                        }
                    }
                }
            }
            x += m.advance_width;
        }
    }
    fn centered(&self, image: &mut RgbaImage, r: Rect, size: f32, s: &str, c: [u8; 4]) {
        self.draw(
            image,
            [
                r.0 + (r.2 - self.width(s, size)) * 0.5,
                r.1 + (r.3 - size) * 0.5 - 1.0,
            ],
            size,
            s,
            c,
        )
    }
    fn lines(&self, image: &mut RgbaImage, p: [f32; 2], size: f32, s: &str, color: [u8; 4]) {
        for (i, line) in s.lines().enumerate() {
            self.draw(
                image,
                [p[0], p[1] + i as f32 * (size + 5.0)],
                size,
                line,
                color,
            )
        }
    }
}
type ScaledKey = (String, u32, u32);
type LoadingImages = Vec<(String, Option<RgbaImage>)>;
#[derive(Default)]
struct LoadingMotion {
    value: f32,
    last: Option<Duration>,
}
impl LoadingMotion {
    fn sample(&mut self, target: f32, now: Duration) -> f32 {
        let target = target.clamp(0.0, 1.0);
        if let Some(last) = self.last.filter(|last| now >= *last) {
            if target < self.value {
                self.value = target;
            } else {
                let dt = now.saturating_sub(last).as_secs_f32();
                self.value += (target - self.value) * (1.0 - (-dt / 0.08).exp());
                if target - self.value < 0.0001 {
                    self.value = target;
                }
            }
        } else {
            self.value = target;
        }
        self.last = Some(now);
        self.value
    }
}
pub struct View {
    loading_motion: LoadingMotion,
    loading_art: Option<std::thread::JoinHandle<LoadingImages>>,
    font: Font,
    mono: Font,
    root: PathBuf,
    images: HashMap<String, Option<RgbaImage>>,
    registrations: HashMap<String, (Rect, [u32; 2])>,
    scaled: HashMap<ScaledKey, RgbaImage>,
    shells: HashMap<bool, RgbaImage>,
    pub labels: HashMap<String, String>,
    pub layout: crate::frontend_layout::Layout,
    tips: HashMap<String, String>,
    action_hover: Option<Action>,
    action_started: Duration,
    hover_from: Option<usize>,
    descriptions: [String; 4],
    short_descriptions: [String; 4],
    base: Option<(u64, RgbaImage)>,
    cached: Option<(u64, RgbaImage)>,
    last_card: Option<usize>,
    last_hover: Option<usize>,
    card_started: Duration,
    hover_started: Duration,
    last_server: Option<(usize, usize)>,
    server_started: Duration,
    offsets: [f32; 8],
    velocity: [f32; 8],
    motion_last: Duration,
    motion_remainder: Duration,
    pub compositions: u64,
    pub resizes: u64,
}
fn wrap_text(font: &Font, text: &str, size: f32, width: f32) -> String {
    if let Some(lines) = crate::unicode_text::wrap(text, width, size, font.style) {
        return lines.join("\n");
    }
    let mut result = String::new();
    let mut line = String::new();
    for paragraph in text.split('\n').take(20) {
        for word in paragraph.split_whitespace().take(100) {
            if !line.is_empty() && font.width(&format!("{line} {word}"), size) > width {
                result.push_str(&line);
                result.push('\n');
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            for c in word.chars().take(2000) {
                if font.width(&format!("{line}{c}"), size) > width && !line.is_empty() {
                    result.push_str(&line);
                    result.push('\n');
                    line.clear();
                }
                line.push(c);
            }
        }
        result.push_str(&line);
        result.push('\n');
        line.clear();
    }
    result.trim_end().to_owned()
}

// Align visible art, accounting for transparent registration margins.
fn fit_registration(bounds: Rect, size: [u32; 2], target: Rect) -> Rect {
    let sx = target.2 / bounds.2;
    let sy = target.3 / bounds.3;
    Rect(
        target.0 - bounds.0 * sx,
        target.1 - bounds.1 * sy,
        size[0] as f32 * sx,
        size[1] as f32 * sy,
    )
}

// start.dat's selected server sprite plays once through frame 47, then loops
// from label "aa" at frame 23. This is separate from role.dat's class effect.
fn server_selection_frame(tick: usize) -> usize {
    if tick < 47 {
        tick + 1
    } else {
        23 + (tick - 47) % 25
    }
}
// role.dat sprite 149 clips bitmap 144 at four successive widths.
fn loading_label_width(now: Duration) -> u32 {
    let tick = now.as_nanos() * 30 / 1_000_000_000;
    [68, 72, 76, 80][((tick % 40) / 10) as usize]
}
fn loading_glow(now: Duration) -> u16 {
    let tick = now.as_nanos() * 30 / 1_000_000_000;
    [256, 213, 171, 128, 171, 213, 256][(tick % 7) as usize]
}

mod assets;
mod exports;
mod render;
pub use exports::{benchmark, export_intro, export_unicode};

pub use widgets::*;
mod composition;
mod illustrations;
#[cfg(test)]
#[path = "../tests/frontend_view.rs"]
mod tests;
mod widgets;
