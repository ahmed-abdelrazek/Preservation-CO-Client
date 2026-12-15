use super::social_panels::*;
use super::*;
impl View {
    pub(super) fn draw_guild_panel(&self, image: &mut RgbaImage) {
        let x = 260.0;
        let y = 110.0;
        draw_panel_box(image, [x, y, 360.0, 300.0], PANEL_BORDER, PANEL_BACKGROUND);
        crate::labels::write_sized(
            image,
            &self.font,
            "Guild",
            [x + 12.0, y + 8.0],
            13.0,
            [255, 225, 130],
        );
        draw_panel_box(
            image,
            [x + 334.0, y + 6.0, 20.0, 20.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        self.art(image, "Button4", 0, x as i64 + 260, y as i64 + 6);
        crate::labels::write_sized(
            image,
            &self.font,
            "X",
            [x + 340.0, y + 9.0],
            12.0,
            [255, 255, 255],
        );
        if let Some(guild) = self.status.as_ref().and_then(|s| s.guild.as_ref()) {
            let gname = guild.name.as_deref().unwrap_or("Guild");
            for (i, line) in [
                format!("Name: {gname}  Leader: {}", guild.leader),
                format!(
                    "Rank: {}  Members: {}",
                    guild.position(),
                    guild.members_count
                ),
                format!("Fund: {}  Donation: {}", guild.fund, guild.donation),
                format!(
                    "Bulletin: {}",
                    if guild.bulletin.is_empty() {
                        "(None)"
                    } else {
                        &guild.bulletin
                    }
                ),
            ]
            .into_iter()
            .enumerate()
            {
                crate::labels::write_sized(
                    image,
                    &self.font,
                    &line,
                    [x + 16.0, y + 40.0 + i as f32 * 24.0],
                    12.0,
                    [240, 240, 240],
                );
            }
        } else {
            crate::labels::write_sized(
                image,
                &self.font,
                "Not in a guild.",
                [x + 16.0, y + 46.0],
                12.0,
                [200, 200, 200],
            );
        }
        draw_panel_box(
            image,
            [x + 16.0, y + 166.0, 130.0, 22.0],
            PANEL_BORDER,
            INPUT_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            &self.social_ui.guild_donate_input,
            [x + 20.0, y + 170.0],
            12.0,
            [255, 255, 255],
        );
        draw_panel_box(
            image,
            [x + 154.0, y + 166.0, 72.0, 22.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            "Donate",
            [x + 168.0, y + 170.0],
            12.0,
            [255, 255, 255],
        );
        draw_panel_box(
            image,
            [x + 16.0, y + 220.0, 260.0, 24.0],
            PANEL_BORDER,
            INPUT_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            &self.social_ui.guild_bulletin_input,
            [x + 20.0, y + 225.0],
            12.0,
            [255, 255, 255],
        );
        draw_panel_box(
            image,
            [x + 282.0, y + 220.0, 62.0, 24.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            "Save",
            [x + 296.0, y + 225.0],
            12.0,
            [255, 255, 255],
        );
        for (bx, label) in [
            (x + 16.0, "Members"),
            (x + 124.0, "Join"),
            (x + 232.0, "Leave"),
        ] {
            draw_panel_box(
                image,
                [bx, y + 262.0, 96.0, 24.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                label,
                [bx + 22.0, y + 267.0],
                12.0,
                [255, 255, 255],
            );
        }
        if self.social_ui.guild_members_open {
            let mx = x + 368.0;
            draw_panel_box(image, [mx, y, 210.0, 260.0], PANEL_BORDER, PANEL_BACKGROUND);
            crate::labels::write_sized(
                image,
                &self.font,
                "Guild Members",
                [mx + 12.0, y + 8.0],
                13.0,
                [255, 225, 130],
            );
            if let Some(guild) = self.status.as_ref().and_then(|s| s.guild.as_ref()) {
                for (i, m) in guild.members.iter().take(9).enumerate() {
                    crate::labels::write_sized(
                        image,
                        &self.font,
                        &format!("{} (Lv.{})", m.name, m.level),
                        [mx + 12.0, y + 36.0 + i as f32 * 22.0],
                        12.0,
                        [230, 230, 230],
                    );
                }
            }
        }
    }
}
