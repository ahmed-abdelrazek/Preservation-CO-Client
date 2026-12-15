use super::social_panels::*;
use super::*;
impl View {
    pub(super) fn draw_team_panel(&self, image: &mut RgbaImage) {
        let x = 300.0;
        let y = 140.0;
        draw_panel_box(image, [x, y, 260.0, 240.0], PANEL_BORDER, PANEL_BACKGROUND);
        crate::labels::write_sized(
            image,
            &self.font,
            "Team",
            [x + 12.0, y + 8.0],
            13.0,
            [255, 225, 130],
        );
        draw_panel_box(
            image,
            [x + 234.0, y + 6.0, 20.0, 20.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        self.art(image, "Button4", 0, x as i64 + 160, y as i64 + 6);
        crate::labels::write_sized(
            image,
            &self.font,
            "X",
            [x + 240.0, y + 9.0],
            12.0,
            [255, 255, 255],
        );
        for (bx, by, label) in [
            (x + 14.0, y + 38.0, "Create"),
            (x + 92.0, y + 38.0, "Join"),
            (x + 170.0, y + 38.0, "Invite"),
            (x + 14.0, y + 68.0, "Leave"),
            (x + 92.0, y + 68.0, "Dismiss"),
            (x + 170.0, y + 68.0, "Options"),
        ] {
            draw_panel_box(image, [bx, by, 70.0, 22.0], PANEL_BORDER, BUTTON_BACKGROUND);
            crate::labels::write_sized(
                image,
                &self.font,
                label,
                [bx + 10.0, by + 5.0],
                12.0,
                [255, 255, 255],
            );
        }
        if let Some(status) = &self.status {
            for (i, m) in status.team.members.iter().take(5).enumerate() {
                let ry = y + 104.0 + i as f32 * 24.0;
                crate::labels::write_sized(
                    image,
                    &self.font,
                    &format!("{} ({}/{})", m.name, m.hp, m.max_hp),
                    [x + 14.0, ry + 3.0],
                    12.0,
                    [235, 235, 235],
                );
                draw_panel_box(
                    image,
                    [x + 190.0, ry, 50.0, 20.0],
                    PANEL_BORDER,
                    BUTTON_BACKGROUND,
                );
                crate::labels::write_sized(
                    image,
                    &self.font,
                    "Kick",
                    [x + 202.0, ry + 3.0],
                    11.0,
                    [255, 180, 180],
                );
            }
            if self.social_ui.team_options_open {
                let ox = x + 150.0;
                for (oy, txt) in [
                    (
                        y + 92.0,
                        if status.team.forbid_join {
                            "Allow Join"
                        } else {
                            "Forbid Join"
                        },
                    ),
                    (
                        y + 116.0,
                        if status.team.close_money {
                            "Open Money"
                        } else {
                            "Close Money"
                        },
                    ),
                    (
                        y + 140.0,
                        if status.team.close_item {
                            "Open Item"
                        } else {
                            "Close Item"
                        },
                    ),
                ] {
                    draw_panel_box(
                        image,
                        [ox, oy, 104.0, 22.0],
                        PANEL_BORDER,
                        [28, 34, 48, 250],
                    );
                    crate::labels::write_sized(
                        image,
                        &self.font,
                        txt,
                        [ox + 10.0, oy + 4.0],
                        12.0,
                        [240, 240, 240],
                    );
                }
            }
        }
    }
}
