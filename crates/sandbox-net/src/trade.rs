//! Native Trade (`1056` `CMsgTrade` and `1008` mode `2` partner items).
use crate::{Result, packet};

#[cfg(test)]
#[path = "tests/multiplayer.rs"]
mod multiplayer;

pub const MAX_TRADE_ITEMS: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradePacket {
    pub param: u32,
    pub action: u16,
}

impl TradePacket {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1056, 12)?;
        if bytes.len() != 12 {
            return Err("Unexpected trade packet length".into());
        }
        Ok(Self {
            param: packet::dword(bytes, 4)?,
            action: packet::word(bytes, 8)?,
        })
    }

    pub fn encode(action: u16, param: u32) -> Vec<u8> {
        let mut bytes = vec![0_u8; 12];
        bytes[..2].copy_from_slice(&12_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1056_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&param.to_le_bytes());
        bytes[8..10].copy_from_slice(&action.to_le_bytes());
        bytes
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TradeState {
    pub open: bool,
    pub partner_id: u32,
    pub partner_name: String,
    pub level: u16,
    pub partner_rank: u32,
    pub partner_look: u32,
    pub own_items: Vec<u32>,
    pub partner_items: Vec<packet::ItemInfo>,
    pub own_silver: u32,
    pub(crate) silver_pending: bool,
    pub partner_silver: u32,
    pub own_emoney: u32,
    pub partner_emoney: u32,
    pub own_accepted: bool,
    pub partner_accepted: bool,
}

impl TradeState {
    pub(crate) fn completed_silver(&self, balance: u64) -> Option<u64> {
        if self.silver_pending {
            return None;
        }
        let remaining = u32::try_from(balance).ok()?.checked_sub(self.own_silver)?;
        remaining.checked_add(self.partner_silver).map(u64::from)
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn apply_packet(&mut self, pkt: TradePacket) {
        match pkt.action {
            3 => {
                // ShowWindow
                self.clear();
                self.open = true;
                self.partner_id = pkt.param;
            }
            2 | 4 | 5 | 16 => {
                // Only 4 completes the exchange. 5 cancels it.
                self.clear();
            }
            _ if !self.open => (),
            8 => {
                self.partner_silver = pkt.param;
            }
            9 => {
                self.own_silver = pkt.param;
                self.silver_pending = false;
            }
            14 => {
                self.own_emoney = pkt.param;
            }
            12 => self.partner_emoney = pkt.param,
            10 => {
                self.partner_accepted = true;
            }
            11 => {
                self.own_items.retain(|id| *id != pkt.param);
            }
            _ => {}
        }
    }

    pub fn add_partner_item(&mut self, item: packet::ItemInfo) {
        if !self.open || item.mode != 2 || item.identity == 0 || item.kind == 0 {
            return;
        }
        if let Some(existing) = self
            .partner_items
            .iter_mut()
            .find(|i| i.identity == item.identity)
        {
            *existing = item;
        } else if self.partner_items.len() < MAX_TRADE_ITEMS {
            self.partner_items.push(item);
        }
    }
}
