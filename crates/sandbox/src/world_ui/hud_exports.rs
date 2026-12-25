use super::*;
impl View {
    fn check_interface_sizes(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let saved = (self.panel, self.inventory, self.cursor, self.hover);
        let confirming = self.social_ui.confirming_broadcast;
        let original = [self.width as f32, self.height as f32];
        let mut report = Vec::new();
        for viewport in [[800., 600.], [1024., 768.], [1366., 768.], [1920., 1080.]] {
            self.set_viewport(viewport);
            let scale = (viewport[0] / self.width as f32).min(viewport[1] / self.height as f32);
            let mut checked = 0;
            for (name, panel, inventory, mut actions) in [
                (
                    "footer",
                    None,
                    false,
                    [
                        Action::Inventory,
                        Action::Settings,
                        Action::Trade,
                        Action::ChatChannel,
                        Action::ChatInputFocus,
                        Action::Experience,
                    ]
                    .into_iter()
                    .chain((0..10).map(Action::Hotbar))
                    .collect::<Vec<_>>(),
                ),
                (
                    "settings",
                    Some(Panel::Settings),
                    false,
                    vec![Action::Music, Action::Sound, Action::MusicSwitch],
                ),
                (
                    "warehouse",
                    Some(Panel::Warehouse(1)),
                    true,
                    vec![Action::BankAmount, Action::Silver],
                ),
                (
                    "trade",
                    Some(Panel::Trade),
                    true,
                    vec![
                        Action::TradeSilverFocus,
                        Action::TradeEmoneyFocus,
                        Action::TradeAccept,
                        Action::TradeConfirm,
                    ],
                ),
                (
                    "shop",
                    Some(Panel::Shop(3)),
                    true,
                    vec![Action::InventoryHelp],
                ),
                (
                    "broadcast",
                    None,
                    false,
                    vec![Action::BroadcastAccept, Action::BroadcastCancel],
                ),
            ] {
                self.panel = panel;
                self.inventory = inventory;
                self.social_ui.confirming_broadcast = actions.contains(&Action::BroadcastAccept);
                let buttons = self.buttons();
                if panel == Some(Panel::Shop(3)) {
                    let mut append = |matches: fn(Action) -> bool| -> Result<()> {
                        let (action, _, _) = buttons
                            .iter()
                            .find(|(a, _, _)| matches(*a))
                            .ok_or("Shop check requires a bag item and an offer")?;
                        actions.push(*action);
                        Ok(())
                    };
                    append(|a| matches!(a, Action::Offer(_)))?;
                    append(|a| matches!(a, Action::Item(_)))?;
                }
                for action in actions {
                    let (_, rect, _) = buttons
                        .iter()
                        .find(|(a, _, _)| *a == action)
                        .ok_or_else(|| format!("Missing {action:?} in {panel:?}"))?;
                    let [x, y, w, h] = placed_rect(panel, inventory, self.width, action, *rect);
                    let point = [(x + w * 0.5) * scale, (y + h * 0.5) * scale];
                    for covered in [false, true, false] {
                        self.route_pointer(point, viewport, covered);
                        if self.hover != (!covered).then_some(action)
                            || !self.contains(point, viewport)
                        {
                            return Err(format!(
                                "{viewport:?} {panel:?} {action:?} at {point:?} covered={covered} hit {:?}, contained={}",
                                self.hover, self.contains(point, viewport)
                            ).into());
                        }
                    }
                    checked += 1;
                }
                self.revision = self.revision.wrapping_add(1);
                let expected = (self.width, self.height);
                let (image, _) = self.render(character);
                if image.dimensions() != expected {
                    return Err(format!("Wrong {name} canvas size at {viewport:?}").into());
                }
                image.save(directory.join(format!(
                    "interface-{}x{}-{name}.png",
                    viewport[0], viewport[1]
                )))?;
            }
            report.push(serde_json::json!({"viewport": viewport, "controls": checked}));
        }
        self.set_viewport(original);
        self.social_ui.confirming_broadcast = confirming;
        (self.panel, self.inventory, self.cursor, self.hover) = saved;
        std::fs::write(
            directory.join("interface-sizes.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        Ok(())
    }

    pub fn export(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
        assets: &mut Assets,
    ) -> Result<()> {
        std::fs::create_dir(directory)?;
        // The shop and socket fixtures can use icons absent from a live inventory.
        let shop_items = self
            .catalog
            .shops
            .get(&3)
            .map(|s| s.items.clone())
            .unwrap_or_default();
        self.catalog.prepare(assets, shop_items);
        self.catalog.prepare(assets, [480239, 700003, 700013]);
        self.check_interface_sizes(directory, character)?;
        self.export_market(directory, character)?;
        self.export_social_checks(directory)?;
        let original = self.panel;
        let inventory = self.inventory;
        let battle_power = self.battle_power;
        let details = self.details;
        let hover = self.hover.take();
        for (name, panel, detail) in [
            ("hud", None, false),
            ("status", Some(Panel::Status), false),
            ("details", Some(Panel::Status), true),
            ("settings", Some(Panel::Settings), false),
            ("shortcuts", Some(Panel::Shortcuts), false),
            ("equipment", Some(Panel::Equipment), false),
            ("battle-power", Some(Panel::Status), false),
            ("shop-layout", Some(Panel::Shop(3)), false),
            (
                "synthetic-empty-warehouse-layout",
                Some(Panel::Warehouse(8)),
                false,
            ),
        ] {
            self.panel = panel;
            self.battle_power = name == "battle-power";
            self.details = detail;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("{name}.png")))?;
            if name == "hud" {
                self.check_war_scores(directory, character)?;
            }
            if name == "battle-power" {
                for (page, suffix) in [
                    (PowerPage::Quality, "quality"),
                    (PowerPage::Sockets, "sockets"),
                    (PowerPage::Gems, "gems"),
                    (PowerPage::Upgrades, "upgrades"),
                ] {
                    self.power_page = Some(page);
                    self.revision = self.revision.wrapping_add(1);
                    self.render(character)
                        .0
                        .save(directory.join(format!("battle-power-{suffix}.png")))?;
                }
                self.power_page = None;
            }
            if name == "settings" {
                let original = self.preferences.music_enabled;
                let label =
                    image::imageops::crop_imm(&self.art["Dialog10"][0], 184, 36, 45, 16).to_image();
                let x = (self.width - 1024) / 2 + 327 + 190;
                let y = (self.height - 768) / 2 + 237 + 36;
                for enabled in [!original, original] {
                    self.preferences.music_enabled = enabled;
                    self.revision = self.revision.wrapping_add(1);
                    let panel = self.render(character).0;
                    if image::imageops::crop_imm(panel, x, y, 45, 16).to_image() != label {
                        return Err("Options controls obscured the Sound label".into());
                    }
                    if enabled != original {
                        panel.save(directory.join("settings-music-toggled.png"))?;
                    }
                }
            }
            if name == "equipment" {
                for frame in 0..8 {
                    let mut image = self.render(character).0.clone();
                    for slot in &self.slot_frames {
                        image::imageops::overlay(
                            &mut image,
                            &slot.frames[frame % slot.frames.len()],
                            slot.rect[0] as i64,
                            slot.rect[1] as i64,
                        );
                    }
                    if let Some(portrait) = &self.portrait {
                        image::imageops::overlay(
                            &mut image,
                            portrait,
                            crate::paperdoll::ORIGIN[0],
                            crate::paperdoll::ORIGIN[1],
                        );
                    }
                    image.save(directory.join(format!("equipment-quality-{frame}.png")))?;
                }
            }
        }
        if let Some(id) = self
            .status
            .as_ref()
            .and_then(|s| s.items.iter().find(|i| i.slot == 4).map(|i| i.identity))
        {
            self.panel = Some(Panel::Equipment);
            self.hover = Some(Action::Item(id));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("equipment-tooltip.png"))?;
            self.hover = None;
        }
        self.panel = None;
        self.inventory = true;
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("inventory.png"))?;
        if let Some((id, revision)) = self.status.as_ref().and_then(|s| {
            s.items
                .iter()
                .find(|i| i.slot == 0)
                .map(|i| (i.identity, s.revision))
        }) {
            self.hover = Some(Action::Item(id));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("item-tooltip.png"))?;
            self.hover = None;
            self.drop_confirmation = Some((id, revision));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-drop-confirmation.png"))?;
            self.drop_confirmation = None;
        }
        self.inventory = false;
        for (name, action) in [
            ("health-tooltip", Action::Health),
            ("xp-tooltip", Action::Xp),
            ("stamina-tooltip", Action::Stamina),
            ("experience-tooltip", Action::Experience),
            (
                "right-gauge-tooltip",
                if self.display_capacities()[1] == Some(0) {
                    Action::Health
                } else {
                    Action::Mana
                },
            ),
        ] {
            self.hover = Some(action);
            self.exp_visible = action == Action::Experience;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("{name}.png")))?;
            self.exp_visible = false;
        }
        // Explicitly synthetic visual fixture: exercise positive mana and a
        // partial fill without changing the live snapshot or sending packets.
        let status = self.status.clone();
        // Exercise the real cache-update path, rather than only repainting
        // synthetic artwork directly: counters must update with panels closed.
        for key in [5, 9, 28] {
            if let Some(mut sample) = status.clone() {
                self.status = status.clone();
                self.panel = None;
                self.inventory = false;
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                let before = self.render(character).1;
                let value = sample
                    .attributes
                    .get(&key)
                    .copied()
                    .unwrap_or(0)
                    .wrapping_add(1);
                sample.attributes.insert(key, value);
                sample.revision = sample.revision.wrapping_add(1);
                self.update(sample);
                if self.render(character).1 == before {
                    return Err("A server gauge update did not invalidate the HUD".into());
                }
            }
        }
        if let Some(fixture) = status.clone() {
            let mut chat = fixture.clone();
            chat.messages = vec![
                sandbox_net::state::ChatMessage {
                    sender_lookface: 0,
                    id: 1,
                    channel: 2005,
                    color: 0xffff00,
                    sender: String::new(),
                    recipient: String::new(),
                    text: "Synthetic chat layout: an earlier line.".into(),
                },
                sandbox_net::state::ChatMessage {
                    sender_lookface: 0,
                    id: 2,
                    channel: 2005,
                    color: 0xffff00,
                    sender: String::new(),
                    recipient: String::new(),
                    text: "Synthetic chat layout: newest line above the HUD.".into(),
                },
            ];
            self.status = Some(chat);
            self.hover = None;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-layout.png"))?;
            let cursor = self.cursor;
            self.social_ui.chat_channel = 2000;
            self.cursor = [80., self.chat_bottom_y() + 4.];
            let state = self.status.as_mut().unwrap();
            state.messages[1].channel = 2000;
            state.messages[1].sender = state.character.name.clone();
            self.highlight_chat(true);
            if self.chat_row_click(true) {
                return Err("Own row selected for whisper".into());
            }
            self.status.as_mut().unwrap().messages[1].sender = "Visitor".into();
            self.highlight_chat(false);
            if self.chat_row_click(true) {
                return Err("Selected a sender without Alt".into());
            }
            self.highlight_chat(true);
            if !self.chat_row_click(true) || !self.chat_editing() {
                return Err("Alt-click did not focus chat".into());
            }
            self.handle_social_text("hello");
            if !matches!(self.accept(), Command::SendChat {channel:2000,recipient,..} if recipient=="Visitor")
                || !self.handle_social_text("again")
                || self.social_ui.chat_input != "again"
            {
                return Err("Whisper recipient or repeat input focus mismatch".into());
            }
            let mut broadcast = self.status.as_ref().unwrap().messages[1].clone();
            broadcast.sender = "Publisher".into();
            broadcast.channel = 2500;
            self.status.as_mut().unwrap().broadcasts = vec![broadcast];
            self.cursor = [95., self.chat_slider_knob_rect()[1] - 10.];
            self.highlight_chat(true);
            if !self.chat_row_click(true) || self.social_ui.chat_recipient != "Publisher" {
                return Err("Broadcast addressing mismatch".into());
            }
            self.status.as_mut().unwrap().broadcasts.clear();
            self.cursor = cursor;
            self.social_ui.chat_recipient = "Test[PM]".into();
            self.social_ui.chat_input = if crate::unicode_text::enabled() {
                "Hello! مرحبا بالعالم 👋🏽 🇪🇬"
            } else {
                "Hello! مرحبا بالعالم"
            }
            .into();
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-bilingual.png"))?;
            self.speech_image(&self.social_ui.chat_input)
                .save(directory.join("synthetic-speech-bilingual.png"))?;
            self.social_ui = Default::default();
            for (i, label) in [
                "settings",
                "history",
                "board",
                "broadcast",
                "private",
                "blocked",
            ]
            .into_iter()
            .enumerate()
            {
                self.social_ui = Default::default();
                self.broadcasts_open = i == 3;
                self.panel = (i == 2).then_some(Panel::Messages);
                self.social_ui.comm.settings = i == 0;
                self.social_ui.chat_log_open = i == 1;
                if i == 4 {
                    use communication::Control;
                    let mut sample = fixture.clone();
                    let msg = sandbox_net::state::ChatMessage {
                        id: 42,
                        sender_lookface: 10_421_003,
                        channel: 2001,
                        color: 0xffff00,
                        sender: "Visitor".into(),
                        recipient: sample.character.name.clone(),
                        text: "Hello from another map!".into(),
                    };
                    sample.messages = vec![msg.clone()];
                    sample.whispers = vec![sandbox_net::state::WhisperThread {
                        peer: "Visitor".into(),
                        lookface: msg.sender_lookface,
                        messages: vec![msg],
                        unread: 1,
                    }];
                    self.update(sample.clone());
                    if self
                        .art
                        .get("CSSashGloom")
                        .and_then(|v| v.first())
                        .map(|i| i.dimensions())
                        != Some((32, 32))
                    {
                        return Err("Unread glow exceeds portrait bounds".into());
                    }
                    self.render(character)
                        .0
                        .save(directory.join("synthetic-chat-unread.png"))?;
                    let peer = |view: &View| {
                        view.communication_controls()
                            .into_iter()
                            .find(|b| matches!(b.action, Control::Peer(_)))
                            .map(|b| b.action)
                    };
                    let button = peer(self).ok_or("Missing cross-map avatar")?;
                    if !matches!(self.communication_action(button),Command::MarkWhisperRead(name) if name=="Visitor")
                    {
                        return Err("Private chat did not open".into());
                    }
                    let viewport = [self.width as f32, self.height as f32];
                    self.press([220., 18.], viewport);
                    self.pointer([310., 110.], viewport);
                    self.release_at(false);
                    if !self
                        .communication_controls()
                        .iter()
                        .any(|b| b.action == Control::Window && b.rect[..2] == [190., 92.])
                    {
                        return Err("Private chat drag mismatch".into());
                    }
                    self.communication_action(Control::Minimize);
                    if peer(self) != Some(button) || self.open_whisper_peer().is_some() {
                        return Err("Minimize lost private chat shortcut".into());
                    }
                    self.communication_action(button);
                    self.communication_action(Control::End);
                    self.update(sample.clone());
                    if peer(self).is_some() {
                        return Err("Dismissed avatar reappeared".into());
                    }
                    sample.whispers[0].messages[0].id += 1;
                    sample.social.whisper_profiles.insert(
                        "visitor".into(),
                        sandbox_net::friends::WhisperProfile {
                            identity: 1234567,
                            level: 130,
                            battle_power: 282,
                            guild: "NewGuild".into(),
                            secondary: String::new(),
                            spouse: "Partner".into(),
                            rank: 12,
                            gender: 1,
                        },
                    );
                    self.update(sample);
                    self.communication_action(peer(self).ok_or("Missing returning avatar")?);
                    if self.peer_spouse() != Some("Partner") {
                        return Err("Whisper spouse mismatch".into());
                    }
                    self.render(character)
                        .0
                        .save(directory.join("synthetic-chat-profile.png"))?;
                    self.communication_action(Control::Help(50));
                    self.render(character)
                        .0
                        .save(directory.join("synthetic-help-whisper.png"))?;
                    self.communication_action(Control::HelpClose);
                    if !matches!(self.communication_action(Control::Details),Command::InspectPeer(1234567,name) if name=="Visitor")
                    {
                        return Err("Whisper inspection mismatch".into());
                    }
                    self.communication_action(peer(self).unwrap());

                    self.cursor = cursor;
                    self.hover = None;
                    self.social_ui.comm.faces = Some(0);
                }
                self.social_ui.blacklist_open = i == 5;
                if i == 5 {
                    self.social_ui.blacklist_input = "test1".into();
                }
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("synthetic-chat-{label}.png")))?;
            }
            self.panel = Some(Panel::Trade);
            self.panel_help();
            self.render(character)
                .0
                .save(directory.join("synthetic-help-trade.png"))?;
            self.scroll_help(3);
            if self
                .social_ui
                .comm
                .help
                .as_ref()
                .is_none_or(|p| p.scroll == 0)
            {
                return Err("Trade help failed to scroll".into());
            }
            self.panel = None;
            self.social_ui = Default::default();
            self.social_ui.channels_open = true;
            self.social_ui.chat_input = "chat input box".into();
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-channels.png"))?;
            self.social_ui.channels_open = false;
            self.social_ui.chat_channel = 2500;
            self.social_ui.confirming_broadcast = true;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-confirm.png"))?;
            self.social_ui = Default::default();
            self.social_ui.chat_recipient = "Visitor".into();
            self.social_ui.saved_names.push("Visitor".into());
            self.handle_social_action(Action::SaveRecipient);
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-delete.png"))?;
            self.handle_social_escape();
            self.social_ui = Default::default();
            self.handle_social_action(Action::Faces);
            for id in 0..62 {
                if self.art.get(&format!("ICON{id}")).is_none_or(Vec::is_empty) {
                    return Err(format!("Missing chat face {id}").into());
                }
            }
            for id in [0, 11, 31, 61] {
                self.handle_social_action(Action::Face(id));
            }
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-faces.png"))?;
            self.speech_image(&self.social_ui.chat_input)
                .save(directory.join("synthetic-speech-faces.png"))?;
            let rtl = "مرحبا بالعالم 123 Hello كيف حالك؟";
            self.social_ui.face_page = None;
            self.social_ui.chat_input = rtl.into();
            self.social_ui.chat_recipient = "أحمد".into();
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-rtl.png"))?;
            self.speech_image(rtl)
                .save(directory.join("synthetic-speech-rtl.png"))?;
            self.social_ui = Default::default();
            if let Some(s) = &mut self.status {
                s.system_notices=["Team mode: attack monsters and other players. You and your teammates are protected.","PK mode: you can attack anyone."].into_iter().enumerate().map(|(i,text)|sandbox_net::state::SystemNotice{id:i as u64,created:std::time::Instant::now(),text:text.into(),personal:true,color:0xff0000,flash_until:None}).collect();
            }
            self.pk_menu_open = true;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-pk-menu.png"))?;
            self.pk_menu_open = false;
            self.revision = self.revision.wrapping_add(1);
            if let Some(maximum) = self
                .experience
                .maximum(fixture.character.level)
                .filter(|m| *m > 0)
            {
                let mut exp = fixture.clone();
                exp.attributes.insert(5, maximum / 2);
                self.status = Some(exp);
                self.hover = None;
                self.exp_visible = true;
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join("synthetic-experience-half.png"))?;
                self.exp_visible = false;
            }
            for (name, xp, stamina) in [
                ("synthetic-xp-stamina-half", 50, 50),
                ("synthetic-xp-stamina-full", 100, 100),
                ("synthetic-blessed-stamina", 75, 150),
            ] {
                let mut sample = fixture.clone();
                sample.attributes.extend([(28, xp), (9, stamina)]);
                self.status = Some(sample);
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("{name}.png")))?;
            }
            for (name, mana, max_mana, action) in [
                ("synthetic-mana-tooltip", 25, 100, Action::Mana),
                ("synthetic-no-mana-tooltip", 0, 0, Action::Health),
            ] {
                let mut fixture = fixture.clone();
                fixture
                    .attributes
                    .extend([(0, 50), (1, 100), (2, mana), (3, max_mana)]);
                self.status = Some(fixture);
                self.hover = Some(action);
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("{name}.png")))?;
            }
        }
        self.status = status;
        self.hover = hover;
        self.panel = original;
        self.inventory = inventory;
        self.battle_power = battle_power;
        self.details = details;
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }

    fn check_war_scores(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self.status.clone().ok_or("Missing HUD snapshot")?;
        let mut ranked = original.clone();
        ranked.social.score_rows = (1..=5)
            .map(|rank| format!("Rank {rank}: LabGuild{rank} ({})", 8400 / rank))
            .collect();
        let region = |image: &RgbaImage| {
            image::imageops::crop_imm(image, image.width() - 300, 22, 300, 85).to_image()
        };
        let before = region(self.render(character).0);
        self.update(ranked);
        let image = self.render(character).0;
        let scores = region(image);
        for row in 0..5 {
            if !scores.enumerate_pixels().any(|(x, y, p)| {
                y / 17 == row
                    && p != before.get_pixel(x, y)
                    && p[0] > 180
                    && p[1] > 180
                    && p[2] < 80
            }) {
                return Err(format!("Missing Guild War score row {}", row + 1).into());
            }
        }
        image.save(directory.join("synthetic-guild-war-scores.png"))?;
        self.update(original);
        if region(self.render(character).0) != before {
            return Err("Guild War scores remained on the HUD after removal".into());
        }
        Ok(())
    }
}
