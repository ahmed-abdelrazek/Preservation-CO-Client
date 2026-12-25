//! CMsgPeerage, shared by the ranking window and the server's Peerage.dll.
use crate::{Result, packet};
pub const MINIMUM: u32 = 3_000_000;
pub const RANKS: [u32; 6] = [12, 9, 7, 5, 3, 1];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Page(u16),
    Minimum(u32),
    Donate(u32),
}
impl Request {
    pub(crate) fn encode(self) -> Result<Vec<u8>> {
        let (action, value) = match self {
            Self::Page(page) if page < 5 => (2, u32::from(page)),
            Self::Minimum(rank) if RANKS.contains(&rank) => (4, rank),
            Self::Donate(n) if n >= MINIMUM => (1, n),
            _ => return Err("Invalid nobility request".into()),
        };
        let mut b = vec![0; 24];
        b[0] = 24;
        b[2..4].copy_from_slice(&2064u16.to_le_bytes());
        b[4] = action;
        b[8..16].copy_from_slice(&u64::from(value).to_le_bytes());
        Ok(b)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub id: u32,
    pub gender: u32,
    pub display: u32,
    pub name: String,
    pub total: u64,
    pub rank: u32,
    pub index: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ranking {
    pub rows: Vec<Entry>,
    pub page: u16,
    pub pages: u16,
    pub minimum: Option<u64>,
    pub donation_reply: Option<String>,
}
impl Ranking {
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn receive(&mut self, b: &[u8]) -> Result<bool> {
        self.receive_with(b, crate::profile::TextEncoding::Gbk)
    }
    pub(crate) fn receive_with(
        &mut self,
        b: &[u8],
        encoding: crate::profile::TextEncoding,
    ) -> Result<bool> {
        packet::sized(b, 2064, 24)?;
        let action = packet::word(b, 4)?;
        match action {
            4 => {
                self.minimum = Some(u64::from_le_bytes(b[8..16].try_into()?));
                return Ok(true);
            }
            1 | 2 => {}
            _ => return Ok(false),
        }
        let count = b[16];
        if count > 10 || action == 1 && count != 1 {
            return Err("Invalid contribution count".into());
        }
        let mut rows = Vec::new();
        let mut offset = 17;
        for _ in 0..count {
            let n = usize::from(*b.get(offset).ok_or("Missing contribution row")?);
            offset += 1;
            let line = packet::decode_text(
                b.get(offset..offset + n).ok_or("Short contribution row")?,
                encoding,
            )?;
            offset += n;
            if action == 1 {
                let fields: Vec<_> = line.split_ascii_whitespace().collect();
                let [a, b, c, d, e] = fields.as_slice() else {
                    return Err("Invalid contribution receipt".into());
                };
                let _ = (
                    a.parse::<u32>()?,
                    b.parse::<u32>()?,
                    c.parse::<u64>()?,
                    d.parse::<u64>()?,
                    e.parse::<u32>()?,
                );
                self.donation_reply = Some(line);
                self.minimum = None;
                return Ok(true);
            }
            let parts: Vec<_> = line.split_ascii_whitespace().collect();
            let [id, gender, display, name, total, rank, index] = parts.as_slice() else {
                return Err("Invalid contribution row".into());
            };
            rows.push(Entry {
                id: id.parse()?,
                gender: gender.parse()?,
                display: display.parse()?,
                name: name.replace('~', " "),
                total: total.parse()?,
                rank: rank.parse()?,
                index: index.parse()?,
            });
        }
        let page = packet::word(b, 8)?;
        let pages = packet::word(b, 10)?;
        if page >= 5 || pages > 5 || !matches!(b.len() - offset, 0 | 7) {
            return Err("Invalid contribution page".into());
        }
        self.page = page;
        self.pages = pages;
        self.rows = rows;
        Ok(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requests_are_distinct_and_bounded() {
        assert!(Request::Donate(MINIMUM - 1).encode().is_err());
        assert!(Request::Page(5).encode().is_err());
        assert!(Request::Minimum(8).encode().is_err());
        for (request, action, value) in [
            (Request::Donate(MINIMUM), 1, MINIMUM),
            (Request::Page(2), 2, 2),
            (Request::Minimum(12), 4, 12),
        ] {
            let b = request.encode().unwrap();
            assert_eq!(b.len(), 24);
            assert_eq!(b[4], action);
            assert_eq!(packet::dword(&b, 8).unwrap(), value);
            assert!(b[12..].iter().all(|v| *v == 0));
        }
    }
    #[test]
    fn preserve_server_rows_and_reject_partial_replacements() {
        let mut r = Ranking::default();
        let mut b = Request::Page(0).encode().unwrap();
        b[10] = 1;
        b[16] = 2;
        for _ in 0..2 {
            let row = b"1100000 1 0 Tester 5000000001 12 0";
            b.insert(b.len() - 7, row.len() as u8);
            b.splice(b.len() - 7..b.len() - 7, row.iter().copied());
        }
        b[0] = b.len() as u8;
        r.receive(&b).unwrap();
        assert_eq!(r.rows.len(), 2);
        assert_eq!(r.rows[0].total, 5000000001);
        b[17] = 255;
        assert!(r.receive(&b).is_err());
        assert_eq!(r.rows.len(), 2);
        let mut m = Request::Minimum(9).encode().unwrap();
        m[8..16].copy_from_slice(&6300000000u64.to_le_bytes());
        r.receive(&m).unwrap();
        assert_eq!(r.minimum, Some(6300000000));
    }
}
