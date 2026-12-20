use super::trade_panel::Buttons;
use super::*;
use sandbox_net::packet::ItemInfo;

impl View {
    pub(super) fn toggle_item_lock(&mut self) -> Command {
        if self
            .status
            .as_ref()
            .is_some_and(|s| s.trade.open || s.booth.own_booth)
        {
            return Command::Notice("Close the trade or leave your booth first.".into());
        }
        self.social_ui.lock_item = None;
        self.social_ui.lock_confirm = None;
        self.toggle_panel(Panel::ItemLock);
        if self.panel.is_some() {
            self.inventory = true;
            self.battle_power = false;
            self.repair = false;
            self.social_ui.active_input = None;
        }
        Command::None
    }

    pub(super) fn lock_rect(&self) -> [f32; 4] {
        let mut r = self.rect("0-329");
        r[0] += self.width.saturating_sub(1024) as f32 * 0.5;
        r[1] += self.height.saturating_sub(768) as f32 * 0.5;
        r
    }
    fn lock_control(&self, id: u16) -> [f32; 4] {
        let [x, y, ..] = self.lock_rect();
        let mut r = self.rect(&format!("329-{id}"));
        r[0] += x;
        r[1] += y;
        r
    }
    pub(super) fn lock_item(&self) -> Option<&ItemInfo> {
        let id = self.social_ui.lock_item?;
        self.status
            .as_ref()?
            .items
            .iter()
            .find(|i| i.identity == id && i.slot == 0)
    }
    pub(super) fn select_lock_item(&mut self, id: u32) -> Command {
        let Some(item) = self
            .status
            .as_ref()
            .and_then(|s| s.items.iter().find(|i| i.identity == id && i.slot == 0))
        else {
            return Command::None;
        };
        if crate::item_catalog::slot(item.kind) == 0 || item.kind / 10000 == 105 {
            return Command::Notice("Only equipment can be locked!".into());
        }
        self.social_ui.lock_item = Some(id);
        self.revision = self.revision.wrapping_add(1);
        Command::None
    }
    pub(super) fn lock_buttons(&self) -> Buttons {
        let mut buttons = vec![
            (Action::MarketBackground, self.lock_rect(), ""),
            (Action::LockSlot, self.lock_control(2191), ""),
            (
                Action::LockClose,
                self.lock_control(1180),
                "EquipTie_CloseBtn",
            ),
        ];
        if let Some(item) = self.lock_item() {
            let key = if item.unlocking() {
                "EquipTie_ReTieBtn"
            } else if item.locked() {
                "EquipTie_RavelTieBtn"
            } else {
                "EquipTie_TieBtn"
            };
            buttons.push((Action::LockSubmit, self.lock_control(2188), key));
        }
        buttons
    }
    pub(super) fn draw_item_lock(&self, image: &mut RgbaImage) {
        let [x, y, ..] = self.lock_rect();
        self.art(image, "EquipTie_TieBG", 0, x as i64, y as i64);
        let [tx, ty, ..] = self.lock_control(2066);
        // StrRes 11194 with the line breaks in the December 13 recording.
        let hint = [
            "Put in the",
            "equipment to lock",
            "or unlock. Locked",
            "items can only be",
            "traded to your",
            "trade partners. It",
            "will take 5 days to",
            "unlock.",
        ];
        for (i, line) in hint.into_iter().enumerate() {
            self.market_label(image, line, tx, ty + i as f32 * 14., [255; 3]);
        }
        if let Some(item) = self.lock_item() {
            let [ix, iy, iw, ih] = self.lock_control(2191);
            if let Some(icon) = self
                .catalog
                .icons
                .get(&self.catalog.icon_key(item.kind, item.color))
            {
                let icon = image::imageops::resize(
                    icon,
                    iw as u32,
                    ih as u32,
                    image::imageops::FilterType::Nearest,
                );
                image::imageops::overlay(image, &icon, ix as i64, iy as i64);
            }
            let [lx, ly, ..] = self.lock_control(2190);
            let key = if item.locked() {
                "EquipTie_TieIco"
            } else {
                "EquipTie_UnTieIco"
            };
            self.art(image, key, 0, lx as i64, ly as i64);
            let [nx, ny, nw, ..] = self.lock_control(2044);
            let name = self.catalog.name(item.kind);
            let width = name
                .chars()
                .map(|c| self.font.metrics(c, 12.).advance_width)
                .sum::<f32>();
            self.market_label(
                image,
                &name,
                nx + ((nw - width) / 2.).max(0.),
                ny + 2.,
                [255; 3],
            );
        } else {
            let [bx, by, ..] = self.lock_control(2188);
            self.art(image, "EquipTie_TieBtn", 0, bx as i64, by as i64);
        }
        self.market_art(image, self.lock_buttons());
    }
    pub(super) fn draw_lock_question(
        &self,
        image: &mut RgbaImage,
        item: &ItemInfo,
        x: f32,
        y: f32,
    ) {
        let name = self.catalog.name(item.kind);
        let text = if item.unlocking() {
            format!("Cancel the unlock request and keep {name} locked?")
        } else if item.locked() {
            format!("Are you sure you want to unlock {name}? It will take 5 days to unlock.")
        } else {
            format!(
                "Once {name} is locked, it can't be sold or discarded. Trading is limited to trade partners. Lock it?"
            )
        };
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let next = format!("{line} {word}");
            let width: f32 = next
                .chars()
                .map(|c| self.font.metrics(c, 12.).advance_width)
                .sum();
            if width > 268. && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
        for (i, line) in lines.iter().enumerate() {
            self.market_label(
                image,
                line,
                x + 10.,
                y + 10. + 14. * i as f32,
                [255, 255, 40],
            );
        }
    }
    #[cfg(feature = "dev-checks")]
    pub(super) fn check_lock_and_team(&mut self, dir: &std::path::Path) -> Result<()> {
        let viewport = [self.width as f32, self.height as f32];
        let prior = (
            self.status.clone(),
            self.panel,
            self.inventory,
            self.battle_power,
            self.repair,
            self.hover,
        );
        self.panel = None;
        let s = self.status.as_mut().unwrap();
        s.pending_prompt = None;
        s.trade = Default::default();
        s.booth = Default::default();
        let mut item = ItemInfo {
            identity: 98765432,
            kind: 480339,
            mode: 1,
            slot: 0,
            color: 3,
            raw: [0; 44],
        };
        s.items.push(item.clone());
        self.toggle_item_lock();
        self.select_lock_item(item.identity);
        let click = |v: &mut Self, action: Action| -> Result<Command> {
            let (_, [x, y, w, h], _) = v
                .buttons()
                .into_iter()
                .find(|b| b.0 == action)
                .ok_or_else(|| format!("Missing {action:?}"))?;
            v.press([x + w / 2., y + h / 2.], viewport);
            if v.hover != Some(action) {
                return Err(format!("Panel hit test {action:?} got {:?}", v.hover).into());
            }
            Ok(v.release_at(false))
        };
        for (flag, label) in [(0, "lock"), (1, "unlock"), (3, "relock")] {
            item.raw[38] = flag;
            *self.status.as_mut().unwrap().items.last_mut().unwrap() = item.clone();
            let mut image = RgbaImage::new(self.width, self.height);
            self.draw_item_lock(&mut image);
            image.save(dir.join(format!("synthetic-{label}.png")))?;
            click(self, Action::LockSubmit)?;
            self.draw_market_dialog(&mut image);
            image.save(dir.join(format!("synthetic-{label}-question.png")))?;
            click(self, Action::BoothPriceCancel)?;
            if self.market_modal() {
                return Err("Cancelling the item lock confirmation failed".into());
            }
            click(self, Action::LockSubmit)?;
            if !self.market_modal()
                || !matches!(click(self,Action::BoothAgree)?,Command::ChangeLock(i) if i==item)
            {
                return Err("Lock confirmation did not preserve the selected item".into());
            }
        }
        click(self, Action::LockClose)?;
        self.inventory = false;
        self.check_team_controls(dir, click)?;
        (
            self.status,
            self.panel,
            self.inventory,
            self.battle_power,
            self.repair,
            self.hover,
        ) = prior;
        self.social_ui = Default::default();
        Ok(())
    }
}
