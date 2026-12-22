use super::*;
use sandbox_net::state::InspectedEquipment;

const SLOT_CONTROLS: [u16; 9] = [1376, 1378, 1382, 1381, 1379, 1377, 1385, 1380, 1386];

impl View {
    pub(super) fn inspection(&self) -> Option<&InspectedEquipment> {
        self.status.as_ref()?.inspected_equipment.as_ref()
    }
    pub(super) fn inspection_rect(&self) -> [f32; 4] {
        [self.width as f32 - 256., 100., 256., 440.]
    }
    pub(super) fn inspection_power_rect(&self) -> Option<[f32; 4]> {
        let target = self.inspection()?.target;
        (self.social_ui.power_target == Some(target))
            .then(|| [self.inspection_rect()[0] - 257., 130., 257., 382.])
    }
    fn inspection_control(&self, id: u16) -> [f32; 4] {
        let [x, y, _, _] = self.inspection_rect();
        let [dx, dy, w, h] = self.rect(&format!("258-{id}"));
        [x + dx, y + dy, w, h]
    }
    pub(super) fn inspect_controls(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let Some(panel) = self.inspection() else {
            return Vec::new();
        };
        let mut b = vec![
            (Action::InspectBackground, self.inspection_rect(), ""),
            (Action::InspectPower, self.inspection_control(1464), ""),
            (
                Action::CloseInspect,
                self.inspection_control(1384),
                "Button5",
            ),
            (
                Action::CloseInspect,
                self.inspection_control(1383),
                "Button3",
            ),
            (
                Action::InspectHelp,
                self.inspection_control(1667),
                "Button4",
            ),
        ];
        if let Some(r) = self.inspection_power_rect() {
            b.extend([
                (Action::InspectBackground, r, ""),
                (
                    Action::InspectPowerHelp,
                    [r[0] + 50., r[1] + 350., 46., 20.],
                    "Button4",
                ),
                (
                    Action::InspectPower,
                    [r[0] + 150., r[1] + 350., 46., 20.],
                    "Button3",
                ),
            ]);
        }
        for item in &panel.items {
            if let Some(id) = SLOT_CONTROLS.get(usize::from(item.slot.wrapping_sub(1))) {
                b.push((
                    Action::InspectedItem(item.slot),
                    self.inspection_control(*id),
                    "",
                ));
            }
        }
        b
    }
    pub fn remote_portrait(&self, viewport: [f32; 2]) -> Option<(u32, [f32; 4])> {
        let inspected = self.inspection()?;
        if self.modal() || self.social_ui.comm.peer.is_some() && !self.social_ui.whisper_minimized {
            return None;
        }
        let [x, y, _, _] = self.inspection_rect();
        let [left, top, w, h] = viewport_rect(viewport);
        let sx = w / self.width as f32;
        let sy = h / self.height as f32;
        Some((
            inspected.target,
            [
                left + (x + 50.) * sx,
                top + (y + 109.) * sy,
                140. * sx,
                195. * sy,
            ],
        ))
    }
    pub(super) fn draw_inspection(&self, image: &mut RgbaImage) {
        let Some(panel) = self.inspection() else {
            return;
        };
        let Some(status) = &self.status else { return };
        let [x, y, _, _] = self.inspection_rect();
        self.art(image, "Dialog42", 0, x as i64, y as i64);
        let [left, top, ..] = self.inspection_control(1379);
        self.art(image, "Image160", 0, left as i64, top as i64);
        let profile = status
            .social
            .whisper_profiles
            .get(&panel.target_name.to_ascii_lowercase())
            .filter(|p| p.identity == panel.target);
        if let Some([left, top, ..]) = self.inspection_power_rect() {
            self.art(image, "Dialog60", 0, left as i64, top as i64);
            let gear = sandbox_net::battle_power::equipment(&panel.items);
            let level = profile.map(|p| u32::from(p.level));
            let total = profile.map(|p| p.battle_power);
            // A positive remainder can include shared bonuses. Never infer a rebirth count.
            let zero = profile
                .filter(|p| p.battle_power == u32::from(p.level) + gear.total())
                .map(|_| 0);
            for (n, dy) in [
                (level, 48),
                (zero, 84),
                (Some(gear.quality), 120),
                (Some(gear.sockets), 156),
                (Some(gear.gems), 192),
                (Some(gear.upgrades), 228),
                (zero, 264),
                (total, 310),
            ] {
                let text = n.map_or_else(|| "--".to_owned(), |n| n.to_string());
                crate::labels::write(
                    image,
                    &self.font,
                    &text,
                    [left + 140., top + dy as f32],
                    [255; 3],
                );
            }
        }
        let spouse = profile
            .map(|p| p.spouse.as_str())
            .or_else(|| {
                status
                    .social
                    .info_cache
                    .get(&panel.target)
                    .map(|f| f.mate.as_str())
            })
            .unwrap_or_default();
        for (id, label) in [
            (1389, panel.target_name.as_str()),
            (1618, spouse_label(spouse)),
        ] {
            let [tx, ty, _, _] = self.inspection_control(id);
            crate::labels::write_sized(image, &self.font, label, [tx, ty], 12., [255; 3]);
        }
        if let Some(p) = profile {
            self.draw_power_number(
                image,
                &self.inspection_digits,
                p.battle_power.to_string(),
                [x, y],
            );
            self.draw_noble_badge(
                image,
                p.rank as u32,
                p.gender != 1,
                x as i64 + 40,
                y as i64 + 118,
            );
        }
        for (a, r, art) in self.inspect_controls() {
            if !art.is_empty() {
                self.art(
                    image,
                    art,
                    usize::from(self.pressed == Some(a) && inside(self.cursor, r)),
                    r[0] as i64,
                    r[1] as i64,
                );
            }
        }
    }
}
