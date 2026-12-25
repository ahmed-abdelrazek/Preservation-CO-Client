use super::*;

fn lock_packet(id: u32, unlock: bool) -> Vec<u8> {
    let mut b = vec![0; 16];
    b[..4].copy_from_slice(&[16, 0, 0, 8]);
    b[4..8].copy_from_slice(&id.to_le_bytes());
    b[8] = u8::from(unlock);
    b
}
impl Session {
    pub fn change_item_lock(&self, expected: &packet::ItemInfo) -> Result<()> {
        self.require_alive()?;
        let state = super::lock(&self.state, "Character")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        if expected.identity == 0
            || expected.slot != 0
            || !s.items.contains(expected)
            || s.trade.open
            || s.booth.own_booth
        {
            return Err("Check the equipment again before changing its lock.".into());
        }
        // An unlock request uses action 1. A new lock and a relock both use 0.
        let unlock = expected.locked() && !expected.unlocking();
        if !unlock && expected.suspicious() {
            return Err("Suspicious equipment cannot be locked.".into());
        }
        self.transaction(lock_packet(expected.identity, unlock))
    }
    pub fn cancel_unlock(&self, id: u32, date: u32) -> Result<()> {
        let s = self.status(None).ok_or("Character is not ready")?;
        if id == 0 || s.unlocking.get(&id) != Some(&date) {
            return Err("Unlock request has changed.".into());
        }
        // MsgEquipLock action zero restores the lock. Wait for the server update.
        self.transaction(lock_packet(id, false))
    }
    pub fn peerage(&self, request: crate::nobility::Request) -> Result<()> {
        if let crate::nobility::Request::Donate(amount) = request {
            self.require_alive()?;
            let s = self.status(None).ok_or("Character is not ready")?;
            if s.character.level < 70 {
                return Err("You must be level 70 to donate.".into());
            }
            if s.attributes.get(&4).copied().unwrap_or_default() < u64::from(amount)
                && s.attributes.get(&30).copied().unwrap_or_default() < u64::from(amount / 50000)
            {
                return Err("Insufficient silver and CPs.".into());
            }
        }
        self.transaction(request.encode()?)
    }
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
        let mut batch = vec![crate::communication::request_with(
            channel,
            index,
            action,
            name,
            self.encoding,
        )?];
        if action == 1 {
            batch.push(crate::communication::request_with(
                channel,
                index,
                2,
                "",
                self.encoding,
            )?);
        }
        self.transactions(batch)?;
        Ok(())
    }
    pub fn promote_broadcast(&self, p: crate::communication::Promotion) -> Result<()> {
        let mut state = super::lock(&self.state, "Character state")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        self.transaction(p.packet(
            s.character.identity,
            s.attributes.get(&30).copied().unwrap_or(0),
            &s.queue,
        )?)?;
        // Don't offer another paid action against the same position before refresh.
        state.invalidate_queue();
        Ok(())
    }
    pub fn broadcast_queue(&self, mine: bool, index: u32) -> Result<()> {
        let mut state = super::lock(&self.state, "Character state")?;
        self.transaction(crate::communication::query(mine, index))?;
        // A silent or empty reply must not leave a previous page actionable.
        state.invalidate_queue();
        Ok(())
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
            return self.transaction(crate::creation::broadcast_with(message, self.encoding)?);
        }
        if channel == 2111
            && !self
                .status(None)
                .and_then(|s| s.guild)
                .is_some_and(|g| g.rank >= 90)
        {
            return Err("Guild officer permission required.".into());
        }
        if channel == 2104 {
            if !super::lock(&self.state, "Character state")?.booth.own_booth {
                return Err("Your booth is closed.".into());
            }
            crate::booth::validate_hawk_with(message, self.encoding)?;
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
        self.transaction(talk.encode_with(self.encoding)?)?;
        // A refresh failure must never suggest resubmitting a queued post.
        if (2201..=2205).contains(&channel) {
            let _ = self.queue(crate::communication::request_with(
                channel,
                0,
                2,
                "",
                self.encoding,
            )?);
        }
        Ok(())
    }
    pub fn friend_action(&self, identity: u32, action: u8, name: &str) -> Result<()> {
        if !matches!(action, 10 | 14 | 18) || identity == 0 {
            return Err("Invalid friend request.".into());
        }
        if matches!(action, 14 | 18)
            && !self.status(None).is_some_and(|s| {
                let list = if action == 14 {
                    &s.social.friends
                } else {
                    &s.social.enemies
                };
                list.get(&identity).is_some_and(|entry| entry.name == name)
            })
        {
            return Err("This list entry has changed.".into());
        }
        self.transaction(crate::friends::FriendPacket::encode_with(
            identity,
            action,
            name,
            self.encoding,
        )?)?;
        if action == 10
            && let Ok(mut s) = self.state.lock()
            && matches!(s.snapshot().and_then(|s|s.pending_prompt),Some(crate::state::PendingPrompt::FriendRequest{id,..}) if id==identity)
        {
            s.clear_prompt();
        }
        Ok(())
    }
    pub fn guide(&self, request: crate::state::mentor::Request) -> Result<()> {
        use crate::state::mentor::Request;
        let mut state = super::lock(&self.state, "Character state")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        let mut packets = request.packets(&s)?;
        if matches!(request, Request::Claim(_)) {
            packets.push(crate::state::mentor::reward_query(false));
        }
        self.transactions(packets)?;
        if matches!(request, Request::Reply(..)) {
            state.clear_prompt();
        }
        if matches!(request, Request::Claim(_)) {
            state.invalidate_rewards();
        }
        Ok(())
    }
    pub fn query_friend_info(&self, identity: u32, enemy: bool) -> Result<()> {
        let s = self.status(None).ok_or("Character is not ready")?;
        let list = if enemy {
            &s.social.enemies
        } else {
            &s.social.friends
        };
        let person = list
            .get(&identity)
            .ok_or("List entry is no longer available.")?;
        let hero_id = s.character.identity;
        let bytes = packet::Action {
            identity: hero_id,
            data: identity,
            x: 0,
            y: 0,
            facing: 0,
            subtype: if enemy { 123 } else { 140 },
            timestamp: 0,
        }
        .encode();
        self.transaction(bytes)?;
        if person.online {
            let _ = self.request_whisper_profile(&person.name);
        }
        Ok(())
    }
    pub fn trade_buddy_action(&self, identity: u32, action: u8, name: &str) -> Result<()> {
        let s = self.status(None).ok_or("Character is not ready")?;
        let current = s.social.partners.get(&identity);
        let allowed = match action {
            0 => current.is_none(),
            1 => {
                matches!(s.pending_prompt,Some(crate::state::PendingPrompt::PartnerRequest{id,name:ref peer}) if id==identity && peer==name)
            }
            4 | 7 => current.is_some_and(|p| name.is_empty() || p.name == name),
            _ => false,
        };
        if identity == 0 || identity == s.character.identity || !allowed {
            return Err("Check the partner selection and try again.".into());
        }
        self.transaction(crate::friends::TradeBuddyPacket::encode_with(
            identity,
            action,
            name,
            self.encoding,
        )?)?;
        if matches!(action, 0 | 1)
            && let Ok(mut s) = self.state.lock()
            && matches!(s.snapshot().and_then(|s|s.pending_prompt),Some(crate::state::PendingPrompt::PartnerRequest{id,..}) if id==identity)
        {
            s.clear_prompt();
        }
        Ok(())
    }
    pub fn query_teammate(&self, id: u32) -> Result<()> {
        if self.paused.load(Ordering::Relaxed)
            || !self
                .status(None)
                .is_some_and(|s| s.team.other_member(s.character.identity, id))
        {
            return Err("Teammate no longer available.".into());
        }
        // Conquer 0x4d9e1e puts the selected member in both fields.
        self.queue(
            packet::Action {
                identity: id,
                data: id,
                x: 0,
                y: 0,
                facing: 0,
                subtype: 106,
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn set_team_auto(&self, invite: bool, enabled: bool) -> Result<()> {
        let mut state = super::lock(&self.state, "Character state")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        if invite {
            if !s.team.is_leader(s.character.identity) {
                return Err("Only the captain can change Auto Invite.".into());
            }
            self.transaction(crate::team::auto_invite_packet(enabled))?;
        } else if s.team.in_team() {
            return Err("Already on a team.".into());
        }
        state.set_team_auto(invite, enabled);
        Ok(())
    }
    pub fn team_action(&self, action: u32, player_id: u32) -> Result<()> {
        use crate::state::PendingPrompt;
        let mut state = super::lock(&self.state, "Character state")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        let hero = s.character.identity;
        let leader = s.team.is_leader(hero);
        let solo = !s.team.in_team();
        let other = player_id != 0 && player_id != hero;
        let teammate = s.team.members.iter().any(|m| m.identity == player_id);
        let room = s.team.members.len() < crate::team::MAX_TEAM_MEMBERS;
        let valid = match action {
            0 => solo && player_id == 0,
            1 => solo && other,
            2 => !solo && !leader && player_id == 0,
            3 => {
                solo && other
                    && matches!(s.pending_prompt, Some(PendingPrompt::TeamInvite{id,..}) if id==player_id)
            }
            4 => leader && room && other && !teammate,
            5 => {
                leader
                    && room
                    && other
                    && !teammate
                    && matches!(s.pending_prompt, Some(PendingPrompt::TeamApply{id,..}) if id==player_id)
            }
            6 | 8..=13 => leader && player_id == 0,
            7 => leader && other && teammate,
            _ => false,
        };
        if !valid {
            return Err("That team action is no longer available.".into());
        }
        self.transaction(crate::team::TeamPacket::encode(action, player_id))?;
        match action {
            3 | 5 => state.clear_prompt(),
            // MsgServer changes these switches without a 1023 acknowledgement.
            8..=13 => state.apply_team(crate::team::TeamPacket { action, player_id }, None),
            _ => {}
        }
        Ok(())
    }
    pub fn delete_character(&self, identity: u32, password: u32) -> Result<()> {
        let m = self.movement().ok_or("World is not ready")?;
        let s = self.status(None).ok_or("Character is not ready")?;
        if identity == 0
            || identity != m.identity
            || identity != s.character.identity
            || password > i32::MAX as u32
        {
            return Err("Character or password changed".into());
        }
        self.transaction(
            packet::Action {
                identity,
                data: password,
                x: m.location.x,
                y: m.location.y,
                facing: m.location.facing,
                subtype: 95,
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn guild_members(&self, cursor: u32) -> Result<()> {
        if self.status(None).and_then(|s| s.guild).is_none() {
            return Err("You are not in a guild.".into());
        }
        self.transaction(crate::guild::member_request(cursor))
    }
    pub fn guild_action(&self, action: u32, param: u32, name: Option<&str>) -> Result<()> {
        use crate::state::PendingPrompt;
        let param = if action == 4 {
            let name = name.ok_or("Choose a guild member.")?;
            self.npcs(None)
                .and_then(|world| {
                    world
                        .actors
                        .into_iter()
                        .find(|a| a.spawn.human() && a.spawn.name() == name)
                        .map(|a| a.spawn.identity)
                })
                .or_else(|| {
                    let s = self.status(None)?;
                    let profile = s.social.whisper_profiles.get(&name.to_ascii_lowercase())?;
                    let guild = s.guild.as_ref()?.name.as_deref()?;
                    (profile.guild == guild).then_some(profile.identity)
                })
                .ok_or("Member identity unavailable. Select the online member again.")?
        } else {
            param
        };
        let mut state = super::lock(&self.state, "Character state")?;
        let s = state.snapshot().ok_or("Character not ready")?;
        let other = param != 0 && param != s.character.identity;
        let g = s.guild.as_ref();
        let valid = match action {
            1 => other && g.is_none(),
            2 => other && g.is_some_and(|g| g.rank >= 90),
            3 => g.is_some_and(|g| g.rank != 100 && g.donation >= 20000),
            4 => {
                other
                    && g.is_some_and(|g| {
                        g.rank == 100
                            && g.fund >= 100_000
                            && Some(g.leader.as_str()) != name
                            && g.members
                                .iter()
                                .any(|m| Some(m.name.as_str()) == name && m.online)
                    })
            }
            11 => {
                g.is_some()
                    && param > 0
                    && param <= i32::MAX as u32
                    && s.attributes.get(&4).is_some_and(|v| *v >= u64::from(param))
            }
            12 => g.is_some(),
            _ => false,
        };
        if !valid {
            return Err("Check the guild, target, permissions and silver amount.".into());
        }
        self.transaction(crate::guild::SyndicatePacket::encode(action, param, None)?)?;
        if matches!(s.pending_prompt,Some(PendingPrompt::Guild{id,invite,..}) if id==param && ((invite && action==1)||(!invite && action==2)))
        {
            state.clear_prompt()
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

    pub fn request_whisper_profile(&self, name: &str) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed) {
            return Err("Wait for an active world connection".into());
        }
        self.queue(crate::friends::WhisperProfile::request_with(
            name,
            self.encoding,
        )?)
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
