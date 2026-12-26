//! 5065 Guide.dll packets. Relationships and rewards are server-owned.
use super::{PendingPrompt, State};
use crate::{Result, friends::MentorEntry, packet};

#[derive(Clone, Debug, Default)]
pub struct Guide {
    // Only a positive first 1017/37 entry activates scoring. A later 2066/6
    // may replace it, including with zero, until the server revokes it.
    pub confirmed_share: Option<u32>,
    // An explicit share update (including a clear) wins over roster refreshes.
    pub(crate) share_source: Option<u32>,
    // Ignore in-flight power updates after our mentor relationship ends.
    pub(super) awaiting_mentor: bool,
    pub rewards: Option<[u64; 3]>,
    pub today: Vec<(String, [u64; 3])>,
    // Guide 0x1000685b sends reset alone for an empty ranking, or
    // reset, rows and an end marker. Never publish a partial ranking.
    pending_today: Option<Vec<(String, [u64; 3])>>,
    pub students: Vec<(u32, MentorEntry)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    List,
    Rewards(bool),
    Students(u32),
    Claim(u8),
    Recruit(u32),
    Ask(u32),
    Leave(u32),
    Expel(u32),
    Reply(u32, u8, bool),
}
fn message(kind: u16, action: u8, size: u16) -> Vec<u8> {
    let mut b = vec![0; size as usize];
    b[..2].copy_from_slice(&size.to_le_bytes());
    b[2..4].copy_from_slice(&kind.to_le_bytes());
    b[4] = action;
    b
}
fn relation(action: u8, from: u32, to: u32, yes: bool) -> Result<Vec<u8>> {
    if from == 0 || to == 0 || from == to {
        return Err("Choose another player.".into());
    }
    let mut b = message(2065, action, 24);
    b[8..12].copy_from_slice(&from.to_le_bytes());
    b[12..16].copy_from_slice(&to.to_le_bytes());
    b[16] = u8::from(yes);
    Ok(b)
}
fn list(action: u8, id: u32) -> Vec<u8> {
    let mut b = message(2066, action, 72);
    b[8..12].copy_from_slice(&id.to_le_bytes());
    b
}
impl State {
    // A friend delta can precede the Guide roster. Ask for the relevant side
    // again without inferring shared power or changing a relationship.
    pub(crate) fn friend_update(&mut self, pkt: crate::friends::FriendPacket) -> Option<Vec<u8>> {
        let id = pkt.identity;
        let delta = matches!(pkt.action, 12 | 13);
        let previous = self.social.friends.get(&id).map(|p| p.online);
        self.apply_friend(pkt);
        if !delta || previous == Some(self.social.friends.get(&id)?.online) {
            return None;
        }
        let row = self.social.mentors.iter().find(|row| row.identity == id)?;
        Some(list(if row.is_mentor { 1 } else { 2 }, 0))
    }
}
pub(crate) fn reward_query(today: bool) -> Vec<u8> {
    message(2067, if today { 5 } else { 4 }, 40)
}
impl Request {
    pub(crate) fn packets(self, s: &super::Snapshot) -> Result<Vec<Vec<u8>>> {
        use Request::*;
        let hero = s.character.identity;
        let known = |id, master| {
            s.social
                .mentors
                .iter()
                .any(|p| p.identity == id && p.is_mentor == master)
        };
        let packet = match self {
            List => return Ok(vec![list(1, 0), list(2, 0)]),
            Rewards(today) => {
                return Ok(vec![list(2, 0), reward_query(today)]);
            }
            Students(id) if known(id, false) => list(4, id),
            Claim(i @ 0..=2)
                if s.social
                    .guide
                    .rewards
                    .is_some_and(|r| r[i as usize] >= if i == 2 { 100 } else { 1 }) =>
            {
                message(2067, i + 1, 40)
            }
            Recruit(id) => relation(1, hero, id, true)?,
            Ask(id) if !s.social.mentors.iter().any(|m| m.is_mentor) => {
                relation(2, hero, id, true)?
            }
            Leave(id) if known(id, true) => relation(3, hero, id, true)?,
            Expel(id) if known(id, false) => relation(4, hero, id, true)?,
            Reply(id, action @ (6 | 8 | 9), yes) if matches!(s.pending_prompt,Some(PendingPrompt::Mentor{id:peer,action:a,..}) if id==peer && a==action) => {
                relation(action, id, hero, yes)?
            }
            _ => return Err("The mentor information changed. Please check it again.".into()),
        };
        Ok(vec![packet])
    }
}

