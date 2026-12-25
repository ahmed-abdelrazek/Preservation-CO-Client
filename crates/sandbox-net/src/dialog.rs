//! Native NPC conversations. Choices and outcomes remain server-owned.
use crate::profile::TextEncoding;
use crate::{Result, packet};

#[derive(Clone, Debug)]
pub struct Message {
    pub data: u32,
    pub id: u16,
    pub link: u8,
    pub kind: u8,
    pub strings: Vec<String>,
    pub raw: Vec<u8>,
}
impl Message {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, TextEncoding::Gbk)
    }
    pub fn decode_with(bytes: &[u8], encoding: TextEncoding) -> Result<Self> {
        packet::sized(bytes, 2032, 16)?;
        let count = usize::from(bytes[12]);
        if count > 16 {
            return Err("Too many NPC dialog strings".into());
        }
        let mut cursor = 13;
        let mut strings = Vec::new();
        for _ in 0..count {
            let length = usize::from(*bytes.get(cursor).ok_or("Missing NPC text length")?);
            cursor += 1;
            let value = bytes
                .get(cursor..cursor + length)
                .ok_or("Truncated NPC text")?;
            if value.contains(&0) {
                return Err("Embedded NUL in NPC dialog".into());
            }
            strings.push(packet::decode_text(value, encoding)?);
            cursor += length;
        }
        if cursor + 3 != bytes.len() {
            return Err("Trailing NPC dialog data".into());
        }
        Ok(Self {
            data: packet::dword(bytes, 4)?,
            id: packet::word(bytes, 8)?,
            link: bytes[10],
            kind: bytes[11],
            strings,
            raw: bytes.to_vec(),
        })
    }
}
pub fn contact(identity: u32) -> Result<Vec<u8>> {
    if identity == 0 {
        return Err("Invalid NPC identity".into());
    }
    let mut bytes = vec![0; 16];
    bytes[..2].copy_from_slice(&16_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&2031_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&identity.to_le_bytes());
    Ok(bytes)
}
pub fn answer(link: u8, text: &str, limit: usize) -> Result<Vec<u8>> {
    answer_with(link, text, limit, TextEncoding::Gbk)
}
pub fn answer_with(link: u8, text: &str, limit: usize, encoding: TextEncoding) -> Result<Vec<u8>> {
    let encoded = packet::encode_short(text, limit.min(127), encoding)?;
    let mut bytes = vec![0; 16];
    bytes[2..4].copy_from_slice(&2032_u16.to_le_bytes());
    bytes[10] = link;
    bytes[11] = 101;
    if !text.is_empty() {
        bytes[12] = 1;
        bytes.truncate(13);
        bytes.push(encoded.len() as u8);
        bytes.extend_from_slice(&encoded);
        bytes.extend_from_slice(&[0; 3]);
    }
    let size = bytes.len() as u16;
    bytes[..2].copy_from_slice(&size.to_le_bytes());
    Ok(bytes)
}
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub revision: u64,
    pub npc: u32,
    pub epoch: u64,
    pub visible: bool,
    pub awaiting: bool,
    pub text: String,
    pub options: Vec<(u8, String)>,
    pub input: Option<(u8, usize, String)>,
    pub portrait: Option<(u16, u32)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub lookface: u16,
    pub kind: u16,
    pub epoch: u64,
    pub origin: [u16; 2],
    pub sent: u64,
}
impl Placement {
    pub(crate) fn current(self, m: crate::movement::Snapshot) -> bool {
        self.epoch == m.epoch
            && self.sent == m.sent
            && self.origin == m.destination()
            && m.step.is_none()
    }
    pub(crate) fn in_range(self, [x, y]: [u16; 2]) -> bool {
        x.abs_diff(self.origin[0]) <= 18 && y.abs_diff(self.origin[1]) <= 18
    }
    pub(crate) fn reply(self, [x, y]: [u16; 2]) -> Result<Vec<u8>> {
        if !self.in_range([x, y]) {
            return Err("Choose a tile within view.".into());
        }
        let mut b = vec![0; 20];
        b[..4].copy_from_slice(&[20, 0, 238, 7]);
        b[8..10].copy_from_slice(&x.to_le_bytes());
        b[10..12].copy_from_slice(&y.to_le_bytes());
        b[12..14].copy_from_slice(&self.lookface.to_le_bytes());
        Ok(b)
    }
}
#[derive(Clone, Default)]
pub struct Conversation {
    pub(crate) service: Option<services::Service>,
    pole_owner: Option<String>,
    gate: Option<(u16, u16, u16)>,
    contact_started: Option<std::time::Instant>,
    pub view: Snapshot,
    pub(crate) placement: Option<Placement>,
    active: bool,
    parts: usize,
    staging: Snapshot,
}
impl Conversation {
    pub fn begin(&mut self, npc: u32, epoch: u64) {
        let revision = self.view.revision.wrapping_add(1);
        self.placement = None;
        self.gate = None;
        self.service = None;
        self.pole_owner = None;
        self.contact_started = Some(std::time::Instant::now());
        self.view = Snapshot {
            revision,
            npc,
            epoch,
            awaiting: true,
            ..Snapshot::default()
        };
        self.staging = Snapshot::default();
        self.active = true;
        self.parts = 0;
    }
    pub(crate) fn begin_service(&mut self, map: u32, npc: &crate::packet::NpcInfo) {
        self.service = services::Service::at(map, npc);
        if matches!(self.service, Some(services::Service::Pole)) {
            self.pole_owner.clone_from(&npc.name);
        }
    }
    pub(crate) fn allow_write(
        &mut self,
        revision: u64,
        movement: Option<crate::movement::Snapshot>,
        entities: &crate::entities::Entities,
    ) -> bool {
        if !self.active || !self.view.awaiting || self.view.revision != revision {
            return false;
        }
        if movement.is_some_and(|m| {
            m.epoch == self.view.epoch
                && entities.npc_in_range(self.view.npc, m.location.x, m.location.y)
        }) {
            return true;
        }
        self.forget_npc(self.view.npc);
        false
    }
    pub(crate) fn forget_npc(&mut self, id: u32) {
        if self.active && self.view.npc == id {
            // A separate furniture-placement request can outlive its menu.
            let placement = self.placement.take();
            self.clear();
            self.placement = placement;
        }
    }
    pub(crate) fn pole_update(&mut self, npc: &crate::packet::NpcInfo) {
        // A capture can reuse the same runtime identity for a different guild.
        if matches!(self.service, Some(services::Service::Pole))
            && npc.guild_pole(1038)
            && (npc.identity != self.view.npc || npc.name != self.pole_owner)
        {
            self.clear();
        }
    }
    pub(crate) fn begin_gate(&mut self, now: std::time::Instant, npc: &crate::packet::NpcInfo) {
        self.gate = Some((npc.x, npc.y, npc.lookface));
        self.contact_started = Some(now);
    }
    pub(crate) fn gate_update(&mut self, id: u32, x: u16, y: u16, face: u16) {
        // The same tile may now hold a repaired gate with a new identity.
        if let Some((gx, gy, old)) = self.gate
            && (gx, gy) == (x, y)
            && (id != self.view.npc || old != face)
        {
            self.clear();
        }
    }
    // A contact can end with a server chat message or no response at all.
    // Discard incomplete initial pages locally without sending a reply.
    pub(crate) fn expire_contact(&mut self, now: std::time::Instant) -> bool {
        let Some(start) = self.contact_started else {
            return false;
        };
        if now.saturating_duration_since(start)
            < std::time::Duration::from_secs(if self.gate.is_some() && self.parts == 0 {
                3
            } else {
                8
            })
        {
            return false;
        }
        self.clear();
        true
    }
    pub fn clear(&mut self) {
        let revision = self.view.revision.wrapping_add(1);
        *self = Self::default();
        self.view.revision = revision;
    }
    pub fn receive(&mut self, message: Message) -> Result<()> {
        if !self.active {
            return Ok(());
        }
        self.parts += 1;
        if self.parts > 128 {
            return Err("NPC dialog exceeds packet bound".into());
        }
        let mut text = message.strings.join("");
        // Conquer 0x4e5215 stages both kinds as a selectable row. The
        // second operand of script action 111 stays server-owned.
        let choice = matches!(message.kind, 2 | 5);
        if self.view.npc == 30112 && choice {
            text = match text.replace('~', " ").trim() {
                "Can not open message" => "Deliver the sealed message",
                "Get the weapons." => "Supply a blade (levels 15–20)",
                "I'm willing to contribute." => "Give the blade for 32,000 EXP",
                _ => &text,
            }
            .to_owned();
        }
        if matches!(self.view.npc, 400 | 10000 | 10001 | 10022)
            && choice
            && matches!(
                text.replace('~', " ").trim(),
                "I want to take up office." | "I'm taking up the post."
            )
        {
            text = "Apply for promotion".to_owned();
        }
        if matches!(self.view.npc, 300500 | 3600) && choice {
            text = match text.replace('~', " ").trim() {
                "Warriors." => "Trojan",
                "Soldiers." => "Warrior",
                "Archers." => "Archer",
                "A watercourser." => "Water Taoist",
                "A fireman." => "Fire Taoist",
                "I'd like to pick a small size." => "Small build",
                "I'd like to pick the broad." => "Large build",
                "What's a Neo-Leon stone?" => "What is a Celestial Stone?",
                "Free Distribution Properties" => "How do I distribute attribute points?",
                "I want to be reborn." => "Show rebirth options",
                "God bless the reincarnation" => "Blessed rebirth",
                "Ordinary reincarnation" => "Ordinary rebirth",
                "What is God's reincarnation?" => "About blessed rebirth",
                "What's an ordinary reincarnation?" => "About ordinary rebirth",
                "And then God will come back." => "Review blessed rebirth",
                "You'll have to pay for the reincarnation." => "Start blessed rebirth",
                "I want God's refuge." => "Confirm equipment blessing",
                "Started a normal rebirth." => "Start ordinary rebirth",
                _ => &text,
            }
            .to_owned();
        }
        if self.view.npc == 10003 && (choice || message.kind == 3) {
            // Keep the server-issued link and input limit on translated choices.
            text = match text.replace('~', " ").trim() {
                "Creation of gangs" => "Create a guild",
                "The gang wants to call..." => "New guild name",
                "Other functions" => "More guild options",
                "Dismiss the gang." => "Disband the guild",
                "Gang contributions" => "Donate silver",
                "Master Zen Jean." => "Transfer leadership",
                "I'll pass you..." => "New guild leader's name",
                "I appoint..." => "New deputy's name",
                "I'll donate..." => "Silver to donate",
                "The name of the gang..." => "Guild name",
                "Appoint the deputy." => "Appoint a deputy",
                "Removal from office" => "Dismiss a deputy",
                "Gang foe." => "Declare an enemy guild",
                "Clear the tree enemy." => "Remove an enemy guild",
                "Gang alliance." => "Form an alliance",
                "Disarm the alliance." => "End an alliance",
                "The search gang." => "Look up a guild",
                "Dismissal of the name of the gang" => "Deputy's name",
                "The name of the rival gang..." => "Enemy guild name",
                "The name of the coalition gang..." => "Allied guild name",
                _ => &text,
            }
            .to_owned();
        }
        match message.kind {
            1 => self.staging.text.push_str(&text),
            2 | 5 => {
                if let Some(option) = self
                    .staging
                    .options
                    .iter_mut()
                    .find(|o| o.0 == message.link)
                {
                    option.1 = text;
                } else {
                    self.staging.options.push((message.link, text));
                }
            }
            3 => {
                self.staging.input =
                    Some((message.link, usize::from(message.id).clamp(1, 127), text))
            }
            4 => self.staging.portrait = Some((message.id, message.data)),
            100 => {
                let mut next = std::mem::take(&mut self.staging);
                let has_content = !next.text.trim().is_empty()
                    || !next.options.is_empty()
                    || next.input.is_some();
                if has_content && let Some(service) = self.service {
                    service.describe(&mut next);
                }
                if self.gate.is_some() {
                    let prompt = next.text.replace('~', " ");
                    let action = match prompt.trim() {
                        "Would you like to repair the damaged gate?" => {
                            Some("Yes. (100,000 guild silver)")
                        }
                        "The gate has been damaged. Do you want to fix it?" => {
                            next.text = "Repair the damaged gate for 100,000 guild silver?".into();
                            Some("Repair for 100,000 guild silver")
                        }
                        "Do you want to close the gate?" => Some("Close the gate"),
                        "Do you want to get into the gang map?"
                        | "Are you going to join the gang?" => {
                            next.text = "What would you like to do at the guild gate?".into();
                            Some("Enter the guild grounds")
                        }
                        _ => None,
                    };
                    if let Some(label) = action {
                        for (_, option) in &mut next.options {
                            match option.replace('~', " ").trim() {
                                "Yeah." | "Yes." => *option = label.into(),
                                "Open the gate." => *option = "Open the gate".into(),
                                "No, I'm just passing by." | "No, I'm fine." => {
                                    *option = "Cancel".into()
                                }
                                _ => {}
                            }
                        }
                    }
                }
                next.npc = self.view.npc;
                next.epoch = self.view.epoch;
                next.revision = self.view.revision.wrapping_add(1);
                next.visible = has_content;
                self.contact_started = None;
                self.view = next;
                self.parts = 0;
            }
            _ => {}
        }
        if self.staging.text.len() > 8192
            || self.staging.options.len() > 32
            || self.staging.options.iter().any(|o| o.1.len() > 1024)
        {
            return Err("NPC dialog exceeds presentation bounds".into());
        }
        Ok(())
    }
    pub fn reply(&mut self, revision: u64, link: u8, text: &str) -> Result<Vec<u8>> {
        self.reply_with(revision, link, text, TextEncoding::Gbk)
    }
    pub fn reply_with(
        &mut self,
        revision: u64,
        link: u8,
        text: &str,
        encoding: TextEncoding,
    ) -> Result<Vec<u8>> {
        if revision != self.view.revision
            || !self.active
            || !self.view.visible
            || self.view.awaiting
        {
            return Err("NPC dialog page is no longer current".into());
        }
        if link != 255
            && !self.view.options.iter().any(|o| o.0 == link)
            && self.view.input.as_ref().is_none_or(|i| i.0 != link)
        {
            return Err("NPC did not offer this choice".into());
        }
        let input = self.view.input.as_ref().filter(|i| i.0 == link);
        let bytes = answer_with(
            link,
            if input.is_some() { text } else { "" },
            input.map_or(0, |i| i.1),
            encoding,
        )?;
        self.view.visible = false;
        self.view.awaiting = true;
        self.view.revision = self.view.revision.wrapping_add(1);
        self.staging = Snapshot::default();
        self.parts = 0;
        if link == 255 {
            self.active = false;
        }
        Ok(bytes)
    }
    pub fn cancel(&mut self, revision: u64) -> Result<Option<Vec<u8>>> {
        if revision != self.view.revision {
            return Ok(None);
        }
        let active = self.active;
        self.clear();
        if active {
            Ok(Some(answer(255, "", 0)?))
        } else {
            Ok(None)
        }
    }
}

pub(crate) mod services;

#[test]
fn rebirth_choices_preserve_the_offered_link() {
    for (npc, label) in [(300500, "Trojan"), (3600, "Trojan"), (390, "Warriors.")] {
        let mut conversation = Conversation::default();
        conversation.begin(npc, 1);
        for kind in [2, 100] {
            conversation
                .receive(Message {
                    kind,
                    link: 42,
                    id: 0,
                    data: 0,
                    strings: vec!["Warriors.".into()],
                    raw: vec![],
                })
                .unwrap();
        }
        assert_eq!(conversation.view.options, [(42, label.to_owned())]);
    }
}
#[cfg(test)]
#[path = "tests/dialog.rs"]
mod tests;
