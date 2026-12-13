use super::*;
impl View {
    pub(super) fn controls(&mut self, dst: &mut RgbaImage, f: &Frontend) {
        self.controls_for(dst, f, f.page)
    }
    pub(super) fn controls_for(&mut self, dst: &mut RgbaImage, f: &Frontend, page: Page) {
        if page == Page::Login && f.history_open {
            let count = f.history.len().max(1) as f32;
            let r = Rect(
                466.0 + self.layout.dx() * 0.5,
                635.0 - count * 24.0 + self.layout.dy(),
                150.0,
                count * 24.0 + 4.0,
            );
            fill(dst, r, [10, 17, 20, 255]);
            frame(dst, r, GOLD);
            if f.history.is_empty() {
                self.font
                    .draw(dst, [r.0 + 5.0, r.1 + 5.0], 11.0, "No saved accounts", GOLD);
            }
        }
        for w in self.widgets(f, page) {
            let hover = f.hover == Some(w.action);
            let active = hover || w.selected;
            let original_button = match w.action {
                Action::ToggleHistory => Some(336),
                Action::Remember => Some(343),
                Action::ClearAccount => Some(350),
                Action::Link(crate::frontend::Link::SignUp) => Some(300),
                Action::Link(crate::frontend::Link::Purchase) => Some(306),
                Action::Link(crate::frontend::Link::Help) => Some(311),
                _ => None,
            };
            if let Some(id) = original_button {
                let state = if f.pressed == Some(w.action) {
                    "3_down"
                } else if hover {
                    "2_over"
                } else {
                    "1_up"
                };
                self.image(
                    dst,
                    &format!("login-buttons/DefineButton2_{id}/{state}.png"),
                    w.rect,
                );
                continue;
            }
            if matches!(w.action, Action::ChooseAccount(_)) {
                if active {
                    fill(dst, w.rect, [58, 72, 75, 255]);
                }
                self.mono
                    .draw(dst, [w.rect.0 + 5.0, w.rect.1 + 2.0], 14.0, &w.label, GOLD);
                continue;
            }
            if let Action::Card(_) = w.action {
                continue;
            }
            if matches!(w.action, Action::Large(_)) && w.label.is_empty() {
                continue;
            }
            if let Action::Focus(field) = w.action {
                let input = match field {
                    Field::Account => &f.account,
                    Field::Password => &f.password,
                    Field::Name => &f.name,
                };
                let shown = if field == Field::Password {
                    crate::unicode_text::mask(&input.value)
                } else {
                    input.value.clone()
                };
                if input.selected {
                    fill(
                        dst,
                        Rect(
                            w.rect.0 + 2.0,
                            w.rect.1 + 2.0,
                            w.rect.2 - 4.0,
                            w.rect.3 - 4.0,
                        ),
                        [43, 60, 76, 255],
                    );
                }
                let prefix = if field == Field::Password {
                    crate::unicode_text::mask(&input.value[..input.caret])
                } else {
                    input.value[..input.caret].to_owned()
                };
                let caret = crate::unicode_text::caret(&shown, input.caret, 14., self.mono.style)
                    .unwrap_or_else(|| self.mono.width(&prefix, 14.));
                let align = crate::unicode_text::right_aligned_x(
                    &shown,
                    14.,
                    self.mono.style,
                    0.,
                    w.rect.2 - 12.,
                );
                let pan = (caret + align - (w.rect.2 - 12.0)).max(0.0);
                let x = (w.rect.0 + 3.0).max(0.0) as u32;
                let y = w.rect.1.max(0.0) as u32;
                let width = (w.rect.2 - 6.0).max(1.0) as u32;
                let height = w.rect.3.max(1.0) as u32;
                let mut field_image =
                    image::imageops::crop_imm(dst, x, y, width, height).to_image();
                self.mono.draw(
                    &mut field_image,
                    [
                        2.0 + align - pan,
                        if field == Field::Name { -3.0 } else { 3.0 },
                    ],
                    14.0,
                    &shown,
                    [225, 222, 185, 255],
                );
                blit(dst, &field_image, x as i32, y as i32);
                continue;
            }
            if let Action::Group(g) = w.action {
                self.image(
                    dst,
                    &format!("movie-frames/{}/1.png", f.catalog.groups[g].movie),
                    w.rect,
                );
                if active {
                    self.image(
                        dst,
                        &format!("group-label/{}", f.catalog.groups[g].movie),
                        w.rect,
                    );
                }
                continue;
            }
            if matches!(w.action, Action::Server(_)) {
                self.image(
                    dst,
                    "login/32.png",
                    Rect(w.rect.0 + 8.0, w.rect.1 + 61.0, 18.0, 18.0),
                );
                self.font.centered(
                    dst,
                    Rect(w.rect.0 + 22.0, w.rect.1 + 56.0, w.rect.2 - 22.0, 24.0),
                    13.0,
                    &w.label,
                    INK,
                );

                continue;
            }
            if matches!(w.action, Action::Login | Action::Exit) {
                let id = match w.action {
                    Action::Login => {
                        if active {
                            314
                        } else {
                            312
                        }
                    }
                    _ => {
                        if active {
                            321
                        } else {
                            319
                        }
                    }
                };
                self.image(dst, &format!("login/{id}.png"), w.rect);
                continue;
            }
            let id = match w.action {
                Action::Back => Some(if active { 214 } else { 212 }),
                Action::Next => Some(if active { 222 } else { 220 }),
                Action::Create => Some(if active { 354 } else { 352 }),
                Action::Large(true) => Some(if active { 305 } else { 303 }),
                Action::Large(false) => Some(if active { 312 } else { 310 }),
                Action::Accept | Action::Dismiss => Some(if active { 15 } else { 13 }),
                Action::Cancel => Some(if active { 8 } else { 6 }),
                _ => None,
            };
            if let Some(id) = id {
                self.art(dst, id, w.rect);
            } else {
                fill(
                    dst,
                    w.rect,
                    if active {
                        [84, 57, 32, 255]
                    } else {
                        [21, 31, 31, 255]
                    },
                );
                frame(dst, w.rect, GOLD);
                self.font.centered(dst, w.rect, 15.0, &w.label, GOLD);
            }
        }
    }
    pub(super) fn compose(&mut self, f: &Frontend) -> RgbaImage {
        self.compositions += 1;
        let mut dst =
            RgbaImage::from_pixel(self.layout.width, self.layout.height, Rgba([0, 0, 0, 255]));
        if matches!(f.page, Page::Loading(..)) {
            return dst;
        }
        let login = f.page == Page::Login;
        if !self.shells.contains_key(&login) {
            self.shell(&mut dst, login);
            self.shells.insert(login, dst.clone());
        } else if let Some(shell) = self.shells.get(&login) {
            dst = shell.clone();
        }
        match f.page {
            Page::Login => {
                self.font.draw(
                    &mut dst,
                    [20.0, 16.0],
                    13.0,
                    "Version: 5065",
                    [205, 205, 185, 255],
                );
                self.image(
                    &mut dst,
                    "login/182.png",
                    Rect(41.15, 158.0 + self.layout.dy() * 0.5, 346.0, 442.0),
                );
                for i in 0..12 {
                    let x = 425.7 + (i % 3) as f32 * 168.3 + self.layout.dx();
                    let y = 193.75 + (i / 3) as f32 * 91.25 + self.layout.dy() * 0.5;
                    fill(
                        &mut dst,
                        Rect(x + 4.0, y + 52.0, 156.0, 31.0),
                        [126, 111, 77, 75],
                    );
                    self.image(&mut dst, "login/23.png", Rect(x + 4.0, y, 156.0, 58.0));
                }
                for w in self.widgets(f, f.page) {
                    if let Action::Server(s) = w.action {
                        let server = &f.catalog.groups[f.group].servers[s];
                        let key = format!("movie-frames/{}/1.png", server.picture);
                        if !self.image(&mut dst, &key, w.rect) {
                            self.image(&mut dst, &format!("server-{}-{s}.png", f.group), w.rect);
                        }
                    }
                }
            }
            Page::Class => {
                self.art(&mut dst, 153, Rect(5.0, 112.0, 214.0, 26.0));
                self.footer(&mut dst);
                self.font.lines(
                    &mut dst,
                    [262.0, 686.0 + self.layout.dy()],
                    12.0,
                    &self.short_descriptions[f.profession],
                    GOLD,
                );
            }
            Page::Details | Page::Confirm => {
                self.art(&mut dst, 261, Rect(5.0, 112.0, 214.0, 26.0));
                for big in [true, false] {
                    let id = match (f.female, big) {
                        (true, true) => 287,
                        (true, false) => 302,
                        (false, true) => 335,
                        (false, false) => 348,
                    };
                    let state = if f.hover == Some(Action::Large(big)) {
                        2
                    } else {
                        1
                    };
                    self.image(
                        &mut dst,
                        &format!(
                            "{}/DefineSprite_{id}/{state}.png",
                            if f.large == big {
                                "selected-body"
                            } else {
                                "components"
                            }
                        ),
                        self.layout
                            .rect(f.page, Action::Large(big), body_rect(f.female, big)),
                    );
                }
                self.mono.lines(
                    &mut dst,
                    [664.3 + self.layout.dx(), 168.05 + self.layout.dy() * 0.5],
                    14.0,
                    &self.descriptions[f.profession],
                    [0, 0, 0, 255],
                );
                self.art(
                    &mut dst,
                    263,
                    Rect(
                        648.3 + self.layout.dx(),
                        375.6 + self.layout.dy() * 0.5,
                        320.0,
                        42.0,
                    ),
                );
                self.font.draw(
                    &mut dst,
                    [706.0 + self.layout.dx(), 445.0 + self.layout.dy() * 0.5],
                    16.0,
                    "Body size",
                    INK,
                );
                self.footer(&mut dst);
                if f.page == Page::Confirm {
                    self.controls_for(&mut dst, f, Page::Details);
                    fill(
                        &mut dst,
                        Rect(
                            0.0,
                            0.0,
                            self.layout.width as f32,
                            self.layout.height as f32,
                        ),
                        [0, 0, 0, 204],
                    );
                    // These foreground display-list layers sit above the original modal mask.
                    self.foreground_trim(&mut dst);
                    self.art(
                        &mut dst,
                        3,
                        Rect(
                            275.0 + self.layout.dx() * 0.5,
                            230.0 + self.layout.dy() * 0.5,
                            450.0,
                            276.0,
                        ),
                    );
                    self.art(
                        &mut dst,
                        (24 + selected_card(f) * 2) as u16,
                        Rect(
                            282.0 + self.layout.dx() * 0.5,
                            282.0 + self.layout.dy() * 0.5,
                            128.0,
                            141.0,
                        ),
                    );
                    self.mono.draw(
                        &mut dst,
                        [
                            555.0 + self.layout.dx() * 0.5,
                            290.0 + self.layout.dy() * 0.5,
                        ],
                        13.0,
                        &f.name.value,
                        [235, 232, 212, 255],
                    );
                    self.mono.draw(
                        &mut dst,
                        [
                            555.0 + self.layout.dx() * 0.5,
                            333.0 + self.layout.dy() * 0.5,
                        ],
                        13.0,
                        if f.large { "Big" } else { "Small" },
                        [235, 232, 212, 255],
                    );
                    self.mono.draw(
                        &mut dst,
                        [
                            555.0 + self.layout.dx() * 0.5,
                            371.0 + self.layout.dy() * 0.5,
                        ],
                        13.0,
                        &format!(
                            "{} {}",
                            if f.female { "Female" } else { "Male" },
                            PROFESSIONS[f.profession]
                        ),
                        [235, 232, 212, 255],
                    );
                }
            }
            _ => {}
        }
        self.controls(&mut dst, f);
        dst
    }
    pub(super) fn paint_cards(&mut self, dst: &mut RgbaImage, f: &Frontend, now: Duration) {
        let selected = selected_card(f);
        let click = (now.saturating_sub(self.card_started).as_secs_f64() * 30.0) as usize;
        let hover = (now.saturating_sub(self.hover_started).as_secs_f64() * 30.0) as usize;
        let current = self.last_hover;
        let elapsed = now
            .saturating_sub(self.motion_last)
            .min(Duration::from_secs(1));
        self.motion_last = now;
        self.motion_remainder += elapsed;
        let step = Duration::from_nanos(1_000_000_000 / 30);
        while self.motion_remainder >= step {
            for i in 0..8 {
                let target = match current {
                    Some(h) if i < h => -10.0,
                    Some(h) if i > h => 10.0,
                    _ => 0.0,
                };
                self.velocity[i] += (target - self.offsets[i]) * 0.2;
                self.velocity[i] *= 0.7;
                self.offsets[i] += self.velocity[i];
            }
            self.motion_remainder -= step;
        }
        let mut order: Vec<usize> = (0..8)
            .filter(|i| Some(*i) != current && *i != selected)
            .collect();
        order.push(selected);
        if let Some(i) = current.filter(|i| *i != selected) {
            order.push(i)
        }
        for i in order {
            let bitmap = if i == selected {
                if click < 21 { 21 } else { 23 }
            } else if current == Some(i) {
                [5, 7, 9, 11, 13, 15, 17, 19, 21][hover.min(8)]
            } else if self.hover_from == Some(i) && hover < 9 {
                [21, 19, 17, 15, 13, 11, 9, 7, 5][hover]
            } else {
                1
            };
            let mut r = animated_card_rect(i, bitmap);
            r.0 += self.layout.dx() * i as f32 / 7.0 + self.offsets[i];
            r.1 += self.layout.dy() * 0.5;
            let key = if i == selected && bitmap == 23 {
                format!("selected-card/{}.png", i + 1)
            } else {
                format!("cards/{}-{bitmap}.png", i + 1)
            };
            self.image(dst, &key, r);
            if i == selected {
                let center =
                    92.5 + i as f32 * 120.0 + self.layout.dx() * i as f32 / 7.0 + self.offsets[i];
                let y = 386.5 + self.layout.dy() * 0.5;
                let frame = (now.as_secs_f64() * 30.0) as usize % 13 + 1;
                self.image_in(
                    dst,
                    &format!("portrait-border/{frame}.png"),
                    Rect(r.0 + 3.0, r.1 + 3.0, r.2 - 6.0, r.3 - 36.0),
                    Rect(r.0, r.1, r.2, r.3 - 30.0),
                );
                if click < 22 {
                    self.image_in(
                        dst,
                        &format!("effects/DefineSprite_111/{}.png", click + 1),
                        Rect(center - 105.0, y - 290.0, 210.0, 580.0),
                        Rect(r.0, r.1, r.2, r.3 - 30.0),
                    );
                }
            }
        }
        // The footer and header sit above the card/effect display list.
        if let Some((_, base)) = &self.base {
            let first = ((660.0 + self.layout.dy()) as u32).min(dst.height());
            let start = (first * dst.width() * 4) as usize;
            dst.as_mut()[start..].copy_from_slice(&base.as_raw()[start..]);
        }
        self.foreground_trim(dst);
    }
    pub(super) fn paint_birds(&mut self, dst: &mut RgbaImage, now: Duration) {
        // Original 18-frame wing cycle. Three staggered native background
        // flights; their paths reflow with the viewport and remain behind UI.
        for (index, (delay, y, width)) in
            [(0.0, 178.0, 27.0), (6.7, 365.0, 22.0), (13.4, 580.0, 18.0)]
                .into_iter()
                .enumerate()
        {
            let phase = (now.as_secs_f32() + delay).rem_euclid(20.066_668) / 20.066_668;
            let x = -40.0 + phase * (self.layout.width as f32 + 80.0);
            let y = y + self.layout.dy() * 0.5 + (phase * std::f32::consts::TAU).sin() * 18.0;
            let frame = ((now.as_secs_f64() * 30.0) as usize + index * 6) % 18 + 1;
            self.image(
                dst,
                &format!("login-birds/DefineSprite_21/{frame}.png"),
                Rect(x, y, width, width * 1.21),
            );
        }
        // Restore opaque foreground panels/controls over the background birds.
        let Some((_, base)) = &self.base else { return };
        let mut masks = vec![
            Rect(0.0, 0.0, self.layout.width as f32, 168.0),
            Rect(
                0.0,
                660.0 + self.layout.dy(),
                self.layout.width as f32,
                108.0,
            ),
            Rect(41.15, 158.0 + self.layout.dy() * 0.5, 346.0, 442.0),
            Rect(
                256.5 + self.layout.dx() * 0.5,
                606.4 + self.layout.dy(),
                508.0,
                98.0,
            ),
        ];
        for i in 0..12 {
            masks.push(Rect(
                425.7 + (i % 3) as f32 * 168.3 + self.layout.dx(),
                193.75 + (i / 3) as f32 * 91.25 + self.layout.dy() * 0.5,
                170.0,
                90.0,
            ));
        }
        for r in masks {
            let left = (r.0.max(0.0) as u32).min(dst.width());
            let right = ((r.0 + r.2).max(0.0) as u32).min(dst.width());
            for y in (r.1.max(0.0) as u32)..((r.1 + r.3).max(0.0) as u32).min(dst.height()) {
                let start = ((y * dst.width() + left) * 4) as usize;
                let end = ((y * dst.width() + right) * 4) as usize;
                dst.as_mut()[start..end].copy_from_slice(&base.as_raw()[start..end]);
            }
        }
    }
    pub(super) fn loading(&mut self, dst: &mut RgbaImage, f: &Frontend, now: Duration) {
        let frame = (self.loading_motion.sample(f.progress(now), now) * 97.0).round() as usize;
        let key = format!("loading/{frame}.png");
        self.load(&key);
        // Preserve both dragon ends and the central lettering; only empty bar spans stretch.
        for (suffix, x, w) in [
            ("left", 0, 82),
            ("span-left", 82, 366),
            ("center", 448, 128),
            ("span-right", 576, 366),
            ("right", 942, 82),
        ] {
            let part = format!("{key}#{suffix}");
            if !self.images.contains_key(&part) {
                let image = self
                    .images
                    .get(&key)
                    .and_then(|i| i.as_ref())
                    .map(|source| {
                        image::imageops::crop_imm(source, x, 0, w, source.height()).to_image()
                    });
                self.images.insert(part, image);
            }
        }
        let y = 286.0 + self.layout.dy() * 0.5;
        let middle = (self.layout.width as f32 - 292.0) * 0.5;
        for (suffix, x, w) in [
            ("left", 0.0, 82.0),
            ("span-left", 82.0, middle),
            ("center", 82.0 + middle, 128.0),
            ("span-right", 210.0 + middle, middle),
            ("right", self.layout.width as f32 - 82.0, 82.0),
        ] {
            self.image(dst, &format!("{key}#{suffix}"), Rect(x, y, w, 192.0));
        }
        // The native lettering has its own 40-frame / 30 Hz dot loop.
        // Replace the complete lower center crop, including its background,
        // so the progress-selected bitmap cannot leave stale dots behind.
        let label_key = format!("loading/{}.png", loading_label_frame(now));
        self.load(&label_key);
        let label = format!("{label_key}#lettering");
        if !self.images.contains_key(&label) {
            let image = self
                .images
                .get(&label_key)
                .and_then(|i| i.as_ref())
                .map(|source| image::imageops::crop_imm(source, 448, 128, 128, 64).to_image());
            self.images.insert(label.clone(), image);
        }
        self.image(dst, &label, Rect(82.0 + middle, y + 128.0, 128.0, 64.0));
    }
    pub(super) fn tooltip(&self, f: &Frontend) -> Option<String> {
        let action = f.hover?;
        let key = match action {
            Action::Remember => "saveAccount",
            Action::ClearAccount => "clearAccount",
            Action::ToggleHistory => "popAccountList",
            Action::Link(crate::frontend::Link::SignUp) => "register",
            Action::Link(crate::frontend::Link::Purchase) => "paid",
            Action::Link(crate::frontend::Link::Help) => "help",
            Action::Login => "enterGame",
            Action::Exit => "exitGame",
            Action::GroupPage(false) | Action::ServerPage(false) => "leftPage",
            Action::GroupPage(true) | Action::ServerPage(true) => "rightPage",
            Action::Back => return Some("Back".into()),
            Action::Next => return Some("Next".into()),
            Action::Create => return Some("Create the character".into()),
            Action::Server(i) => {
                let server = f.catalog.groups[f.group].servers.get(i)?;
                return Some(if server.hint.is_empty() {
                    server.name.clone()
                } else {
                    format!("{}\n{}", server.name, server.hint)
                });
            }
            _ => return None,
        };
        self.tips.get(key).cloned()
    }
    pub(super) fn wrapped(&self, value: &str, width: f32) -> String {
        if let Some(lines) = crate::unicode_text::wrap(value, width, 13., self.font.style) {
            return lines.join("\n");
        }
        let mut result = String::new();
        let mut line = String::new();
        for word in value.split_whitespace().take(100) {
            if !line.is_empty() && self.font.width(&format!("{line} {word}"), 13.0) > width {
                result.push_str(&line);
                result.push('\n');
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ')
            }
            line.push_str(word);
        }
        result.push_str(&line);
        result
    }
    pub fn render(&mut self, f: &Frontend, now: Duration) -> (&RgbaImage, u64) {
        if let Some(intro) = &f.intro {
            let frame = intro.frame(now);
            let key = 0x1a00000000000000
                ^ (frame as u64)
                ^ (u64::from(self.layout.width) << 32)
                ^ u64::from(self.layout.height);
            if self.cached.as_ref().is_none_or(|(old, _)| *old != key) {
                let mut image = RgbaImage::from_pixel(
                    self.layout.width,
                    self.layout.height,
                    Rgba([0, 0, 0, 255]),
                );
                if frame <= 24 {
                    self.image(
                        &mut image,
                        &format!("login-intro/{frame}.png"),
                        self.layout.intro_movie(),
                    );
                } else {
                    self.intro_handoff(&mut image, frame);
                }
                self.cached = Some((key, image));
            }
            let (key, image) = self.cached.as_ref().expect("prepared intro frame");
            return (image, *key);
        }
        if self
            .loading_art
            .as_ref()
            .is_some_and(|job| job.is_finished())
            && let Some(job) = self.loading_art.take()
            && let Ok(images) = job.join()
        {
            for (key, image) in images {
                self.images.entry(key).or_insert(image);
            }
        }
        if !matches!(f.page, Page::Loading(..)) {
            self.loading_motion = LoadingMotion::default();
        }
        if f.page == Page::Login {
            if self.last_server != Some((f.group, f.server)) {
                self.server_started = now;
                self.last_server = Some((f.group, f.server));
            }
        } else {
            self.last_server = None;
        }
        let selected = selected_card(f);
        let hover = if let Some(Action::Card(i)) = f.hover {
            Some(i)
        } else {
            None
        };
        if self.last_card != Some(selected) {
            self.card_started = now;
            self.last_card = Some(selected)
        }
        if self.last_hover != hover {
            self.hover_from = self.last_hover;
            self.hover_started = now;
            self.last_hover = hover;
        }
        if self.action_hover != f.hover {
            self.action_started = now;
            self.action_hover = f.hover;
        }
        let phase = match f.page {
            Page::Login | Page::Class | Page::Loading(..) => (now.as_secs_f64() * 30.0) as u64,
            _ => (now.as_millis() / 500) as u64 % 2,
        };
        let key = f.revision.wrapping_mul(1_000_000_007)
            ^ phase
            ^ (u64::from(self.layout.width) << 32)
            ^ u64::from(self.layout.height);
        if self.cached.as_ref().is_none_or(|(old, _)| *old != key) {
            if self
                .base
                .as_ref()
                .is_none_or(|(revision, _)| *revision != f.revision)
            {
                let base = self.compose(f);
                self.base = Some((f.revision, base));
            }
            let mut dst = self.base.as_ref().expect("UI base").1.clone();
            if matches!(f.page, Page::Loading(..)) {
                self.loading(&mut dst, f, now)
            } else if f.page == Page::Class {
                self.paint_cards(&mut dst, f, now)
            }
            if f.page == Page::Login {
                self.paint_birds(&mut dst, now);
                for w in self.widgets(f, Page::Login) {
                    if let Action::Group(i) = w.action
                        && i == f.group
                    {
                        let frame = (now.as_secs_f64() * 30.0) as usize % 25 + 1;
                        let target = self.painted_rect(
                            &format!("movie-frames/{}/1.png", f.catalog.groups[i].movie),
                            w.rect,
                        );
                        let key = format!("group-fire/DefineSprite_60/{frame}.png");
                        let r = self.fit_painted(&key, target);
                        self.image(&mut dst, &key, r);
                        self.image(
                            &mut dst,
                            &format!("group-label/{}", f.catalog.groups[i].movie),
                            w.rect,
                        );
                    }
                    if let Action::Group(i) = w.action
                        && i != f.group
                        && f.hover == Some(w.action)
                    {
                        let level = ((now.as_secs_f64() * 5.0).sin() * 5.0 + 10.0).round() as u8;
                        let target = self.painted_rect(
                            &format!("movie-frames/{}/1.png", f.catalog.groups[i].movie),
                            w.rect,
                        );
                        let r = self.fit_painted("login/39.png", target);
                        self.image(&mut dst, &format!("pulse/{level}"), r);
                    }
                    if let Action::Server(i) = w.action
                        && (i == f.server || f.hover == Some(w.action))
                    {
                        let selected = i == f.server;
                        let elapsed = now.saturating_sub(if selected {
                            self.server_started
                        } else {
                            self.action_started
                        });
                        let tick = (elapsed.as_secs_f64() * 30.0) as usize;
                        let (id, frame, rect) = if selected {
                            (
                                179,
                                server_selection_frame(tick),
                                Rect(w.rect.0 - 26.0, w.rect.1 - 29.0, 220.0, 120.0),
                            )
                        } else {
                            (
                                84,
                                tick % 34 + 1,
                                Rect(w.rect.0 - 22.65, w.rect.1 - 9.0, 200.0, 120.0),
                            )
                        };
                        self.image(
                            &mut dst,
                            &format!("server-effects/DefineSprite_{id}/{frame}.png"),
                            rect,
                        );
                    }
                }
            }
            if f.page == Page::Login && f.history_open {
                self.controls_for(&mut dst, f, Page::Login);
            }
            if matches!(f.page, Page::Login | Page::Details)
                && (now.as_millis() / 500).is_multiple_of(2)
                && !f.has_modal()
            {
                for w in self.widgets(f, f.page) {
                    if let Action::Focus(field) = w.action {
                        if !w.selected {
                            continue;
                        }
                        let input = match field {
                            Field::Account => &f.account,
                            Field::Password => &f.password,
                            Field::Name => &f.name,
                        };
                        let prefix = if field == Field::Password {
                            crate::unicode_text::mask(&input.value[..input.caret])
                        } else {
                            input.value[..input.caret].to_owned()
                        };
                        let caret = if field == Field::Password {
                            self.mono.width(&prefix, 14.)
                        } else {
                            crate::unicode_text::caret(
                                &input.value,
                                input.caret,
                                14.,
                                self.mono.style,
                            )
                            .unwrap_or_else(|| self.mono.width(&prefix, 14.))
                        };
                        let align = if field == Field::Password {
                            0.
                        } else {
                            crate::unicode_text::right_aligned_x(
                                &input.value,
                                14.,
                                self.mono.style,
                                0.,
                                w.rect.2 - 12.,
                            )
                        };
                        let pan = (caret + align - (w.rect.2 - 12.0)).max(0.0);
                        let x = w.rect.0 + 5.0 + caret + align - pan;
                        let y = if field == Field::Name {
                            w.rect.1 - 1.0
                        } else {
                            w.rect.1 + 4.0
                        };
                        fill(&mut dst, Rect(x, y, 1.0, 17.0), GOLD);
                    }
                }
            }
            if let Some(message) = f.modal_message() {
                fill(
                    &mut dst,
                    Rect(
                        0.0,
                        0.0,
                        self.layout.width as f32,
                        self.layout.height as f32,
                    ),
                    [0, 0, 0, 204],
                );
                if f.page == Page::Login {
                    self.header_trim(&mut dst);
                } else {
                    self.foreground_trim(&mut dst);
                }
                let r = Rect(
                    360.5 + self.layout.dx() * 0.5,
                    257.35 + self.layout.dy() * 0.5,
                    297.0,
                    194.0,
                );
                self.image(&mut dst, "dialog-panel.png", r);
                let (text_x, text_y, width) = if f.error.is_some() || f.notice.is_some() {
                    (372.45, 290.0, 275)
                } else {
                    match &f.confirmation {
                        Some(crate::frontend::Confirmation::Remember(_)) => (378.9, 315.0, 272),
                        Some(crate::frontend::Confirmation::Clear(_)) => (365.2, 293.0, 291),
                        Some(crate::frontend::Confirmation::Exit) => (369.3, 340.0, 280),
                        None => (372.45, 290.0, 275),
                    }
                };
                let text_y = text_y + self.layout.dy() * 0.5;
                let x = (text_x + self.layout.dx() * 0.5) as u32;
                let y = text_y as u32;
                let height = (408.0 + self.layout.dy() * 0.5 - text_y).max(1.0) as u32;
                let mut body = image::imageops::crop_imm(&dst, x, y, width, height).to_image();
                let wrapped = wrap_text(&self.mono, &message, 14.0, width as f32);
                self.mono
                    .lines(&mut body, [0.0, 0.0], 14.0, &wrapped, [255, 70, 66, 255]);
                blit(&mut dst, &body, x as i32, y as i32);
                for button in widgets(f) {
                    let rect = self.layout.rect(f.page, button.action, button.rect);
                    let state = if f.pressed == Some(button.action) {
                        "3_down"
                    } else if f.hover == Some(button.action) {
                        "2_over"
                    } else {
                        "1_up"
                    };
                    let id = if button.action == Action::DialogCancel {
                        284
                    } else {
                        274
                    };
                    self.image(
                        &mut dst,
                        &format!("login-buttons/DefineButton2_{id}/{state}.png"),
                        rect,
                    );
                }
            } else if now.saturating_sub(self.action_started) >= Duration::from_millis(350)
                && let Some(value) = self.tooltip(f)
            {
                let value = self.wrapped(&value, 270.0);
                let w = value
                    .lines()
                    .map(|line| self.font.width(line, 13.0))
                    .fold(0.0, f32::max)
                    + 18.0;
                let h = value.lines().count() as f32 * 18.0 + 12.0;
                let x = (f.pointer[0] + 14.0)
                    .min(self.layout.width as f32 - w - 4.0)
                    .max(4.0);
                let y = (f.pointer[1] + 22.0)
                    .min(self.layout.height as f32 - h - 4.0)
                    .max(4.0);
                fill(&mut dst, Rect(x, y, w, h), [8, 11, 12, 244]);
                frame(&mut dst, Rect(x, y, w, h), GOLD);
                self.font.lines(
                    &mut dst,
                    [x + 8.0, y + 5.0],
                    13.0,
                    &value,
                    [241, 235, 212, 255],
                );
            }
            self.cached = Some((key, dst));
        }
        let (key, image) = self.cached.as_ref().expect("UI frame");
        (image, *key)
    }
}
