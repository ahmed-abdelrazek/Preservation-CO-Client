use super::*;
impl View {
    pub(super) fn furniture_rect(&self) -> [f32; 4] {
        [
            (self.width as f32 - 380.) / 2.,
            (self.height as f32 - 250.) / 2.,
            380.,
            250.,
        ]
    }
    pub(super) fn furniture_buttons(&self) -> trade_panel::Buttons {
        let [x, y, ..] = self.furniture_rect();
        vec![
            (Action::MarketBackground, self.furniture_rect(), ""),
            (Action::CloseTop, [x + 341., y + 20., 15., 12.], "Button5"),
            (
                Action::LayFurniture,
                [x + 151., y + 107., 61., 20.],
                "Button401",
            ),
            (
                Action::RemoveFurniture,
                [x + 248., y + 107., 61., 20.],
                "Button402",
            ),
            (Action::Help, [x + 63., y + 212., 62., 20.], "Button4"),
            (Action::Close, [x + 258., y + 212., 62., 20.], "Button3"),
        ]
    }
    pub(super) fn draw_furniture(&self, img: &mut RgbaImage) {
        let [x, y, ..] = self.furniture_rect();
        self.art(img, "Dialog40", 0, x as i64, y as i64);
        self.market_art(img, self.furniture_buttons());
    }
}
