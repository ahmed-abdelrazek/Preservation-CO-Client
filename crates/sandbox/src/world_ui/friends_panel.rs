use super::social_panels::*;
use super::*;
impl View {
    pub(super) fn draw_friends_panel(&self, image: &mut RgbaImage) {
        let x = 280.0;
        let y = 120.0;
        draw_panel_box(image, [x, y, 280.0, 302.0], PANEL_BORDER, PANEL_BACKGROUND);
        crate::labels::write_sized(
            image,
            &self.font,
            "Friend List",
            [x + 12.0, y + 8.0],
            13.0,
            [255, 225, 130],
        );
        draw_panel_box(
            image,
            [x + 254.0, y + 6.0, 20.0, 20.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        self.art(image, "Button4", 0, x as i64 + 180, y as i64 + 6);
        crate::labels::write_sized(
            image,
            &self.font,
            "X",
            [x + 260.0, y + 9.0],
            12.0,
            [255, 255, 255],
        );
        for (tab, title) in [
            (0_u8, "Friend"),
            (1, "Mentor"),
            (2, "Enemy"),
            (3, "Partner"),
        ] {
            let tx = x + 12.0 + f32::from(tab) * 64.0;
            draw_panel_box(
                image,
                [tx, y + 32.0, 60.0, 22.0],
                PANEL_BORDER,
                if self.social_ui.friend_tab == tab {
                    [70, 82, 110, 255]
                } else {
                    BUTTON_BACKGROUND
                },
            );
            crate::labels::write_sized(
                image,
                &self.font,
                title,
                [tx + 8.0, y + 37.0],
                12.0,
                [255, 255, 255],
            );
        }
        if let Some(status) = &self.status {
            let rows: Vec<(u32, String, bool)> = match self.social_ui.friend_tab {
                0 => status
                    .social
                    .friends
                    .values()
                    .take(8)
                    .map(|f| (f.identity, f.name.clone(), f.online))
                    .collect(),
                1 => status
                    .social
                    .mentors
                    .iter()
                    .take(8)
                    .map(|m| (m.identity, m.name.clone(), m.online))
                    .collect(),
                2 => status
                    .social
                    .enemies
                    .values()
                    .take(8)
                    .map(|e| (e.identity, e.name.clone(), e.online))
                    .collect(),
                _ => status
                    .social
                    .partners
                    .values()
                    .take(8)
                    .map(|p| {
                        (
                            p.identity,
                            format!("{} ({}h)", p.name, p.hours_left),
                            p.online,
                        )
                    })
                    .collect(),
            };
            for (i, (id, label, online)) in rows.into_iter().enumerate() {
                let ry = y + 62.0 + i as f32 * 24.0;
                if self.social_ui.selected_friend == Some(id) {
                    fill_rect(image, [x + 14.0, ry, 252.0, 22.0], [60, 75, 105, 200]);
                }
                crate::labels::write_sized(
                    image,
                    &self.font,
                    &label,
                    [x + 18.0, ry + 4.0],
                    12.0,
                    if online {
                        [140, 255, 150]
                    } else {
                        [155, 160, 170]
                    },
                );
            }
        }
        for (bx, label) in [
            (x + 12.0, "Add"),
            (x + 76.0, "Info"),
            (x + 140.0, "Whisper"),
            (x + 208.0, "Delete"),
        ] {
            draw_panel_box(
                image,
                [bx, y + 268.0, 58.0, 22.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                label,
                [bx + 8.0, y + 273.0],
                12.0,
                [255, 255, 255],
            );
        }
        if self.social_ui.friend_info_open {
            let ix = x + 286.0;
            draw_panel_box(image, [ix, y, 214.0, 196.0], PANEL_BORDER, PANEL_BACKGROUND);
            crate::labels::write_sized(
                image,
                &self.font,
                "Friend Info",
                [ix + 12.0, y + 8.0],
                13.0,
                [255, 225, 130],
            );
            draw_panel_box(
                image,
                [ix + 188.0, y + 6.0, 20.0, 20.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "X",
                [ix + 194.0, y + 9.0],
                12.0,
                [255, 255, 255],
            );
            if let Some(id) = self.social_ui.selected_friend
                && let Some(status) = &self.status
            {
                let name = status
                    .social
                    .friends
                    .get(&id)
                    .map_or("--", |f| f.name.as_str());
                crate::labels::write_sized(
                    image,
                    &self.font,
                    &format!("Name: {name}"),
                    [ix + 12.0, y + 40.0],
                    12.0,
                    [255, 255, 255],
                );
                if let Some(info) = status.social.info_cache.get(&id) {
                    let prof = self
                        .professions
                        .get(&info.profession)
                        .map_or("Unknown", String::as_str);
                    for (line_idx, txt) in [
                        format!("Level: {}", info.level),
                        format!("Class: {prof}"),
                        format!("PK Points: {}", info.pk_points),
                        format!("Guild ID: {}", info.guild_id),
                        format!(
                            "Spouse: {}",
                            if info.mate.is_empty() {
                                "None"
                            } else {
                                &info.mate
                            }
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        crate::labels::write_sized(
                            image,
                            &self.font,
                            &txt,
                            [ix + 12.0, y + 64.0 + line_idx as f32 * 22.0],
                            12.0,
                            [225, 225, 225],
                        );
                    }
                } else {
                    crate::labels::write_sized(
                        image,
                        &self.font,
                        "Querying server...",
                        [ix + 12.0, y + 68.0],
                        12.0,
                        [180, 180, 180],
                    );
                }
            }
        }
    }
}
