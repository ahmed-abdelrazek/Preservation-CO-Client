//! Native Player Booth (`1108` `CMsgItemInfoEx` and `1009`/`1010` booth actions).
use crate::{Result, packet};

pub const LOCK_WARNING: &str = "This equipment is locked. It can’t be sold in the booth.";
pub const MAX_BOOTH_ITEMS: usize = 20;
pub fn validate_hawk(text: &str) -> Result<()> {
    validate_hawk_with(text, crate::profile::TextEncoding::Gbk)
}
pub fn validate_hawk_with(text: &str, encoding: crate::profile::TextEncoding) -> Result<()> {
    let max_bytes = match encoding {
        crate::profile::TextEncoding::Gbk => 64,
        crate::profile::TextEncoding::Utf8 => 192,
    };
    if text.trim().is_empty() || crate::creation::chat_bytes_with(text, encoding)?.len() > max_bytes
    {
        return Err(format!("Enter a hawk message of 1 to {max_bytes} encoded bytes.").into());
    }
    Ok(())
}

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
    pub(crate) fn check_price(&self, silver: Option<u64>, cp: Option<u64>) -> Result<()> {
        if !(1..=i32::MAX as u32).contains(&self.price) {
            return Err("This listing has an invalid price.".into());
        }
        let (available, error) = if self.is_emoney() {
            (cp, "Not enough CPs.")
        } else {
            (silver, "Not enough silver.")
        };
        if available.ok_or("Wait for your balance.")? < u64::from(self.price) {
            return Err(error.into());
        }
        Ok(())
    }
    pub fn is_emoney(&self) -> bool {
        self.mode == 3
    }

    pub fn listing(i: &packet::ItemInfo, owner_id: u32, price: u32, cp: bool) -> Self {
        let b = &i.raw;
        Self {
            item_id: i.identity,
            owner_id,
            price,
            item_type: i.kind,
            amount: u16::from_le_bytes([b[12], b[13]]),
            limit: u16::from_le_bytes([b[14], b[15]]),
            mode: if cp { 3 } else { 1 },
            ident: b[17],
            pos: i.slot,
            gems: [b[24], b[25]],
            plus: b[28],
            bless: b[29],
            enchant: b[30],
            color: i.color as u8,
        }
    }

    pub fn preview(&self) -> packet::ItemInfo {
        let mut raw = [0; 44];
        raw[12..14].copy_from_slice(&self.amount.to_le_bytes());
        raw[14..16].copy_from_slice(&self.limit.to_le_bytes());
        raw[17] = self.ident;
        raw[24..26].copy_from_slice(&self.gems);
        raw[28..31].copy_from_slice(&[self.plus, self.bless, self.enchant]);
        packet::ItemInfo {
            raw,
            identity: self.item_id,
            kind: self.item_type,
            slot: self.pos,
            color: u16::from(self.color),
            mode: 2,
        }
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
    pub facing: u16,
    pub owner_name: String,
    pub hawk: String,
    pub items: Vec<BoothItem>,
    pub pending: std::collections::BTreeMap<u32, std::time::Instant>,
}

impl BoothState {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn upsert_item(&mut self, item: BoothItem) {
        if !self.open
            || item.owner_id != self.booth_id
            || item.item_id == 0
            || item.item_type == 0
            || ![1, 3].contains(&item.mode)
        {
            return;
        }
        self.pending.remove(&item.item_id);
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
#[test]
fn buyer_checks_only_the_requested_currency() {
    let mut raw = [0; 52];
    raw[..2].copy_from_slice(&52u16.to_le_bytes());
    raw[2..4].copy_from_slice(&1108u16.to_le_bytes());
    raw[12..16].copy_from_slice(&500u32.to_le_bytes());
    raw[24] = 1;
    let mut item = BoothItem::decode(&raw).unwrap();
    assert!(item.check_price(Some(500), None).is_ok());
    assert!(item.check_price(Some(499), Some(1000)).is_err());
    item.mode = 3;
    assert!(item.check_price(Some(1000), Some(499)).is_err());
    assert!(item.check_price(None, Some(500)).is_ok());
    item.price = 0;
    assert!(item.check_price(Some(500), Some(500)).is_err());
}
