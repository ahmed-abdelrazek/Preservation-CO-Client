//! Native Player Booth (`1108` `CMsgItemInfoEx` and `1009`/`1010` booth actions).
use crate::{Result, packet};

pub const MAX_BOOTH_ITEMS: usize = 18;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoothItem {
    pub item_id: u32,
    pub owner_id: u32,
    pub price: u32,
    pub item_type: u32,
    pub amount: u16,
    pub limit: u16,
    pub mode: u8,
    pub ident: u8,
    pub pos: u8,
    pub gems: [u8; 2],
    pub plus: u8,
    pub bless: u8,
    pub enchant: u8,
    pub color: u8,
}

impl BoothItem {
    pub fn is_emoney(&self) -> bool {
        self.mode == 3
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1108, 52)?;
        Ok(Self {
            item_id: packet::dword(bytes, 4)?,
            owner_id: packet::dword(bytes, 8)?,
            price: packet::dword(bytes, 12)?,
            item_type: packet::dword(bytes, 16)?,
            amount: packet::word(bytes, 20)?,
            limit: packet::word(bytes, 22)?,
            mode: bytes[24],
            ident: bytes[25],
            pos: bytes[26],
            gems: [bytes[32], bytes[33]],
            plus: bytes[36],
            bless: bytes[37],
            enchant: bytes[38],
            color: bytes[44],
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoothState {
    pub open: bool,
    pub own_booth: bool,
    pub booth_id: u32,
    pub owner_name: String,
    pub hawk: String,
    pub items: Vec<BoothItem>,
}

impl BoothState {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn upsert_item(&mut self, item: BoothItem) {
        if ![1, 3].contains(&item.mode) {
            return;
        }
        if self.booth_id != 0 && self.booth_id != item.owner_id {
            self.items.clear();
        }
        self.open = true;
        self.booth_id = item.owner_id;
        if let Some(existing) = self.items.iter_mut().find(|i| i.item_id == item.item_id) {
            *existing = item;
        } else if self.items.len() < MAX_BOOTH_ITEMS {
            self.items.push(item);
        }
    }
}

pub fn encode_booth_action(action: u8, identity: u32, parameter: u32) -> Vec<u8> {
    crate::items::Action {
        identity,
        parameter,
        kind: u16::from(action),
        timestamp: 0,
    }
    .encode()
}
