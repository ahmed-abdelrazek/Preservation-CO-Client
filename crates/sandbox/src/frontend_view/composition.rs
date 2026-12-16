use super::*;
impl View {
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
                        Some(
                            crate::frontend::Confirmation::Training(..)
                            | crate::frontend::Confirmation::Exit,
                        ) => (369.3, 340.0, 280),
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
