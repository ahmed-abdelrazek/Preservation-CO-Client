use super::social_panels::*;
use super::*;
impl View {
    pub(super) fn draw_booth_panel(&self, image: &mut RgbaImage) {
        let x = 250.0;
        let y = 100.0;
        let own = self.status.as_ref().is_some_and(|s| s.booth.own_booth);
        draw_panel_box(image, [x, y, 340.0, 286.0], PANEL_BORDER, PANEL_BACKGROUND);
        crate::labels::write_sized(
            image,
            &self.font,
            if own { "My Booth" } else { "Player Booth" },
            [x + 12.0, y + 8.0],
            13.0,
            [255, 225, 130],
        );
        draw_panel_box(
            image,
            [x + 314.0, y + 6.0, 20.0, 20.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        self.art(image, "Button4", 0, x as i64 + 240, y as i64 + 6);
        crate::labels::write_sized(
            image,
            &self.font,
            "X",
            [x + 320.0, y + 9.0],
            12.0,
            [255, 255, 255],
        );
        if let Some(status) = &self.status {
            for (i, item) in status.booth.items.iter().take(18).enumerate() {
                let col = (i % 6) as f32;
                let row = (i / 6) as f32;
                let rect = [x + 16.0 + col * 52.0, y + 42.0 + row * 52.0, 46.0, 46.0];
                draw_panel_box(image, rect, PANEL_BORDER, INPUT_BACKGROUND);
                self.item_icon(
                    image,
                    item.item_type,
                    u16::from(item.color),
                    [rect[0] + 3.0, rect[1] + 3.0, 40.0, 40.0],
                );
            }
        }
        if own {
            draw_panel_box(
                image,
                [x + 16.0, y + 214.0, 210.0, 22.0],
                PANEL_BORDER,
                INPUT_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                &self.social_ui.booth_hawk_input,
                [x + 20.0, y + 218.0],
                12.0,
                [255, 255, 255],
            );
            draw_panel_box(
                image,
                [x + 232.0, y + 214.0, 56.0, 22.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Hawk",
                [x + 244.0, y + 218.0],
                12.0,
                [255, 255, 255],
            );
            draw_panel_box(
                image,
                [x + 124.0, y + 246.0, 90.0, 24.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Close Booth",
                [x + 132.0, y + 251.0],
                12.0,
                [255, 180, 180],
            );
        } else {
            draw_panel_box(
                image,
                [x + 124.0, y + 246.0, 96.0, 24.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Open Booth",
                [x + 134.0, y + 251.0],
                12.0,
                [255, 255, 255],
            );
        }
        if self.social_ui.booth_price_item.is_some() {
            let mx = x + 60.0;
            let my = y + 86.0;
            draw_panel_box(
                image,
                [mx, my, 220.0, 124.0],
                PANEL_BORDER,
                [22, 26, 36, 245],
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Set Booth Price",
                [mx + 16.0, my + 10.0],
                12.0,
                [255, 225, 130],
            );
            draw_panel_box(
                image,
                [mx + 16.0, my + 34.0, 188.0, 22.0],
                PANEL_BORDER,
                INPUT_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                &self.social_ui.booth_price_input,
                [mx + 20.0, my + 38.0],
                12.0,
                [255, 255, 255],
            );
            draw_panel_box(
                image,
                [mx + 16.0, my + 62.0, 88.0, 20.0],
                PANEL_BORDER,
                if !self.social_ui.booth_price_emoney {
                    [70, 82, 110, 255]
                } else {
                    BUTTON_BACKGROUND
                },
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Silver",
                [mx + 42.0, my + 65.0],
                11.0,
                [255, 255, 255],
            );
            draw_panel_box(
                image,
                [mx + 116.0, my + 62.0, 88.0, 20.0],
                PANEL_BORDER,
                if self.social_ui.booth_price_emoney {
                    [70, 82, 110, 255]
                } else {
                    BUTTON_BACKGROUND
                },
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "CPs",
                [mx + 148.0, my + 65.0],
                11.0,
                [255, 255, 255],
            );
            draw_panel_box(
                image,
                [mx + 16.0, my + 90.0, 88.0, 22.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "OK",
                [mx + 48.0, my + 94.0],
                12.0,
                [140, 255, 160],
            );
            draw_panel_box(
                image,
                [mx + 116.0, my + 90.0, 88.0, 22.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Cancel",
                [mx + 138.0, my + 94.0],
                12.0,
                [255, 170, 170],
            );
        }
    }
}
