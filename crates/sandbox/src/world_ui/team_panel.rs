use super::social_panels::fill_rect;
use super::trade_panel::Buttons;
use super::*;
use sandbox_net::team::TeamMember;

impl View {
    pub(super) fn team_rect(&self, id: u16) -> [f32; 4] {
        let mut r = self.rect("0-141");
        r[0] += self.width.saturating_sub(1024) as f32 * 0.5;
        if id == 0 {
            return r;
        }
        let mut child = if (1650..=1652).contains(&id) {
            let mut c = self.rect(&format!("268-{id}"));
            c[0] += 119.;
            c[1] += r[3];
            c
        } else {
            self.rect(&format!("141-{id}"))
        };
        child[0] += r[0];
        child[1] += r[1];
        child
    }
    pub(super) fn captain(&self) -> bool {
        self.status
            .as_ref()
            .is_some_and(|s| s.team.is_leader(s.character.identity))
    }
    pub(super) fn team_buttons(&self) -> Buttons {
        let team = self.status.as_ref().map(|s| &s.team);
        let mut b = vec![
            (Action::MarketBackground, self.team_rect(0), ""),
            (Action::Close, self.team_rect(1642), "Button5"),
            (Action::Help, self.team_rect(1667), "Button4"),
        ];
        if self.captain() || team.is_some_and(|t| !t.in_team()) {
            b.push((Action::TeamAuto, self.team_rect(2019), ""));
        }
        let (left, right) = if self.captain() {
            b.push((Action::TeamOptionsToggle, self.team_rect(1648), "Button197"));
            if self.social_ui.team_options_open {
                for (id, action) in [
                    (1650, Action::TeamForbidJoin),
                    (1651, Action::TeamCloseMoney),
                    (1652, Action::TeamCloseItem),
                ] {
                    b.push((action, self.team_rect(id), ""));
                }
            }
            (
                (Action::TeamInvite, "Button192"),
                (Action::TeamDismiss, "Button194"),
            )
        } else if team.is_some_and(|t| t.in_team()) {
            (
                (Action::TeamLeave, "Button193"),
                (Action::TeamFollow, "Button196"),
            )
        } else {
            (
                (Action::TeamCreate, "Button190"),
                (Action::TeamJoin, "Button191"),
            )
        };
        b.push((left.0, self.team_rect(1640), left.1));
        b.push((right.0, self.team_rect(1641), right.1));
        if let Some(s) = &self.status {
            for (i, m) in s.team.members.iter().take(5).enumerate() {
                b.push((
                    Action::TeamSelect(m.identity),
                    self.team_rect(1643 + i as u16),
                    "",
                ));
                if self.captain()
                    && self.social_ui.team_selection == Some(m.identity)
                    && m.identity != s.character.identity
                {
                    b.push((
                        Action::TeamKick(m.identity),
                        self.team_rect(1649),
                        "Button195",
                    ));
                }
            }
        }
        b
    }
    fn teammate_face(&self, image: &mut RgbaImage, m: &TeamMember, [x, y, w, h]: [f32; 4]) {
        let face = super::communication::portrait(m.lookface);
        if let Some(src) = self
            .art
            .get(&format!("Face{face}_bmp"))
            .and_then(|f| f.first())
        {
            let icon = image::imageops::resize(
                src,
                w as u32,
                h as u32,
                image::imageops::FilterType::Triangle,
            );
            image::imageops::overlay(image, &icon, x as i64, y as i64);
        }
    }
    pub(crate) fn visible_teammates(&mut self, nearby: [Option<(u32, u32)>; 4]) {
        if self.social_ui.nearby_team != nearby {
            self.social_ui.nearby_team = nearby;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn team_lookup(&mut self, ready: bool, now: std::time::Instant) -> Option<u32> {
        let ui = &mut self.social_ui;
        let Some(Action::TeamWhisper(id)) = self.hover.filter(|_| ready && !self.inventory) else {
            ui.team_hover = None;
            return None;
        };
        let s = self.status.as_ref()?;
        if !s.team.other_member(s.character.identity, id)
            || s.inspected_equipment.is_some()
            || ui.nearby_team.iter().flatten().any(|&(who, _)| who == id)
        {
            ui.team_hover = None;
            return None;
        }
        ui.team_queries
            .retain(|(uid, _)| s.team.other_member(s.character.identity, *uid));
        let Some((_, since)) = ui.team_hover.filter(|(who, _)| *who == id) else {
            ui.team_hover = Some((id, now));
            ui.magnifier = 0;
            return None;
        };
        let elapsed = now.saturating_duration_since(since).as_millis();
        let frame = (elapsed / 300 % 4) as usize;
        if ui.magnifier != frame {
            ui.magnifier = frame;
            self.revision = self.revision.wrapping_add(1);
        }
        if elapsed <= 500 {
            return None;
        }
        if let Some((_, last)) = ui.team_queries.iter_mut().find(|(who, _)| *who == id) {
            if now.saturating_duration_since(*last).as_millis() <= 2000 {
                return None;
            }
            *last = now;
        } else {
            ui.team_queries.push((id, now));
        }
        Some(id)
    }
    pub(super) fn team_strip_buttons(&self) -> Buttons {
        let mut b = Buttons::new();
        if let Some(s) = &self.status
            && !self.inventory
            && s.inspected_equipment.is_none()
        {
            for (i, m) in s
                .team
                .members
                .iter()
                .filter(|m| m.identity != s.character.identity)
                .take(4)
                .enumerate()
            {
                b.push((
                    Action::TeamWhisper(m.identity),
                    [self.width as f32 - 46., 192. + i as f32 * 66., 46., 46.],
                    "",
                ));
            }
        }
        b
    }
    pub(super) fn draw_team_strip(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else { return };
        for (action, r, _) in self.team_strip_buttons() {
            let Some(m) = s
                .team
                .members
                .iter()
                .find(|m| action == Action::TeamWhisper(m.identity))
            else {
                continue;
            };
            let [x, y, w, h] = r;
            self.teammate_face(image, m, r);
            let visible = self
                .social_ui
                .nearby_team
                .iter()
                .flatten()
                .find(|&&(id, _)| id == m.identity);
            if let Some(&(_, rank)) = visible {
                let female = matches!(m.lookface % 10000, 2001 | 2002);
                if let Some(title) = Self::rank_art(rank, female) {
                    self.art(image, &format!("nob_{title}32"), 0, x as i64 - 56, y as i64);
                }
            } else {
                fill_rect(image, r, [0, 0, 0, 119]);
            }
            if m.max_hp > 0 {
                let hp = (h * f32::from(m.hp.min(m.max_hp)) / f32::from(m.max_hp)).floor();
                let color = if hp * 3. < h {
                    [255, 0, 0, 255]
                } else {
                    [255, 255, 0, 255]
                };
                fill_rect(image, [x + w - 5., y + h - hp, 5., hp], color);
            }
            if self.hover == Some(action) {
                if visible.is_none() {
                    self.art(
                        image,
                        "Magnifier",
                        self.social_ui.magnifier,
                        x as i64,
                        y as i64,
                    );
                }
                let width = crate::labels::width_at(&self.font, &m.name, 12.);
                self.market_label(
                    image,
                    &m.name,
                    (x + (w - width) * 0.5).min(self.width as f32 - width - 2.),
                    y - 16.,
                    [255, 240, 160],
                );
            }
        }
    }
    pub(super) fn draw_team_panel(&self, image: &mut RgbaImage) {
        let [x, y, ..] = self.team_rect(0);
        self.art(image, "Dialog19", 0, x as i64, y as i64);
        let buttons = self.team_buttons();
        if self.captain() && !buttons.iter().any(|b| matches!(b.0, Action::TeamKick(_))) {
            let [x, y, ..] = self.team_rect(1649);
            self.art(image, "Button195", 2, x as i64, y as i64);
        }

        self.market_art(image, buttons);
        let Some(s) = &self.status else { return };
        let t = &s.team;
        let (label, enabled) = if t.in_team() {
            ("GroupinvitePic", t.auto_invite)
        } else {
            ("GroupapplyPic", t.auto_join)
        };
        let [cx, cy, ..] = self.team_rect(2019);
        // Both English labels start at the same inset in the recordings.
        let [lx, ly, ..] = self.team_rect(2021);
        self.art(
            image,
            "ChkAutoGroup",
            usize::from(enabled),
            cx as i64,
            cy as i64,
        );
        self.art(image, label, 0, lx as i64, ly as i64);
        for (i, m) in t.members.iter().take(5).enumerate() {
            let r = self.team_rect(1643 + i as u16);
            self.teammate_face(image, m, r);

            if self.social_ui.team_selection == Some(m.identity) {
                let [x, y, w, h] = r;
                for edge in [
                    [x, y, w, 1.],
                    [x, y, 1., h],
                    [x, y + h - 1., w, 1.],
                    [x + w - 1., y, 1., h],
                ] {
                    fill_rect(image, edge, [255, 220, 45, 255]);
                }
            }
        }
        if self.captain() && self.social_ui.team_options_open {
            for (id, key, checked) in [
                (1650, "Check190", t.forbid_join),
                (1651, "Check191", t.close_money),
                (1652, "Check192", t.close_item),
            ] {
                let [x, y, ..] = self.team_rect(id);
                self.art(image, key, usize::from(checked), x as i64, y as i64);
            }
        }
    }
    #[cfg(feature = "dev-checks")]
    pub(super) fn check_team_controls(
        &mut self,
        dir: &std::path::Path,
        click: impl Fn(&mut Self, Action) -> Result<Command>,
    ) -> Result<()> {
        self.panel = Some(Panel::Team);
        self.status.as_mut().unwrap().team.clear();
        if !matches!(
            click(self, Action::TeamAuto)?,
            Command::TeamAuto(false, true)
        ) {
            return Err("Missing solo Auto Join".into());
        }
        if !matches!(
            click(self, Action::TeamCreate)?,
            Command::TeamAction { action: 0, .. }
        ) {
            return Err("Team creation control failed".into());
        }
        let s = self.status.as_mut().unwrap();
        let hero = s.character.identity;
        s.team.leader_id = Some(hero);
        s.team.close_item = true;
        s.team.members = vec![
            TeamMember {
                name: s.character.name.clone(),
                identity: hero,
                lookface: s.character.lookface,
                hp: 200,
                max_hp: 300,
            },
            TeamMember {
                name: "Visitor".into(),
                identity: 777,
                lookface: 10421003,
                hp: 100,
                max_hp: 400,
            },
        ];
        if !matches!(
            click(self, Action::TeamAuto)?,
            Command::TeamAuto(true, true)
        ) {
            return Err("Missing captain Auto Invite".into());
        }
        let strip = self.team_strip_buttons();
        if strip.len() != 1 || strip[0].0 != Action::TeamWhisper(777) {
            return Err("Unexpected team portrait list".into());
        }
        let [_, top, _, height] = self.path_button_rect(self.width);
        if strip[0].1[1] - 16. < top + height {
            return Err("First teammate name overlaps Path Finding".into());
        }
        self.visible_teammates([None; 4]);
        let [x, y, _, _] = strip[0].1;
        let p = [x + 22., y + 22.];
        let viewport = [self.width as f32, self.height as f32];
        self.pointer(p, viewport);
        if !self.contains(p, viewport) || self.hover != Some(strip[0].0) {
            return Err("Teammate portrait leaked input to the world".into());
        }
        let previous = self.selected_skill;
        let cases = [
            (1075, Some(777)),
            (1095, Some(777)),
            (1005, None),
            (1000, None),
            (1015, None),
        ];
        let fixture = cases
            .map(|(identity, _)| sandbox_net::combat::Skill {
                identity,
                level: 0,
                experience: 0,
                raw: [0; 12],
            })
            .to_vec();
        let old = std::mem::replace(&mut self.status.as_mut().unwrap().skills, fixture);
        for (skill, expected) in cases {
            self.selected_skill = Some(skill);
            if self.portrait_target() != expected {
                return Err(format!("Invalid teammate portrait target for skill {skill}").into());
            }
            if expected.is_some() {
                self.press(p, viewport);
                if self.portrait_target().is_some() {
                    return Err("Teammate cast leaked through a captured press".into());
                }
                self.cancel_pointer();
                self.route_pointer(p, viewport, true);
                if self.portrait_target().is_some() {
                    return Err("Covered team portrait accepted a cast".into());
                }
                self.route_pointer(p, viewport, false);
                if self.portrait_target() != expected {
                    return Err("Uncovered team portrait did not recover".into());
                }
            }
        }
        self.status.as_mut().unwrap().skills = old;
        self.selected_skill = previous;
        let start = std::time::Instant::now();
        for (ms, expected) in [
            (0, None),
            (500, None),
            (501, Some(777)),
            (2501, None),
            (2502, Some(777)),
        ] {
            if self.team_lookup(true, start + std::time::Duration::from_millis(ms)) != expected {
                return Err("Wrong teammate query timing".into());
            }
        }
        self.visible_teammates([Some((777, 12)), None, None, None]);
        if self
            .team_lookup(true, start + std::time::Duration::from_secs(6))
            .is_some()
        {
            return Err("Nearby teammate triggered a location request".into());
        }
        self.hover = None;
        click(self, Action::TeamSelect(777))?;
        if !matches!(
            click(self, Action::TeamKick(777))?,
            Command::TeamAction {
                action: 7,
                player_id: 777
            }
        ) {
            return Err("Kick did not target selection".into());
        }
        click(self, Action::TeamOptionsToggle)?;
        if !matches!(
            click(self, Action::TeamCloseMoney)?,
            Command::TeamAction { action: 10, .. }
        ) {
            return Err("Team options hit test failed".into());
        }
        let mut img = RgbaImage::new(self.width, self.height);
        self.draw_team_panel(&mut img);
        self.hover = Some(strip[0].0);
        self.draw_team_strip(&mut img);
        self.hover = None;
        img.save(dir.join("synthetic-team.png"))?;
        self.status.as_mut().unwrap().team.leader_id = Some(777);
        if !matches!(click(self, Action::TeamFollow)?, Command::TeamFollow)
            || self.social_ui.team_follow != Some(777)
            || !matches!(click(self, Action::TeamFollow)?, Command::TeamFollow)
            || self.social_ui.team_follow.is_some()
        {
            return Err("Follow did not latch and cancel".into());
        }
        if self.team_buttons().iter().any(|b| {
            matches!(
                b.0,
                Action::TeamKick(_) | Action::TeamOptionsToggle | Action::TeamAuto
            )
        }) || !matches!(
            click(self, Action::TeamLeave)?,
            Command::TeamAction { action: 2, .. }
        ) {
            return Err("Incorrect member controls".into());
        }
        Ok(())
    }
}
