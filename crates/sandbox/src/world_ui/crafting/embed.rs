use super::super::*;
use sandbox_net::{items::Socket, packet::ItemInfo};

#[derive(Clone, Debug, Default)]
pub(in crate::world_ui) struct Selection {
    pub(super) gear: Option<u32>,
    gear_kind: u32,
    gem_kinds: [u32; 2],
    pub(super) sockets: [u8; 2],
    pub(super) gems: [Option<u32>; 2],
    selected: Option<usize>,
}
impl Selection {
    pub(super) fn prune(&mut self, owned: &[ItemInfo]) {
        let Some(id) = self.gear else { return };
        let Some(item) = owned.iter().find(|i| i.identity == id && i.slot == 0) else {
            *self = Self::default();
            return;
        };
        if item.kind != self.gear_kind || item.raw[24..26] != self.sockets {
            *self = Self::default();
            return;
        }
        for (idx, gem) in self.gems.iter_mut().enumerate() {
            if gem.is_some_and(|id| {
                !owned.iter().any(|i| {
                    i.slot == 0
                        && i.identity == id
                        && i.kind == self.gem_kinds[idx]
                        && !i.suspicious()
                })
            }) {
                *gem = None
            }
        }
    }
    pub(super) fn click(&mut self, action: Action) -> bool {
        match action {
            Action::CraftMainSlot => *self = Self::default(),
            Action::CraftGridSlot(i @ 0..=1) => {
                self.gems[i] = None;
                self.selected = (!matches!(self.sockets[i], 0 | 255)).then_some(i);
            }
            _ => return false,
        }
        true
    }
    pub(super) fn assign(
        &mut self,
        action: Action,
        item: &ItemInfo,
        owned: &[ItemInfo],
    ) -> std::result::Result<bool, &'static str> {
        match action {
            Action::CraftMainSlot => {
                if super::item_sort(item.kind) == 0 || item.raw[24..26] == [0, 0] {
                    return Err("Choose socketed equipment.");
                }
                *self = Self {
                    gear: Some(item.identity),
                    gear_kind: item.kind,
                    sockets: [item.raw[24], item.raw[25]],
                    ..Default::default()
                };
            }
            Action::CraftGridSlot(i @ 0..=1) => {
                let gear = self.gear.ok_or("Place the equipment first.")?;
                if self.gems[1 - i] == Some(item.identity) {
                    return Err("This gem is already selected.");
                }
                Socket::select(owned, gear, Some(item.identity), i as u8 + 1)
                    .map_err(|_| "Place a gem in an empty socket.")?;
                self.gems[i] = Some(item.identity);
                self.gem_kinds[i] = item.kind;
                self.selected = None;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
#[test]
fn changes_to_socket_inputs_cancel_only_stale_slots() {
    let mut gear = ItemInfo {
        identity: 1,
        kind: 420239,
        raw: [0; 44],
        slot: 0,
        mode: 1,
        color: 3,
    };
    gear.raw[24] = 255;
    let gem = ItemInfo {
        identity: 2,
        kind: 700013,
        ..gear.clone()
    };
    let mut bag = [gear, gem];
    let mut selection = Selection::default();
    selection
        .assign(Action::CraftMainSlot, &bag[0], &bag)
        .unwrap();
    selection
        .assign(Action::CraftGridSlot(0), &bag[1], &bag)
        .unwrap();
    bag[1].kind = 700023;
    selection.prune(&bag);
    assert_eq!(selection.gems, [None, None]);
    assert_eq!(selection.gear, Some(1));
    bag[0].kind = 420249;
    selection.prune(&bag);
    assert_eq!(selection.gear, None);
}
impl View {
    pub(in crate::world_ui) fn embedded_kind(&self, action: Action) -> Option<u32> {
        if let (Some(Panel::Embed(_)), Action::CraftGridSlot(i @ 0..=1)) = (self.panel, action) {
            let code = self.craft_ui.embed.sockets[i];
            if !matches!(code, 0 | 255) {
                return Some(700000 + u32::from(code));
            }
        }
        None
    }
    pub(in crate::world_ui) fn draw_embed_slot(
        &self,
        img: &mut RgbaImage,
        action: Action,
        rect: [f32; 4],
    ) {
        if let Action::CraftGridSlot(i @ 0..=1) = action {
            let state = &self.craft_ui.embed;
            if state.sockets[i] != 0 {
                self.art(img, "Dialog30", 0, rect[0] as i64, rect[1] as i64);
            }
            if let Some(kind) = self.embedded_kind(action) {
                self.item_icon(img, kind, 3, rect);
            }
            if state.selected == Some(i) {
                selection_border(img, rect)
            }
        }
    }
    pub(in crate::world_ui) fn submit_embed(&mut self, remove: bool) -> Command {
        let (Some(Panel::Embed(npc)), Some(status)) = (self.panel, self.status.as_ref()) else {
            return Command::None;
        };
        let state = &self.craft_ui.embed;
        let Some(gear) = state.gear else {
            return Command::Notice("Place socketed equipment first.".into());
        };
        if remove {
            let Some(i) = state.selected else {
                return Command::Notice("Select the embedded gem to remove.".into());
            };
            return match Socket::select(&status.items, gear, None, i as u8 + 1) {
                Ok(r) => self.open_prompt(prompt::Kind::Socket(npc, r)),
                Err(e) => Command::Notice(e.to_string()),
            };
        }
        let mut requests = Vec::new();
        for (i, gem) in state.gems.iter().enumerate() {
            if gem.is_some() {
                match Socket::select(&status.items, gear, *gem, i as u8 + 1) {
                    Ok(r) => requests.push(r),
                    Err(e) => return Command::Notice(e.to_string()),
                }
            }
        }
        if requests.is_empty() {
            return Command::Notice("Place a gem in an empty socket.".into());
        }
        Command::Socket(npc, requests)
    }
}
