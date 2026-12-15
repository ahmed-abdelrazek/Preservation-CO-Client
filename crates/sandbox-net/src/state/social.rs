use super::*;
impl State {
    pub fn push_whisper_message(&mut self, peer: &str, msg: ChatMessage, incoming: bool) {
        if let Some(thread) = self
            .whispers
            .iter_mut()
            .find(|t| t.peer.eq_ignore_ascii_case(peer))
        {
            if thread.messages.len() >= 100 {
                thread.messages.remove(0);
            }
            if incoming && msg.sender_lookface != 0 {
                thread.lookface = msg.sender_lookface;
            }
            thread.messages.push(msg);
            if incoming {
                thread.unread = thread.unread.saturating_add(1);
            }
        } else {
            if self.whispers.len() >= 32 {
                self.whispers.remove(0);
            }
            self.whispers.push(WhisperThread {
                lookface: if incoming { msg.sender_lookface } else { 0 },
                peer: peer.to_owned(),
                messages: vec![msg],
                unread: u32::from(incoming),
            });
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn mark_whisper_read(&mut self, peer: &str) {
        if let Some(thread) = self
            .whispers
            .iter_mut()
            .find(|t| t.peer.eq_ignore_ascii_case(peer))
            && thread.unread > 0
        {
            thread.unread = 0;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn add_blacklist(&mut self, name: String) {
        let name = name.trim().to_owned();
        if name.is_empty()
            || self.blacklist.len() >= 64
            || self
                .blacklist
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&name))
        {
            return;
        }
        self.blacklist.push(name);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn remove_blacklist(&mut self, name: &str) {
        let before = self.blacklist.len();
        self.blacklist
            .retain(|existing| !existing.eq_ignore_ascii_case(name));
        if self.blacklist.len() != before {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn clear_prompt(&mut self) {
        if self.pending_prompt.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn apply_friend(&mut self, pkt: crate::friends::FriendPacket) {
        if pkt.action == 10 {
            self.pending_prompt = Some(PendingPrompt::FriendRequest {
                id: pkt.identity,
                name: pkt.name,
            });
        } else {
            self.social.apply_friend(pkt);
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_friend_info(&mut self, info: crate::friends::FriendInfo) {
        self.social.apply_friend_info(info);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_trade_buddy(&mut self, pkt: crate::friends::TradeBuddyPacket) {
        if pkt.action == 0 {
            self.pending_prompt = Some(PendingPrompt::PartnerRequest {
                id: pkt.identity,
                name: pkt.name,
            });
        } else {
            self.social.apply_trade_buddy(pkt);
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_team(&mut self, pkt: crate::team::TeamPacket, sender_name: Option<String>) {
        let hero_id = self.character.as_ref().map_or(0, |c| c.identity);
        if pkt.action == 4 {
            self.pending_prompt = Some(PendingPrompt::TeamInvite {
                id: pkt.player_id,
                name: sender_name.unwrap_or_else(|| format!("Player {}", pkt.player_id)),
            });
        } else if pkt.action == 1 {
            self.pending_prompt = Some(PendingPrompt::TeamApply {
                id: pkt.player_id,
                name: sender_name.unwrap_or_else(|| format!("Player {}", pkt.player_id)),
            });
        } else {
            self.team.apply_team_packet(&pkt, hero_id);
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_team_members(&mut self, pkt: crate::team::TeamMemberPacket) {
        self.team.apply_members(pkt);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_trade(&mut self, pkt: crate::trade::TradePacket, partner_name: Option<String>) {
        if pkt.action == 1 {
            self.pending_prompt = Some(PendingPrompt::TradeRequest {
                id: pkt.param,
                name: partner_name.unwrap_or_else(|| format!("Player {}", pkt.param)),
            });
        } else {
            self.trade.apply_packet(pkt);
            if let Some(name) = partner_name
                && self.trade.open
            {
                self.trade.partner_name = name;
            }
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn trade_partner_item(&mut self, item: packet::ItemInfo) {
        self.trade.add_partner_item(item);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_booth_item(&mut self, item: crate::booth::BoothItem) {
        let hero_id = self.character.as_ref().map_or(0, |c| c.identity);
        if item.owner_id == hero_id {
            self.booth.own_booth = true;
        }
        self.booth.upsert_item(item);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_syndicate(&mut self, pkt: crate::guild::SyndicatePacket) {
        match pkt.action {
            3 => {
                // Leave guild.
                self.guild = None;
            }
            6 => {
                if let Some(name) = pkt.name {
                    if pkt.param != 0
                        && (self.guild_names.len() < 256
                            || self.guild_names.contains_key(&pkt.param))
                    {
                        self.guild_names.insert(pkt.param, name.clone());
                    }
                    if let Some(guild) = &mut self.guild {
                        guild.name = Some(name);
                    }
                }
            }
            7 => {
                if let Some(guild) = &mut self.guild
                    && let Some(name) = pkt.name
                    && !guild.allies.contains(&name)
                    && guild.allies.len() < 32
                {
                    guild.allies.push(name);
                }
            }
            8 => {
                if let Some(guild) = &mut self.guild
                    && let Some(name) = pkt.name
                {
                    guild.allies.retain(|a| a != &name);
                }
            }
            9 => {
                if let Some(guild) = &mut self.guild
                    && let Some(name) = pkt.name
                    && !guild.enemies.contains(&name)
                    && guild.enemies.len() < 32
                {
                    guild.enemies.push(name);
                }
            }
            10 => {
                if let Some(guild) = &mut self.guild
                    && let Some(name) = pkt.name
                {
                    guild.enemies.retain(|e| e != &name);
                }
            }
            _ => {}
        }
        self.revision = self.revision.wrapping_add(1);
    }
}
