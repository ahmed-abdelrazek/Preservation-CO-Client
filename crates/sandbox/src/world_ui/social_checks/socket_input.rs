use super::*;

impl View {
    pub(super) fn check_channel_and_socket_input(&mut self, dir: &std::path::Path) -> Result<()> {
        let saved = std::mem::take(&mut self.social_ui);
        let panel = self.panel.replace(Panel::Warehouse(1));
        let focus = std::mem::replace(&mut self.bank_focus, true);
        let amount = std::mem::replace(&mut self.bank_amount, "12".into());
        if self.channel_shortcut(1) || self.social_ui.chat_channel != 2000 {
            return Err("Channel shortcut interrupted warehouse input".into());
        }
        self.bank_text("3", false);
        if self.bank_amount != "123" || self.social_ui.active_input.is_some() {
            return Err("Warehouse amount lost keyboard focus".into());
        }
        self.bank_amount = amount;
        self.bank_focus = focus;
        self.panel = panel;
        self.social_ui.chat_input = "مرحبا#12Hello".into();
        for (i, channel) in [2000, 2001, 2003, 2004, 2009, 2014, 2500]
            .into_iter()
            .enumerate()
        {
            if !self.channel_shortcut(i)
                || self.social_ui.chat_channel != channel
                || self.social_ui.chat_input != "مرحبا#12Hello"
            {
                return Err("Channel change lost the draft or selected a different channel".into());
            }
        }
        let font = crate::labels::chat_row_font().unwrap_or_else(|_| self.font.clone());
        let rows = self.chat_wrap(&font, "مرحبا#12Hello", 25.);
        if rows.concat() != "مرحبا#12Hello" || !rows.iter().any(|r| r.contains("#12")) {
            return Err("Emoticon split or text lost during wrapping".into());
        }
        self.social_ui = Default::default();
        let original = self.status.clone().ok_or("Snapshot required")?;
        let mut s = original.clone();
        let mut items = s.items.iter_mut().filter(|i| i.slot == 0);
        let gear = items.next().ok_or("Fixture requires two bag cells")?;
        gear.kind = 480239;
        gear.raw[24..26].copy_from_slice(&[3, 255]);
        let target = gear.identity;
        let stone = items.next().ok_or("Fixture requires a gem cell")?;
        stone.kind = 700013;
        let gem = stone.identity;
        self.status = Some(s);
        let panel = self.panel;
        self.open_embed(35);
        let viewport = [self.width as f32, self.height as f32];
        let point = |view: &Self, action| -> Result<[f32; 2]> {
            let (_, rect, _) = view
                .buttons()
                .into_iter()
                .find(|b| b.0 == action)
                .ok_or("Missing artisan control")?;
            let [x, y, w, h] = placed_rect(view.panel, view.inventory, view.width, action, rect);
            Ok([x + w / 2., y + h / 2.])
        };
        for (id, slot) in [
            (target, Action::CraftMainSlot),
            (gem, Action::CraftGridSlot(1)),
        ] {
            let from = point(self, Action::Item(id))?;
            let to = point(self, slot)?;
            self.pointer(from, viewport);
            self.press(from, viewport);
            self.pointer(to, viewport);
            if !matches!(self.release_at(false), Command::None)
                || self.craft_ui.slot_item_id(Panel::Embed(35), slot) != Some(id)
            {
                return Err(
                    format!("Artisan drop failed at {slot:?}, hover {:?}", self.hover).into(),
                );
            }
        }
        let mut img = RgbaImage::new(1024, 768);
        self.art(&mut img, "Dialog29", 0, 0, 65);
        for kind in [480239, 700003, 700013] {
            if !self
                .catalog
                .icons
                .contains_key(&self.catalog.icon_key(kind, 3))
            {
                return Err(format!("Missing artisan item icon {kind}").into());
            }
        }
        self.draw_controls(&mut img);
        image::imageops::crop_imm(&img, 0, 65, 192, 226)
            .to_image()
            .save(dir.join("synthetic-artisan.png"))?;
        let click = |v: &mut Self, a| -> Result<Command> {
            let p = point(v, a)?;
            v.pointer(p, viewport);
            v.press(p, viewport);
            Ok(v.release_at(false))
        };
        if !matches!(click(self,Action::CraftSubmit)?,Command::Socket(35,r) if r.len()==1 && !r[0].removing() && r[0].slot()==2)
        {
            return Err("Embed did not submit the staged gem".into());
        }
        click(self, Action::CraftGridSlot(0))?;
        click(self, Action::CraftPreview)?;
        if !matches!(self.market_agree(),Command::Socket(35,r) if r.len()==1 && r[0].removing() && r[0].slot()==1)
        {
            return Err("Gem removal confirmation failed".into());
        }
        self.craft_ui.clear_slots();
        self.panel = panel;
        self.cancel_pointer();
        self.status = Some(original);
        self.social_ui = saved;
        Ok(())
    }
}
