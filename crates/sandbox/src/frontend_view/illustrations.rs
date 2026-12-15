use super::*;
impl View {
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
        let progress = self.loading_motion.sample(f.progress(now), now);
        let w = self.layout.width as f32;
        let y = (286. + self.layout.dy() * 0.5).floor();
        let tip = (69. + (w - 138.) * progress).floor();
        // Sprite 150 masks the gradient and bright core between two frame rails.
        let slot = Rect(0., y + 90., w, 12.);
        self.image_in(dst, "role/132.png", slot, Rect(0., slot.1, tip, 12.));
        self.image_in(
            dst,
            "role/134.png",
            Rect(tip - 18., y + 73., 36., 50.),
            slot,
        );
        self.image(dst, "role/137.png", Rect(0., y, w, 90.));
        self.image(dst, "role/138.png", Rect(0., y + 102., w, 90.));

        // Nested sprite 143 keeps playing when the parent timeline stops.
        let alpha = loading_glow(now);
        let key = format!("role/140.png#{alpha}");
        if !self.images.contains_key(&key) {
            self.load("role/140.png");
            let mut glow = self.images.get("role/140.png").cloned().flatten();
            if let Some(image) = &mut glow {
                for p in image.pixels_mut() {
                    p[3] = (u16::from(p[3]) * alpha / 256) as u8;
                }
            }
            self.images.insert(key.clone(), glow);
        }
        self.image(dst, &key, Rect(tip - 15., y + 71., 30., 50.));
        self.image(dst, "role/130.png", Rect(w - 82., y + 49., 82., 70.));
        let left = "role/130.png#left";
        if !self.images.contains_key(left) {
            let dragon = self
                .images
                .get("role/130.png")
                .and_then(Option::as_ref)
                .map(image::imageops::flip_horizontal);
            self.images.insert(left.into(), dragon);
        }
        self.image(dst, left, Rect(0., y + 49., 82., 70.));
        let label = Rect((w * 0.5 - 45.).floor(), y + 145., 80., 24.);
        self.image_in(
            dst,
            "role/144.png",
            label,
            Rect(label.0, label.1, loading_label_width(now) as f32, 24.),
        );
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
}
