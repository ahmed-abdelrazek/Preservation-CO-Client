use super::*;
mod socket_input;
use sandbox_net::{communication::QueuedBroadcast, friends::MentorEntry, state::mentor::Request};
impl View {
    pub(super) fn export_social_checks(&mut self, dir: &std::path::Path) -> Result<()> {
        for (digit, (own, peer)) in self
            .status_digits
            .iter()
            .zip(&self.inspection_digits)
            .enumerate()
        {
            let (Some(own), Some(peer)) = (own, peer) else {
                return Err(format!("Missing Battle Power digit {digit}").into());
            };
            if own.dimensions() != (17, 24) || peer.dimensions() != (17, 24) || own == peer {
                return Err(format!("Incorrect Status or inspection digit {digit}").into());
            }
        }
        let Some(original) = self.status.clone() else {
            return Ok(());
        };
        let ui = std::mem::take(&mut self.social_ui);
        let panel = self.panel;
        let old_pointer = (self.hover, self.cursor);
        let click = |view: &mut Self, a: Action| -> Result<Command> {
            let (_, rect, _) = view
                .buttons()
                .into_iter()
                .find(|b| b.0 == a)
                .ok_or_else(|| format!("Missing {a:?}"))?;
            let [x, y, w, h] = placed_rect(view.panel, view.inventory, view.width, a, rect);
            let point = [x + w / 2., y + h / 2.];
            let viewport = [view.width as f32, view.height as f32];
            if !view.contains(point, viewport) {
                return Err(format!("World would intercept {a:?}").into());
            }
            view.press(point, viewport);
            if view.hover != Some(a) {
                return Err(format!("Expected {a:?}, hit {:?}", view.hover).into());
            }
            Ok(view.release_at(false))
        };
        let open = self.broadcasts_open;
        let mut s = original.clone();
        self.panel = None;
        let inventory = self.inventory;
        self.inventory = true;
        self.broadcasts_open = false;
        s.attributes.insert(4, 100000);
        self.status = Some(s.clone());
        self.check_spell_targets()?;
        self.check_channel_and_socket_input(dir)?;
        click(self, Action::Silver)?;
        self.handle_social_text("100");
        click(self, Action::BoothAgree)?;
        if !matches!(
            click(self, Action::BoothAgree)?,
            Command::DropSilver(_, 100)
        ) {
            return Err("Silver drop confirmation".into());
        }
        click(self, Action::Credit)?;
        click(self, Action::BoothPriceCancel)?;
        self.inventory = false;
        self.panel = Some(Panel::Status);
        click(self, Action::BattlePower)?;
        let viewport = [self.width as f32, self.height as f32];
        for page in [
            PowerPage::Quality,
            PowerPage::Sockets,
            PowerPage::Gems,
            PowerPage::Upgrades,
        ] {
            click(self, Action::PowerDetails(page))?;
            if self.power_page != Some(page) || !self.contains([790., 515.], viewport) {
                return Err("Battle power detail page did not capture its background".into());
            }
        }
        click(self, Action::ClosePowerDetails)?;
        if !self.battle_power || self.power_page.is_some() {
            return Err("Closing details dismissed the evaluation".into());
        }
        let status = self.status.as_mut().ok_or("Missing status")?;
        let saved = status.nobility.take();
        let saved_share = status.social.guide.confirmed_share.take();
        if self
            .buttons()
            .iter()
            .any(|b| b.0 == Action::PowerDetails(PowerPage::Other))
        {
            return Err("Bonus details enabled without a bonus".into());
        }
        let status = self.status.as_mut().ok_or("Missing status")?;
        status.nobility = Some(sandbox_net::battle_power::Nobility {
            identity: status.character.identity,
            bonus: 12,
            donation: 0,
            ranking: 0,
            raw: Vec::new(),
        });
        click(self, Action::PowerDetails(PowerPage::Other))?;
        let mut preview = RgbaImage::new(self.width, self.height);
        self.draw_battle_power(&mut preview);
        preview.save(dir.join("synthetic-battle-power-nobility.png"))?;
        let status = self.status.as_mut().ok_or("Missing status")?;
        status.social.guide.confirmed_share = Some(9);
        if sandbox_net::battle_power::calculate(status).other != 21 {
            return Err("Combined mentor and nobility subtotal".into());
        }
        let mut preview = RgbaImage::new(self.width, self.height);
        self.draw_battle_power(&mut preview);
        preview.save(dir.join("synthetic-battle-power-shared.png"))?;
        if !self.close() || !self.battle_power || self.power_page.is_some() {
            return Err("Battle power detail Escape routing".into());
        }
        click(self, Action::PowerDetails(PowerPage::Other))?;
        let mut cleared = self.status.clone().ok_or("Missing status")?;
        cleared.nobility = None;
        self.update(cleared);
        if self.power_page != Some(PowerPage::Other) {
            return Err("Mentor share lost when nobility cleared".into());
        }
        let mut cleared = self.status.clone().ok_or("Missing status")?;
        cleared.social.guide.confirmed_share = None;
        self.update(cleared);
        if self.power_page.is_some() {
            return Err("Removed nobility bonus retained the detail page".into());
        }
        let status = self.status.as_mut().ok_or("Missing status")?;
        status.nobility = saved;
        status.social.guide.confirmed_share = saved_share;
        click(self, Action::CloseBattlePower)?;
        self.panel = Some(Panel::Settings);
        let enabled = self.preferences.music_enabled;
        let music = self.preferences.music;
        let sound = self.preferences.sound;
        self.preferences.music_enabled = true;
        click(self, Action::MusicSwitch)?;
        if self.preferences.music_enabled
            || self.preferences.music_level() != 0.0
            || self.preferences.music != music
        {
            return Err("Music switch did not mute independently of the slider".into());
        }
        let viewport = [self.width as f32, self.height as f32];
        let [x, y, _, h] = placed_rect(
            self.panel,
            self.inventory,
            self.width,
            Action::Music,
            self.buttons()
                .into_iter()
                .find(|b| b.0 == Action::Music)
                .ok_or("Missing music slider")?
                .1,
        );
        self.press([x + 80., y + h * 0.5], viewport);
        if self.preferences.music != 1.0 || self.pressed != Some(Action::Music) {
            return Err("Music slider maximum position".into());
        }
        self.pointer([x + 40., y + h * 0.5], viewport);
        self.release_at(false);
        if self.preferences.music_level() != 0.0 {
            return Err("Slider re-enabled disabled music".into());
        }
        click(self, Action::MusicSwitch)?;
        if self.preferences.music_level() != 0.5 || self.preferences.sound != sound {
            return Err("Music switch did not restore only music".into());
        }
        self.preferences.music_enabled = enabled;
        self.preferences.music = music;
        let old_shadow = self.preferences.full_shadow;
        click(self, Action::FullShadow)?;
        if !self.preferences.full_shadow {
            return Err("Full shadow selection".into());
        }
        click(self, Action::SimpleShadow)?;
        if self.preferences.full_shadow {
            return Err("Simple shadow selection".into());
        }
        self.preferences.full_shadow = old_shadow;
        self.panel = Some(Panel::Shortcuts);
        click(self, Action::Help)?;
        if self.social_ui.comm.help.as_ref().map(|p| p.id) != Some(25) {
            return Err("Shortcut Help".into());
        }
        click(
            self,
            Action::Communication(communication::Control::HelpClose),
        )?;
        self.panel = Some(Panel::Settings);
        click(self, Action::DeleteCharacter)?;
        click(self, Action::BoothAgree)?;
        self.handle_social_text("0");
        click(self, Action::BoothPriceCancel)?;
        if self.market_modal() || !self.social_ui.digits.0.is_empty() {
            return Err("Password survived cancel".into());
        }
        click(self, Action::Furniture)?;
        let mut img = RgbaImage::new(self.width, self.height);
        self.draw_furniture(&mut img);
        img.save(dir.join("synthetic-furniture.png"))?;
        click(self, Action::Help)?;
        if self.social_ui.comm.help.as_ref().map(|p| p.id) != Some(35) {
            return Err("Furniture Help".into());
        }
        click(
            self,
            Action::Communication(communication::Control::HelpMore),
        )?;
        self.scroll_help(100);
        click(
            self,
            Action::Communication(communication::Control::Help(66)),
        )?;
        if self.social_ui.comm.help.as_ref().map(|p| p.id) != Some(66) {
            return Err("Mining Help index".into());
        }
        click(
            self,
            Action::Communication(communication::Control::HelpMore),
        )?;
        click(self, Action::Communication(communication::Control::Help(8)))?;
        if self.social_ui.comm.help.as_ref().map(|p| p.id) != Some(8) {
            return Err("Guild Help index".into());
        }
        click(
            self,
            Action::Communication(communication::Control::HelpClose),
        )?;
        self.panel = None;
        let mut ranked = s.clone();
        ranked.status_icons = vec![sandbox_net::state::StatusIcon {
            id: 36,
            mode: 1,
            seconds: 3600,
            received: std::time::Instant::now(),
        }];
        self.status = Some(ranked);
        let viewport = [self.width as f32, self.height as f32];
        let [x, y, w, h] = self
            .status_cells()
            .first()
            .ok_or("Missing nobility icon")?
            .rect;
        let point = [x + w / 2., y + h / 2.];
        self.pointer(point, viewport);
        if self.hover != Some(Action::StatusIcon(36)) {
            return Err("Uncovered nobility icon is unreachable".into());
        }
        self.route_pointer(point, viewport, true);
        if self.hover.is_some() || self.cursor != point {
            return Err("NPC overlay leaked a tooltip or displaced the pointer".into());
        }
        self.route_pointer(point, viewport, false);
        if self.hover != Some(Action::StatusIcon(36)) {
            return Err("Closing NPC overlay did not restore hover".into());
        }
        for panel in [
            Panel::Friends,
            Panel::Trade,
            Panel::Booth,
            Panel::Status,
            Panel::Compose,
        ] {
            self.panel = Some(panel);
            if !self.status_cells().is_empty() {
                return Err(format!("Nobility visible through {panel:?}").into());
            }
        }
        self.panel = Some(Panel::Settings);
        if self.status_cells().is_empty() {
            return Err("Centered settings hid an uncovered icon".into());
        }
        self.panel = Some(Panel::Guild);
        for p in [point, [178., 96.]] {
            self.pointer(p, viewport);
            if self.hover != Some(Action::MarketBackground) || !self.status_cells().is_empty() {
                return Err(format!("Guild background at {p:?} hit {:?}", self.hover).into());
            }
        }
        let mut raw = [0; 40];
        raw[..5].copy_from_slice(&[40, 0, 82, 4, 7]);
        raw[20] = 100;
        raw[21..26].copy_from_slice(b"Owner");
        let mut guild = sandbox_net::guild::Guild::decode(&raw)?;
        guild.name = Some("NewGuild".into());
        guild.members_count = 2;
        guild.allies = (1..=6).map(|n| format!("Ally{n}")).collect();
        guild.enemies = (1..=11).map(|n| format!("Enemy{n}")).collect();
        guild.members.push(sandbox_net::guild::GuildMember {
            name: "Visitor".into(),
            level: 120,
            rank: 50,
            online: true,
        });
        s.guild = Some(guild);
        self.status = Some(s.clone());
        for (tab, last) in [(Action::GuildAllies, 1), (Action::GuildEnemies, 2)] {
            click(self, tab)?;
            for _ in 0..3 {
                click(self, Action::GuildPage(true))?;
            }
            if self.social_ui.guild_page != last {
                return Err("Guild relation page bounds".into());
            }
            click(self, Action::GuildPage(false))?;
            if self.social_ui.guild_page != last - 1 {
                return Err("Previous guild relation page".into());
            }
        }
        for (action, title) in [
            (Action::GuildStatus, "status"),
            (Action::GuildMembersToggle, "members"),
            (Action::GuildEdit, "edit"),
        ] {
            click(self, action)?;
            if action == Action::GuildEdit {
                click(self, Action::GuildBulletinFocus)?;
                if !self.chat_text_hover() || self.hand_cursor() {
                    return Err("Guild announcement must use the text cursor".into());
                }
                self.handle_social_text("Meet in Twin City at noon.");
            }
            let mut img = RgbaImage::new(260, 465);
            self.draw_guild_panel(&mut img);
            img.save(dir.join(format!("synthetic-guild-{title}.png")))?;
        }
        if !matches!(
            click(self, Action::GuildBulletinSave)?,
            Command::SendChat { channel: 2111, .. }
        ) {
            return Err("Guild bulletin channel".into());
        }
        click(self, Action::GuildDonateFocus)?;
        self.handle_social_text("20000");
        click(self, Action::BoothAgree)?;
        if !matches!(
            click(self, Action::BoothAgree)?,
            Command::GuildAction {
                action: 11,
                param: 20000,
                ..
            }
        ) {
            return Err("Guild donation confirmation".into());
        }
        self.panel = None;
        self.inventory = inventory;
        self.broadcasts_open = true;
        s.queue = vec![QueuedBroadcast {
            page: 0,
            id: 18,
            position: 7,
            sender_id: s.character.identity,
            sender: "Visitor".into(),
            points: 5,
            text: "Meet at the market.".into(),
        }];
        self.status = Some(s.clone());
        let mut img = RgbaImage::new(self.width, self.height);
        self.draw_communication(&mut img);
        img.save(dir.join("synthetic-queue.png"))?;
        for first in [false, true] {
            click(
                self,
                Action::Communication(communication::Control::Promote(0, first)),
            )?;
            if !matches!(self.market_agree(),Command::Promote(p) if p.id==18 && p.first==first) {
                return Err("Missing queue priority confirmation".into());
            }
        }
        self.broadcasts_open = false;
        self.panel = Some(Panel::Messages);
        click(self, Action::Communication(communication::Control::Compose))?;
        let mut img = RgbaImage::new(self.width, self.height);
        self.draw_communication(&mut img);
        img.save(dir.join("synthetic-board-compose.png"))?;
        self.social_ui = Default::default();
        self.panel = Some(Panel::Friends);
        if !matches!(
            click(self, Action::FriendTab(1))?,
            Command::Guide(Request::List)
        ) {
            return Err("Missing mentor list request".into());
        }
        for (id, is_mentor, name) in [(777, false, "Visitor"), (778, true, "Teacher")] {
            s.social.mentors.push(MentorEntry {
                identity: id,
                name: name.into(),
                online: true,
                is_mentor,
                lookface: 10421003,
                level: 122,
                profession: 15,
                pk: 0,
                spouse: String::new(),
                date: 20261215,
                shared: 52,
                contribution: [600, 2, 100],
            });
        }
        s.social.guide.rewards = Some([600, 2, 100]);
        s.social.guide.today.push(("Visitor".into(), [300, 1, 50]));
        self.status = Some(s);
        click(self, Action::Guide(mentor::Control::Select(777)))?;
        let viewport = [self.width as f32, self.height as f32];
        if !self.contains([340., 183.], viewport) {
            return Err("Mentor card click reached ground".into());
        }
        let mut img = RgbaImage::new(430, 458);
        self.draw_guide(&mut img);
        img.save(dir.join("synthetic-mentor.png"))?;
        click(self, Action::Guide(mentor::Control::Rewards(false)))?;
        let mut img = RgbaImage::new(580, 600);
        if !self.contains([100., 270.], viewport) || self.contains([302., 271.], viewport) {
            return Err("Mentor reward background or adjacent ground hit incorrectly".into());
        }
        self.draw_rewards(&mut img);
        img.save(dir.join("synthetic-rewards.png"))?;
        click(self, Action::Guide(mentor::Control::Claim(2)))?;
        if !matches!(self.market_agree(), Command::Guide(Request::Claim(2))) {
            return Err("Missing reward confirmation".into());
        }
        click(self, Action::Guide(mentor::Control::Rewards(true)))?;
        click(self, Action::Guide(mentor::Control::Rank(0)))?;
        click(self, Action::Guide(mentor::Control::ToggleRanking))?;
        click(self, Action::Guide(mentor::Control::Rank(2)))?;
        if self.social_ui.guide.choosing_rank || self.ranking().first() != Some(&("Visitor", 50)) {
            return Err("Incorrect daily mentor contribution ranking".into());
        }
        let mut img = RgbaImage::new(580, 600);
        self.draw_rewards(&mut img);
        img.save(dir.join("synthetic-today.png"))?;
        if !self.contains([340., 350.], viewport) {
            return Err("Ranking background click reached ground".into());
        }
        click(self, Action::Guide(mentor::Control::CloseRank))?;
        click(self, Action::Guide(mentor::Control::CloseRewards))?;
        if self.contains([100., 270.], viewport) {
            return Err("Closed rewards still block movement".into());
        }
        (self.hover, self.cursor) = old_pointer;
        self.social_ui = ui;
        self.panel = panel;
        self.status = Some(original);
        self.broadcasts_open = open;
        Ok(())
    }
}
