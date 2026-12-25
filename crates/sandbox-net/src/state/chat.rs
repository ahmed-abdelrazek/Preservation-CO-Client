use super::*;
impl State {
    pub(crate) fn clear_scores(&mut self) {
        self.scores_updated = None;
        if !self.social.score_rows.is_empty() {
            self.social.score_rows.clear();
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn expire_scores(&mut self, now: std::time::Instant) {
        // Conquer 0x4c77fa draws through elapsed millisecond 60,000.
        if self
            .scores_updated
            .is_some_and(|at| now.saturating_duration_since(at).as_millis() > 60_000)
        {
            self.clear_scores();
        }
    }
    fn score_row(&mut self, first: bool, text: String) {
        if first {
            self.clear_scores();
        }
        if !text.is_empty() && self.social.score_rows.len() < 5 {
            self.social.score_rows.push(text);
            self.scores_updated = Some(std::time::Instant::now());
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn invalidate_queue(&mut self) {
        self.queue.clear();
        self.revision = self.revision.wrapping_add(1);
    }
    /// Native Conquer.exe CGameMsg (0x47d43b / 0x47c29f / 0x47ac60): 3 top-left
    /// system slots with 15s lifetime; repeating an active notice flashes it
    /// red/black for 3s instead of adding a duplicate entry.
    pub fn push_system_notice_at(&mut self, text: String, now: std::time::Instant) -> Result<()> {
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        self.system_notices.retain(|n| {
            now.saturating_duration_since(n.created) < std::time::Duration::from_secs(15)
        });
        if let Some(existing) = self.system_notices.iter_mut().find(|n| n.text == text) {
            existing.created = now;
            existing.flash_until = Some(now + std::time::Duration::from_secs(3));
            self.revision = self.revision.wrapping_add(1);
            return Ok(());
        }
        self.system_notice_sequence = self.system_notice_sequence.wrapping_add(1);
        if self.system_notices.len() >= 3 {
            self.system_notices.remove(0);
        }
        self.system_notices.push(SystemNotice {
            id: self.system_notice_sequence,
            personal: false,
            color: 0xff0000,
            text,
            created: now,
            flash_until: None,
        });
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn push_system_notice(&mut self, text: String) -> Result<()> {
        self.push_system_notice_at(text, std::time::Instant::now())
    }
    pub(crate) fn blocked_hawk(&self, name: &str) -> bool {
        self.blacklist.iter().any(|n| n.eq_ignore_ascii_case(name))
    }
    // Conquer stores channel 2104 on the actor, outside chat history.
    pub(crate) fn local_hawk(&mut self, talk: &crate::creation::Talk) -> bool {
        if self
            .character
            .as_ref()
            .is_none_or(|c| c.name != talk.sender)
        {
            return false;
        }
        if self.booth.own_booth && self.booth.hawk != talk.message {
            self.booth.hawk = talk.message.replace('~', " ");
            self.revision = self.revision.wrapping_add(1);
        }
        true
    }
    pub(crate) fn sent_chat(&mut self, talk: crate::creation::Talk) -> Result<()> {
        if talk.channel == 2104 {
            self.local_hawk(&talk);
            return Ok(());
        }
        let previous = self.message_sequence;
        self.record_chat(talk)?;
        if previous != self.message_sequence
            && let Some(msg) = self.messages.last()
        {
            if self.sent_chat.len() >= 32 {
                self.sent_chat.remove(0);
            }
            self.sent_chat
                .push((std::time::Instant::now(), msg.clone()));
        }
        Ok(())
    }
    /// Native Conquer.exe CGameMsg (0x47d43b / 0x47c9cd / 0x47ac60): channel
    /// 2011 (`_TXTATR_GM`) uses a dedicated single-slot center queue outside
    /// bottom-left chat history.
    pub fn set_gm_notice_at(
        &mut self,
        talk: crate::creation::Talk,
        style: u16,
        now: std::time::Instant,
    ) -> Result<()> {
        let text = talk.message.replace('~', " ");
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        if !talk.sender.is_empty()
            && self
                .blacklist
                .iter()
                .any(|b| b.eq_ignore_ascii_case(&talk.sender))
        {
            return Ok(());
        }
        let personal = self.character.as_ref().is_some_and(|hero| {
            !hero.name.is_empty()
                && [&talk.sender, &talk.recipient, &text]
                    .iter()
                    .any(|s| s.contains(&hero.name))
        });
        self.system_notice_sequence = self.system_notice_sequence.wrapping_add(1);
        self.gm_notice = Some(GmNotice {
            id: self.system_notice_sequence,
            sender: talk.sender,
            recipient: talk.recipient,
            text,
            created: now,
            flash: style & 2 != 0,
            personal,
            color: talk.color,
        });
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub(crate) fn received_chat(&mut self, talk: crate::creation::Talk, style: u16) -> Result<()> {
        if talk.channel == 2011 {
            return self.set_gm_notice_at(talk, style, std::time::Instant::now());
        }
        if talk.channel != 2005 {
            return self.talk(talk);
        }
        let now = std::time::Instant::now();
        let personal = self.character.as_ref().is_some_and(|hero| {
            !hero.name.is_empty()
                && [&talk.sender, &talk.recipient, &talk.message]
                    .iter()
                    .any(|s| s.contains(&hero.name))
        });
        let text = talk.message.replace('~', " ");
        self.push_system_notice_at(text.clone(), now)?;
        if let Some(n) = self.system_notices.iter_mut().find(|n| n.text == text) {
            n.personal = personal;
            n.color = talk.color;
            if style & 2 != 0 {
                n.flash_until = Some(now + std::time::Duration::from_secs(3));
            }
        }
        Ok(())
    }
    pub fn talk(&mut self, talk: crate::creation::Talk) -> Result<()> {
        self.sent_chat.retain(|(at, _)| at.elapsed().as_secs() < 5);
        if let Some(i) = self.sent_chat.iter().position(|(_, m)| {
            m.channel == talk.channel
                && m.sender == talk.sender
                && m.recipient == talk.recipient
                && m.text == talk.message
        }) {
            self.sent_chat.remove(i);
            return Ok(());
        }
        self.record_chat(talk)
    }
    pub(crate) fn whisper_profile(&mut self, names: &[String]) {
        let [name, detail] = names else { return };
        if name.is_empty() || name.len() > 60 {
            return;
        }
        let Some(profile) = crate::friends::WhisperProfile::parse(detail) else {
            return;
        };
        let profiles = &mut self.social.whisper_profiles;
        let key = name.to_ascii_lowercase();
        if profiles.len() >= 32 && !profiles.contains_key(&key) {
            profiles.pop_first();
        }
        profiles.insert(key, profile);
        self.revision = self.revision.wrapping_add(1);
    }
    pub(crate) fn communication(&mut self, bytes: &[u8]) -> Result<()> {
        match packet::word(bytes, 2)? {
            1111 => {
                if let Some(board) = crate::communication::board_with(bytes, self.encoding)? {
                    self.board = board
                }
            }
            2050 => {
                packet::sized(bytes, 2050, 12)?;
                let rank = packet::dword(bytes, 8)?;
                let place = match bytes[4] {
                    3 | 5 => rank,
                    4 => 1,
                    _ => return Ok(()),
                };
                self.queue.clear();
                self.broadcast_rank = Some((self.revision.wrapping_add(1), place));
            }
            2051 => crate::communication::queue_with(bytes, &mut self.queue, self.encoding)?,
            _ => return Ok(()),
        }
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub(super) fn record_chat(&mut self, talk: crate::creation::Talk) -> Result<()> {
        let text = talk.message.replace('~', " ");
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        if matches!(talk.channel, 2108 | 2109) && talk.system() {
            self.score_row(talk.channel == 2108, text);
            return Ok(());
        }
        if talk.channel == 2005 {
            return self.push_system_notice(text);
        }
        if talk.channel == 2011 {
            return self.set_gm_notice_at(talk, 0, std::time::Instant::now());
        }
        if !talk.sender.is_empty()
            && self
                .blacklist
                .iter()
                .any(|b| b.eq_ignore_ascii_case(&talk.sender))
        {
            return Ok(());
        }
        self.message_sequence = self.message_sequence.wrapping_add(1);
        let msg = ChatMessage {
            sender_lookface: talk.sender_lookface,
            id: self.message_sequence,
            channel: talk.channel,
            color: talk.color,
            sender: talk.sender,
            recipient: talk.recipient,
            text,
        };
        if (2201..=2205).contains(&msg.channel) {
            self.social.board_body = Some(msg);
            self.revision = self.revision.wrapping_add(1);
            return Ok(());
        }
        if talk.channel == 2111
            && let Some(guild) = &mut self.guild
        {
            guild.bulletin = msg.text.clone();
        }

        if talk.channel == 2001 {
            let hero_name = self.character.as_ref().map_or("", |c| c.name.as_str());
            let incoming = !msg.sender.is_empty() && msg.sender != hero_name;
            let peer = if incoming {
                msg.sender.clone()
            } else {
                msg.recipient.clone()
            };
            if !peer.is_empty() {
                self.push_whisper_message(&peer, msg.clone(), incoming);
            }
        }
        if talk.channel == 2500 {
            self.queue.clear();
            if self.broadcasts.len() >= 32 {
                self.broadcasts.remove(0);
            }
            self.broadcasts.push(msg.clone());
        }
        if self.messages.len() >= 32 {
            self.messages.remove(0);
        }
        self.messages.push(msg);
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn message(&mut self, text: String) -> Result<()> {
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        self.message_sequence = self.message_sequence.wrapping_add(1);
        if self.messages.len() >= 32 {
            self.messages.remove(0);
        }
        self.messages.push(ChatMessage {
            sender_lookface: 0,
            id: self.message_sequence,
            channel: 2005,
            color: 0xffff_ff00,
            sender: String::new(),
            recipient: String::new(),
            text,
        });
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
}
