use super::*;
mod marriage;
impl State {
    pub(crate) fn set_team_auto(&mut self, invite: bool, enabled: bool) {
        if invite {
            self.team.auto_invite = enabled;
        } else {
            self.team.auto_join = enabled;
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn team_scan_due(&mut self, now: std::time::Instant) -> Option<(u32, u32, usize)> {
        let hero = self.character.as_ref()?.identity;
        let (action, limit) = if self.team.auto_invite && self.team.is_leader(hero) {
            (
                4,
                crate::team::MAX_TEAM_MEMBERS.saturating_sub(self.team.members.len()),
            )
        } else if self.team.auto_join && !self.team.in_team() {
            (1, 4)
        } else {
            return None;
        };
        if limit == 0
            || self
                .team_scan
                .is_some_and(|t| now.saturating_duration_since(t).as_secs() < 30)
        {
            return None;
        }
        self.team_scan = Some(now);
        self.team_requests
            .retain(|_, t| now.saturating_duration_since(*t).as_secs() < 60);
        Some((hero, action, limit))
    }

    pub(crate) fn auto_requests(
        &mut self,
        now: std::time::Instant,
        (hero, action, limit): (u32, u32, usize),
        candidates: impl Iterator<Item = (u32, u32, u32)>,
    ) -> Vec<Vec<u8>> {
        let mut requests = Vec::new();
        for (id, leader, size) in candidates {
            let eligible = if action == 4 {
                leader == 0
            } else {
                leader == id && size < 5
            };
            if id == hero
                || self.team.other_member(hero, id)
                || !eligible
                || self.team_requests.contains_key(&(action, id))
            {
                continue;
            }
            self.team_requests.insert((action, id), now);
            requests.push(crate::team::TeamPacket::encode(action, id));
            if requests.len() == limit {
                break;
            }
        }
        requests
    }

    fn share_notice(&mut self, share: u32) -> Result<()> {
        // StrRes 100244, channel 2005 (Conquer 0x4e7f2c / 0x4c7d66).
        self.push_system_notice(format!("The share percentage has changed. Now you can share {share} points of battle power from your mentor."))
    }

    fn known_mentor(&self) -> u32 {
        self.social
            .mentors
            .iter()
            .find(|row| row.is_mentor)
            .map(|row| row.identity)
            .or(self.social.guide.share_source)
            .unwrap_or(0)
    }

    pub(super) fn receive_power_share(&mut self, share: u32, master: Option<u32>) -> Result<()> {
        let active = share > 0;
        let pair = master.filter(|_| active).map(|power| (power, share));
        let source = self.known_mentor();
        if self.attributes.get(&37) == Some(&u64::from(share))
            && self.social.guide.confirmed_share == active.then_some(share)
            && self.social.mentor_power == pair
        {
            return Ok(());
        }
        if self.social.guide.confirmed_share.unwrap_or(0) != share {
            self.share_notice(share)?;
        }
        self.attributes.insert(37, u64::from(share));
        self.social.guide.confirmed_share = active.then_some(share);
        self.social.guide.share_source = Some(source);
        self.social.mentor_power = pair;
        self.share_icon(active);
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }

    pub(crate) fn mentor_share(&mut self, packet: &[u8]) -> Result<()> {
        packet::sized(packet, 2066, 72)?;
        if packet[4] != 6
            || self.social.guide.awaiting_mentor
            || self.attributes.get(&37) == Some(&0)
        {
            return Ok(());
        }
        let source = packet::dword(packet, 8)?;
        let pupil = packet::dword(packet, 12)?;
        if pupil != 0 && self.character.as_ref().is_none_or(|c| c.identity != pupil)
            || source != 0
                && self
                    .social
                    .mentors
                    .iter()
                    .any(|m| m.is_mentor && m.identity != source)
        {
            return Ok(());
        }
        let shared = packet::dword(packet, 20)?;
        let master = packet::dword(packet, 24)?;
        if shared > i32::MAX as u32 || master > i32::MAX as u32 {
            return Err("Invalid mentor power".into());
        }
        if self
            .social
            .guide
            .confirmed_share
            .is_some_and(|old| old != shared)
        {
            self.share_notice(shared)?;
        }
        let source = if source == 0 {
            self.known_mentor()
        } else {
            source
        };
        let changed = self.social.guide.share_source.replace(source) != Some(source);
        let value = (master > 0).then_some((master, shared));
        let confirmed = self.social.guide.confirmed_share.map(|_| shared);
        if changed
            || self.social.mentor_power != value
            || self.social.guide.confirmed_share != confirmed
        {
            self.social.guide.confirmed_share = confirmed;
            self.social.mentor_power = value;
            self.share_icon(value.is_some());
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub(super) fn share_icon(&mut self, visible: bool) {
        if visible {
            self.status_icons.insert(
                44,
                StatusIcon {
                    id: 44,
                    mode: 3,
                    seconds: 0,
                    received: std::time::Instant::now(),
                },
            );
        } else {
            self.status_icons.remove(&44);
        }
    }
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
            if matches!(pkt.action, 14 | 15)
                && matches!(&self.pending_prompt,Some(PendingPrompt::FriendRequest{id,..}) if *id==pkt.identity)
            {
                self.clear_prompt();
            }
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

    pub(crate) fn team_location(&mut self, map: u32, action: packet::Action) {
        if let Some(hero) = &self.character
            && self.team.locate(hero.identity, map, action)
        {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn clear_team_locations(&mut self) {
        self.team.clear_locations();
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn apply_team(&mut self, pkt: crate::team::TeamPacket, sender_name: Option<String>) {
        let hero_id = self.character.as_ref().map_or(0, |c| c.identity);
        if matches!(pkt.action, 1 | 4) && (pkt.player_id == 0 || pkt.player_id == hero_id) {
            return;
        }
        if pkt.action == 4 && !self.team.in_team() {
            self.pending_prompt = Some(PendingPrompt::TeamInvite {
                id: pkt.player_id,
                name: sender_name.unwrap_or_else(|| format!("Player {}", pkt.player_id)),
            });
        } else if pkt.action == 1 && self.team.is_leader(hero_id) {
            self.pending_prompt = Some(PendingPrompt::TeamApply {
                id: pkt.player_id,
                name: sender_name.unwrap_or_else(|| format!("Player {}", pkt.player_id)),
            });
        } else {
            self.team.apply_team_packet(&pkt, hero_id);
            if pkt.action == 0
                && let Some(c) = &self.character
            {
                // Creation is acknowledged separately from the 1026 member rows.
                self.team.members.push(crate::team::TeamMember {
                    identity: c.identity,
                    name: c.name.clone(),
                    lookface: c.lookface,
                    hp: c.health,
                    max_hp: self
                        .attributes
                        .get(&1)
                        .copied()
                        .unwrap_or_default()
                        .min(u64::from(u16::MAX)) as u16,
                });
            }
            self.prune_team_prompt(hero_id);
        }
        self.revision = self.revision.wrapping_add(1);
    }

    fn prune_team_prompt(&mut self, hero: u32) {
        if self
            .team
            .member_location
            .is_some_and(|p| !self.team.other_member(hero, p.identity))
        {
            self.team.member_location = None;
        }
        let stale = match &self.pending_prompt {
            Some(PendingPrompt::TeamInvite { .. }) => self.team.in_team(),
            Some(PendingPrompt::TeamApply { id, .. }) => {
                !self.team.is_leader(hero) || self.team.members.iter().any(|m| m.identity == *id)
            }
            _ => false,
        };
        if stale {
            self.clear_prompt();
        }
    }
    pub fn apply_team_members(&mut self, pkt: crate::team::TeamMemberPacket) {
        let hero = self.character.as_ref().map_or(0, |c| c.identity);
        if pkt.action == 1 && pkt.members.iter().any(|m| m.identity == hero) {
            self.team.clear();
        } else {
            self.team.apply_members(pkt);
        }
        self.prune_team_prompt(hero);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_trade(&mut self, pkt: crate::trade::TradePacket, partner_name: Option<String>) {
        if pkt.action == 1 {
            self.pending_prompt = Some(PendingPrompt::TradeRequest {
                id: pkt.param,
                name: partner_name.unwrap_or_else(|| format!("Player {}", pkt.param)),
            });
        } else {
            if matches!(
                self.pending_prompt,
                Some(PendingPrompt::TradeRequest { .. })
            ) && matches!(pkt.action, 2..=5 | 16)
            {
                self.pending_prompt = None;
            }
            // MsgServer 0x48c38d sends 1056/4 without a separate silver update.
            // Use the acknowledged offers once, before the window is cleared.
            if pkt.action == 4
                && pkt.param == 0
                && self.trade.open
                && self.trade.own_accepted
                && self.trade.partner_accepted
            {
                if let Some(balance) = self.attributes.get_mut(&4)
                    && let Some(updated) = self.trade.completed_silver(*balance)
                {
                    *balance = updated;
                }
                self.settle_trade_items();
            }
            self.trade.apply_packet(pkt);
            if let Some(name) = partner_name
                && pkt.action == 3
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
        if self.booth.open && item.owner_id == self.booth.booth_id {
            self.booth.upsert_item(item);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn set_booth(&mut self, id: u32, own: bool, name: String) {
        self.booth = crate::booth::BoothState {
            open: id != 0,
            own_booth: own && id != 0,
            booth_id: id,
            owner_name: name,
            ..Default::default()
        };
        self.revision = self.revision.wrapping_add(1);
    }
    pub(crate) fn booth_action(&mut self, a: packet::Action) {
        if a.subtype == 132 && a.identity == self.booth.booth_id && self.booth.open {
            self.set_booth(0, false, String::new());
        } else if matches!(a.subtype, 111 | 113)
            && a.data != 0
            && let Some(c) = &self.character
            && c.identity == a.identity
            && (!self.booth.own_booth || self.booth.booth_id != a.data)
        {
            self.set_booth(a.data, true, c.name.clone());
            self.booth.facing = a.facing;
        }
    }
    pub(crate) fn sent_trade(&mut self, action: u16, param: u32) {
        match action {
            1 if matches!(self.pending_prompt,Some(PendingPrompt::TradeRequest{id,..}) if id==param) => {
                self.pending_prompt = None
            }
            2 => self.trade.clear(),
            6 => self.trade.own_items.push(param),
            7 => {
                self.trade.own_silver = param;
                self.trade.silver_pending = true;
            }
            13 => self.trade.own_emoney = param,
            10 => self.trade.own_accepted = true,
            _ => return,
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn guild_page(&mut self, cursor: u32, rows: Vec<crate::guild::GuildMember>) {
        if let Some(g) = &mut self.guild {
            g.members = rows;
            g.cursor = cursor;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn guild_string(&mut self, command: u8, id: u32, name: String) {
        self.guild_name(id, name);
        if matches!(command, 21 | 22) {
            self.guild_relation(id, command == 21, true);
        }
    }
    pub(super) fn refresh_guild_relations(&mut self) {
        let Some(g) = &mut self.guild else { return };
        for (ids, names) in [(&g.ally_ids, &mut g.allies), (&g.enemy_ids, &mut g.enemies)] {
            names.clear();
            names.extend(
                ids.iter()
                    .filter_map(|id| self.social.guild_names.get(id).cloned()),
            );
        }
    }
    fn guild_relation(&mut self, id: u32, ally: bool, add: bool) {
        let Some(g) = &mut self.guild else { return };
        if id == 0 || id == g.identity {
            return;
        }
        let ids = if ally {
            &mut g.ally_ids
        } else {
            &mut g.enemy_ids
        };
        if add {
            if ids.len() >= 32 || ids.contains(&id) {
                return;
            }
            ids.push(id);
        } else {
            ids.retain(|other| *other != id);
        }
        self.refresh_guild_relations();
        self.revision = self.revision.wrapping_add(1);
    }
    pub(crate) fn request_relation_name(&mut self, id: u32) -> bool {
        self.guild
            .as_ref()
            .is_some_and(|g| g.ally_ids.contains(&id) || g.enemy_ids.contains(&id))
            && self.request_guild_name(id)
    }
    pub fn apply_syndicate(&mut self, pkt: crate::guild::SyndicatePacket) {
        match pkt.action {
            1 | 2 if pkt.param != 0 => {
                if let Some(name) = pkt.name.filter(|n| !n.is_empty()) {
                    self.pending_prompt = Some(PendingPrompt::Guild {
                        id: pkt.param,
                        name,
                        invite: pkt.action == 2,
                    });
                }
            }
            3 => {
                // Leave guild.
                self.guild = None;
            }
            6 => {
                if let Some(name) = pkt.name {
                    self.guild_name(pkt.param, name);
                }
            }
            7..=10 => {
                // The native 12-byte form supplies only the other guild's ID.
                if let Some(name) = pkt.name {
                    self.guild_name(pkt.param, name);
                }
                self.guild_relation(pkt.param, pkt.action <= 8, matches!(pkt.action, 7 | 9));
                return;
            }
            _ => {}
        }
        self.revision = self.revision.wrapping_add(1);
    }
}
