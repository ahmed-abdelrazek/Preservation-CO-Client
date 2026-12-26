use super::*;
impl Session {
    pub fn start(login: Login) -> Result<Self> {
        let encoding = login.profile.text_encoding();
        let telemetry = Arc::new(Mutex::new(crate::telemetry::Telemetry::default()));
        let creation = Arc::new(Mutex::new(crate::creation::Credentials::default()));
        let mut initial_state = crate::state::State::default();
        initial_state.encoding = encoding;
        let state = Arc::new(Mutex::new(initial_state));
        let (sender, events) = mpsc::sync_channel(EVENT_QUEUE);
        let cancelled = Arc::new(AtomicBool::new(false));
        let socket = Arc::new(Mutex::new(None));
        let packets = Arc::new(AtomicU64::new(0));
        let entities = Arc::new(Mutex::new(crate::entities::Entities::default()));
        let movement = Arc::new(Mutex::new(crate::movement::Movement::default()));
        let intent = Arc::new(Mutex::new(None));
        let dialog = Arc::new(Mutex::new(crate::dialog::Conversation::default()));
        let commands = Arc::new(Mutex::new(std::collections::VecDeque::new()));
        let paused = Arc::new(AtomicBool::new(false));
        let portals = Arc::new(Mutex::new(crate::portals::Portals::default()));
        let repeat = Arc::new(Mutex::new(None));
        let chase = Arc::new(Mutex::new(None));
        let grid: WalkGrid = Arc::new(Mutex::new(None));
        let worker = Worker {
            encoding,
            chase: chase.clone(),
            grid: grid.clone(),
            repeat: repeat.clone(),
            telemetry: telemetry.clone(),
            state: state.clone(),
            creation: creation.clone(),
            sender,
            cancelled: cancelled.clone(),
            socket: socket.clone(),
            packets: packets.clone(),
            entities: entities.clone(),
            movement: movement.clone(),
            intent: intent.clone(),
            dialog: dialog.clone(),
            commands: commands.clone(),
            paused: paused.clone(),
            portals: portals.clone(),
            output: RefCell::new(None),
            portal_deadline: RefCell::new(None),
        };
        thread::Builder::new()
            .name("game-session".into())
            .spawn(move || {
                if let Err(error) = worker.run(login)
                    && !worker.cancelled.load(Ordering::Relaxed)
                {
                    deliver_final(&worker.sender, Event::Failed(error.to_string()));
                }
                worker.cancelled.store(true, Ordering::Relaxed);
                if let Ok(mut socket) = worker.socket.lock()
                    && let Some(socket) = socket.take()
                {
                    let _ = socket.shutdown(Shutdown::Both);
                }
                worker.output.borrow_mut().take();
                if let Ok(mut creation) = worker.creation.lock() {
                    creation.clear();
                }
            })?;
        Ok(Self {
            encoding,
            repeat,
            telemetry,
            state,
            creation,
            events,
            cancelled,
            socket,
            packets,
            entities,
            movement,
            intent,
            dialog,
            commands,
            paused,
            portals,
            chase,
            grid,
        })
    }
    pub fn create_character(&self, name: &str, body: u16, profession: u16) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let mut commands = super::lock(&self.commands, "Command queue")?;
        if commands.len() >= 16 {
            return Err("Command queue is full".into());
        }
        let bytes = super::lock(&self.creation, "Creation state")?.request_with(
            name,
            body,
            profession,
            self.encoding,
        )?;
        commands.push_back(bytes.into());
        Ok(())
    }
    pub fn status(&self, revision: Option<u64>) -> Option<crate::state::Snapshot> {
        self.state.lock().ok()?.snapshot_since(revision)
    }
    pub fn telemetry(&self) -> crate::telemetry::Snapshot {
        self.telemetry
            .lock()
            .map(|t| t.snapshot())
            .unwrap_or_default()
    }
    pub(super) fn transaction(&self, bytes: Vec<u8>) -> Result<()> {
        self.transactions(vec![bytes])
    }
    pub(super) fn transactions(&self, packets: Vec<Vec<u8>>) -> Result<()> {
        self.cancel_attack();
        if self.paused.load(Ordering::Relaxed) {
            return Err("Wait for an active world connection".into());
        }
        self.queue_batch(packets)
    }
    pub fn allocate(&self, revision: u64, points: [u8; 4]) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed)
            || self.paused.load(Ordering::Relaxed)
            || self.movement().is_none()
        {
            return Err("An active world connection is required".into());
        }
        let snapshot = self.status(None).ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err(crate::NetError::InputBusy("Character changed; try again"));
        }
        let fixed_cap = if snapshot.character.profession == 135 {
            110
        } else {
            120
        };
        if snapshot.character.level <= fixed_cap
            && snapshot.attributes.get(&23).copied().unwrap_or(0) == 0
        {
            return Err(
                format!("First-life attributes are fixed through level {fixed_cap}").into(),
            );
        }
        self.queue(crate::items::allocate(
            points,
            snapshot.attributes.get(&11).copied().unwrap_or(0),
        )?)
    }
    pub(super) fn local_dead_or_ghost(&self) -> (bool, bool) {
        self.state
            .lock()
            .ok()
            .and_then(|s| s.snapshot())
            .map_or((false, false), |s| {
                let flags = s.attributes.get(&26).copied().unwrap_or(0);
                let ghost = s.is_ghost();
                (flags & 0x20 != 0 || ghost, ghost)
            })
    }
    pub(super) fn require_alive(&self) -> Result<()> {
        let (dead, _) = self.local_dead_or_ghost();
        if dead {
            return Err("Cannot perform that action while dead.".into());
        }
        Ok(())
    }
    pub fn received_packets(&self) -> u64 {
        self.packets.load(Ordering::Relaxed)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if let Ok(mut creation) = self.creation.lock() {
            creation.clear();
        }
        self.cancelled.store(true, Ordering::Relaxed);
        if let Ok(mut socket) = self.socket.lock()
            && let Some(socket) = socket.take()
        {
            let _ = socket.shutdown(Shutdown::Both);
        }
    }
}
