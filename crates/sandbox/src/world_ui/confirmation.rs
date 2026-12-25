use super::*;
impl View {
    pub(super) fn draw_purchase(&self, image: &mut RgbaImage) {
        let Some(p) = &self.purchase else {
            return;
        };
        let x = 321.0 + (self.width.saturating_sub(1024) / 2) as f32;
        let y = 263.0 + (self.height - 768) as f32 * 0.5;
        self.art(image, "VipInfoBG", 0, x as i64, y as i64);
        self.art(image, "VipInfo1", 0, (x + 21.) as i64, (y + 130.) as i64);
        self.item_icon(image, p.item, 3, [x + 38., y + 38., 64., 64.]);
        let name = self.catalog.name(p.item);
        let write = |image: &mut RgbaImage, text: &str, offset: [f32; 2], color| {
            crate::labels::write_sized(
                image,
                &self.number_font,
                text,
                [x + offset[0], y + offset[1]],
                12.,
                color,
            );
        };
        write(image, &name, [25., 132.], [255, 255, 255]);
        if p.confirm {
            let price = self.catalog.items.get(&p.item).map_or(0, |i| i.cp_price);
            let amount = p.amount().unwrap_or(0);
            write(
                image,
                "Are you sure you want to spend",
                [130., 20.],
                [255, 255, 255],
            );
            write(
                image,
                &format!(
                    "{} CPs",
                    crate::currency::text(u64::from(price) * u64::from(amount))
                ),
                [130., 45.],
                [255, 255, 0],
            );
            write(
                image,
                &format!("on {amount} {name}(s)?"),
                [130., 75.],
                [255, 255, 255],
            );
        } else {
            write(
                image,
                "Please enter the amount you want to buy.",
                [130., 20.],
                [255, 255, 255],
            );
            self.art(image, "VipInfo2", 0, (x + 129.) as i64, (y + 40.) as i64);
            write(image, &format!("{}|", p.text), [132., 42.], [255, 255, 255]);
            write(image, "More", [130., 65.], [255, 255, 255]);
            write(image, "At most, you can buy", [130., 95.], [255, 255, 255]);
            write(
                image,
                &format!("{} more", self.purchase_maximum(p)),
                [187., 111.],
                [255, 255, 0],
            );
            write(image, &format!("{name}(s)"), [170., 125.], [255, 255, 0]);
        }
        for (a, r, art) in self.buttons() {
            if !art.is_empty() {
                self.art(
                    image,
                    art,
                    usize::from(self.pressed == Some(a)),
                    (r[0] + (self.width.saturating_sub(1024) / 2) as f32) as i64,
                    r[1] as i64,
                );
            }
        }
    }
    pub(super) fn draw_drop(&self, image: &mut RgbaImage) {
        if self.drop_confirmation.is_none() {
            return;
        }
        let [x, y, ..] = self.invite_rect();
        self.art(image, "Dialog15", 0, x as i64, y as i64);
        let text = "Are you sure you want to drop it?";
        let width = text.chars().count() as f32 * 6.0;
        let tx = x + 10.0 + ((275.0 - width) * 0.5).max(0.0);
        crate::labels::write(image, &self.font, text, [tx, y + 16.0], [255, 255, 0]);
        for (action, r, art) in self.buttons() {
            if !art.is_empty() {
                self.art(
                    image,
                    art,
                    usize::from(self.pressed == Some(action)),
                    r[0] as i64,
                    r[1] as i64,
                );
            }
        }
    }
}
