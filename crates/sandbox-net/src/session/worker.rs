use super::*;
impl Worker {
    /// Advances the chase intent: re-plan between completed steps while
    /// approaching, then stop, face and attack once adjacent.
    fn pump_chase(&self) -> Result<()> {
        use crate::chase::{Decision, Me, Target, decide};
        let Some(chase) = self.chase.lock().map_err(|_| "Chase lock failed")?.clone() else {
            return Ok(());
        };
        if self.paused.load(Ordering::Relaxed) {
            return Ok(());
        }
        let movement = self
            .movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .snapshot;
        let status = self
            .state
            .lock()
            .map_err(|_| "Character lock failed")?
            .snapshot();
        let (Some(movement), Some(status)) = (movement, status) else {
            return Ok(());
        };
        let now = Instant::now();
        let (target, attacking) = {
            let entities = self.entities.lock().map_err(|_| "Entity lock failed")?;
            let target = entities.actor(chase.target).map(|actor| Target {
                position: actor.position,
                alive: actor.motion != crate::actors::Motion::Dead
                    && !actor.is_ghost()
                    && actor.spawn.flags & 0x20 == 0
                    && actor
                        .attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(actor.spawn.health))
                        > 0,
            });
            (target, entities.attack_active(now))
        };
        let me = Me {
            map: movement.location.map,
            epoch: movement.epoch,
            position: movement.destination(),
            facing: movement.location.facing,
            stepping: movement.step.is_some(),
            attacking,
            alive: status
                .attributes
                .get(&0)
                .copied()
                .unwrap_or(u64::from(status.character.health))
                > 0,
        };
        let grid = self
            .grid
            .lock()
            .map_err(|_| "Walk grid lock failed")?
            .as_ref()
            .filter(|(map, _)| *map == me.map)
            .map(|(_, grid)| grid.clone());
        let repeating_active = self
            .repeat
            .lock()
            .map_err(|_| "Attack lock failed")?
            .is_some();
        // A repeating chase whose attacks were cancelled (server correction,
        // target gone) is over rather than silently idle.
        let decision = if chase.engaged && chase.repeating && !repeating_active {
            Decision::Cancel
        } else {
            decide(&chase, now, &me, target.as_ref(), grid.as_deref())
        };
        if decision == Decision::Wait {
            return Ok(());
        }
        // Apply under the chase lock: a movement plan submitted meanwhile has
        // already dropped the intent, and must not be overwritten by ours.
        let mut slot = self.chase.lock().map_err(|_| "Chase lock failed")?;
        if slot.as_ref() != Some(&chase) {
            return Ok(());
        }
        match &decision {
            Decision::Wait => {}
            Decision::Cancel => cancel_attacks(&self.repeat, &self.commands),
            Decision::Stop => {
                *self.intent.lock().map_err(|_| "Intent lock failed")? =
                    Some(crate::movement::Plan::Stop { epoch: me.epoch });
            }
            Decision::Engage { facing } => {
                let flags = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .status_flags();
                let request = if status
                    .items
                    .iter()
                    .any(|i| i.slot == 4 && i.kind / 1000 == 500)
                {
                    crate::combat::shoot
                } else {
                    crate::combat::attack
                };
                let Ok(bytes) = request(movement.identity, chase.target, me.position) else {
                    // An unbuildable request must not take the session down.
                    *slot = None;
                    return Ok(());
                };
                {
                    let mut queue = self
                        .commands
                        .lock()
                        .map_err(|_| "Command queue lock failed")?;
                    if queue.len() >= 16 {
                        return Ok(());
                    }
                    queue.push_back(bytes);
                }
                self.entities
                    .lock()
                    .map_err(|_| "Entity lock failed")?
                    .set_attack_duration(chase.attack_clip);
                *self.intent.lock().map_err(|_| "Intent lock failed")? = Some(match facing {
                    Some(facing) => crate::movement::Plan::Face {
                        epoch: me.epoch,
                        facing: *facing,
                    },
                    None => crate::movement::Plan::Stop { epoch: me.epoch },
                });
                if chase.repeating {
                    *self.repeat.lock().map_err(|_| "Attack lock failed")? =
                        Some(crate::combat::Repeat {
                            target: chase.target,
                            epoch: me.epoch,
                            map: me.map,
                            interval: chase.attack_clip,
                            next: now + crate::combat::attack_duration(chase.attack_clip, flags),
                        });
                }
            }
            Decision::Disengage => cancel_attacks(&self.repeat, &self.commands),
            Decision::Approach { goal, cells } => {
                if chase.goal != Some(*goal) {
                    cancel_attacks(&self.repeat, &self.commands);
                    *self.intent.lock().map_err(|_| "Intent lock failed")? =
                        Some(crate::movement::Plan::Route {
                            epoch: chase.epoch,
                            from: me.position,
                            cells: cells.clone(),
                            running: chase.running,
                            durations: chase.durations,
                        });
                }
            }
        }
        *slot = chase.after(&decision, now);
        Ok(())
    }
    fn pump_attack(&self) -> Result<()> {
        let requested = self
            .repeat
            .lock()
            .map_err(|_| "Attack lock failed")?
            .clone();
        let Some(attack) = requested.as_ref() else {
            return Ok(());
        };
        let movement = self
            .movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .snapshot;
        let status = self
            .state
            .lock()
            .map_err(|_| "Character lock failed")?
            .snapshot();
        let entities = self.entities.lock().map_err(|_| "Entity lock failed")?;
        let target = entities.actor(attack.target);
        let valid = movement
            .zip(status.as_ref())
            .zip(target)
            .filter(|((m, s), target)| {
                !self.paused.load(Ordering::Relaxed)
                    && m.epoch == attack.epoch
                    && m.location.map == attack.map
                    && s.attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(s.character.health))
                        > 0
                    && target.motion != crate::actors::Motion::Dead
                    && !target.is_ghost()
                    && target.spawn.flags & 0x20 == 0
                    && target
                        .attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(target.spawn.health))
                        > 0
            });
        let mut repeat = self.repeat.lock().map_err(|_| "Attack lock failed")?;
        if *repeat != requested {
            return Ok(());
        }
        let Some(((movement, status), target)) = valid else {
            *repeat = None;
            return Ok(());
        };
        if movement.step.is_some()
            || movement
                .location
                .x
                .abs_diff(target.position[0])
                .max(movement.location.y.abs_diff(target.position[1]))
                > 1
        {
            return Ok(());
        }
        drop(entities);
        if !repeat
            .as_mut()
            .expect("unchanged repeat intent")
            .due(Instant::now())
        {
            return Ok(());
        }
        let flags = status.attributes.get(&26).copied().unwrap_or(0);
        let repeat_state = repeat.as_mut().expect("unchanged repeat intent");
        repeat_state.next =
            Instant::now() + crate::combat::attack_duration(repeat_state.interval, flags);
        let request = if status
            .items
            .iter()
            .any(|i| i.slot == 4 && i.kind / 1000 == 500)
        {
            crate::combat::shoot
        } else {
            crate::combat::attack
        };
        let mut bytes = request(movement.identity, attack.target, movement.destination())?;
        crate::combat::stamp_request(&mut bytes, self.timestamp())?;
        drop(repeat);
        self.send(bytes)
    }
    fn send(&self, mut bytes: Vec<u8>) -> Result<()> {
        let local_identity = if packet::word(&bytes, 2)? == 1101 {
            self.movement
                .lock()
                .map_err(|_| "Movement lock failed")?
                .snapshot
                .map(|m| m.identity)
        } else {
            None
        };
        let presentation = crate::combat::Event::sent(&bytes, local_identity)?;
        let mut output = self.output.borrow_mut();
        let output = output.as_mut().ok_or("Game writer is not ready")?;
        bytes.extend_from_slice(b"TQClient");
        output.cipher.encrypt(&mut bytes);
        output.stream.write_all(&bytes)?;
        if let Some(event) = presentation {
            self.entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .combat(event);
        }
        Ok(())
    }
    fn timestamp(&self) -> u32 {
        self.output
            .borrow()
            .as_ref()
            .map_or(0, |output| output.started.elapsed().as_millis() as u32)
    }
    fn pump_movement(&self) -> Result<()> {
        if self.output.borrow().is_none() {
            return Ok(());
        }
        let flags = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .status_flags();
        self.movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .set_status_flags(flags);
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .set_local_flags(flags);
        let xp_clear = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .expire_xp(Instant::now());
        if let Some(mut action) = xp_clear {
            action.timestamp = self.timestamp();
            self.send(action.encode())?;
        }
        for _ in 0..16 {
            let bytes = self
                .commands
                .lock()
                .map_err(|_| "Command queue lock failed")?
                .pop_front();
            let Some(mut bytes) = bytes else {
                break;
            };
            if packet::word(&bytes, 2)? == 1022 {
                crate::combat::stamp_request(&mut bytes, self.timestamp())?;
            }
            if packet::word(&bytes, 2)? == 1010 && packet::word(&bytes, 22)? == 85 {
                bytes[4..8].copy_from_slice(&self.timestamp().to_le_bytes());
                self.paused.store(true, Ordering::Relaxed);
                self.portal_deadline
                    .replace(Some(Instant::now() + Duration::from_secs(8)));
            }
            self.send(bytes)?;
        }
        if self
            .portal_deadline
            .borrow()
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.portal_deadline.take();
            self.paused.store(false, Ordering::Relaxed);
        }
        let packet = {
            let mut state = self
                .movement
                .lock()
                .map_err(|_| "Movement state lock failed")?;
            let mut intent = self
                .intent
                .lock()
                .map_err(|_| "Movement intent lock failed")?;
            let defer = matches!(
                intent.as_ref(),
                Some(crate::movement::Plan::Route { .. } | crate::movement::Plan::Jump { .. })
            ) && self
                .entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .attack_active(Instant::now());
            let plan = if defer { None } else { intent.take() };
            drop(intent);
            if let Some(plan) = plan {
                state.plan(plan)?;
            }
            if self.paused.load(Ordering::Relaxed) {
                None
            } else {
                let entrance = state
                    .snapshot
                    .and_then(|snapshot| self.portals.lock().ok()?.poll(snapshot, Instant::now()));
                if let Some(entrance) = entrance {
                    let snapshot = state.snapshot.ok_or("Missing portal position")?;
                    state.plan(crate::movement::Plan::Stop {
                        epoch: snapshot.epoch,
                    })?;
                    self.paused.store(true, Ordering::Relaxed);
                    self.portal_deadline
                        .replace(Some(Instant::now() + Duration::from_secs(8)));
                    Some(
                        packet::Action {
                            timestamp: self.timestamp(),
                            identity: snapshot.identity,
                            data: u32::from(entrance[0]) | (u32::from(entrance[1]) << 16),
                            x: snapshot.location.x,
                            y: snapshot.location.y,
                            facing: snapshot.location.facing,
                            subtype: 85,
                        }
                        .encode(),
                    )
                } else {
                    state.advance(Instant::now(), self.timestamp())?
                }
            }
        };
        if let Some(packet) = packet {
            self.send(packet)?;
        }
        self.prune_out_of_range()?;
        self.pump_chase()?;
        self.pump_attack()?;
        let active = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?
            .snapshot
            .is_some();
        if active {
            let ping = self
                .telemetry
                .lock()
                .map_err(|_| "Telemetry lock failed")?
                .poll_ping(Instant::now(), self.timestamp());
            if let Some(ping) = ping {
                self.send(ping)?;
            }
        }
        Ok(())
    }
    fn prune_out_of_range(&self) -> Result<()> {
        let hero = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?
            .snapshot
            .map(|s| [s.location.x, s.location.y]);
        let Some(hero) = hero else {
            return Ok(());
        };
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .prune_out_of_range(hero);
        self.state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .prune_ground_out_of_range(hero);
        Ok(())
    }
    fn phase(&self, phase: Phase) -> Result<()> {
        self.sender
            .try_send(Event::Phase(phase))
            .map_err(|_| "Session event queue unavailable".into())
    }
    fn active(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            Err("Connection cancelled".into())
        } else {
            Ok(())
        }
    }
    fn connect(&self, address: SocketAddr) -> Result<TcpStream> {
        self.active()?;
        let stream = TcpStream::connect_timeout(&address, Duration::from_secs(5))?;
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_millis(100)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        stream.set_nodelay(true)?;
        let mut owned = self
            .socket
            .lock()
            .map_err(|_| "Session socket lock failed")?;
        *owned = Some(stream.try_clone()?);
        drop(owned);
        self.active()?;
        Ok(stream)
    }
    fn read(&self, stream: &mut TcpStream, bytes: &mut [u8], deadline: Instant) -> Result<()> {
        let mut offset = 0;
        while offset < bytes.len() {
            self.active()?;
            self.pump_movement()?;
            if Instant::now() >= deadline {
                return Err("Server response timed out".into());
            }
            match stream.read(&mut bytes[offset..]) {
                Ok(0) => return Err("Server closed the connection".into()),
                Ok(count) => offset += count,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock
                            | std::io::ErrorKind::TimedOut
                            | std::io::ErrorKind::Interrupted
                    ) => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }
    fn account_packet(
        &self,
        stream: &mut TcpStream,
        cipher: &mut AccountCipher,
        deadline: Instant,
    ) -> Result<Vec<u8>> {
        let mut head = [0; 4];
        self.read(stream, &mut head, deadline)?;
        cipher.inverse(&mut head);
        let size = usize::from(packet::word(&head, 0)?);
        if !(4..=1024).contains(&size) {
            return Err("Invalid account packet size".into());
        }
        let mut result = vec![0; size];
        result[..4].copy_from_slice(&head);
        self.read(stream, &mut result[4..], deadline)?;
        cipher.inverse(&mut result[4..]);
        Ok(result)
    }
    fn game_packet(
        &self,
        stream: &mut TcpStream,
        cipher: &mut Cfb,
        deadline: Instant,
    ) -> Result<Vec<u8>> {
        let mut head = [0; 4];
        self.read(stream, &mut head, deadline)?;
        cipher.decrypt(&mut head);
        let size = usize::from(packet::word(&head, 0)?);
        if !(4..=1024).contains(&size) {
            return Err("Invalid game packet size".into());
        }
        let mut result = vec![0; size + 8];
        result[..4].copy_from_slice(&head);
        self.read(stream, &mut result[4..], deadline)?;
        cipher.decrypt(&mut result[4..]);
        packet::frame(&result, b"TQServer")?.ok_or("Incomplete game frame")?;
        result.truncate(size);
        self.packets.fetch_add(1, Ordering::Relaxed);
        Ok(result)
    }
    pub(super) fn run(&self, reference: PathBuf, mut login: Login) -> Result<()> {
        // Read-only native mathematical constants, never execute the reference.
        if std::fs::metadata(&reference)?.len() > 64 * 1024 * 1024 {
            return Err("Cipher reference is too large".into());
        }
        let seed = crypto::native_seed(&std::fs::read(&reference)?)?;
        self.telemetry
            .lock()
            .map_err(|_| "Telemetry lock failed")?
            .reset();
        self.phase(Phase::ConnectingAccount)?;
        let mut account = self.connect(login.target)?;
        self.phase(Phase::Authenticating)?;
        let mut auth_tx = AccountCipher::new(false);
        auth_tx.inverse(&mut login.packet);
        account.write_all(&login.packet)?;
        login.packet.fill(0);
        let mut auth_rx = AccountCipher::new(false);
        let account_deadline = Instant::now() + Duration::from_secs(15);
        let mut redirect = None;
        // The local compatibility bridge may supply the native calendar before
        // its redirect. Keep one continuous receive cipher and bound the prelude.
        for _ in 0..4 {
            let packet = self.account_packet(&mut account, &mut auth_rx, account_deadline)?;
            if packet::word(&packet, 2)? == 1033 {
                self.telemetry
                    .lock()
                    .map_err(|_| "Telemetry lock failed")?
                    .time(&packet, Instant::now())?;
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
            return Err(format!("Login rejected by the account server (code {token})").into());
        }
        let mut creation = login
            .creation
            .take()
            .ok_or("Missing creation credentials")?;
        creation.identity = identity;
        *self
            .creation
            .lock()
            .map_err(|_| "Creation state lock failed")? = creation;
        let ip = std::str::from_utf8(packet::fixed(&redirect, 12)?)?.parse::<IpAddr>()?;
        let game_address = match login.game_override {
            Some(address) => address,
            None => redirect_address(ip)?,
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
        let mut game = self.connect(game_address)?;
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
        let mut rx = Cfb {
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
        self.phase(Phase::WaitingForCharacter)?;
        let started = Instant::now();
        self.output.replace(Some(Output {
            stream: game.try_clone()?,
            cipher: tx,
            started,
        }));
        game.set_read_timeout(Some(Duration::from_millis(10)))?;
        let mut entry = None;
        let mut character_info: Option<packet::UserInfo> = None;
        let mut items = std::collections::BTreeMap::new();
        let mut creation_started: Option<Instant> = None;
        let initialization_deadline = started + Duration::from_secs(30);
        let mut creation_request_started: Option<Instant> = None;
        loop {
            // Irrelevant packets must not extend the initialization deadline.
            let pending_creation = self
                .creation
                .lock()
                .map_err(|_| "Creation state lock failed")?
                .pending;
            let deadline = if pending_creation {
                *creation_request_started.get_or_insert_with(Instant::now) + Duration::from_secs(15)
            } else if let Some(started) = creation_started {
                started + Duration::from_secs(900)
            } else if entry.as_ref().is_some_and(|e: &Entry| e.expected == 130) {
                Instant::now() + Duration::from_secs(60)
            } else {
                initialization_deadline
            };
            let packet = self.game_packet(&mut game, &mut rx, deadline)?;
            if packet::word(&packet, 2)? == 1004 && entry.is_none() {
                let talk = crate::creation::Talk::decode(&packet)?;
                if talk.system() && [2100, 2101].contains(&talk.channel) {
                    let mut creation = self
                        .creation
                        .lock()
                        .map_err(|_| "Creation state lock failed")?;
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
                            let next = login.after_registration(&creation);
                            creation.clear();
                            drop(creation);
                            self.sender
                                .try_send(Event::CreationAccepted)
                                .map_err(|_| "Session event queue unavailable")?;
                            self.output.borrow_mut().take();
                            let _ = game.shutdown(Shutdown::Both);
                            drop(game);
                            return self.run(reference, next);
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
                self.telemetry
                    .lock()
                    .map_err(|_| "Telemetry lock failed")?
                    .time(&packet, Instant::now())?;
            } else if packet::word(&packet, 2)? == 1012 {
                if let Some(character) = &character_info {
                    let (name_gbk, _, _) = encoding_rs::GBK.encode(&character.name);
                    let mut junk = [0_u8; 16];
                    random(&mut junk)?;
                    let client_ms = self.timestamp().wrapping_add(1000).max(1);
                    let reply = crate::telemetry::tick_reply(
                        &packet,
                        character.identity,
                        &name_gbk,
                        client_ms,
                        junk,
                    )?;
                    self.send(reply)?;
                }
            } else if packet::word(&packet, 2)? == 1004 {
                let mut talk = crate::creation::Talk::decode(&packet)?;
                talk.message = talk.message.replace('~', " ");
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .talk(talk)?;
            } else if packet::word(&packet, 2)? == 1006 {
                self.creation
                    .lock()
                    .map_err(|_| "Creation state lock failed")?
                    .clear();
                creation_started = None;
                if entry.is_some() {
                    return Err("Duplicate initial character data".into());
                }
                let character = packet::user_info(&packet)?;
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .initialize(character.clone())?;
                let identity = character.identity;
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .set_local_identity(identity);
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
                let action = packet::Action::decode(&packet)?;
                if matches!(action.subtype, 109 | 110) {
                    self.state
                        .lock()
                        .map_err(|_| "Character lock failed")?
                        .forget(action);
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
                        let mut movement = self
                            .movement
                            .lock()
                            .map_err(|_| "Movement state lock failed")?;
                        self.paused.store(true, Ordering::Relaxed);
                        movement.transfer(location);
                    }
                    self.intent
                        .lock()
                        .map_err(|_| "Movement intent lock failed")?
                        .take();
                    self.commands
                        .lock()
                        .map_err(|_| "Command queue lock failed")?
                        .clear();
                    *self.chase.lock().map_err(|_| "Chase lock failed")? = None;
                    *self.grid.lock().map_err(|_| "Walk grid lock failed")? = None;
                    self.dialog
                        .lock()
                        .map_err(|_| "Dialog state lock failed")?
                        .clear();
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .storage_clear();
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .clear();
                    let snapshot = self
                        .state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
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
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .action(action);
                let acknowledgement = self
                    .movement
                    .lock()
                    .map_err(|_| "Movement state lock failed")?
                    .receive(action, self.timestamp())?;
                if action.subtype == 108 && acknowledgement.is_some() {
                    cancel_attacks(&self.repeat, &self.commands);
                }
                if let Some(packet) = acknowledgement {
                    self.send(packet)?;
                }
                if action.subtype == 132 {
                    crate::trace::line(format_args!("1010/132 despawn id={}", action.identity));
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .remove(action.identity);
                }
                self.prune_out_of_range()?;
                if let Some(entry) = &mut entry
                    && entry.accept(action)?
                {
                    self.send(entry.request(started).encode())?;
                    if entry.expected == 130 {
                        self.movement
                            .lock()
                            .map_err(|_| "Movement state lock failed")?
                            .activate(entry.identity, entry.location.ok_or("Missing server map")?);
                        self.phase(Phase::WorldReceived)?;
                        self.sender
                            .try_send(Event::World(packet::World {
                                character: character_info
                                    .clone()
                                    .ok_or("Missing character data")?,
                                location: entry.location.ok_or("Missing server map")?,
                                items: self
                                    .state
                                    .lock()
                                    .map_err(|_| "Character state lock failed")?
                                    .snapshot()
                                    .ok_or("Missing character state")?
                                    .items,
                            }))
                            .map_err(|_| "Session event queue unavailable")?;
                    }
                }
            } else if packet::word(&packet, 2)? == 1015 && packet.get(8) == Some(&10) {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .combat(crate::combat::Event::RoleEffect(
                        crate::combat::RoleEffect::decode(&packet)?,
                    ));
            } else if packet::word(&packet, 2)? == 1022 {
                let interaction = crate::combat::Interaction::decode(&packet)?;
                if interaction.kind == 14 {
                    crate::trace::line(format_args!(
                        "1022 die actor={} target={}",
                        interaction.actor, interaction.target
                    ));
                }
                if interaction.kind == 14
                    && self
                        .movement
                        .lock()
                        .map_err(|_| "Movement lock failed")?
                        .snapshot
                        .is_some_and(|s| s.identity == interaction.target)
                {
                    cancel_attacks(&self.repeat, &self.commands);
                }
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .combat(&interaction);
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .combat(crate::combat::Event::Interaction(interaction));
            } else if packet::word(&packet, 2)? == 1105 {
                let mut spell = crate::combat::SpellEffect::decode(&packet)?;
                spell.source_position = self
                    .movement
                    .lock()
                    .map_err(|_| "Movement lock failed")?
                    .snapshot
                    .filter(|m| m.identity == spell.actor)
                    .map(|m| m.destination());
                let mut entities = self
                    .entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?;
                if spell.source_position.is_none() {
                    spell.source_position = entities.actor(spell.actor).map(|a| a.position);
                }
                entities.combat(crate::combat::Event::Spell(spell));
            } else if packet::word(&packet, 2)? == 1025 {
                let proficiency = crate::combat::Proficiency::decode(&packet)?;
                crate::trace::line(format_args!(
                    "1025 proficiency id={} level={} exp={}",
                    proficiency.identity, proficiency.level, proficiency.experience
                ));
                self.state
                    .lock()
                    .map_err(|_| "Character lock failed")?
                    .proficiency(proficiency)?;
            } else if packet::word(&packet, 2)? == 1103 {
                let skill = crate::combat::Skill::decode(&packet)?;
                crate::trace::line(format_args!(
                    "1103 skill id={} level={} exp={}",
                    skill.identity, skill.level, skill.experience
                ));
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .skill(skill)?;
            } else if packet::word(&packet, 2)? == 1104 {
                let flush = crate::combat::FlushExp::decode(&packet)?;
                crate::trace::line(format_args!(
                    "1104 flush_exp action={} id={} exp={}",
                    flush.action, flush.identity, flush.experience
                ));
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .flush_exp(flush);
            } else if packet::word(&packet, 2)? == 1017 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .attributes(&packet)?;
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?;
                state.receive(&packet)?;
                let leveled = state.take_level_up();
                if leveled {
                    // Server-confirmed rise: the native client prints StrRes 100035 and runs
                    // the effect locally (0x4a8902); a full message list is not fatal.
                    let _ = state.message(crate::state::LEVEL_UP_MESSAGE.to_owned());
                }
                if let Some(snapshot) = state.snapshot() {
                    character_info = Some(snapshot.character);
                }
                drop(state);
                if leveled && let Some(identity) = character_info.as_ref().map(|c| c.identity) {
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .combat(crate::combat::Event::RoleEffect(
                            crate::combat::RoleEffect {
                                actor: identity,
                                command: 10,
                                names: vec![crate::state::LEVEL_UP_EFFECT.to_owned()],
                                raw: Vec::new(),
                            },
                        ));
                }
            } else if packet::word(&packet, 2)? == 2064 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .nobility(&packet)?;
            } else if packet::word(&packet, 2)? == 2032 {
                self.dialog
                    .lock()
                    .map_err(|_| "Dialog state lock failed")?
                    .receive(crate::dialog::Message::decode(&packet)?)?;
            } else if packet::word(&packet, 2)? == 1014 {
                let spawn = crate::actors::Spawn::decode(&packet)?;
                if character_info
                    .as_ref()
                    .is_none_or(|c| c.identity != spawn.identity)
                {
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .spawn(spawn)?;
                }
            } else if packet::word(&packet, 2)? == 1005 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .walk(&packet)?;
                self.prune_out_of_range()?;
            } else if packet::word(&packet, 2)? == 2030 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .upsert(packet::NpcInfo::decode(&packet)?)?;
            } else if packet::word(&packet, 2)? == 1106 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .guild(crate::guild::Guild::decode(&packet)?);
            } else if packet::word(&packet, 2)? == 1101 {
                let item = crate::ground::Item::decode(&packet)?;
                crate::trace::line(format_args!(
                    "1101 action={} id={} kind={} at {},{}",
                    item.action, item.identity, item.kind, item.x, item.y
                ));
                if item.action == 3 {
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .combat(crate::combat::Event::Pickup {
                            actor: item.identity,
                            position: [item.x, item.y],
                        });
                }
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .ground(item)?;
            } else if packet::word(&packet, 2)? == 1102 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .storage(&packet)?;
            } else if packet::word(&packet, 2)? == 1009 {
                let action = crate::items::Action::decode(&packet)?;
                if action.kind == 27 {
                    self.telemetry
                        .lock()
                        .map_err(|_| "Telemetry lock failed")?
                        .ping(action, Instant::now());
                } else {
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .item_action(action)?;
                }
            } else if packet::word(&packet, 2)? == 1008 {
                let item = packet::ItemInfo::decode(&packet)?;
                // Initial add/update records only. Observe-other-player records
                // must not become the local character's equipment.
                if [1, 3].contains(&item.mode) {
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .item(item.clone())?;
                    if item.identity == 0 || item.kind == 0 {
                        return Err("Invalid item identity/type".into());
                    }
                    if items.len() >= 512 && !items.contains_key(&item.identity) {
                        return Err("Initial inventory exceeds bounded capacity".into());
                    }
                    items.insert(item.identity, item);
                } else if item.mode == 4 {
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .inspected_item(item);
                }
            }
            // Other valid packet kinds are counted, never interpreted as a
            // fabricated successful world/creation transition.
        }
    }
}
