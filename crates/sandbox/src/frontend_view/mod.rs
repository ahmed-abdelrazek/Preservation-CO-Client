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
fn widget(rect: Rect, action: Action, label: impl Into<String>, selected: bool) -> Widget {
    Widget {
        rect,
        action,
        label: label.into(),
        selected,
        enabled: true,
    }
}
pub fn stage_position(cursor: [f32; 2], size: [f32; 2]) -> Option<[f32; 2]> {
    if size[0] <= 0.0
        || size[1] <= 0.0
        || cursor[0] < 0.0
        || cursor[1] < 0.0
        || cursor[0] >= size[0]
        || cursor[1] >= size[1]
    {
        return None;
    }
    Some(crate::frontend_layout::Layout::new(size).point(cursor))
}
pub fn widgets(f: &Frontend) -> Vec<Widget> {
    if f.intro.is_some() {
        return Vec::new();
    }
    if f.has_modal() {
        return if f.modal_action() == Action::DialogAccept {
            vec![
                widget(
                    Rect(382.5, 415.0, 96.0, 26.0),
                    Action::DialogAccept,
                    "OK",
                    false,
                ),
                widget(
                    Rect(542.5, 415.0, 96.0, 26.0),
                    Action::DialogCancel,
                    "Cancel",
                    false,
                ),
            ]
        } else {
            vec![widget(
                Rect(462.5, 415.0, 96.0, 26.0),
                Action::Dismiss,
                "OK",
                false,
            )]
        };
    }
    widgets_for(f, f.page)
}
fn widgets_for(f: &Frontend, page: Page) -> Vec<Widget> {
    let mut out = Vec::new();
    match page {
        Page::Login => {
            for (i, g) in f
                .catalog
                .groups
                .iter()
                .enumerate()
                .skip(f.group_page * 16)
                .take(16)
            {
                let slot = i % 16;
                out.push(widget(
                    Rect(
                        57.0 + (slot / 8) as f32 * 157.85,
                        168.0 + (slot % 8) as f32 * 51.9,
                        158.0,
                        58.0,
                    ),
                    Action::Group(i),
                    &g.name,
                    i == f.group,
                ));
            }
            if f.catalog.groups.len() > 16 {
                out.push(widget(
                    Rect(60.0, 582.0, 140.0, 28.0),
                    Action::GroupPage(false),
                    "Previous",
                    false,
                ));
                out.push(widget(
                    Rect(214.0, 582.0, 140.0, 28.0),
                    Action::GroupPage(true),
                    "Next",
                    false,
                ));
            }
            for (i, s) in f.catalog.groups[f.group]
                .servers
                .iter()
                .enumerate()
                .skip(f.server_page * 12)
                .take(12)
            {
                let slot = i % 12;
                out.push(widget(
                    Rect(
                        425.7 + (slot % 3) as f32 * 168.3,
                        193.75 + (slot / 3) as f32 * 91.25,
                        170.0,
                        90.0,
                    ),
                    Action::Server(i),
                    &s.name,
                    i == f.server,
                ));
            }
            if f.catalog.groups[f.group].servers.len() > 12 {
                out.push(widget(
                    Rect(430.0, 570.0, 140.0, 28.0),
                    Action::ServerPage(false),
                    "Previous",
                    false,
                ));
                out.push(widget(
                    Rect(790.0, 570.0, 140.0, 28.0),
                    Action::ServerPage(true),
                    "Next",
                    false,
                ));
            }
            out.push(widget(
                Rect(469.0, 642.0, 124.0, 25.0),
                Action::Focus(Field::Account),
                "",
                f.focus == Field::Account,
            ));
            out.push(widget(
                Rect(469.0, 673.0, 145.0, 25.0),
                Action::Focus(Field::Password),
                "",
                f.focus == Field::Password,
            ));
            out.push(widget(
                Rect(596.5, 646.4, 17.0, 15.0),
                Action::ToggleHistory,
                "",
                f.history_open,
            ));
            out.push(widget(
                Rect(624.5, 647.4, 22.0, 19.0),
                Action::Remember,
                "",
                false,
            ));
            out.push(widget(
                Rect(655.5, 647.4, 20.0, 20.0),
                Action::ClearAccount,
                "",
                false,
            ));
            for (link, x, w) in [
                (crate::frontend::Link::SignUp, 26.05, 82.0),
                (crate::frontend::Link::Purchase, 138.0, 109.0),
                (crate::frontend::Link::Help, 255.85, 57.0),
            ] {
                out.push(widget(
                    Rect(x, 713.35, w, 24.0),
                    Action::Link(link),
                    "",
                    false,
                ));
            }
            let mut enter = widget(
                Rect(657.0, 710.0, 125.0, 33.0),
                Action::Login,
                "Enter",
                false,
            );
            enter.enabled = f.selected_server().is_some();
            out.push(enter);
            out.push(widget(
                Rect(868.0, 710.0, 125.0, 33.0),
                Action::Exit,
                "Exit",
                false,
            ));
        }
        Page::Class => {
            for i in 0..8 {
                out.push(widget(
                    card_rect(i),
                    Action::Card(i),
                    format!(
                        "{} {}",
                        if i % 2 == 0 { "Male" } else { "Female" },
                        PROFESSIONS[i / 2]
                    ),
                    i == selected_card(f),
                ));
            }
            out.push(widget(
                Rect(41.4, 700.3, 132.0, 40.0),
                Action::Back,
                "Back",
                false,
            ));
            out.push(widget(
                Rect(859.05, 698.0, 132.0, 40.0),
                Action::Next,
                "Next",
                true,
            ));
        }
        Page::Details => {
            // The silhouettes and the buttons both select body size.
            out.push(widget(
                body_hit_rect(f.female, true),
                Action::Large(true),
                "",
                f.large,
            ));
            out.push(widget(
                body_hit_rect(f.female, false),
                Action::Large(false),
                "",
                !f.large,
            ));
            out.push(widget(
                Rect(805.0, 389.0, 146.0, 23.0),
                Action::Focus(Field::Name),
                "",
                true,
            ));
            out.push(widget(
                Rect(799.3, 438.0, 78.0, 48.0),
                Action::Large(true),
                "Big",
                f.large,
            ));
            out.push(widget(
                Rect(889.3, 438.0, 78.0, 48.0),
                Action::Large(false),
                "Small",
                !f.large,
            ));
            out.push(widget(
                Rect(41.4, 700.3, 132.0, 40.0),
                Action::Back,
                "Back",
                false,
            ));
            out.push(widget(
                Rect(843.0, 696.0, 164.0, 40.0),
                Action::Create,
                "Create the character",
                !f.name.value.trim().is_empty(),
            ));
        }
        Page::Confirm => {
            out.push(widget(
                Rect(370.0, 463.0, 96.0, 26.0),
                Action::Accept,
                "OK",
                false,
            ));
            out.push(widget(
                Rect(535.0, 463.0, 96.0, 26.0),
                Action::Cancel,
                "Cancel",
                false,
            ));
        }
        _ => {}
    };
    if page == Page::Login && f.history_open {
        let top = 637.0 - f.history.len().max(1) as f32 * 24.0;
        for (i, name) in f.history.iter().enumerate() {
            out.push(widget(
                Rect(468.0, top + i as f32 * 24.0, 146.0, 24.0),
                Action::ChooseAccount(i),
                name,
                i == f.history_index,
            ));
        }
    }
    out
}
fn selected_card(f: &Frontend) -> usize {
    f.profession * 2 + usize::from(f.female)
}
fn card_rect(i: usize) -> Rect {
    Rect(32.5 + i as f32 * 120.0, 181.5, 120.0, 410.0)
}
fn body_rect(female: bool, big: bool) -> Rect {
    match (female, big) {
        (false, true) => Rect(31.45, 141.35, 500.0, 705.0),
        (false, false) => Rect(399.7, 318.362, 312.0, 453.0),
        (true, true) => Rect(161.7, 168.65, 250.0, 650.0),
        (true, false) => Rect(482.06, 343.52, 156.0, 405.0),
    }
}
fn animated_card_rect(i: usize, bitmap: u16) -> Rect {
    let (w, h) = match bitmap {
        1 | 23 => (120.0, 410.0),
        21 => (140.0, 430.0),
        _ => (150.0, 450.0),
    };
    Rect(92.5 + i as f32 * 120.0 - w * 0.5, 386.5 - h * 0.5, w, h)
}
fn body_hit_rect(female: bool, big: bool) -> Rect {
    let mut rect = body_rect(female, big);
    rect.3 = rect.3.min(660.0 - rect.1);
    rect
}
pub fn hit(f: &Frontend, cursor: [f32; 2], size: [f32; 2]) -> Option<Action> {
    let p = stage_position(cursor, size)?;
    widgets(f)
        .into_iter()
        .rev()
        .find(|w| {
            w.enabled
                && crate::frontend_layout::Layout::new(size)
                    .rect(f.page, w.action, w.rect)
                    .contains(p)
        })
        .map(|w| w.action)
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
/// Measures CPU composition separately from GPU presentation, with real local art.
fn loading_label_frame(now: Duration) -> usize {
    const LETTERING: [usize; 4] = [48, 64, 80, 97];
    let tick = now.as_nanos() * 30 / 1_000_000_000;
    LETTERING[((tick % 40) / 10) as usize]
}

mod assets;
mod exports;
mod render;
pub use exports::{benchmark, export_intro, export_unicode};

#[cfg(test)]
#[path = "../tests/frontend_view.rs"]
mod tests;
