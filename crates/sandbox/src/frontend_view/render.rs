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
}
