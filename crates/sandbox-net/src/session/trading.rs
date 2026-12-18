use super::*;
use crate::{booth, trade};

impl Worker {
    pub(super) fn booth_update(&self, a: packet::Action) -> Result<()> {
        if matches!(a.subtype, 111 | 113)
            && self
                .movement
                .lock()
                .map_err(|_| "Movement lock failed")?
                .snapshot
                .is_none_or(|m| m.identity != a.identity)
        {
            return Ok(());
        }
        let owner = {
            let mut state = self.state.lock().map_err(|_| "Character lock failed")?;
            state.booth_action(a);
            let b = &state.booth;
            if !matches!(a.subtype, 111 | 113) || !b.own_booth || b.booth_id != a.data {
                return Ok(());
            }
            b.owner_name.clone()
        };
        // The accepted stall and its spawn share the server-assigned ID.
        // Preserve any complete 2030 that already arrived.
        self.entities
            .lock()
            .map_err(|_| "Entity lock failed")?
            .ensure_booth(a, owner)?;
        Ok(())
    }
}
impl Session {
    pub(super) fn require_mobile(&self) -> Result<()> {
        if self
            .state
            .lock()
            .map_err(|_| "Character lock failed")?
            .booth
            .own_booth
        {
            return Err("Leave your booth first.".into());
        }
        Ok(())
    }
    pub fn trade_action(&self, action: u16, param: u32) -> Result<()> {
        self.send_offer(action, param, None)
    }
    pub fn accept_offer(&self, expected: &trade::TradeState) -> Result<()> {
        self.send_offer(10, 0, Some(expected))
    }
    fn send_offer(
        &self,
        action: u16,
        param: u32,
        expected: Option<&trade::TradeState>,
    ) -> Result<()> {
        if action != 2 {
            self.require_alive()?;
        }
        let mut state = self.state.lock().map_err(|_| "Character lock failed")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        let t = &s.trade;
        match action {
            1 if !t.open && param != 0 && param != s.character.identity && !s.booth.open => {}
            2 if t.open => {}
            _ if !t.open || t.own_accepted => return Err("The offer is no longer editable".into()),
            6 if s
                .items
                .iter()
                .any(|i| i.identity == param && i.suspicious()) =>
            {
                return Err("Suspicious items cannot be traded.".into());
            }
            6 if t.own_items.len() < trade::MAX_TRADE_ITEMS
                && !t.own_items.contains(&param)
                && s.items.iter().any(|i| i.identity == param && i.slot == 0) => {}
            10 if expected == Some(t) => {}
            _ => return Err("Trade changed. Review the offer again.".into()),
        }
        self.transaction(trade::TradePacket::encode(action, param))?;
        state.sent_trade(action, param);
        Ok(())
    }
    pub fn trade_funds(&self, silver: u32, cp: u32) -> Result<()> {
        self.require_alive()?;
        let mut state = self.state.lock().map_err(|_| "Character lock failed")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        if !s.trade.open || s.trade.own_accepted || (silver == 0 && cp == 0) {
            return Err("Check your trade offer.".into());
        }
        let amounts = [
            (7, silver, s.trade.own_silver, 4),
            (13, cp, s.trade.own_emoney, 30),
        ];
        let pending = amounts
            .into_iter()
            .filter(|(_, n, _, _)| *n > 0)
            .collect::<Vec<_>>();
        for &(_, n, current, key) in &pending {
            if n > 1_000_000_000
                || current != 0
                || s.attributes.get(&key).copied().unwrap_or(0) < u64::from(n)
            {
                return Err("Check the amount and your balance.".into());
            }
        }
        self.cancel_attack();
        let mut queue = self
            .commands
            .lock()
            .map_err(|_| "Command queue lock failed")?;
        if self.cancelled.load(Ordering::Relaxed)
            || self.paused.load(Ordering::Relaxed)
            || queue.len() + pending.len() > 16
        {
            return Err("Wait for an active world connection.".into());
        }
        for (action, n, _, _) in pending {
            queue.push_back(trade::TradePacket::encode(action, n).into());
            state.sent_trade(action, n);
        }
        Ok(())
    }
    pub fn booth_target(&self, flag: u32) -> Result<[u16; 2]> {
        self.entities
            .lock()
            .map_err(|_| "Market information unavailable.")?
            .booth_target(flag)
    }
    pub fn booth_open(&self, flag: u32) -> Result<()> {
        self.require_alive()?;
        let m = self.movement().ok_or("World is not ready")?;
        let (x, y) = (m.location.x, m.location.y);
        if self.booth_target(flag)? != [x, y] || m.step.is_some() {
            return Err("Stand two tiles east of a free ShopFlag.".into());
        }
        if self
            .status(None)
            .is_none_or(|s| s.trade.open || s.booth.open)
        {
            return Err("Close the current trade or booth first.".into());
        }
        self.stop();
        let mat = x + 1;
        let setup = packet::Action {
            identity: m.identity,
            data: u32::from(mat) | (u32::from(y) << 16),
            x: mat,
            y,
            facing: 6,
            subtype: 111,
            timestamp: 0,
        };
        // Conquer 0x4a7db5/0x4a7de6 sends a separate turn from the seller tile.
        let turn = packet::Action {
            data: 0,
            x,
            subtype: 79,
            ..setup
        };
        self.cancel_attack();
        let mut queue = self
            .commands
            .lock()
            .map_err(|_| "Command queue lock failed")?;
        if self.cancelled.load(Ordering::Relaxed)
            || self.paused.load(Ordering::Relaxed)
            || queue.len() > 14
        {
            return Err("Wait for an active world connection.".into());
        }
        queue.push_back(setup.encode().into());
        queue.push_back(turn.encode().into());
        Ok(())
    }
    pub fn booth_query(&self, id: u32, name: String) -> Result<()> {
        self.require_alive()?;
        if !self
            .entities
            .lock()
            .map_err(|_| "Entity lock failed")?
            .visible_booth(id)
        {
            return Err("The booth is no longer nearby.".into());
        }
        let mut state = self.state.lock().map_err(|_| "Character lock failed")?;
        if state.trade.open || state.booth.own_booth || id == 0 {
            return Err("Close the current trade or booth first.".into());
        }
        self.transaction(booth::encode_booth_action(21, 0, id))?;
        state.set_booth(id, false, name);
        Ok(())
    }
    pub fn booth_close(&self) -> Result<()> {
        let mut state = self.state.lock().map_err(|_| "Character lock failed")?;
        if state.booth.own_booth {
            let identity = state
                .snapshot()
                .ok_or("Character is not ready")?
                .character
                .identity;
            self.transaction(
                packet::Action {
                    identity,
                    data: 0,
                    x: 0,
                    y: 0,
                    facing: 0,
                    subtype: 114,
                    timestamp: 0,
                }
                .encode(),
            )?;
        }
        let remove = state.booth.own_booth.then_some(state.booth.booth_id);
        state.set_booth(0, false, String::new());
        drop(state);
        if let Some(id) = remove {
            self.entities
                .lock()
                .map_err(|_| "Entity lock failed")?
                .remove_npc(id);
        }
        Ok(())
    }
    pub fn buy_listing(&self, item: &booth::BoothItem) -> Result<()> {
        self.require_alive()?;
        if !self.npcs(None).is_some_and(|e| {
            e.npcs
                .iter()
                .any(|n| n.kind == 14 && n.identity == item.owner_id)
        }) {
            return Err("The booth is no longer nearby.".into());
        }
        let state = self.state.lock().map_err(|_| "Character lock failed")?;
        let b = &state.booth;
        if !b.open || b.own_booth || b.booth_id != item.owner_id || !b.items.contains(item) {
            return Err("This listing changed. Review it again.".into());
        }
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.trade.open || snapshot.items.iter().filter(|i| i.slot == 0).count() >= 40 {
            return Err("Finish trading and make room in your inventory.".into());
        }
        item.check_price(
            snapshot.attributes.get(&4).copied(),
            snapshot.attributes.get(&30).copied(),
        )?;
        self.transaction(booth::encode_booth_action(24, item.item_id, item.owner_id))
    }
    pub fn booth_item_action(&self, action: u8, identity: u32, parameter: u32) -> Result<()> {
        self.require_alive()?;
        if matches!(action, 22 | 29) {
            let m = self.movement().ok_or("World is not ready")?;
            let own = self
                .state
                .lock()
                .map_err(|_| "Character lock failed")?
                .booth
                .booth_id;
            if self
                .entities
                .lock()
                .map_err(|_| "Entity lock failed")?
                .mat_conflict(own, [m.location.x, m.location.y])
            {
                return Err(
                    "Another seller occupies this space. Leave the booth and choose another flag."
                        .into(),
                );
            }
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        let b = &s.booth;
        let listed = b.items.iter().any(|i| i.item_id == identity);
        if !b.open || !b.own_booth {
            return Err("Your booth is closed.".into());
        }
        match action {
            23 if listed => {}
            22 | 29
                if s.items
                    .iter()
                    .any(|i| i.identity == identity && i.suspicious()) =>
            {
                return Err("Suspicious items cannot be sold in a booth.".into());
            }
            22 | 29 if s.items.iter().any(|i| i.identity == identity && i.locked()) => {
                return Err(booth::LOCK_WARNING.into());
            }
            22 | 29
                if !listed
                    && !b.pending.contains_key(&identity)
                    && b.items.len() + b.pending.len() < booth::MAX_BOOTH_ITEMS
                    && parameter > 0
                    && parameter <= i32::MAX as u32
                    && s.items
                        .iter()
                        .any(|i| i.identity == identity && i.slot == 0) => {}
            _ => return Err("Check the listing, item and price.".into()),
        }
        self.transaction(booth::encode_booth_action(action, identity, parameter))?;
        if matches!(action, 22 | 29) {
            state.booth.pending.insert(identity, Instant::now());
        }
        Ok(())
    }
}
