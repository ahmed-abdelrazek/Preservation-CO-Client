use super::*;
impl Session {
    pub fn social(&self, action: crate::social::Social) -> Result<()> {
        self.require_alive()?;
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
    pub fn board(&self, channel: u16, index: u16, action: u8, name: &str) -> Result<()> {
        if action == 1 && !self.status(None).is_some_and(|s| s.character.name == name) {
            return Err("Only your own messages can be deleted".into());
        }
        self.transaction(crate::communication::request(channel, index, action, name)?)?;
        if action == 1 {
            self.transaction(crate::communication::request(channel, index, 2, "")?)?;
        }
        Ok(())
    }
    pub fn broadcast_queue(&self, mine: bool, index: u32) -> Result<()> {
        self.transaction(crate::communication::query(mine, index))
    }
    pub fn send_chat(&self, channel: u16, recipient: &str, message: &str) -> Result<()> {
        let sender = self
            .status(None)
            .map(|s| s.character.name)
            .ok_or("Character is not ready")?;
        if channel == 2500 {
            let status = self.status(None).ok_or("Character is not ready")?;
            if status.character.level < 50 {
                return Err("Broadcast requires level 50.".into());
            }
            if status.attributes.get(&30).copied().unwrap_or(0) < 5 {
                return Err("You need 5 CPs to broadcast.".into());
            }
            return self.transaction(crate::creation::broadcast(message)?);
        }
        if channel == 2001 && recipient.is_empty() {
            return Err("Enter a whisper recipient.".into());
        }
        let recipient = if recipient.is_empty() {
            "ALLUSERS"
        } else {
            recipient
        };
        let talk = crate::creation::Talk {
            sender_lookface: 0,
            channel,
            color: 0x00ff_ffff,
            sender: sender.clone(),
            recipient: recipient.to_owned(),
            message: message.to_owned(),
            trailer: Vec::new(),
        };
        self.transaction(talk.encode()?)
    }
    pub fn friend_action(&self, identity: u32, action: u8, name: &str) -> Result<()> {
        self.transaction(crate::friends::FriendPacket::encode(
            identity, action, name,
        )?)
    }
    pub fn query_friend_info(&self, identity: u32) -> Result<()> {
        let hero_id = self
            .status(None)
            .map(|s| s.character.identity)
            .ok_or("Character is not ready")?;
        let bytes = packet::Action {
            identity: hero_id,
            data: identity,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 140,
            timestamp: 0,
        }
        .encode();
        self.transaction(bytes)
    }
    pub fn trade_buddy_action(&self, identity: u32, action: u8, name: &str) -> Result<()> {
        self.transaction(crate::friends::TradeBuddyPacket::encode(
            identity, action, name,
        )?)
    }
    pub fn team_action(&self, action: u32, player_id: u32) -> Result<()> {
        self.transaction(crate::team::TeamPacket::encode(action, player_id))
    }
    pub fn guild_action(&self, action: u32, param: u32, name: Option<&str>) -> Result<()> {
        self.transaction(crate::guild::SyndicatePacket::encode(action, param, name)?)
    }
    pub fn trade_action(&self, action: u16, param: u32) -> Result<()> {
        self.require_alive()?;
        self.transaction(crate::trade::TradePacket::encode(action, param))?;
        if let Ok(mut state) = self.state.lock() {
            match action {
                6 => {
                    if !state.trade.own_items.contains(&param)
                        && state.trade.own_items.len() < crate::trade::MAX_TRADE_ITEMS
                    {
                        state.trade.own_items.push(param);
                    }
                }
                7 => state.trade.own_silver = param,
                13 => state.trade.own_emoney = param,
                10 => state.trade.own_accepted = true,
                2 => state.trade.clear(),
                _ => {}
            }
        }
        Ok(())
    }
    /// Native `Conquer.exe 0x4a9a72`: sends `1010` subtype `96` (`0x60`) with `data = mode` (`0..=3`).
    pub fn set_pk_mode(&self, mode: u8) -> Result<()> {
        if mode > 3 {
            return Err("Invalid PK mode".into());
        }
        let hero_id = self
            .status(None)
            .map(|s| s.character.identity)
            .ok_or("Character is not ready")?;
        let bytes = packet::Action {
            identity: hero_id,
            data: u32::from(mode),
            x: 0,
            y: 0,
            facing: 0,
            subtype: 96,
            timestamp: 0,
        }
        .encode();
        self.transaction(bytes)
    }
    pub fn booth_open(&self) -> Result<()> {
        self.require_alive()?;
        let hero_id = self
            .status(None)
            .map(|s| s.character.identity)
            .ok_or("Character is not ready")?;
        let bytes = packet::Action {
            identity: hero_id,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 111,
            timestamp: 0,
        }
        .encode();
        self.transaction(bytes)?;
        if let Ok(mut state) = self.state.lock() {
            state.booth.open = true;
            state.booth.own_booth = true;
            state.booth.booth_id = hero_id;
        }
        Ok(())
    }
    pub fn booth_close(&self) -> Result<()> {
        let hero_id = self
            .status(None)
            .map(|s| s.character.identity)
            .ok_or("Character is not ready")?;
        let bytes = packet::Action {
            identity: hero_id,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 114,
            timestamp: 0,
        }
        .encode();
        self.transaction(bytes)?;
        if let Ok(mut state) = self.state.lock() {
            state.booth.clear();
        }
        Ok(())
    }
    pub fn booth_item_action(&self, action: u8, identity: u32, parameter: u32) -> Result<()> {
        self.require_alive()?;
        self.transaction(crate::booth::encode_booth_action(
            action, identity, parameter,
        ))
    }
    pub fn request_whisper_profile(&self, name: &str) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed) {
            return Err("Wait for an active world connection".into());
        }
        self.queue(crate::friends::WhisperProfile::request(name)?)
    }
    pub fn mark_whisper_read(&self, peer: &str) {
        if let Ok(mut state) = self.state.lock() {
            state.mark_whisper_read(peer);
        }
    }
    pub fn blacklist_add(&self, name: &str) {
        if let Ok(mut state) = self.state.lock() {
            state.add_blacklist(name.to_owned());
        }
    }
    pub fn blacklist_remove(&self, name: &str) {
        if let Ok(mut state) = self.state.lock() {
            state.remove_blacklist(name);
        }
    }
    pub fn dismiss_prompt(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.clear_prompt();
        }
    }
}
