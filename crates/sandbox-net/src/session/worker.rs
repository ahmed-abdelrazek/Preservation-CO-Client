use super::*;
impl Worker {
    pub(super) fn send(&self, mut bytes: Vec<u8>) -> Result<()> {
        let local_identity = if packet::word(&bytes, 2)? == 1101 {
            super::lock(&self.movement, "Movement")?
                .snapshot
                .map(|m| m.identity)
        } else {
            None
        };
        let sent_chat = if packet::word(&bytes, 2)? == 1004 {
            Some(crate::creation::Talk::decode_with(&bytes, self.encoding)?).filter(|t| {
                t.channel == 2104
                    || matches!(t.channel, 2000 | 2001 | 2003 | 2004 | 2009 | 2014)
                        && !t.message.starts_with('/')
            })
        } else {
            None
        };
        let presentation = crate::combat::Event::sent(&bytes, local_identity)?;
        {
            let mut output = self.output.borrow_mut();
            let output = output.as_mut().ok_or("Game writer is not ready")?;
            match &mut output.transport {
                GameTransport::Legacy { stream, tx, .. } => {
                    bytes.extend_from_slice(b"TQClient");
                    tx.encrypt(&mut bytes);
                    stream.write_all(&bytes)?;
                }
                GameTransport::Modern(tls) => {
                    tls.write_all(&bytes)?;
                    tls.flush()?;
                }
            }
        }
        if let Some(chat) = sent_chat {
            super::lock(&self.state, "Character state")?.sent_chat(chat)?;
        }
        if let Some(event) = presentation {
            if matches!(event, crate::combat::Event::AttackStarted(_)) {
                super::lock(&self.movement, "Movement")?.attack_sent();
            }
            if matches!(event, crate::combat::Event::CastStarted { .. })
                && let Ok(mut movement) = self.movement.lock()
            {
                let now = Instant::now();
                let cast = movement.casting.sent(now);
                movement.clear_social();
                drop(movement);
                if let Some(cast) = cast.filter(|c| c.requirements.transformation) {
                    super::lock(&self.state, "Character state")?.sent_form_cast =
                        Some((cast.skill, cast.level, now));
                }
            }
            super::lock(&self.entities, "Entity state")?.combat(event);
        }
        Ok(())
    }
    pub(super) fn timestamp(&self) -> u32 {
        self.output
            .borrow()
            .as_ref()
            .map_or(0, |output| output.started.elapsed().as_millis() as u32)
    }
    pub(super) fn prune_out_of_range(&self) -> Result<()> {
        let hero = super::lock(&self.movement, "Movement state")?
            .snapshot
            .map(|s| [s.location.x, s.location.y]);
        let Some(hero) = hero else {
            return Ok(());
        };
        let viewing = {
            let state = super::lock(&self.state, "Character state")?;
            (state.booth.open && !state.booth.own_booth).then_some(state.booth.booth_id)
        };
        let contact = super::lock(&self.dialog, "Dialog")?.view.npc;
        let (gone, lost_contact) = {
            let mut entities = super::lock(&self.entities, "Entity state")?;
            entities.set_local_position(hero);
            entities.prune_out_of_range(hero);
            (
                viewing.filter(|id| !entities.visible_booth(*id)),
                contact != 0 && !entities.contains_npc(contact),
            )
        };
        if lost_contact {
            super::lock(&self.dialog, "Dialog")?.forget_npc(contact);
        }
        let mut state = super::lock(&self.state, "Character state")?;
        if gone == Some(state.booth.booth_id) && !state.booth.own_booth {
            state.set_booth(0, false, String::new());
        }
        state.prune_ground_out_of_range(hero);
        Ok(())
    }
    pub(super) fn phase(&self, phase: Phase) -> Result<()> {
        self.sender
            .try_send(Event::Phase(phase))
            .map_err(|_| "Session event queue unavailable".into())
    }
    pub(super) fn active(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            Err(crate::NetError::Cancelled)
        } else {
            Ok(())
        }
    }
    pub(super) fn connect_modern(
        &self,
        stream: TcpStream,
        endpoint: &Endpoint,
        config: std::sync::Arc<rustls::ClientConfig>,
        websocket: bool,
        deadline: Instant,
    ) -> Result<ModernStream> {
        let tls =
            crate::tls::connect_tls(stream, &endpoint.host, config, deadline, || self.active())?;
        if websocket {
            let mut nonce = [0_u8; 16];
            random(&mut nonce)?;
            let ws = crate::websocket::WsStream::connect(
                tls,
                &endpoint.host,
                endpoint.port,
                endpoint.ws_path(),
                nonce,
                deadline,
                || self.active(),
            )?;
            Ok(ModernStream::WebSocket(ws))
        } else {
            Ok(ModernStream::RawTls(tls))
        }
    }
    pub(super) fn connect(&self, endpoint: &Endpoint) -> Result<TcpStream> {
        self.active()?;
        let addrs: Vec<SocketAddr> = (endpoint.host.as_str(), endpoint.port)
            .to_socket_addrs()?
            .collect();
        if addrs.is_empty() {
            return Err("Could not resolve server address".into());
        }
        let mut last_error = None;
        let mut connected = None;
        for addr in addrs {
            self.active()?;
            match TcpStream::connect_timeout(&addr, Duration::from_secs(5)) {
                Ok(stream) => {
                    connected = Some(stream);
                    break;
                }
                Err(error) => last_error = Some(error),
            }
        }
        let stream = match connected {
            Some(stream) => stream,
            None => {
                return Err(last_error
                    .expect("at least one connect attempt failed")
                    .into());
            }
        };
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_millis(100)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        stream.set_nodelay(true)?;
        let mut owned = super::lock(&self.socket, "Session socket")?;
        *owned = Some(stream.try_clone()?);
        drop(owned);
        self.active()?;
        Ok(stream)
    }
    pub(super) fn read(
        &self,
        stream: &mut impl Read,
        bytes: &mut [u8],
        deadline: Instant,
    ) -> Result<()> {
        let mut offset = 0;
        while offset < bytes.len() {
            self.active()?;
            self.pump_movement()?;
            if Instant::now() >= deadline {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "Server response timed out",
                )
                .into());
            }
            match stream.read(&mut bytes[offset..]) {
                Ok(0) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "Server closed the connection",
                    )
                    .into());
                }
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
    pub(super) fn account_packet(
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
    pub(super) fn plain_packet(
        &self,
        stream: &mut impl Read,
        deadline: Instant,
    ) -> Result<Vec<u8>> {
        let mut head = [0; 4];
        self.read(stream, &mut head, deadline)?;
        let size = usize::from(packet::word(&head, 0)?);
        if !(4..=1024).contains(&size) {
            return Err("Invalid bounded packet size".into());
        }
        let mut result = vec![0; size];
        result[..4].copy_from_slice(&head);
        self.read(stream, &mut result[4..], deadline)?;
        Ok(result)
    }
    fn read_game_exact(&self, bytes: &mut [u8], deadline: Instant) -> Result<()> {
        let mut offset = 0;
        while offset < bytes.len() {
            self.active()?;
            self.pump_movement()?;
            if Instant::now() >= deadline {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "Server response timed out",
                )
                .into());
            }
            let read_result = {
                let mut output = self.output.borrow_mut();
                let output = output.as_mut().ok_or("Game reader is not ready")?;
                match &mut output.transport {
                    GameTransport::Legacy { stream, .. } => stream.read(&mut bytes[offset..]),
                    GameTransport::Modern(tls) => tls.read(&mut bytes[offset..]),
                }
            };
            match read_result {
                Ok(0) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "Server closed the connection",
                    )
                    .into());
                }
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
    pub(super) fn game_packet(&self, deadline: Instant) -> Result<Vec<u8>> {
        let is_modern = {
            let output = self.output.borrow();
            let output = output.as_ref().ok_or("Game reader is not ready")?;
            matches!(output.transport, GameTransport::Modern(_))
        };
        if is_modern {
            let mut head = [0; 4];
            self.read_game_exact(&mut head, deadline)?;
            let size = usize::from(packet::word(&head, 0)?);
            if !(4..=1024).contains(&size) {
                return Err("Invalid game packet size".into());
            }
            let mut result = vec![0; size];
            result[..4].copy_from_slice(&head);
            self.read_game_exact(&mut result[4..], deadline)?;
            self.packets.fetch_add(1, Ordering::Relaxed);
            return Ok(result);
        }
        let mut head = [0; 4];
        self.read_game_exact(&mut head, deadline)?;
        {
            let mut output = self.output.borrow_mut();
            let output = output.as_mut().ok_or("Game reader is not ready")?;
            if let GameTransport::Legacy { rx, .. } = &mut output.transport {
                rx.decrypt(&mut head);
            }
        }
        let size = usize::from(packet::word(&head, 0)?);
        if !(4..=1024).contains(&size) {
            return Err("Invalid game packet size".into());
        }
        let mut result = vec![0; size + 8];
        result[..4].copy_from_slice(&head);
        self.read_game_exact(&mut result[4..], deadline)?;
        {
            let mut output = self.output.borrow_mut();
            let output = output.as_mut().ok_or("Game reader is not ready")?;
            if let GameTransport::Legacy { rx, .. } = &mut output.transport {
                rx.decrypt(&mut result[4..]);
            }
        }
        packet::frame(&result, b"TQServer")?.ok_or("Incomplete game frame")?;
        result.truncate(size);
        self.packets.fetch_add(1, Ordering::Relaxed);
        Ok(result)
    }
}
