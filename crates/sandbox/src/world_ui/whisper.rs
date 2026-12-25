//! Local private-chat window state. Network threads own the actual messages.
impl View {
    pub(in crate::world_ui) fn peer_spouse(&self) -> Option<&str> {
        let s = self.status.as_ref()?;
        let name = self.open_whisper_peer()?;
        let mate = s
            .social
            .whisper_profiles
            .get(&name.to_ascii_lowercase())
            .map(|p| p.spouse.as_str())
            .or_else(|| {
                s.social
                    .friends
                    .values()
                    .find(|f| f.name.eq_ignore_ascii_case(name))
                    .and_then(|f| s.social.info_cache.get(&f.identity))
                    .map(|i| i.mate.as_str())
            })?;
        (spouse_label(mate) != "--").then_some(mate)
    }
}
use super::*;

const MAX_PEERS: usize = 32;
const PAGE: usize = 9;
#[derive(Clone, Debug)]
struct Avatar {
    id: u64,
    name: String,
    lookface: u32,
    unread: bool,
    position: Option<[f32; 2]>,
    draft: String,
}
#[derive(Clone, Debug, Default)]
pub(in crate::world_ui) struct WhisperStrip {
    avatars: Vec<Avatar>,
    next: u64,
    seen: u64,
    concealed: bool,
    page: Option<usize>,
    flash: u64,
    active: Option<u64>,
    grab: Option<[f32; 2]>,
}
impl WhisperStrip {
    fn current(&self) -> Option<&Avatar> {
        self.avatars.iter().find(|a| Some(a.id) == self.active)
    }
    fn current_mut(&mut self) -> Option<&mut Avatar> {
        self.avatars.iter_mut().find(|a| Some(a.id) == self.active)
    }
    pub(super) fn switch(&mut self, name: &str, look: u32, input: &mut String) {
        self.grab = None;
        if let Some(old) = self.current_mut() {
            old.draft = std::mem::take(input);
        }
        self.active = None;
        self.remember(name, look, false);
        let peer = self
            .avatars
            .iter_mut()
            .find(|a| a.name.eq_ignore_ascii_case(name))
            .unwrap();
        self.active = Some(peer.id);
        *input = std::mem::take(&mut peer.draft);
    }
    pub(in crate::world_ui) fn remember(&mut self, name: &str, lookface: u32, unread: bool) {
        if let Some(index) = self
            .avatars
            .iter()
            .position(|a| a.name.eq_ignore_ascii_case(name))
        {
            let a = &mut self.avatars[index];
            if lookface != 0 {
                a.lookface = lookface;
            }
            a.unread = unread;
            if unread {
                let avatar = self.avatars.remove(index);
                self.avatars.push(avatar);
            }
            return;
        }
        if self.avatars.len() == MAX_PEERS {
            let first = usize::from(Some(self.avatars[0].id) == self.active);
            self.avatars.remove(first);
        }
        self.next = self.next.wrapping_add(1);
        self.avatars.push(Avatar {
            id: self.next,
            name: name.into(),
            lookface,
            unread,
            draft: String::new(),
            position: None,
        });
    }
    pub(super) fn remove(&mut self, name: &str) {
        if self
            .current()
            .is_some_and(|a| a.name.eq_ignore_ascii_case(name))
        {
            self.active = None;
        }
        self.avatars.retain(|a| !a.name.eq_ignore_ascii_case(name));
        self.page = None;
        self.grab = None;
    }
    pub(super) fn peer(&self, id: u64) -> Option<String> {
        self.avatars
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.name.clone())
    }
    pub(in crate::world_ui) fn conceal_flashing(&self) -> bool {
        self.concealed
    }
    pub(super) fn unread_flash(&self) -> u64 {
        self.flash
    }
    pub(super) fn reveal(&mut self) {
        self.concealed = false;
        self.page = None;
    }
    pub(super) fn toggle(&mut self) {
        self.concealed = !self.concealed;
        self.page = None;
    }
    pub(super) fn more(&mut self) {
        self.page = if self.page.is_none() { Some(0) } else { None };
    }
    pub(super) fn page(&mut self, next: bool) {
        let n = self.page.unwrap_or_default();
        self.page = Some(if next {
            (n + 1).min(self.avatars.len().saturating_sub(1) / PAGE)
        } else {
            n.saturating_sub(1)
        });
    }
    pub(super) fn close_list(&mut self) -> bool {
        self.page.take().is_some()
    }
    fn sync(&mut self, s: &Snapshot, active: Option<&str>) {
        let mut incoming: Vec<_> = s
            .whispers
            .iter()
            .filter_map(|thread| {
                let m = thread
                    .messages
                    .iter()
                    .rev()
                    .find(|m| m.sender.eq_ignore_ascii_case(&thread.peer))?;
                (m.id > self.seen).then_some((m.id, thread))
            })
            .collect();
        incoming.sort_unstable_by_key(|v| v.0);
        for (id, thread) in incoming {
            let unread = thread.unread != 0
                && active.is_none_or(|name| !name.eq_ignore_ascii_case(&thread.peer));
            self.remember(&thread.peer, thread.lookface, unread);
            self.seen = id;
            if unread {
                self.reveal();
            }
        }
    }
    pub(in crate::world_ui) fn cancel_drag(&mut self) {
        self.grab = None;
    }
}
fn bounded([x, y]: [f32; 2], width: u32, height: u32) -> [f32; 2] {
    [
        x.round().clamp(0., width.saturating_sub(449) as f32),
        y.round().clamp(0., height.saturating_sub(319) as f32),
    ]
}
pub(in crate::world_ui) fn portrait(look: u32) -> u32 {
    (look / 10_000) % 1000
}
fn lookup(s: &Snapshot, peer: &str) -> u32 {
    s.whispers
        .iter()
        .find(|w| w.peer.eq_ignore_ascii_case(peer))
        .map(|w| w.lookface)
        .filter(|l| *l != 0)
        .or_else(|| {
            s.social
                .friends
                .values()
                .find(|f| f.name.eq_ignore_ascii_case(peer))
                .map(|f| {
                    s.social
                        .info_cache
                        .get(&f.identity)
                        .map_or(f.lookface, |i| i.lookface)
                })
                .filter(|l| *l != 0)
        })
        .or_else(|| {
            s.team
                .members
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(peer))
                .map(|m| m.lookface)
        })
        .unwrap_or_default()
}
impl View {
    pub fn open_whisper_peer(&self) -> Option<&str> {
        if self.social_ui.whisper_minimized {
            None
        } else {
            self.social_ui.comm.peer.as_deref()
        }
    }
    pub(in crate::world_ui) fn update_whispers(&mut self, s: &Snapshot) {
        let ui = &mut self.social_ui;
        let active = if ui.whisper_minimized {
            None
        } else {
            ui.comm.peer.as_deref()
        };
        ui.comm.strip.sync(s, active);
    }
    pub(in crate::world_ui) fn peer_look(&self, peer: &str) -> u32 {
        let raw = self.status.as_ref().map_or(0, |s| lookup(s, peer));
        if raw != 0 {
            return raw;
        }
        self.social_ui
            .comm
            .strip
            .avatars
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(peer))
            .map_or(0, |a| a.lookface)
    }
    pub(super) fn whisper_origin(&self) -> [f32; 2] {
        bounded(
            self.social_ui
                .comm
                .strip
                .current()
                .and_then(|a| a.position)
                .unwrap_or([100., 0.]),
            self.width,
            self.height,
        )
    }
    pub(in crate::world_ui) fn start_whisper_drag(&mut self) {
        let [x, y] = self.whisper_origin();
        self.social_ui.comm.strip.grab = Some([self.cursor[0] - x, self.cursor[1] - y]);
    }
    pub(in crate::world_ui) fn move_whisper(&mut self, p: [f32; 2]) -> bool {
        let strip = &mut self.social_ui.comm.strip;
        let Some([dx, dy]) = strip.grab else {
            return false;
        };
        let next = bounded([p[0] - dx, p[1] - dy], self.width, self.height);
        if let Some(peer) = strip.current_mut()
            && peer.position != Some(next)
        {
            peer.position = Some(next);
            self.revision = self.revision.wrapping_add(1);
        }
        true
    }
    pub(in crate::world_ui) fn flash_whispers(&mut self) {
        let strip = &mut self.social_ui.comm.strip;
        let step_ms = if strip.conceal_flashing() { 100 } else { 300 };
        let tick = (self.status_epoch.elapsed().as_millis() / step_ms) as u64;
        if strip.flash != tick {
            strip.flash = tick;
            if strip.conceal_flashing()
                || (!strip.concealed && strip.avatars.iter().any(|a| a.unread))
            {
                self.revision = self.revision.wrapping_add(1);
            }
        }
    }
    pub(super) fn strip_controls(&self) -> Vec<Button> {
        let c = &self.social_ui.comm.strip;
        let mut buttons = Vec::new();
        let left = (self.width.saturating_sub(1024) / 2) as f32 + 610.;
        let top = self.height as f32 - 118.;
        let mut add = |action, rect: [f32; 4], art| {
            // Covered strip controls must not intercept clicks on the action tray.
            if self.actions_open
                && matches!(action, Conceal | Peer(_) | More)
                && rect[0] < left + 131.
            {
                return;
            }
            buttons.push(Button {
                action,
                rect,
                art,
                selected: false,
            })
        };
        add(Conceal, [left, top + 3., 18., 27.], "CSConceal");
        if c.concealed {
            return buttons;
        }
        let capacity = ((self.width as f32 - left - 54.) / 36.).floor().max(1.) as usize;
        for (i, a) in c.avatars.iter().rev().take(capacity).enumerate() {
            add(Peer(a.id), [left + 24. + 36. * i as f32, top, 32., 32.], "");
        }
        if c.avatars.len() > capacity {
            add(
                More,
                [left + 24. + 36. * capacity as f32, top + 5., 24., 22.],
                "CSMore",
            );
            if let Some(page) = c.page {
                let x = self.width as f32 - 185.;
                let y = 135.;
                add(List, [x, y, 183., 362.], "CSChatListGB01");
                add(More, [x + 157., y + 6., 18., 20.], "CSListCloseico");
                for (i, a) in c
                    .avatars
                    .iter()
                    .rev()
                    .skip(page * PAGE)
                    .take(PAGE)
                    .enumerate()
                {
                    add(
                        ListPeer(a.id),
                        [x + 12., y + 36. + i as f32 * 33., 158., 32.],
                        "",
                    );
                }
                if page > 0 {
                    add(ListPage(false), [x + 50., y + 334., 20., 22.], "CSPgle");
                }
                if (page + 1) * PAGE < c.avatars.len() {
                    add(ListPage(true), [x + 110., y + 334., 20., 22.], "CSPgri");
                }
            }
        }
        buttons
    }
    pub(super) fn draw_avatar(
        &self,
        image: &mut RgbaImage,
        id: u64,
        [x, y, _, _]: [f32; 4],
        list: bool,
    ) {
        let strip = &self.social_ui.comm.strip;
        let Some(a) = strip.avatars.iter().find(|a| a.id == id) else {
            return;
        };
        let pulse = a.unread && strip.flash.is_multiple_of(2);
        let dx = if pulse {
            if strip.flash.is_multiple_of(4) { 1 } else { -1 }
        } else {
            0
        };
        let left = x as i64 + dx;
        let top = y as i64 + i64::from(pulse);
        let key = format!("Face{}_bmp", portrait(a.lookface));
        if a.lookface != 0 && self.art.contains_key(&key) {
            self.art(image, &key, 1, left, top);
        } else {
            social_panels::draw_panel_box(
                image,
                [x, y, 32., 32.],
                [174, 148, 102, 255],
                [27, 51, 64, 255],
            );
            crate::labels::write_sized(
                image,
                &self.font,
                &a.name.chars().take(2).collect::<String>(),
                [x + 5., y + 7.],
                12.,
                WHITE,
            );
        }
        if pulse {
            self.art(image, "CSSashGloom", 0, left, top);
        }
        if list {
            crate::labels::write_sized(image, &self.font, &a.name, [x + 38., y + 7.], 12., GOLD);
        }
    }
    pub(in crate::world_ui) fn draw_private_portrait(
        &self,
        image: &mut RgbaImage,
        look: u32,
        x: i64,
        y: i64,
    ) {
        if look != 0 {
            self.art(image, &format!("Face{}_bmp", portrait(look)), 0, x, y);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn face_keeps_only_three_portrait_digits() {
        assert_eq!(portrait(10_421_003), 42);
        assert_eq!(portrait(421_003), 42);
    }
    #[test]
    fn conversations_keep_separate_drafts_and_positions() {
        let mut strip = WhisperStrip::default();
        let mut input = String::new();
        strip.switch("Alice", 123, &mut input);
        input.push_str("hello");
        strip.current_mut().unwrap().position = Some([33., 44.]);
        for i in 0..MAX_PEERS {
            strip.remember(&i.to_string(), 0, true);
        }
        strip.switch("31", 456, &mut input);
        assert!(input.is_empty());
        assert_eq!(strip.current().unwrap().position, None);
        strip.switch("ALICE", 0, &mut input);
        assert_eq!(input, "hello");
        assert_eq!(strip.current().unwrap().position, Some([33., 44.]));
        strip.remove("alice");
        strip.switch("Alice", 0, &mut input);
        assert!(input.is_empty());
        assert_eq!(strip.current().unwrap().position, None);
    }
    #[test]
    fn drag_stays_on_screen() {
        assert_eq!(bounded([-50., 600.], 1024, 768), [0., 449.]);
        assert_eq!(bounded([400., -40.], 800, 600), [351., 0.]);
    }
}
#[test]
fn returning_peer_surfaces_without_losing_identity() {
    let mut strip = WhisperStrip::default();
    strip.remember("Alice", 123, false);
    let id = strip.avatars[0].id;
    strip.remember("Bob", 456, false);
    strip.remember("ALICE", 0, true);
    assert_eq!(strip.avatars.len(), 2);
    let a = &strip.avatars[1];
    assert_eq!((a.id, a.lookface, a.unread), (id, 123, true));
}
