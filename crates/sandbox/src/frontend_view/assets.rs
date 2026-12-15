use super::*;
impl View {
    pub fn intro_movie_image(&self, frame: usize) -> Option<(&RgbaImage, u64)> {
        if !(1..=24).contains(&frame) {
            return None;
        }
        Some((
            self.images
                .get(&format!("login-intro/{frame}.png"))?
                .as_ref()?,
            0x1b00000000000000 ^ frame as u64,
        ))
    }
    pub fn prepare_intro(&mut self) -> Result<()> {
        for frame in 1..=crate::login_intro::FRAMES {
            let key = format!("login-intro/{frame}.png");
            self.load(&key);
            if self
                .images
                .get(&key)
                .and_then(Option::as_ref)
                .is_none_or(|image| image.dimensions() != (1024, 768))
            {
                return Err(
                    "Original login intro is missing/invalid; run the platform ui-assets script"
                        .into(),
                );
            }
        }
        Ok(())
    }
    pub fn loading_complete(&self) -> bool {
        self.loading_motion.last.is_some() && self.loading_motion.value == 1.0
    }
    pub fn new(root: &Path, assets: &mut Assets) -> Result<Self> {
        let bytes = assets.read("ini/selectCharacter.ini")?;
        let ini = sandbox_data::ini::SectionCatalog::parse(&bytes);
        let desc = |key: &str| {
            ini.section("info")
                .and_then(|s| s.first(key))
                .unwrap_or("")
                .replace("\\n", "\n")
                .replace("~~~~", "")
        };
        let tip_bytes = assets.read("ini/flashLogin.ini")?;
        let tip_catalog = sandbox_data::ini::SectionCatalog::parse(&tip_bytes);
        let mut tips = HashMap::new();
        for key in [
            "saveAccount",
            "clearAccount",
            "popAccountList",
            "register",
            "paid",
            "help",
            "enterGame",
            "exitGame",
            "leftPage",
            "rightPage",
        ] {
            if let Some(value) = tip_catalog.section("tip").and_then(|s| s.first(key)) {
                tips.insert(key.to_owned(), value.to_owned());
            }
        }
        let loading_root = root.to_owned();
        let loading_art = std::thread::Builder::new()
            .name("loading-art".into())
            .spawn(move || {
                [130, 132, 134, 137, 138, 140, 144]
                    .into_iter()
                    .map(|index| {
                        let key = format!("role/{index}.png");
                        let path = loading_root.join(&key);
                        let image = (|| {
                            if fs::metadata(&path).ok()?.len() > 8 * 1024 * 1024 {
                                return None;
                            }
                            let mut reader = image::ImageReader::open(path).ok()?;
                            let mut limits = image::Limits::default();
                            limits.max_image_width = Some(1024);
                            limits.max_image_height = Some(192);
                            limits.max_alloc = Some(1024 * 1024);
                            reader.limits(limits);
                            reader.decode().ok().map(|image| image.into_rgba8())
                        })();
                        (key, image)
                    })
                    .collect()
            })
            .ok();
        Ok(Self {
            loading_motion: LoadingMotion::default(),
            loading_art,
            font: Font {
                style: crate::unicode_text::Style::Sans,
                font: crate::labels::font()?,
                glyphs: Default::default(),
            },
            mono: Font {
                style: crate::unicode_text::Style::Mono,
                font: crate::labels::monospace_font()?,
                glyphs: Default::default(),
            },
            root: root.to_owned(),
            images: Default::default(),
            registrations: Default::default(),
            scaled: Default::default(),
            shells: Default::default(),
            labels: Default::default(),
            layout: Default::default(),
            tips,
            action_hover: None,
            action_started: Duration::ZERO,
            hover_from: None,
            descriptions: std::array::from_fn(|i| desc(&format!("infoII{i}"))),
            short_descriptions: std::array::from_fn(|i| desc(&format!("info{i}"))),
            base: None,
            cached: None,
            last_card: None,
            last_hover: None,
            card_started: Duration::ZERO,
            hover_started: Duration::ZERO,
            last_server: None,
            server_started: Duration::ZERO,
            offsets: [0.0; 8],
            velocity: [0.0; 8],
            motion_last: Duration::ZERO,
            motion_remainder: Duration::ZERO,
            compositions: 0,
            resizes: 0,
        })
    }
    pub fn set_viewport(&mut self, viewport: [f32; 2]) {
        let next = crate::frontend_layout::Layout::new(viewport);
        if next.width != self.layout.width || next.height != self.layout.height {
            self.layout = next;
            self.base = None;
            self.cached = None;
            self.shells.clear();
            self.scaled.clear();
        }
    }
    pub(super) fn widgets(&self, f: &Frontend, page: Page) -> Vec<Widget> {
        widgets_for(f, page)
            .into_iter()
            .map(|mut w| {
                w.rect = self.layout.rect(page, w.action, w.rect);
                w
            })
            .collect()
    }
    pub(super) fn load(&mut self, key: &str) {
        if self.images.contains_key(key) {
            return;
        }
        if let Some(component) = key.strip_prefix("selected-body/") {
            let normal = format!("components/{component}");
            let selected = normal.replace("/1.png", "/3.png");
            self.load(&normal);
            self.load(&selected);
            let image = match (self.images.get(&normal), self.images.get(&selected)) {
                (Some(Some(mask)), Some(Some(state)))
                    if mask.dimensions() == state.dimensions() =>
                {
                    let mut image = state.clone();
                    for (pixel, mask) in image.pixels_mut().zip(mask.pixels()) {
                        if mask[3] == 0 {
                            pixel[3] = 0;
                        }
                    }
                    Some(image)
                }
                _ => None,
            };
            self.images.insert(key.to_owned(), image);
            return;
        }
        let pulse = key
            .strip_prefix("pulse/")
            .and_then(|v| v.parse::<u8>().ok());
        let group_label = key.strip_prefix("group-label/");
        let selected_card = key.strip_prefix("selected-card/");
        let source = if pulse.is_some() {
            "login/39.png".to_owned()
        } else if let Some(card) = selected_card {
            format!("cards/{}-23.png", card.trim_end_matches(".png"))
        } else if let Some(movie) = group_label {
            format!("movie-frames/{movie}/1.png")
        } else {
            key.to_owned()
        };
        let path = self.root.join(&source);
        // Check the size before reading so an oversized file is never loaded.
        let image = fs::metadata(&path)
            .ok()
            .filter(|m| m.len() < 8 * 1024 * 1024)
            .and_then(|_| fs::read(&path).ok())
            .and_then(|b| {
                let mut r = image::ImageReader::new(std::io::Cursor::new(b))
                    .with_guessed_format()
                    .ok()?;
                let mut lim = image::Limits::default();
                lim.max_image_width = Some(4096);
                lim.max_image_height = Some(4096);
                lim.max_alloc = Some(64 * 1024 * 1024);
                r.limits(lim);
                r.decode().ok()
            })
            .map(|i| {
                let mut image = i.into_rgba8();
                if let Some(level) = pulse {
                    for p in image.pixels_mut() {
                        p[3] = (u16::from(p[3]) * u16::from(level.min(15)) / 15) as u8;
                    }
                }
                if selected_card.is_some() {
                    let start = image.height().saturating_sub(26);
                    for (x, y, p) in image.enumerate_pixels_mut() {
                        if y >= start
                            && x > 4
                            && x < 115
                            && p[0] > 100
                            && p[1] > 85
                            && p[2] > 50
                            && p[3] > 128
                        {
                            *p = Rgba([243, 225, 120, p[3]]);
                        }
                    }
                }
                if group_label.is_some() {
                    for p in image.pixels_mut() {
                        if p[0] < 110 && p[1] < 80 && p[2] < 65 && p[3] > 128 {
                            p[0] = 145;
                            p[1] = 38;
                            p[2] = 15;
                        } else {
                            p[3] = 0;
                        }
                    }
                }
                // rsDragon.swf's root sets alpha to 80%; exported child frames
                // retain their own alpha but do not include that root property.
                if key.starts_with("region-effects/") {
                    for pixel in image.pixels_mut() {
                        pixel[3] = (u16::from(pixel[3]) * 4 / 5) as u8;
                    }
                }
                // The movie masks this authoring strip above its lower border.
                if key == "role/120.png" && image.height() > 32 {
                    image::imageops::crop_imm(&image, 0, 32, image.width(), image.height() - 32)
                        .to_image()
                } else {
                    image
                }
            });
        self.images.insert(key.to_owned(), image);
    }
    pub(super) fn registration(&mut self, key: &str) -> Option<(Rect, [u32; 2])> {
        if let Some(value) = self.registrations.get(key) {
            return Some(*value);
        }
        self.load(key);
        let image = self.images.get(key)?.as_ref()?;
        let mut min = [image.width(), image.height()];
        let mut max = [0, 0];
        for (x, y, p) in image.enumerate_pixels() {
            if p[3] > 128 {
                min[0] = min[0].min(x);
                min[1] = min[1].min(y);
                max[0] = max[0].max(x);
                max[1] = max[1].max(y);
            }
        }
        if min[0] > max[0] || min[1] > max[1] {
            return None;
        }
        let value = (
            Rect(
                min[0] as f32,
                min[1] as f32,
                (max[0] - min[0] + 1) as f32,
                (max[1] - min[1] + 1) as f32,
            ),
            [image.width(), image.height()],
        );
        self.registrations.insert(key.to_owned(), value);
        Some(value)
    }
    pub(super) fn painted_rect(&mut self, key: &str, r: Rect) -> Rect {
        self.registration(key).map_or(r, |(bounds, size)| {
            Rect(
                r.0 + bounds.0 * r.2 / size[0] as f32,
                r.1 + bounds.1 * r.3 / size[1] as f32,
                bounds.2 * r.2 / size[0] as f32,
                bounds.3 * r.3 / size[1] as f32,
            )
        })
    }
    pub(super) fn fit_painted(&mut self, key: &str, target: Rect) -> Rect {
        self.registration(key).map_or(target, |(bounds, size)| {
            fit_registration(bounds, size, target)
        })
    }
    pub(super) fn image(&mut self, dst: &mut RgbaImage, key: &str, r: Rect) -> bool {
        let clip = Rect(0.0, 0.0, dst.width() as f32, dst.height() as f32);
        self.image_in(dst, key, r, clip)
    }
    pub(super) fn image_in(&mut self, dst: &mut RgbaImage, key: &str, r: Rect, clip: Rect) -> bool {
        let cache = (key.to_owned(), r.2.max(1.0) as u32, r.3.max(1.0) as u32);
        if !self.scaled.contains_key(&cache) {
            self.load(key);
            let Some(Some(src)) = self.images.get(key) else {
                return false;
            };
            let image = if src.dimensions() == (cache.1, cache.2) {
                src.clone()
            } else {
                self.resizes += 1;
                image::imageops::resize(
                    src,
                    cache.1,
                    cache.2,
                    image::imageops::FilterType::Triangle,
                )
            };
            self.scaled.insert(cache.clone(), image);
        }
        if let Some(src) = self.scaled.get(&cache) {
            blit_in(dst, src, r.0 as i32, r.1 as i32, clip);
        }
        true
    }
    pub(super) fn art(&mut self, dst: &mut RgbaImage, id: u16, r: Rect) -> bool {
        self.image(dst, &format!("role/{id}.png"), r)
    }
    pub(super) fn footer(&mut self, dst: &mut RgbaImage) {
        self.art(
            dst,
            120,
            Rect(
                0.0,
                660.0 + self.layout.dy(),
                self.layout.width as f32,
                108.0,
            ),
        );
        self.art(
            dst,
            119,
            Rect(
                346.0 + self.layout.dx() * 0.5,
                612.0 + self.layout.dy(),
                320.0,
                74.0,
            ),
        );
    }
    pub(super) fn shell(&mut self, dst: &mut RgbaImage, login: bool) {
        self.art(
            dst,
            51,
            Rect(
                0.0,
                41.5,
                self.layout.width as f32,
                637.0 + self.layout.dy(),
            ),
        );
        self.art(dst, 123, Rect(0.0, 0.0, self.layout.width as f32, 116.0));
        self.art(
            dst,
            122,
            Rect(255.0 + self.layout.dx() * 0.5, 28.0, 494.0, 140.0),
        );
        self.art(
            dst,
            120,
            Rect(
                0.0,
                660.0 + self.layout.dy(),
                self.layout.width as f32,
                108.0,
            ),
        );
        if login {
            self.image(
                dst,
                "login/328.png",
                Rect(
                    256.5 + self.layout.dx() * 0.5,
                    606.4 + self.layout.dy(),
                    508.0,
                    98.0,
                ),
            );
        } else {
            self.art(
                dst,
                119,
                Rect(
                    346.0 + self.layout.dx() * 0.5,
                    612.0 + self.layout.dy(),
                    320.0,
                    74.0,
                ),
            );
        }
        self.image(
            dst,
            "logo-native.png",
            Rect(776.0 + self.layout.dx(), 2.0, 248.0, 78.0),
        );
    }
    pub(super) fn header_trim(&mut self, dst: &mut RgbaImage) {
        self.art(dst, 123, Rect(0.0, 0.0, self.layout.width as f32, 116.0));
        self.art(
            dst,
            122,
            Rect(255.0 + self.layout.dx() * 0.5, 28.0, 494.0, 140.0),
        );
        self.image(
            dst,
            "logo-native.png",
            Rect(776.0 + self.layout.dx(), 2.0, 248.0, 78.0),
        );
    }
    pub(super) fn intro_handoff(&mut self, dst: &mut RgbaImage, frame: usize) {
        let (top, bottom) = self.layout.intro_handoff(frame);
        let width = self.layout.width as f32;
        // Share the actual login chrome, keeping foreground sizes and center
        // anchors. Only the native horizontal strips expand with the viewport.
        self.art(dst, 120, Rect(0., 660. + bottom, width, 108.));
        self.image(
            dst,
            "login/328.png",
            Rect(256.5 + self.layout.dx() * 0.5, 606.4 + bottom, 508., 98.),
        );
        let native_bottom = if frame == 25 { -185.55 } else { -78.25 };
        if frame < 27 {
            let y = if frame == 25 { 533.36 } else { 674.04 } + bottom - native_bottom;
            fill(
                dst,
                Rect(0., y, width, self.layout.height as f32 - y),
                [0, 0, 0, 255],
            );
        }
        self.art(dst, 123, Rect(0., top, width, 116.));
        self.art(
            dst,
            122,
            Rect(255. + self.layout.dx() * 0.5, 28. + top, 494., 140.),
        );
        if frame < 27 {
            let end = top + if frame == 25 { 25.03 } else { 12.98 };
            fill(dst, Rect(0., 0., width, end), [0, 0, 0, 255]);
        }
    }
    pub(super) fn foreground_trim(&mut self, dst: &mut RgbaImage) {
        self.header_trim(dst);
        self.art(
            dst,
            119,
            Rect(
                346.0 + self.layout.dx() * 0.5,
                612.0 + self.layout.dy(),
                320.0,
                74.0,
            ),
        );
    }
}
