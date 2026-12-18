use super::*;
impl Worker {
    pub(super) fn send(&self, mut bytes: Vec<u8>) -> Result<()> {
        let local_identity = if packet::word(&bytes, 2)? == 1101 {
            self.movement
                .lock()
                .map_err(|_| "Movement lock failed")?
                .snapshot
                .map(|m| m.identity)
        } else {
            None
        };
        let sent_chat = if packet::word(&bytes, 2)? == 1004 {
            Some(crate::creation::Talk::decode(&bytes)?).filter(|t| {
                t.channel == 2104
                    || matches!(t.channel, 2000 | 2001 | 2003 | 2004 | 2009 | 2014)
                        && !t.message.starts_with('/')
            })
        } else {
            None
        };
        let presentation = crate::combat::Event::sent(&bytes, local_identity)?;
        let mut output = self.output.borrow_mut();
        let output = output.as_mut().ok_or("Game writer is not ready")?;
        bytes.extend_from_slice(b"TQClient");
        output.cipher.encrypt(&mut bytes);
        output.stream.write_all(&bytes)?;
        if let Some(chat) = sent_chat {
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .sent_chat(chat)?;
        }
        if let Some(event) = presentation {
            if matches!(event, crate::combat::Event::CastStarted { .. })
                && let Ok(mut movement) = self.movement.lock()
            {
                movement.casting.sent(Instant::now());
                movement.clear_social();
            }
            self.entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .combat(event);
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
        let hero = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?
            .snapshot
            .map(|s| [s.location.x, s.location.y]);
        let Some(hero) = hero else {
            return Ok(());
        };
        let viewing = {
            let state = self
                .state
                .lock()
                .map_err(|_| "Character state lock failed")?;
            (state.booth.open && !state.booth.own_booth).then_some(state.booth.booth_id)
        };
        let contact = self
            .dialog
            .lock()
            .map_err(|_| "Dialog lock failed")?
            .view
            .npc;
        let (gone, lost_contact) = {
            let mut entities = self
                .entities
                .lock()
                .map_err(|_| "Entity state lock failed")?;
            entities.set_local_position(hero);
            entities.prune_out_of_range(hero);
            (
                viewing.filter(|id| !entities.visible_booth(*id)),
                contact != 0 && !entities.contains_npc(contact),
            )
        };
        if lost_contact {
            self.dialog
                .lock()
                .map_err(|_| "Dialog lock failed")?
                .forget_npc(contact);
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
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
            Err("Connection cancelled".into())
        } else {
            Ok(())
        }
    }
    pub(super) fn connect(&self, address: SocketAddr) -> Result<TcpStream> {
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
    pub(super) fn read(
        &self,
        stream: &mut TcpStream,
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
    pub(super) fn game_packet(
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
}
