//! Text-only reader for the shipped Help pages. Never run scripts or follow URLs.
use super::*;
const HEIGHT: usize = 365;
const GREY: [u8; 3] = [164, 164, 164];
#[derive(Clone, Debug, Default)]
pub(super) struct Page {
    pub id: u8,
    pub scroll: usize,
    lines: Vec<Line>,
}
#[derive(Clone, Debug, Default)]
struct Line {
    text: String,
    color: [u8; 3],
    indent: f32,
    center: bool,
}
impl Page {
    fn step(&self) -> usize {
        if self.id == 50 { 14 } else { 16 }
    }
    fn max(&self) -> usize {
        (self.lines.len() * self.step() + 5).saturating_sub(HEIGHT)
    }
    fn parse(id: u8, html: &str, font: Option<&fontdue::Font>) -> Self {
        let mut page = Self {
            id,
            ..Default::default()
        };
        let mut body = false;
        let mut color = GREY;
        let mut center = false;
        let mut indent = 0.;
        let mut next = true;
        let mut width = 0.;
        for part in html.split('<').take(12000) {
            let Some((tag, raw)) = part.split_once('>') else {
                continue;
            };
            let tag = tag.to_ascii_lowercase();
            let element = tag.split_whitespace().next().unwrap_or_default();
            if element == "body" {
                body = true;
                continue;
            }
            if !body {
                continue;
            }
            if element == "/body" {
                break;
            }
            if matches!(element, "script" | "style") || element.starts_with('!') {
                continue;
            }
            if matches!(
                element,
                "p" | "/p" | "tr" | "br" | "br/" | "li" | "div" | "td"
            ) {
                if matches!(element, "br" | "br/") && next {
                    page.lines.push(Line::default());
                    indent = 0.;
                }
                next = true;
                if element == "p" || element == "td" {
                    indent = if tag.contains("text-indent") { 25. } else { 0. };
                    center = tag.contains("center");
                    color = GREY;
                }
                if element == "/p" && center {
                    page.lines.push(Line::default());
                    if id == 50 {
                        page.lines.push(Line::default());
                    }
                    center = false;
                }
            }
            if matches!(element, "/font" | "/span") {
                color = GREY;
            }
            if tag.contains("#00ff00")
                || tag.contains("lime")
                || (id == 14 && tag.contains("style4"))
            {
                color = [0, 255, 0]
            } else if tag.contains("#ffff00") {
                color = [255, 255, 0]
            } else if tag.contains("color:red") || tag.contains("#ff0000") {
                color = [255, 0, 0]
            } else if tag.contains("#999999") {
                color = GREY
            }
            let text = raw
                .replace("&nbsp;", " ")
                .replace("&hellip;", "…")
                .replace("&rdquo;", "”")
                .replace("&ldquo;", "“")
                .replace("&quot;", "\"")
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&#39;", "'");
            let size = if id == 50 {
                13.
            } else if center {
                16.
            } else {
                14.
            };
            for word in text.split_whitespace() {
                let advance = |c| font.map_or(size * 0.55, |f| f.metrics(c, size).advance_width);
                let len = crate::unicode_text::width(word, size, crate::unicode_text::Style::Chat)
                    .unwrap_or_else(|| word.chars().map(advance).sum::<f32>());
                let space = advance(' ');
                if next || width + space + len > 654. || page.lines.is_empty() {
                    page.lines.push(Line {
                        text: word.into(),
                        color,
                        center,
                        indent,
                    });
                    width = indent + len;
                    next = false;
                } else if let Some(line) = page.lines.last_mut() {
                    if !matches!(word, ":" | "." | "," | ";") {
                        line.text.push(' ');
                        width += space
                    }
                    line.text.push_str(word);
                    width += len;
                }
            }
        }
        page
    }
}