fn names(b: &[u8], at: usize, encoding: crate::profile::TextEncoding) -> Result<Vec<String>> {
    let mut pos = at + 1;
    let n = b[at];
    if n > 3 {
        return Err("Too many mentor names".into());
    }
    let max_len = match encoding {
        crate::profile::TextEncoding::Gbk => 16,
        crate::profile::TextEncoding::Utf8 => 63,
    };
    let mut names = Vec::new();
    for _ in 0..n {
        let len = usize::from(*b.get(pos).ok_or("Missing mentor name")?);
        pos += 1;
        if len > max_len {
            return Err("Invalid mentor name".into());
        }
        names.push(packet::decode_text(
            b.get(pos..pos + len).ok_or("Short mentor name")?,
            encoding,
        )?);
        pos += len;
    }
    Ok(names)
}
fn amounts(b: &[u8], at: usize) -> [u64; 3] {
    [
        u64::from_le_bytes(b[at..at + 8].try_into().unwrap()),
        u16::from_le_bytes([b[at + 8], b[at + 9]]) as u64,
        u16::from_le_bytes([b[at + 10], b[at + 11]]) as u64,
    ]
}
impl crate::friends::SocialLists {
    pub fn shared_power(&self) -> u32 {
        if let Some(shared) = self.guide.confirmed_share {
            return shared;
        }
        if let Some((_, shared)) = self.mentor_power {
            return shared;
        }
        if self.guide.share_source.is_some() {
            return 0;
        }
        self.mentors
            .iter()
            .find(|m| m.is_mentor && m.online)
            .map_or(0, |m| m.shared)
    }
}
impl State {
    pub(crate) fn invalidate_rewards(&mut self) {
        self.social.guide.rewards = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub(crate) fn guide_packet(&mut self, b: &[u8]) -> Result<()> {
        let Some(hero) = self.character.as_ref().map(|c| c.identity) else {
            return Ok(());
        };
        let kind = packet::word(b, 2)?;
        packet::sized(
            b,
            kind,
            match kind {
                2065 => 24,
                2066 => 72,
                2067 => 40,
                _ => return Ok(()),
            },
        )?;
        let a = b[4];
        let master = packet::dword(b, 8)?;
        let pupil = packet::dword(b, 12)?;
        match (kind, a) {
            (2065, 6 | 8 | 9) if pupil == hero && master != hero && master != 0 => {
                if let Some(name) = names(b, 20, self.encoding)?
                    .into_iter()
                    .next()
                    .filter(|s| !s.is_empty())
                {
                    self.pending_prompt = Some(PendingPrompt::Mentor {
                        id: master,
                        name,
                        action: a,
                    });
                }
            }
            (2065, 16) if hero == master || hero == pupil => {
                let peer = if hero == master { pupil } else { master };
                if matches!(self.pending_prompt, Some(PendingPrompt::Mentor { id, .. }) if id == peer)
                {
                    self.pending_prompt = None;
                }
                self.social
                    .mentors
                    .retain(|m| m.identity != master && m.identity != pupil);
                self.social.guide.students.retain(|(id, student)| {
                    *id != pupil && !(*id == master && student.identity == pupil)
                });
                if hero == pupil
                    && !self.social.mentors.iter().any(|m| m.is_mentor)
                    && self
                        .social
                        .guide
                        .share_source
                        .is_none_or(|id| id == master || id == 0)
                {
                    self.social.guide.awaiting_mentor = true;
                    self.social.guide.confirmed_share = None;
                    self.attributes.remove(&37);
                    self.social.guide.share_source = None;
                    self.social.mentor_power = None;
                    self.status_icons.remove(&44);
                }
            }
            (2066, 6) => return self.mentor_share(b),
            (2066, 1 | 2 | 4) => {
                let labels = names(b, 68, self.encoding)?;
                let mentor = a == 1;
                let id = if mentor { master } else { pupil };
                if id == 0 || id == hero || (mentor && pupil != hero) || (a == 2 && master != hero)
                {
                    return Ok(());
                }
                let Some(name) = labels.get(usize::from(!mentor)).filter(|s| !s.is_empty()) else {
                    return Ok(());
                };
                let row = MentorEntry {
                    identity: id,
                    name: name.clone(),
                    online: b[48] != 0,
                    is_mentor: mentor,
                    lookface: packet::dword(b, 16)?,
                    shared: packet::dword(b, 20)?,
                    date: packet::dword(b, 28)?,
                    level: b[32],
                    profession: b[33],
                    pk: packet::word(b, 34)? as i16,
                    spouse: labels.get(2).cloned().unwrap_or_default(),
                    contribution: amounts(b, 56),
                };
                if a == 4 {
                    // A delayed student page can arrive after the apprentice left.
                    if !self
                        .social
                        .mentors
                        .iter()
                        .any(|m| !m.is_mentor && m.identity == master)
                    {
                        return Ok(());
                    }
                    let rows = &mut self.social.guide.students;
                    rows.retain(|(owner, r)| *owner != master || r.identity != id);
                    if rows.len() < 128 {
                        rows.push((master, row));
                    }
                } else {
                    if mentor {
                        self.social.guide.awaiting_mentor = false;
                        // A local 1017 grant can precede the first roster. Bind
                        // it once so a later mentor switch clears the old grant.
                        if self.social.guide.share_source == Some(0) {
                            self.social.guide.share_source = Some(id);
                        }
                        if self
                            .social
                            .guide
                            .share_source
                            .is_some_and(|source| source != id)
                        {
                            self.social.guide.share_source = None;
                            self.social.guide.confirmed_share = None;
                            self.attributes.remove(&37);
                            self.social.mentor_power = None;
                        }
                        if self.social.guide.share_source.is_none() {
                            self.share_icon(row.online && row.shared > 0);
                        }
                    }
                    let rows = &mut self.social.mentors;
                    if let Some(old) = rows
                        .iter_mut()
                        .find(|p| p.identity == id || mentor && p.is_mentor)
                    {
                        *old = row
                    } else if rows.len() < 64 {
                        rows.push(row);
                    }
                }
            }
            (2067, 4) => self.social.guide.rewards = Some(amounts(b, 24)),
            (2067, 6) => {
                self.social.guide.today.clear();
                self.social.guide.pending_today = Some(Vec::new());
            }
            (2067, 5) => {
                if let Some(rows) = self.social.guide.pending_today.as_mut()
                    && rows.len() < 128
                    && let Some(name) = names(b, 36, self.encoding)?
                        .get(1)
                        .filter(|n| !n.is_empty())
                {
                    rows.push((name.clone(), amounts(b, 24)));
                }
                return Ok(());
            }
            (2067, 7) => {
                let Some(rows) = self.social.guide.pending_today.take() else {
                    return Ok(());
                };
                self.social.guide.today = rows;
            }
            _ => return Ok(()),
        }
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn friend_presence_refreshes_only_the_affected_guide_roster() {
        use crate::friends::FriendPacket;
        let mut s = hero_state();
        let mut p = FriendPacket::decode(&FriendPacket::encode(300, 15, "Peer").unwrap()).unwrap();
        assert!(s.friend_update(p.clone()).is_none());
        let mut roster = message(2066, 1, 76);
        roster[8..12].copy_from_slice(&300u32.to_le_bytes());
        roster[12..16].copy_from_slice(&1001u32.to_le_bytes());
        roster[68..74].copy_from_slice(b"\x01\x04Peer");
        s.guide_packet(&roster).unwrap();
        p.action = 12;
        p.name.clear();
        assert_eq!(s.friend_update(p.clone()), Some(list(1, 0)));
        assert!(!s.social.mentors[0].online);
        assert!(s.friend_update(p.clone()).is_none());
        s.social.mentors[0].is_mentor = false;
        p.action = 13;
        assert_eq!(s.friend_update(p.clone()), Some(list(2, 0)));
        p.action = 14;
        assert!(s.friend_update(p.clone()).is_none());
        p.identity = 0;
        p.action = 12;
        assert!(s.friend_update(p).is_none());
    }
    fn hero_state() -> State {
        let mut s = State::default();
        s.initialize(crate::packet::UserInfo {
            identity: 1001,
            name: "Hero".into(),
            mate: String::new(),
            lookface: 1003,
            level: 18,
            profession: 11,
            hair: 10,
            health: 97,
            raw: vec![0; 75],
        })
        .unwrap();
        s
    }
    #[test]
    fn roster_share_is_distinct_from_an_explicit_power_update() {
        let mut s = hero_state();
        let mut p = message(2066, 1, 76);
        p[8..12].copy_from_slice(&1002u32.to_le_bytes());
        p[12..16].copy_from_slice(&1001u32.to_le_bytes());
        p[20] = 9;
        p[24..28].copy_from_slice(&999999u32.to_le_bytes());
        p[48] = 1;
        p[68..74].copy_from_slice(b"\x01\x04Peer");
        s.guide_packet(&p).unwrap();
        assert_eq!(s.social.mentor_power, None);
        assert!(s.status_icons.contains_key(&44));
        assert_eq!(s.social.shared_power(), 9);
        assert_eq!(
            crate::battle_power::calculate(&s.snapshot().unwrap()).other,
            0
        );
        s.guide_packet(&relation(16, 1003, 1001, true).unwrap())
            .unwrap();
        assert!(s.status_icons.contains_key(&44));
        p[48] = 0;
        s.guide_packet(&p).unwrap();
        assert_eq!(s.social.shared_power(), 0);
        assert!(!s.status_icons.contains_key(&44));
        p[48] = 1;
        s.guide_packet(&p).unwrap();
        let mut update = p.clone();
        update[4] = 6;
        update[24..28].copy_from_slice(&282u32.to_le_bytes());
        update[12] = 0;
        s.guide_packet(&update).unwrap();
        assert_eq!(s.social.mentor_power, None);
        update[12] = p[12];
        s.guide_packet(&update).unwrap();
        assert_eq!(s.social.mentor_power, Some((282, 9)));
        update[20..28].fill(0);
        s.guide_packet(&update).unwrap();
        s.guide_packet(&p).unwrap();
        assert!(!s.status_icons.contains_key(&44));
        assert_eq!(s.social.shared_power(), 0);
        s.guide_packet(&relation(16, 1002, 1001, true).unwrap())
            .unwrap();
        assert!(s.social.mentors.is_empty());
        assert!(s.social.guide.share_source.is_none());
        update[20] = 9;
        update[24] = 127;
        s.guide_packet(&update).unwrap();
        assert_eq!(s.social.shared_power(), 0);
        assert!(!s.status_icons.contains_key(&44));
        s.guide_packet(&p).unwrap();
        s.guide_packet(&update).unwrap();
        assert_eq!(s.social.mentor_power, Some((127, 9)));
    }
    #[test]
    fn removed_apprentice_cannot_repopulate_the_student_list() {
        let mut s = State::default();
        s.initialize(crate::packet::UserInfo {
            identity: 1001,
            name: "Hero".into(),
            mate: String::new(),
            lookface: 1003,
            level: 120,
            profession: 15,
            hair: 10,
            health: 97,
            raw: vec![0; 75],
        })
        .unwrap();
        let row = |action, master: u32, pupil: u32| {
            let mut p = message(2066, action, 84);
            p[8..12].copy_from_slice(&master.to_le_bytes());
            p[12..16].copy_from_slice(&pupil.to_le_bytes());
            p[68..79].copy_from_slice(b"\x02\x04Hero\x04Peer");
            p
        };
        s.guide_packet(&row(2, 1001, 1002)).unwrap();
        let students = row(4, 1002, 1003);
        s.guide_packet(&students).unwrap();
        assert_eq!(s.social.guide.students.len(), 1);
        s.pending_prompt = Some(PendingPrompt::Mentor {
            id: 1002,
            name: "Peer".into(),
            action: 8,
        });
        s.guide_packet(&relation(16, 1001, 1002, true).unwrap())
            .unwrap();
        s.guide_packet(&students).unwrap();
        assert!(s.pending_prompt.is_none());
        assert!(s.social.guide.students.is_empty());
    }
    #[test]
    fn daily_ranking_is_separate_from_claims_and_discards_interrupted_rows() {
        let mut s = State::default();
        s.initialize(crate::packet::UserInfo {
            identity: 1001,
            name: "Hero".into(),
            mate: String::new(),
            lookface: 1003,
            level: 120,
            profession: 15,
            hair: 10,
            health: 97,
            raw: vec![0; 75],
        })
        .unwrap();
        let mut balance = message(2067, 4, 40);
        balance[24..32].copy_from_slice(&600u64.to_le_bytes());
        balance[32] = 1;
        balance[34] = 100;
        s.guide_packet(&balance).unwrap();
        let reset = message(2067, 6, 40);
        let end = message(2067, 7, 40);
        let mut row = message(2067, 5, 48);
        row[24] = 75;
        row[36..47].copy_from_slice(b"\x02\x04Hero\x04Peer");
        s.guide_packet(&reset).unwrap();
        s.guide_packet(&row).unwrap();
        assert!(s.social.guide.today.is_empty());
        s.guide_packet(&reset).unwrap();
        s.guide_packet(&row).unwrap();
        s.guide_packet(&end).unwrap();
        s.guide_packet(&row).unwrap();
        assert_eq!(s.social.guide.today, [("Peer".into(), [75, 0, 0])]);
        s.guide_packet(&reset).unwrap();
        assert!(s.social.guide.today.is_empty());
        assert_eq!(s.social.guide.rewards, Some([600, 1, 100]));
    }
    #[test]
    fn mentor_packet_shapes_and_bounds() {
        let mut invite = relation(1, 100, 200, true).unwrap();
        assert_eq!(&invite[..8], &[24, 0, 17, 8, 1, 0, 0, 0]);
        assert_eq!(&invite[8..20], &[100, 0, 0, 0, 200, 0, 0, 0, 1, 0, 0, 0]);
        assert!(relation(2, 100, 100, true).is_err());
        assert_eq!(list(2, 0).len(), 72);
        assert_eq!(message(2067, 4, 40).len(), 40);
        invite[20] = 1;
        invite[21] = 16;
        assert!(names(&invite, 20, crate::profile::TextEncoding::Gbk).is_err());
        assert_eq!(
            amounts(&[1, 0, 0, 0, 1, 0, 0, 0, 5, 0, 100, 0], 0),
            [4294967297, 5, 100]
        );
    }
}
