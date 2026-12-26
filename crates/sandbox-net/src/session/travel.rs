use super::*;
impl Session {
    pub fn npcs(&self, revision: Option<u64>) -> Option<crate::entities::Snapshot> {
        self.entities.lock().ok()?.snapshot(revision)
    }
    pub fn movement(&self) -> Option<crate::movement::Snapshot> {
        self.movement.lock().ok()?.snapshot
    }
    /// A queued plan can be waiting for its first step even when the actor
    /// looks stationary. Read both queues in the same lock order as the pump.
    pub fn idle_movement(&self) -> Option<crate::movement::Snapshot> {
        let movement = self.movement.lock().ok()?;
        let snapshot = movement.idle_snapshot()?;
        if self.intent.lock().ok()?.is_some() || self.paused.load(Ordering::Relaxed) {
            return None;
        }
        Some(snapshot)
    }
    pub fn plan(&self, mut plan: crate::movement::Plan) -> Result<bool> {
        self.end_chase();
        self.cancel_attack();
        plan.validate()?;
        if !matches!(
            plan,
            crate::movement::Plan::Social { .. }
                | crate::movement::Plan::Stop { .. }
                | crate::movement::Plan::Face { .. }
        ) && super::lock(&self.state, "Character")?.booth.own_booth
        {
            return Ok(false);
        }
        if !matches!(plan, crate::movement::Plan::Stop { .. }) {
            let (dead, ghost) = self.local_dead_or_ghost();
            if dead && !ghost {
                return Ok(false);
            }
            if ghost {
                match &mut plan {
                    crate::movement::Plan::Stop { .. } => {}
                    crate::movement::Plan::Route { running, .. } => *running = false,
                    crate::movement::Plan::Jump { .. }
                    | crate::movement::Plan::Disengage { .. }
                    | crate::movement::Plan::Face { .. }
                    | crate::movement::Plan::Social { .. } => {
                        return Ok(false);
                    }
                }
            }
        }
        if self.paused.load(Ordering::Relaxed)
            && !matches!(plan, crate::movement::Plan::Stop { .. })
        {
            return Ok(false);
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let state = super::lock(&self.movement, "Movement state")?;
        if !state
            .snapshot
            .is_some_and(|snapshot| plan.matches(snapshot))
        {
            return Ok(false);
        }
        *super::lock(&self.intent, "Movement intent")? = Some(plan);
        Ok(true)
    }
    pub fn dialog(&self) -> crate::dialog::Snapshot {
        self.dialog
            .lock()
            .map(|d| d.view.clone())
            .unwrap_or_default()
    }
    pub(super) fn queue(&self, bytes: Vec<u8>) -> Result<()> {
        self.queue_batch(vec![bytes])
    }
    pub(super) fn queue_batch(&self, packets: Vec<Vec<u8>>) -> Result<()> {
        self.enqueue(packets, None)
    }
    fn enqueue(&self, packets: Vec<Vec<u8>>, dialog_revision: Option<u64>) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("The game session has ended".into());
        }
        let mut queue = super::lock(&self.commands, "Command queue")?;
        if queue.len() + packets.len() > 16 {
            return Err(crate::NetError::InputBusy("Too many pending interactions"));
        }
        queue.extend(packets.into_iter().map(|bytes| QueuedCommand {
            bytes,
            dialog_revision,
            restore_form: None,
        }));
        Ok(())
    }
    pub fn placement(&self) -> Option<crate::dialog::Placement> {
        let m = self.movement()?;
        let mut d = self.dialog.lock().ok()?;
        if !d.placement?.current(m) {
            d.placement = None;
        }
        d.placement
    }
    pub fn cancel_placement(&self) -> bool {
        self.dialog
            .lock()
            .is_ok_and(|mut d| d.placement.take().is_some())
    }
    pub fn furniture_space(&self, tile: [u16; 2]) -> bool {
        self.placement().is_some_and(|p| p.in_range(tile)) && self.furniture_clear(tile)
    }
    fn furniture_clear(&self, tile: [u16; 2]) -> bool {
        self.entities.lock().is_ok_and(|e| e.furniture_clear(tile))
    }
    pub fn place_furniture(&self, token: crate::dialog::Placement, tile: [u16; 2]) -> Result<()> {
        self.require_alive()?;
        self.require_mobile()?;
        let m = self.movement().ok_or("World not ready")?;
        let mut d = super::lock(&self.dialog, "Dialog")?;
        if d.placement != Some(token) || !token.current(m) {
            return Err("Placement is no longer active.".into());
        }
        if !self.furniture_clear(tile) {
            return Err("Choose an unoccupied tile.".into());
        }
        self.transaction(token.reply(tile)?)?;
        d.placement = None;
        Ok(())
    }
    pub fn contact(&self, npc: u32) -> Result<()> {
        self.require_mobile()?;
        self.require_alive()?;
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
        let mut dialog = super::lock(&self.dialog, "Dialog state")?;
        let revision = dialog.view.revision.wrapping_add(1);
        self.enqueue(vec![crate::dialog::contact(npc)?], Some(revision))?;
        dialog.begin(npc, state.epoch);
        dialog.begin_service(state.location.map, target);
        if state.location.map == 1038 && target.kind == 26 && target.siege_health().is_some() {
            dialog.begin_gate(Instant::now(), target);
        }
        Ok(())
    }
    pub fn answer(&self, revision: u64, link: u8, text: &str) -> Result<()> {
        if link != 255 {
            self.require_alive()?;
            self.require_mobile()?;
            let page = self.dialog();
            let valid = self
                .movement()
                .filter(|m| m.epoch == page.epoch && !self.paused.load(Ordering::Relaxed))
                .zip(self.npcs(None))
                .is_some_and(|(m, s)| {
                    s.npcs.iter().any(|n| {
                        n.identity == page.npc
                            && n.x.abs_diff(m.location.x) <= 18
                            && n.y.abs_diff(m.location.y) <= 18
                    })
                });
            if !valid {
                return Err("Move closer and talk to the NPC again.".into());
            }
        }
        let mut dialog = super::lock(&self.dialog, "Dialog state")?;
        let mut next = dialog.clone();
        let bytes = if link == 255 {
            next.cancel(revision)?
        } else {
            Some(next.reply_with(revision, link, text, self.encoding)?)
        };
        if let Some(bytes) = bytes {
            self.enqueue(vec![bytes], (link != 255).then_some(next.view.revision))?;
            *dialog = next;
        }
        Ok(())
    }
    pub fn portal(&self, entrance: [u16; 2]) -> Result<()> {
        self.require_mobile()?;
        let (dead, _) = self.local_dead_or_ghost();
        if dead {
            return Err("Dead or ghost characters cannot use portals.".into());
        }
        let state = self.movement().ok_or("World is not ready")?;
        if !crate::portals::in_range([state.location.x, state.location.y], entrance) {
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
        let movement = super::lock(&self.movement, "Movement state")?;
        let state = movement.snapshot.ok_or("World is not ready")?;
        if state.location.map != map {
            return Ok(false);
        }
        super::lock(&self.portals, "Portal state")?.configure(state, points)?;
        self.paused.store(false, Ordering::Relaxed);
        Ok(true)
    }
    pub fn world_ready(&self) {
        self.paused.store(false, Ordering::Relaxed);
    }
    pub fn stop_player(&self) {
        if let Some(snapshot) = self.movement()
            && !matches!(
                self.plan(crate::movement::Plan::Disengage {
                    epoch: snapshot.epoch,
                }),
                Ok(true)
            )
        {
            self.stop();
        }
    }
    pub fn stop(&self) {
        if let Some(snapshot) = self.movement() {
            let _ = self.plan(crate::movement::Plan::Stop {
                epoch: snapshot.epoch,
            });
        }
    }
    /// Immediately halts movement in place on hostile spell-hit stun without
    /// waiting for the current step/jump segment to finish sliding.
    pub fn stun_stop(&self) {
        self.end_chase();
        self.cancel_attack();
        if let Ok(mut intent) = self.intent.lock() {
            *intent = None;
        }
        if let Ok(mut movement) = self.movement.lock() {
            movement.stun_stop();
        }
    }
}