pub(super) fn load(
    assets: &mut Assets,
    art: &mut HashMap<String, Vec<RgbaImage>>,
) -> HashMap<u8, Page> {
    let mut pages = HashMap::new();
    for key in ["HelpBk", "HelpMore", "Close", "InsHelpBtnMoreClick"] {
        if let Ok(frame) = assets.image(&format!("data/main/{key}.bmp")) {
            art.insert(format!("Guide{key}"), vec![frame]);
        }
    }
    if let Some(mut click) = art.remove("GuideInsHelpBtnMoreClick")
        && let Some(more) = art.get_mut("GuideHelpMore")
    {
        more.append(&mut click);
    }
    if let Ok(img) = assets.image("Help/images/index_03.jpg") {
        art.insert("HelpPaper".into(), vec![img]);
    }
    for id in [
        0, 3, 4, 5, 6, 8, 10, 11, 12, 13, 14, 17, 19, 20, 22, 26, 28, 30, 31, 32, 40, 41, 44, 48,
        49, 50, 52, 56, 60,
    ] {
        let path = if id == 0 {
            "Help/Help.html".into()
        } else {
            format!("Help/help{id}.htm")
        };
        if let Ok(bytes) = assets.read(&path) {
            let font = crate::labels::chat_row_font().ok();
            let page = Page::parse(id, &String::from_utf8_lossy(&bytes), font.as_deref());
            if !page.lines.is_empty() {
                pages.insert(id, page);
            }
        }
    }
    pages
}
impl View {
    pub(super) fn show_help(&mut self, id: u8) -> Command {
        self.revision = self.revision.wrapping_add(1);
        let Some(page) = self
            .help_pages
            .get(&id)
            .or_else(|| self.help_pages.get(&20))
        else {
            return Command::Notice("Help page unavailable.".into());
        };
        self.social_ui.comm.help = Some(page.clone());
        self.social_ui.active_input = None;
        Command::None
    }
    pub(super) fn panel_topic(panel: Option<Panel>) -> u8 {
        match panel {
            Some(Panel::Trade) => 14,
            Some(Panel::Friends) => 5,
            Some(Panel::Team) => 6,
            Some(Panel::Guild) => 8,
            Some(Panel::Settings) => 19,
            Some(Panel::Equipment) => 4,
            Some(Panel::Skills) => 10,
            Some(Panel::Proficiencies) => 11,
            Some(Panel::Warehouse(_)) => 17,
            Some(Panel::Improve) => 22,
            Some(Panel::Enchant) => 44,
            Some(Panel::CraftItems) => 41,
            Some(Panel::Compose) => 60,
            Some(Panel::Booth) => 28,
            Some(Panel::Messages) => 32,
            _ => 3,
        }
    }
    pub(super) fn panel_help(&mut self) -> Command {
        self.show_help(Self::panel_topic(self.panel))
    }
    pub(super) fn help_origin(&self) -> [f32; 2] {
        [
            (self.width.saturating_sub(716) / 2) as f32,
            (self.height.saturating_sub(460) / 2) as f32,
        ]
    }
    pub fn help_under_cursor(&self) -> bool {
        let [x, y] = self.help_origin();
        self.social_ui.comm.help.is_some() && inside(self.cursor, [x, y, 716., 460.])
    }
    pub fn scroll_help(&mut self, lines: i32) {
        if let Some(page) = &mut self.social_ui.comm.help {
            page.scroll = page
                .scroll
                .saturating_add_signed(lines as isize * page.step() as isize)
                .min(page.max());
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(super) fn help_track(&mut self) {
        let y = self.help_origin()[1] + 83.;
        let offset = self.cursor[1] - y;
        if offset < 25. {
            self.scroll_help(-1)
        } else if offset > 340. {
            self.scroll_help(1)
        } else if let Some(page) = &mut self.social_ui.comm.help {
            page.scroll = ((offset - 25.) / 315. * page.max() as f32).round() as usize;
        }
    }
    pub(super) fn draw_help(&self, image: &mut RgbaImage, x: i64, y: i64) {
        let Some(page) = self.social_ui.comm.help.as_ref() else {
            return;
        };
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let mut paper = RgbaImage::from_pixel(671, HEIGHT as u32, image::Rgba([38, 65, 84, 255]));
        if let Some(bg) = self.art.get("HelpPaper").and_then(|a| a.first()) {
            for row in (0..HEIGHT).step_by(bg.height() as usize) {
                for col in (0..671).step_by(bg.width() as usize) {
                    image::imageops::overlay(&mut paper, bg, col, row as i64);
                }
            }
        }
        for (i, line) in page
            .lines
            .iter()
            .enumerate()
            .skip(page.scroll / page.step())
            .take(28)
        {
            let size = if page.id == 50 {
                13.
            } else if line.center {
                16.
            } else {
                14.
            };
            let style = crate::unicode_text::Style::Chat;
            let len = crate::unicode_text::width(&line.text, size, style).unwrap_or_else(|| {
                line.text
                    .chars()
                    .map(|c| font.metrics(c, size).advance_width)
                    .sum::<f32>()
            });
            let left = if line.center {
                (671. - len) / 2.
            } else if crate::unicode_text::rtl(&line.text, size, style) {
                667. - line.indent - len
            } else {
                4. + line.indent
            };
            let top = (i * page.step()) as f32 - page.scroll as f32;
            crate::labels::write_chat(&mut paper, &font, &line.text, [left, top], size, line.color);
        }
        image::imageops::overlay(image, &paper, x + 12, y + 83);
        let x = x as f32 + 683.;
        let y = y as f32 + 83.;
        social_panels::fill_rect(image, [x, y, 18., 365.], [244, 244, 244, 255]);
        let thumb = (295. * 365. / (365. + page.max() as f32)).max(24.);
        let pos = 34. + (295. - thumb) * page.scroll as f32 / page.max().max(1) as f32;
        social_panels::fill_rect(image, [x + 2., y + pos, 14., thumb], [205, 205, 205, 255]);
        for j in 0..6 {
            for dx in [-1., 1.] {
                let d = j as f32;
                for top in [y + 18. + d, y + 348. - d] {
                    social_panels::fill_rect(
                        image,
                        [x + 8. + dx * d, top, 3., 3.],
                        [90, 90, 90, 255],
                    );
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_help_topics_are_distinct() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
        if !root.join("Help").exists() {
            return;
        }
        let mut assets = Assets::open(&root).unwrap();
        let pages = load(&mut assets, &mut HashMap::new());
        for (id, title) in [
            (50, "The Whisper Chat Window"),
            (14, "Trade Window"),
            (31, "Black List"),
            (52, "Broadcast Messages"),
        ] {
            assert!(
                pages[&id].lines[0].text.starts_with(title),
                "{}",
                pages[&id].lines[0].text
            );
        }
        assert!(pages[&14].max() > 0);
    }
}
