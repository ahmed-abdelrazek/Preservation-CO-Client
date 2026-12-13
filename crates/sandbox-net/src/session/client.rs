use super::*;
impl Session {
    pub fn start(reference: PathBuf, login: Login) -> Result<Self> {
        let telemetry = Arc::new(Mutex::new(crate::telemetry::Telemetry::default()));
        let creation = Arc::new(Mutex::new(crate::creation::Credentials::default()));
        let state = Arc::new(Mutex::new(crate::state::State::default()));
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
                if let Err(error) = worker.run(reference, login)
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
        let mut commands = self
            .commands
            .lock()
            .map_err(|_| "Command queue lock failed")?;
        if commands.len() >= 16 {
            return Err("Command queue is full".into());
        }
        let bytes = self
            .creation
            .lock()
            .map_err(|_| "Creation state lock failed")?
            .request(name, body, profession)?;
        commands.push_back(bytes);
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
    fn transaction(&self, bytes: Vec<u8>) -> Result<()> {
        self.cancel_attack();
        if self.cancelled.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed) {
            return Err("Wait for an active world connection".into());
        }
        self.queue(bytes)
    }
    pub fn allocate(&self, revision: u64, points: [u8; 4]) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed)
            || self.paused.load(Ordering::Relaxed)
            || self.movement().is_none()
        {
            return Err("An active world connection is required".into());
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Character changed; try again".into());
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
    pub fn shop_request(&self, revision: u64, npc: u32, item: u32, sell: bool) -> Result<()> {
        self.shop_quantity(revision, npc, item, sell, 1)
    }
    pub fn purchase(&self, revision: u64, npc: u32, item: u32, quantity: u32) -> Result<()> {
        self.shop_quantity(revision, npc, item, false, quantity)
    }
    fn shop_quantity(
        &self,
        revision: u64,
        npc: u32,
        item: u32,
        sell: bool,
        quantity: u32,
    ) -> Result<()> {
        if !(1..=40).contains(&quantity) {
            return Err("Invalid purchase quantity".into());
        }
        if npc == crate::items::MALL_ID && sell {
            return Err("The Shopping Mall does not buy items".into());
        }
        if npc != crate::items::MALL_ID {
            let movement = self.movement().ok_or("World is not ready")?;
            let entities = self.npcs(None).ok_or("NPC is unavailable")?;
            let target = entities
                .npcs
                .iter()
                .find(|n| n.identity == npc && n.kind == 1)
                .ok_or("Shop is no longer nearby")?;
            if movement.location.x.abs_diff(target.x) > 18
                || movement.location.y.abs_diff(target.y) > 18
            {
                return Err("Move closer to the shop".into());
            }
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Character changed; review the purchase or sale again".into());
        }
        if sell
            && !snapshot
                .items
                .iter()
                .any(|i| i.identity == item && i.slot == 0)
        {
            return Err("Sale item is no longer in inventory".into());
        }
        if !sell && snapshot.items.iter().filter(|i| i.slot == 0).count() + quantity as usize > 40 {
            return Err("Inventory is full".into());
        }
        if !sell {
            return self.transaction(crate::items::buy(npc, item, quantity)?);
        }
        self.transaction(
            crate::items::Action {
                identity: npc,
                parameter: item,
                kind: if sell { 2 } else { 1 },
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn repair_request(&self, revision: u64, npc: u32, identity: u32) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC is unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 1)
            .ok_or("Shop is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the shop".into());
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Inventory changed; select the item again".into());
        }
        let item = snapshot
            .items
            .iter()
            .find(|i| i.identity == identity)
            .ok_or("Item is no longer owned")?;
        let bytes = crate::items::repair(item)?;
        self.transaction(bytes)
    }
    pub fn warehouse_money(&self, npc: u32, amount: u32, withdraw: bool) -> Result<()> {
        if amount == 0 {
            return Err("Enter a positive silver amount".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 3)
            .ok_or("Warehouse is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the warehouse".into());
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character not ready")?;
        let warehouse = snapshot
            .warehouse
            .as_ref()
            .filter(|w| w.npc == npc && w.ready)
            .ok_or("Wait for warehouse contents")?;
        let available = if withdraw {
            u64::from(warehouse.balance.ok_or("Wait for warehouse savings")?)
        } else {
            snapshot.attributes.get(&4).copied().unwrap_or(0)
        };
        if u64::from(amount) > available {
            return Err("Not enough silver for this amount".into());
        }
        if !withdraw
            && warehouse
                .balance
                .is_none_or(|balance| balance.checked_add(amount).is_none())
            || withdraw
                && snapshot
                    .attributes
                    .get(&4)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(u64::from(amount))
                    > u32::MAX as u64
        {
            return Err("Silver balance would exceed its native limit".into());
        }
        self.transaction(
            crate::items::Action {
                identity: npc,
                parameter: amount,
                kind: if withdraw { 11 } else { 10 },
                timestamp: 0,
            }
            .encode(),
        )?;
        self.queue(
            crate::items::Action {
                identity: npc,
                parameter: 0,
                kind: 9,
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn warehouse_request(
        &self,
        npc: u32,
        action: u8,
        item: u32,
        revision: Option<u64>,
    ) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 3)
            .ok_or("Warehouse is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the warehouse".into());
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character not ready")?;
        if revision.is_some_and(|r| r != snapshot.revision) {
            return Err("Inventory changed; select the item again".into());
        }
        if action == 1
            && !snapshot
                .items
                .iter()
                .any(|i| i.identity == item && i.slot == 0)
        {
            return Err("Select an inventory item to store".into());
        }
        if action == 2 {
            if snapshot.items.iter().filter(|i| i.slot == 0).count() >= 40 {
                return Err("Inventory is full".into());
            }
            if !snapshot.warehouse.as_ref().is_some_and(|w| {
                w.npc == npc && w.ready && w.items.iter().any(|i| i.identity == item)
            }) {
                return Err("Stored item is no longer available".into());
            }
        }
        self.transaction(crate::warehouse::request(npc, action, item)?)?;
        if action == 0 {
            state.storage_begin(npc);
            self.queue(
                crate::items::Action {
                    identity: npc,
                    parameter: 0,
                    kind: 9,
                    timestamp: 0,
                }
                .encode(),
            )?;
        }
        Ok(())
    }
    pub fn pickup(&self, id: u32) -> Result<()> {
        let m = self.movement().ok_or("World is not ready")?;
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        if s.items.iter().filter(|i| i.slot == 0).count() >= 40 {
            return Err("Inventory is full".into());
        }
        let item = s
            .ground
            .iter()
            .find(|i| i.identity == id)
            .ok_or("Item is no longer on the ground")?;
        if m.step.is_some() || [m.location.x, m.location.y] != [item.x, item.y] {
            return Err("Walk onto the item to pick it up".into());
        }
        self.stop();
        self.transaction(item.pickup())
    }
    pub fn item_request(
        &self,
        revision: u64,
        identity: u32,
        kind: u16,
        parameter: u32,
    ) -> Result<()> {
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Inventory changed; select the item again".into());
        }
        let item = snapshot
            .items
            .iter()
            .find(|i| i.identity == identity)
            .ok_or("Item is no longer owned")?;
        match kind {
            4 if item.slot == 0 && parameter <= 9 => {}
            6 if item.slot != 0 && parameter == u32::from(item.slot) => {
                crate::items::check_unequip(item, &snapshot.items)?;
            }
            3 if item.slot == 0 => {
                let movement = self.movement().ok_or("World not ready")?;
                let x = (parameter >> 16) as u16;
                let y = parameter as u16;
                if x.abs_diff(movement.location.x) > 1 || y.abs_diff(movement.location.y) > 1 {
                    return Err("Drop location changed".into());
                }
            }
            _ => return Err("Invalid item operation for the current slot".into()),
        }
        self.transaction(
            crate::items::Action {
                identity,
                parameter,
                kind,
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn received_packets(&self) -> u64 {
        self.packets.load(Ordering::Relaxed)
    }
    pub fn attack(&self, target: u32) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        if self
            .entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .actor(target)
            .is_none()
        {
            return Err("Target is no longer visible".into());
        }
        let status = self.status(None).ok_or("Character is not ready")?;
        if status.attributes.get(&0).copied() == Some(0) {
            return Err("Cannot attack while dead".into());
        }
        let request = if status
            .items
            .iter()
            .any(|i| i.slot == 4 && i.kind / 1000 == 500)
        {
            crate::combat::shoot
        } else {
            crate::combat::attack
        };
        self.transaction(request(
            movement.identity,
            target,
            [movement.location.x, movement.location.y],
        )?)
    }
    pub fn inspect_equipment(&self, target: u32, name: String) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        if target == movement.identity || target == 0 {
            return Err("Invalid inspection target".into());
        }
        self.state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .begin_inspect_equipment(target, name);
        self.transaction(
            packet::Action {
                timestamp: 0,
                identity: target,
                data: 0,
                x: movement.location.x,
                y: movement.location.y,
                facing: 0,
                subtype: 117,
            }
            .encode(),
        )
    }
    pub fn clear_inspected_equipment(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.clear_inspected_equipment();
        }
    }
    pub fn push_system_notice(&self, text: String) -> Result<()> {
        self.state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .push_system_notice(text)
    }
    pub fn cancel_attack(&self) {
        cancel_attacks(&self.repeat, &self.commands);
    }
    /// Shares the current map's walkable cells so the worker can re-plan a
    /// chase between completed steps. Call once per map, with the portals.
    pub fn set_walk_grid(&self, map: u32, grid: crate::pathing::Grid) {
        if let Ok(mut slot) = self.grid.lock() {
            *slot = Some((map, Arc::new(grid)));
        }
    }
    /// Walk up to `target` and attack. The worker re-plans the approach between
    /// completed steps and issues the attack itself, so nothing here depends on
    /// frame pacing. Replaces any previous chase; cancelled by any new movement.
    pub fn chase(
        &self,
        target: u32,
        repeating: bool,
        running: bool,
        durations: [Duration; 4],
        attack_clip: Duration,
        reach: u16,
    ) -> Result<()> {
        if !(1..=crate::chase::MAXIMUM_REACH).contains(&reach) {
            return Err("Unsupported attack reach".into());
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        if !(Duration::from_millis(100)..=Duration::from_secs(5)).contains(&attack_clip)
            || !durations
                .iter()
                .all(|d| crate::movement::valid_duration(*d))
        {
            return Err("Unsupported chase timing".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        if !self
            .grid
            .lock()
            .map_err(|_| "Walk grid lock failed")?
            .as_ref()
            .is_some_and(|(map, _)| *map == movement.location.map)
        {
            return Err("Map pathing data is not ready yet".into());
        }
        let mut chase = crate::chase::Chase::new(
            target,
            movement.location.map,
            movement.epoch,
            attack_clip,
            Instant::now(),
        );
        chase.repeating = repeating;
        chase.running = running;
        chase.durations = durations;
        chase.reach = reach;
        *self.chase.lock().map_err(|_| "Chase lock failed")? = Some(chase);
        Ok(())
    }
    /// True while a chase (approaching or attacking) is still active.
    pub fn chasing(&self) -> bool {
        self.chase.lock().is_ok_and(|chase| chase.is_some())
    }
    /// Cancels the chase. An approach stops its future steps (the committed
    /// step finishes); an engaged chase cancels its attacks. Returns whether it
    /// was still approaching.
    pub fn cancel_chase(&self) -> bool {
        let approaching = self
            .chase
            .lock()
            .ok()
            .and_then(|mut chase| chase.take())
            .is_some_and(|chase| !chase.engaged);
        if approaching {
            self.stop();
        } else {
            self.cancel_attack();
        }
        approaching
    }
    /// Forgets the chase without touching movement or attacks.
    pub fn end_chase(&self) {
        if let Ok(mut chase) = self.chase.lock() {
            *chase = None;
        }
    }
    pub fn set_attack_clip(&self, duration: Duration) -> Result<()> {
        if duration < Duration::from_millis(100) || duration > Duration::from_secs(5) {
            return Err("Unsupported attack clip duration".into());
        }
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .set_attack_duration(duration);
        Ok(())
    }
    pub fn attack_busy(&self) -> bool {
        self.entities
            .lock()
            .is_ok_and(|e| e.attack_active(Instant::now()))
    }
    pub fn repeat_attack(&self, target: u32, interval: Duration) -> Result<()> {
        if interval < Duration::from_millis(100) || interval > Duration::from_secs(5) {
            return Err("Unsupported attack animation interval".into());
        }
        self.attack(target)?;
        let movement = self.movement().ok_or("World is not ready")?;
        let flags = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .status_flags();
        *self.repeat.lock().map_err(|_| "Attack lock failed")? = Some(crate::combat::Repeat {
            target,
            epoch: movement.epoch,
            map: movement.location.map,
            interval,
            next: Instant::now() + crate::combat::attack_duration(interval, flags),
        });
        Ok(())
    }
    pub fn cast(&self, skill: u16, target: u32, position: [u16; 2]) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        let status = self.status(None).ok_or("Character is not ready")?;
        let learned = status
            .skills
            .iter()
            .find(|s| s.identity == skill)
            .ok_or("Skill is not learned")?;
        crate::combat::validate_equipment(skill, &status.items)?;
        if status.attributes.get(&0).copied() == Some(0) {
            return Err("Cannot cast while dead".into());
        }
        // Conquer.exe 0x4c4c9e explicitly centers Hercules on the caster.
        let position = if skill == 1115 && target != 0 {
            [movement.location.x, movement.location.y]
        } else {
            position
        };
        self.transaction(crate::combat::cast(
            movement.identity,
            target,
            position,
            skill,
            learned.level,
        )?)
    }
    pub fn npcs(&self, revision: Option<u64>) -> Option<crate::entities::Snapshot> {
        self.entities.lock().ok()?.snapshot(revision)
    }
    pub fn movement(&self) -> Option<crate::movement::Snapshot> {
        self.movement.lock().ok()?.snapshot
    }
    pub fn plan(&self, plan: crate::movement::Plan) -> Result<bool> {
        self.end_chase();
        self.cancel_attack();
        plan.validate()?;
        if self.paused.load(Ordering::Relaxed)
            && !matches!(plan, crate::movement::Plan::Stop { .. })
        {
            return Ok(false);
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let state = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?;
        if !state
            .snapshot
            .is_some_and(|snapshot| plan.matches(snapshot))
        {
            return Ok(false);
        }
        *self
            .intent
            .lock()
            .map_err(|_| "Movement intent lock failed")? = Some(plan);
        Ok(true)
    }
    pub fn dialog(&self) -> crate::dialog::Snapshot {
        self.dialog
            .lock()
            .map(|d| d.view.clone())
            .unwrap_or_default()
    }
    fn queue(&self, bytes: Vec<u8>) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("The game session has ended".into());
        }
        let mut queue = self
            .commands
            .lock()
            .map_err(|_| "Command queue lock failed")?;
        if queue.len() >= 16 {
            return Err("Too many pending interactions".into());
        }
        queue.push_back(bytes);
        Ok(())
    }
    pub fn contact(&self, npc: u32) -> Result<()> {
        let state = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC state unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc)
            .ok_or("NPC is no longer nearby")?;
        if state.location.x.abs_diff(target.x) > 18 || state.location.y.abs_diff(target.y) > 18 {
            return Err("Move closer to the NPC".into());
        }
        self.stop();
        if self.paused.load(Ordering::Relaxed) {
            return Err("Wait for the map transition".into());
        }
        let mut dialog = self.dialog.lock().map_err(|_| "Dialog state lock failed")?;
        self.queue(crate::dialog::contact(npc)?)?;
        dialog.begin(npc, state.epoch);
        Ok(())
    }
    pub fn answer(&self, revision: u64, link: u8, text: &str) -> Result<()> {
        let mut dialog = self.dialog.lock().map_err(|_| "Dialog state lock failed")?;
        let mut next = dialog.clone();
        let bytes = if link == 255 {
            next.cancel(revision)?
        } else {
            Some(next.reply(revision, link, text)?)
        };
        if let Some(bytes) = bytes {
            self.queue(bytes)?;
            *dialog = next;
        }
        Ok(())
    }
    pub fn portal(&self, entrance: [u16; 2]) -> Result<()> {
        let state = self.movement().ok_or("World is not ready")?;
        if state.location.x.abs_diff(entrance[0]) > 1 || state.location.y.abs_diff(entrance[1]) > 1
        {
            return Err("Portal entrance is too far away".into());
        }
        self.stop();
        self.queue(
            packet::Action {
                timestamp: 0,
                identity: state.identity,
                data: u32::from(entrance[0]) | (u32::from(entrance[1]) << 16),
                x: state.location.x,
                y: state.location.y,
                facing: state.location.facing,
                subtype: 85,
            }
            .encode(),
        )
    }
    pub fn configure_portals(&self, map: u32, points: Vec<[u16; 2]>) -> Result<bool> {
        let movement = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?;
        let state = movement.snapshot.ok_or("World is not ready")?;
        if state.location.map != map {
            return Ok(false);
        }
        self.portals
            .lock()
            .map_err(|_| "Portal state lock failed")?
            .configure(state, points)?;
        self.paused.store(false, Ordering::Relaxed);
        Ok(true)
    }
    pub fn world_ready(&self) {
        self.paused.store(false, Ordering::Relaxed);
    }
    pub fn stop(&self) {
        if let Some(snapshot) = self.movement() {
            let _ = self.plan(crate::movement::Plan::Stop {
                epoch: snapshot.epoch,
            });
        }
    }
    pub fn social(&self, action: crate::social::Social) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed) {
            return Err("An active world connection is required".into());
        }
        let status = self.status(None).ok_or("Character is not ready")?;
        if status.attributes.get(&0).copied().unwrap_or(0) == 0 {
            return Err("Cannot perform this action while dead".into());
        }
        let m = self.movement().ok_or("World is not ready")?;
        if !self.plan(crate::movement::Plan::Social {
            epoch: m.epoch,
            action,
        })? {
            return Err("Movement changed; try the action again".into());
        }
        Ok(())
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
