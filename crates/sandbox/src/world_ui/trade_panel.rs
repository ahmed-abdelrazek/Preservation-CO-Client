use super::social_panels::*;
use super::*;
impl View {
    pub(super) fn draw_trade_panel(&self, image: &mut RgbaImage) {
        let x = 250.0;
        let y = 100.0;
        draw_panel_box(image, [x, y, 350.0, 330.0], PANEL_BORDER, PANEL_BACKGROUND);
        self.art(image, "Button4", 0, x as i64 + 250, y as i64 + 6);
        crate::labels::write_sized(
            image,
            &self.font,
            "Trade",
            [x + 12.0, y + 8.0],
            13.0,
            [255, 225, 130],
        );
        draw_panel_box(
            image,
            [x + 324.0, y + 6.0, 20.0, 20.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            "X",
            [x + 330.0, y + 9.0],
            12.0,
            [255, 255, 255],
        );
        if let Some(status) = &self.status {
            crate::labels::write_sized(
                image,
                &self.font,
                &format!(
                    "Partner: {}  Silver: {}  CP: {} {}",
                    status.trade.partner_name,
                    status.trade.partner_silver,
                    status.trade.partner_emoney,
                    if status.trade.partner_accepted {
                        "[Accepted]"
                    } else {
                        ""
                    }
                ),
                [x + 14.0, y + 36.0],
                12.0,
                [240, 230, 180],
            );
            for i in 0..10 {
                let col = (i % 5) as f32;
                let row = (i / 5) as f32;
                draw_panel_box(
                    image,
                    [x + 16.0 + col * 48.0, y + 60.0 + row * 44.0, 42.0, 40.0],
                    PANEL_BORDER,
                    INPUT_BACKGROUND,
                );
                if let Some(item) = status.trade.partner_items.get(i) {
                    self.item_icon(
                        image,
                        item.kind,
                        item.color,
                        [x + 18.0 + col * 48.0, y + 62.0 + row * 44.0, 38.0, 36.0],
                    );
                }
                draw_panel_box(
                    image,
                    [x + 16.0 + col * 48.0, y + 158.0 + row * 44.0, 42.0, 40.0],
                    PANEL_BORDER,
                    INPUT_BACKGROUND,
                );
                if let Some(&id) = status.trade.own_items.get(i)
                    && let Some(item) = status.items.iter().find(|it| it.identity == id)
                {
                    self.item_icon(
                        image,
                        item.kind,
                        item.color,
                        [x + 18.0 + col * 48.0, y + 160.0 + row * 44.0, 38.0, 36.0],
                    );
                }
            }
        }
        draw_panel_box(
            image,
            [x + 76.0, y + 258.0, 110.0, 22.0],
            PANEL_BORDER,
            INPUT_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            &self.social_ui.trade_silver_input,
            [x + 80.0, y + 262.0],
            12.0,
            [255, 255, 255],
        );
        draw_panel_box(
            image,
            [x + 216.0, y + 258.0, 110.0, 22.0],
            PANEL_BORDER,
            INPUT_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            &self.social_ui.trade_emoney_input,
            [x + 220.0, y + 262.0],
            12.0,
            [255, 255, 255],
        );
        draw_panel_box(
            image,
            [x + 74.0, y + 292.0, 86.0, 24.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            "Accept",
            [x + 96.0, y + 297.0],
            12.0,
            [140, 255, 160],
        );
        draw_panel_box(
            image,
            [x + 194.0, y + 292.0, 86.0, 24.0],
            PANEL_BORDER,
            BUTTON_BACKGROUND,
        );
        crate::labels::write_sized(
            image,
            &self.font,
            "Close",
            [x + 218.0, y + 297.0],
            12.0,
            [255, 170, 170],
        );
    }
}
