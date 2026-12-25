use super::*;
impl Worker {
    pub(super) fn run(&self, mut login: Login) -> Result<()> {
        super::lock(&self.telemetry, "Telemetry")?.reset();
        self.phase(Phase::ConnectingAccount)?;
        let account_stream = self.connect(&login.target)?;
        self.phase(Phase::Authenticating)?;
        let account_deadline = Instant::now() + Duration::from_secs(15);
        let (identity, token, game_endpoint) = match &login.profile {
            Profile::Legacy => {
                let seed = crypto::Blowfish::standard();
                let mut account = account_stream;
                let mut auth_tx = AccountCipher::new(false);
                auth_tx.inverse(&mut login.packet);
                account.write_all(&login.packet)?;
                crate::crypto::wipe_bytes(&mut login.packet);
                let mut auth_rx = AccountCipher::new(false);
                let mut redirect = None;
                // The local compatibility bridge may supply the native calendar before
                // its redirect. Keep one continuous receive cipher and bound the prelude.
                for _ in 0..4 {
                    let packet =
                        self.account_packet(&mut account, &mut auth_rx, account_deadline)?;
                    if packet::word(&packet, 2)? == 1033 {
                        super::lock(&self.telemetry, "Telemetry")?.time(&packet, Instant::now())?;
                    } else {
                        redirect = Some(packet);
                        break;
                    }
                }
                let redirect = redirect.ok_or("Excessive account calendar prelude")?;
                packet::sized(&redirect, 1055, 28)?;
                let identity = packet::dword(&redirect, 4)?;
                let token = packet::dword(&redirect, 8)?;
                if identity == 0 {
                    return Err(crate::NetError::Rejected { code: token });
                }
                let ip = std::str::from_utf8(packet::fixed(&redirect, 12)?)?.parse::<IpAddr>()?;
                let game_address = match &login.game_override {
                    Some(endpoint) => endpoint.clone(),
                    None => Endpoint::from(redirect_address(ip)?),
                };
                let mut ack = [0; 28];
                ack[..2].copy_from_slice(&28_u16.to_le_bytes());
                ack[2..4].copy_from_slice(&1052_u16.to_le_bytes());
                ack[4..8].copy_from_slice(&identity.to_le_bytes());
                ack[12..19].copy_from_slice(b"res.dat");
                auth_tx.inverse(&mut ack);
                // Some account replacements close immediately after their redirect.
                // Preserve the native acknowledgement attempt without discarding an
                // already accepted redirect just because that account socket is gone.
                let _ = account.write_all(&ack);
                let _ = account.shutdown(Shutdown::Both);

                self.phase(Phase::ConnectingGame)?;
                let mut game = self.connect(&game_address)?;
                self.phase(Phase::KeyExchange)?;
                let mut bootstrap = crypto::bootstrap(&seed)?;
                let deadline = Instant::now() + Duration::from_secs(15);
                let mut first = [0; 15];
                self.read(&mut game, &mut first, deadline)?;
                bootstrap.decrypt(&mut first);
                let declared = packet::dword(&first, 11)? as usize;
                if !(12..=1024).contains(&declared) || declared + 11 < 15 {
                    return Err("Invalid game exchange size".into());
                }
                let mut hello = vec![0; declared + 11];
                hello[..15].copy_from_slice(&first);
                self.read(&mut game, &mut hello[15..], deadline)?;
                bootstrap.decrypt(&mut hello[15..]);
                let greeting = packet::greeting(&hello)?;
                let (public, key) = exchange(&greeting)?;
                let mut prefix = [0; 7];
                random(&mut prefix)?;
                let mut junk = [0; 12];
                random(&mut junk)?;
                let mut reply = packet::reply(prefix, &junk, public.as_bytes())?;
                crypto::bootstrap(&seed)?.encrypt(&mut reply);
                // Flush the bootstrap reply before using either negotiated direction.
                game.write_all(&reply)?;
                let rx = Cfb {
                    cipher: seed.clone().keyed(&key)?,
                    iv: greeting.server_iv,
                    index: 0,
                };
                let mut tx = Cfb {
                    cipher: seed.keyed(&key)?,
                    iv: greeting.client_iv,
                    index: 0,
                };
                drop(key);
                let mut admission = vec![0; 28];
                admission[..2].copy_from_slice(&28_u16.to_le_bytes());
                admission[2..4].copy_from_slice(&1052_u16.to_le_bytes());
                admission[4..8].copy_from_slice(&identity.to_le_bytes());
                admission[8..12].copy_from_slice(&token.to_le_bytes());
                admission[12..14].copy_from_slice(&123_u16.to_le_bytes());
                admission[14..16].copy_from_slice(b"EN");
                admission.extend_from_slice(b"TQClient");
                tx.encrypt(&mut admission);
                game.write_all(&admission)?;
                game.set_read_timeout(Some(Duration::from_millis(10)))?;
                let started = Instant::now();
                self.output.replace(Some(Output {
                    transport: GameTransport::Legacy {
                        stream: game,
                        rx: Box::new(rx),
                        tx: Box::new(tx),
                    },
                    started,
                }));
                (identity, token, game_address)
            }
            Profile::Modern(tls) => {
                let tls_config = crate::tls::client_config(tls)?;
                let mut account = self.connect_modern(
                    account_stream,
                    &login.target,
                    tls_config.clone(),
                    tls.websocket,
                    account_deadline,
                )?;
                account.write_all(&login.packet)?;
                account.flush()?;
                crate::crypto::wipe_bytes(&mut login.packet);
                let mut redirect = None;
                for _ in 0..4 {
                    let packet = self.plain_packet(&mut account, account_deadline)?;
                    if packet::word(&packet, 2)? == 1033 {
                        super::lock(&self.telemetry, "Telemetry")?.time(&packet, Instant::now())?;
                    } else {
                        redirect = Some(packet);
                        break;
                    }
                }
                let redirect = redirect.ok_or("Excessive account calendar prelude")?;
                packet::sized(&redirect, 1055, 28)?;
                let identity = packet::dword(&redirect, 4)?;
                let token = packet::dword(&redirect, 8)?;
                if identity == 0 {
                    return Err(crate::NetError::Rejected { code: token });
                }
                let game_endpoint = match &login.game_override {
                    Some(endpoint) => endpoint.clone(),
                    None => redirect_endpoint(packet::fixed(&redirect, 12)?)?,
                };
                let mut ack = [0; 28];
                ack[..2].copy_from_slice(&28_u16.to_le_bytes());
                ack[2..4].copy_from_slice(&1052_u16.to_le_bytes());
                ack[4..8].copy_from_slice(&identity.to_le_bytes());
                ack[12..19].copy_from_slice(b"res.dat");
                let _ = account.write_all(&ack).and_then(|()| account.flush());
                let _ = account.tcp().shutdown(Shutdown::Both);

                self.phase(Phase::ConnectingGame)?;
                let game_tcp = self.connect(&game_endpoint)?;
                self.phase(Phase::KeyExchange)?;
                let game_deadline = Instant::now() + Duration::from_secs(15);
                let mut game = self.connect_modern(
                    game_tcp,
                    &game_endpoint,
                    tls_config,
                    tls.websocket,
                    game_deadline,
                )?;
                let mut admission = [0_u8; 28];
                admission[..2].copy_from_slice(&28_u16.to_le_bytes());
                admission[2..4].copy_from_slice(&1052_u16.to_le_bytes());
                admission[4..8].copy_from_slice(&identity.to_le_bytes());
                admission[8..12].copy_from_slice(&token.to_le_bytes());
                admission[12..14].copy_from_slice(&123_u16.to_le_bytes());
                admission[14..16].copy_from_slice(b"EN");
                game.write_all(&admission)?;
                game.flush()?;
                game.tcp()
                    .set_read_timeout(Some(Duration::from_millis(10)))?;
                let started = Instant::now();
                self.output.replace(Some(Output {
                    transport: GameTransport::Modern(Box::new(game)),
                    started,
                }));
                (identity, token, game_endpoint)
            }
        };
        let _ = token;
        let _ = game_endpoint;
        {
            let mut creation = login
                .creation
                .take()
                .ok_or("Missing creation credentials")?;
            creation.identity = identity;
            *super::lock(&self.creation, "Creation state")? = creation;
        }
        self.phase(Phase::WaitingForCharacter)?;
        let started = self
            .output
            .borrow()
            .as_ref()
            .map_or_else(Instant::now, |o| o.started);
        let mut entry = None;
        let mut character_info: Option<packet::UserInfo> = None;
        let mut items = std::collections::BTreeMap::new();
        let mut creation_started: Option<Instant> = None;
        let initialization_deadline = started + Duration::from_secs(30);
        let mut creation_request_started: Option<Instant> = None;
        loop {
            // Irrelevant packets must not extend the initialization deadline.
            let pending_creation = super::lock(&self.creation, "Creation state")?.pending;
            let first_admission = entry.is_none()
                && !pending_creation
                && creation_started.is_none()
                && login.retry_allowed();
            let deadline = if first_admission {
                started + Duration::from_secs(8)
            } else if pending_creation {
                *creation_request_started.get_or_insert_with(Instant::now) + Duration::from_secs(15)
            } else if let Some(started) = creation_started {
                started + Duration::from_secs(900)
            } else if entry.as_ref().is_some_and(|e: &Entry| e.expected == 130) {
                Instant::now() + Duration::from_secs(60)
            } else {
                initialization_deadline
            };
            let packet = match self.game_packet(deadline) {
                Ok(packet) => packet,
                Err(error) if first_admission && error.is_retryable_io() => {
                    self.active()?;
                    self.output.borrow_mut().take();
                    if let Ok(mut sock) = self.socket.lock()
                        && let Some(stream) = sock.take()
                    {
                        let _ = stream.shutdown(Shutdown::Both);
                    }
                    let next = {
                        let mut credentials = super::lock(&self.creation, "Creation state")?;
                        let next = login.fresh_admission(&credentials, false);
                        credentials.clear();
                        next
                    };
                    crate::trace::line(format_args!(
                        "Game admission interrupted before character, retrying once"
                    ));
                    for _ in 0..10 {
                        self.active()?;
                        thread::sleep(Duration::from_millis(100));
                    }
                    return self.run(next);
                }
                Err(error) => return Err(error),
            };
            if packet::word(&packet, 2)? == 1004 && entry.is_none() {
                let talk = crate::creation::Talk::decode_with(&packet, self.encoding)?;
                if talk.system() && [2100, 2101].contains(&talk.channel) {
                    let mut creation = super::lock(&self.creation, "Creation state")?;
                    if talk.channel == 2101
                        && talk.message == "NEW_ROLE"
                        && !creation.ready
                        && !creation.pending
                    {
                        if login.after_creation {
                            return Err("Server accepted creation but did not return the character on fresh admission".into());
                        }
                        creation.ready = true;
                        creation_started = Some(Instant::now());
                        self.sender
                            .try_send(Event::CreationRequired)
                            .map_err(|_| "Session event queue unavailable")?;
                    } else if talk.channel == 2100 && creation.pending {
                        creation.pending = false;
                        creation_request_started = None;
                        if talk.message == "ANSWER_OK" {
                            let next = login.fresh_admission(&creation, true);
                            creation.clear();
                            drop(creation);
                            self.sender
                                .try_send(Event::CreationAccepted)
                                .map_err(|_| "Session event queue unavailable")?;
                            self.output.borrow_mut().take();
                            if let Ok(mut sock) = self.socket.lock()
                                && let Some(stream) = sock.take()
                            {
                                let _ = stream.shutdown(Shutdown::Both);
                            }
                            return self.run(next);
                        } else {
                            self.sender
                                .try_send(Event::CreationRejected(talk.message))
                                .map_err(|_| "Session event queue unavailable")?;
                        }
                    } else if talk.message != "NEW_ROLE" && talk.message != "ANSWER_OK" {
                        return Err(format!("Game admission rejected: {}", talk.message).into());
                    }
                }
            } else if packet::word(&packet, 2)? == 1033 {
                super::lock(&self.telemetry, "Telemetry")?.time(&packet, Instant::now())?;
            } else if packet::word(&packet, 2)? == 1012 {
                if let Some(character) = &character_info {
                    let name_bytes: std::borrow::Cow<'_, [u8]> = match self.encoding {
                        TextEncoding::Gbk => encoding_rs::GBK.encode(&character.name).0,
                        TextEncoding::Utf8 => std::borrow::Cow::Borrowed(character.name.as_bytes()),
                    };
                    let mut junk = [0_u8; 16];
                    random(&mut junk)?;
                    let client_ms = self.timestamp().wrapping_add(1000).max(1);
                    let reply = crate::telemetry::tick_reply(
                        &packet,
                        character.identity,
                        &name_bytes,
                        client_ms,
                        junk,
                    )?;
                    self.send(reply)?;
                }
            } else if matches!(packet::word(&packet, 2)?, 1111 | 2050 | 2051) {
                super::lock(&self.state, "Character state")?.communication(&packet)?;
            } else if packet::word(&packet, 2)? == 1004 {
                let mut talk = crate::creation::Talk::decode_with(&packet, self.encoding)?;
                talk.message = talk.message.replace('~', " ");
                if talk.channel == 2104 {
                    let mut state = super::lock(&self.state, "Character state")?;
                    if !state.local_hawk(&talk) && !state.blocked_hawk(&talk.sender) {
                        drop(state);
                        super::lock(&self.entities, "Entity")?.hawk(&talk.sender, talk.message);
                    }
                } else {
                    super::lock(&self.state, "Character state")?
                        .received_chat(talk, packet::word(&packet, 10)?)?;
                }
            } else if packet::word(&packet, 2)? == 1006 {
                super::lock(&self.creation, "Creation state")?.clear();
                creation_started = None;
                if entry.is_some() {
                    return Err("Duplicate initial character data".into());
                }
                let character = packet::user_info_with(&packet, self.encoding)?;
                super::lock(&self.state, "Character state")?.initialize(character.clone())?;
                let identity = character.identity;
                super::lock(&self.entities, "Entity state")?.set_local_identity(identity);
                character_info = Some(character.clone());
                self.phase(Phase::CharacterReceived)?;
                self.sender
                    .try_send(Event::Character(character))
                    .map_err(|_| "Session event queue unavailable")?;
                let state = Entry::new(identity)?;
                self.send(state.request(started).encode())?;
                entry = Some(state);
                self.phase(Phase::WaitingForWorld)?;
            } else if packet::word(&packet, 2)? == 1010 {
                if entry.as_ref().is_some_and(|e| {
                    e.expected == 130
                        && e.location.is_some_and(|l| l.map == 700)
                        && packet::Action::lottery_notice(&packet, e.identity)
                }) {
                    continue;
                }
                let action = packet::Action::decode(&packet)?;
                if matches!(action.subtype, 101 | 106) {
                    if let Some(loc) = entry.as_ref().and_then(|e| e.location) {
                        super::lock(&self.state, "Character state")?.team_location(loc.map, action);
                    }
                    continue;
                }
                if matches!(action.subtype, 111 | 113 | 132) {
                    self.booth_update(action)?;
                }
                if matches!(action.subtype, 109 | 110) {
                    super::lock(&self.state, "Character")?.forget(action);
                }
                if let Some(entry) = &mut entry
                    && entry.expected == 130
                    && (action.subtype == 86 && action.identity == entry.identity
                        || action.subtype == 74)
                {
                    if action.data == 0 || action.facing > 7 {
                        return Err("Invalid server map transfer".into());
                    }
                    let location = packet::WorldLocation {
                        map: action.data,
                        x: action.x,
                        y: action.y,
                        facing: action.facing,
                    };
                    entry.location = Some(location);
                    // The pause below normally ends in `world_ready`; the
                    // deadline resumes the worker if the host never calls it.
                    self.portal_deadline
                        .replace(Some(Instant::now() + TRANSFER_PAUSE_LIMIT));
                    {
                        let mut movement = super::lock(&self.movement, "Movement state")?;
                        self.paused.store(true, Ordering::Relaxed);
                        movement.transfer(location);
                    }
                    super::lock(&self.intent, "Movement intent")?.take();
                    super::lock(&self.commands, "Command queue")?.clear();
                    *super::lock(&self.chase, "Chase")? = None;
                    *super::lock(&self.grid, "Walk grid")? = None;
                    super::lock(&self.dialog, "Dialog state")?.clear();
                    {
                        let mut state = super::lock(&self.state, "Character state")?;
                        state.clear_team_locations();
                        state.clear_scores();
                        state.clear_proposal();
                        state.storage_clear();
                        state.training = Default::default();
                    }
                    super::lock(&self.entities, "Entity state")?.clear();
                    let snapshot = super::lock(&self.state, "Character state")?
                        .snapshot()
                        .ok_or("Missing character state")?;
                    self.sender
                        .try_send(Event::World(packet::World {
                            character: snapshot.character,
                            location,
                            items: snapshot.items,
                        }))
                        .map_err(|_| "Session event queue unavailable")?;
                    continue;
                }
                super::lock(&self.entities, "Entity state")?.action(action);
                let acknowledgement = super::lock(&self.movement, "Movement state")?
                    .receive(action, self.timestamp())?;
                if action.subtype == 108 && acknowledgement.is_some() {
                    cancel_attacks(&self.repeat, &self.commands);
                }
                if let Some(packet) = acknowledgement {
                    self.send(packet)?;
                }
                if action.subtype == 96
                    && action.data <= 3
                    && let Ok(mut state) = self.state.lock()
                    && state
                        .snapshot()
                        .is_some_and(|s| s.character.identity == action.identity)
                {
                    state.set_pk_mode(action.data as u8);
                }
                if action.subtype == 132 {
                    crate::trace::line(format_args!("1010/132 despawn id={}", action.identity));
                    super::lock(&self.state, "Character state")?.dismiss_proposer(action.identity);
                    super::lock(&self.entities, "Entity state")?.remove(action.identity);
                    super::lock(&self.dialog, "Dialog")?.forget_npc(action.identity);
                }
                if action.subtype == 126 && action.data == 44 {
                    self.training_preview()?;
                }
                let open_dialog = match (action.subtype, action.data) {
                    (116, 1067) => Some(crate::state::OpenDialog::Propose),
                    (116, 1091) => Some(crate::state::OpenDialog::Enchant),
                    (126, 2) => Some(crate::state::OpenDialog::Fuse),
                    (126, 1) => Some(crate::state::OpenDialog::Compose),
                    _ => None,
                };
                if let Some(dialog) = open_dialog {
                    super::lock(&self.dialog, "Dialog state")?.clear();
                    super::lock(&self.state, "Character state")?.set_open_dialog(dialog);
                }
                self.prune_out_of_range()?;
                if let Some(entry) = &mut entry
                    && entry.accept(action)?
                {
                    self.send(entry.request(started).encode())?;
                    if entry.expected == 130 {
                        super::lock(&self.movement, "Movement state")?
                            .activate(entry.identity, entry.location.ok_or("Missing server map")?);
                        self.phase(Phase::WorldReceived)?;
                        self.sender
                            .try_send(Event::World(packet::World {
                                character: character_info
                                    .clone()
                                    .ok_or("Missing character data")?,
                                location: entry.location.ok_or("Missing server map")?,
                                items: super::lock(&self.state, "Character state")?
                                    .snapshot()
                                    .ok_or("Missing character state")?
                                    .items,
                            }))
                            .map_err(|_| "Session event queue unavailable")?;
                    }
                }
            } else {
                let map = entry.as_ref().and_then(|e| e.location).map_or(0, |l| l.map);
                self.receive_world_packet(&packet, &mut character_info, &mut items, map)?;
            }
        }
    }
}
