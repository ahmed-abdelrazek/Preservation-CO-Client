//! Native message board and broadcast list packets.
use crate::profile::TextEncoding;
use crate::{Result, packet};
#[derive(Clone, Debug, Default)]
pub struct Board {
    pub index: u16,
    pub channel: u16,
    pub rows: Vec<(String, String, String)>,
}
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn request(channel: u16, index: u16, action: u8, name: &str) -> Result<Vec<u8>> {
    request_with(channel, index, action, name, TextEncoding::Gbk)
}
pub(crate) fn request_with(
    channel: u16,
    index: u16,
    action: u8,
    name: &str,
    encoding: TextEncoding,
) -> Result<Vec<u8>> {
    let max_name = match encoding {
        TextEncoding::Gbk => 15,
        TextEncoding::Utf8 => 63,
    };
    let name = packet::encode_short(name, max_name, encoding)?;
    if !(2201..=2205).contains(&channel)
        || !matches!(action, 1 | 2 | 4)
        || name.len() > max_name
        || name.is_empty() != (action == 2)
    {
        return Err("Invalid board request".into());
    }
    let mut b = vec![0; 10];
    b[2..4].copy_from_slice(&1111u16.to_le_bytes());
    if action == 2 {
        b[4..6].copy_from_slice(&index.to_le_bytes());
    }
    b[6..8].copy_from_slice(&channel.to_le_bytes());
    b[8] = action;
    if !name.is_empty() {
        b[9] = 1;
        b.push(name.len() as u8);
        b.extend_from_slice(&name);
    }
    let size = b.len() as u16;
    b[..2].copy_from_slice(&size.to_le_bytes());
    Ok(b)
}
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn board(b: &[u8]) -> Result<Option<Board>> {
    board_with(b, TextEncoding::Gbk)
}
pub(crate) fn board_with(b: &[u8], encoding: TextEncoding) -> Result<Option<Board>> {
    packet::sized(b, 1111, 10)?;
    if b[8] != 3 {
        return Ok(None);
    }
    let channel = packet::word(b, 6)?;
    if !(2201..=2205).contains(&channel) {
        return Ok(None);
    }
    if !b[9].is_multiple_of(3) || b[9] > 60 {
        return Err("Invalid message board count".into());
    }
    let (max_name, max_msg) = match encoding {
        TextEncoding::Gbk => (16, 64),
        TextEncoding::Utf8 => (64, 255),
    };
    let mut pos = 10;
    let mut part = |max: usize| -> Result<String> {
        let n = *b.get(pos).ok_or("Missing board string")? as usize;
        pos += 1;
        if n > max {
            return Err("Oversized board field".into());
        }
        let s = packet::decode_text(
            b.get(pos..pos + n).ok_or("Truncated board string")?,
            encoding,
        )?;
        pos += n;
        Ok(s.replace('~', " "))
    };
    let mut rows = Vec::new();
    for _ in 0..b[9] / 3 {
        rows.push((part(max_name)?, part(max_msg)?, part(max_name)?));
    }
    Ok(Some(Board {
        index: packet::word(b, 4)?,
        channel,
        rows,
    }))
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedBroadcast {
    pub page: u32,
    pub id: u32,
    pub position: u32,
    pub sender_id: u32,
    pub sender: String,
    pub points: u32,
    pub text: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Promotion {
    pub id: u32,
    pub position: u32,
    pub first: bool,
}
impl Promotion {
    pub fn cost(self) -> u64 {
        if self.first { 15 } else { 5 }
    }
    pub fn target(self) -> u32 {
        if self.first {
            1
        } else {
            self.position.saturating_sub(5) + 1
        }
    }
    pub fn packet(self, hero: u32, cp: u64, queue: &[QueuedBroadcast]) -> Result<Vec<u8>> {
        if self.position == 0
            || self.id == 0
            || !queue.iter().any(|row| {
                row.id == self.id && row.sender_id == hero && row.position == self.position
            })
        {
            return Err("Your broadcast has moved. Refresh the queue.".into());
        }
        if cp < self.cost() {
            return Err("You don't have enough CPs for an urgent broadcast.".into());
        }
        Ok(request_pigeon(if self.first { 4 } else { 5 }, self.id))
    }
}
pub(crate) fn query(mine: bool, index: u32) -> Vec<u8> {
    request_pigeon(1 + u8::from(mine), index)
}
fn request_pigeon(action: u8, index: u32) -> Vec<u8> {
    let mut b = vec![0; 15];
    b[0] = 15;
    b[2..4].copy_from_slice(&2050u16.to_le_bytes());
    b[4] = action;
    b[8..12].copy_from_slice(&index.to_le_bytes());
    b
}
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn queue(b: &[u8], rows: &mut Vec<QueuedBroadcast>) -> Result<()> {
    queue_with(b, rows, TextEncoding::Gbk)
}
pub(crate) fn queue_with(
    b: &[u8],
    rows: &mut Vec<QueuedBroadcast>,
    encoding: TextEncoding,
) -> Result<()> {
    packet::sized(b, 2051, 12)?;
    let page = packet::dword(b, 4)?;
    let offset = packet::word(b, 8)?;
    let count = packet::word(b, 10)? as usize;
    if count > 10 || b.len() < 12 + 112 * count {
        return Err("Invalid broadcast row count".into());
    }
    let mut next = Vec::new();
    for row in b[12..].as_chunks::<112>().0.iter().take(count) {
        let field = |bytes: &[u8]| {
            packet::decode_text(
                bytes.split(|v| *v == 0).next().unwrap_or_default(),
                encoding,
            )
        };
        next.push(QueuedBroadcast {
            page,
            id: packet::dword(row, 0)?,
            position: packet::dword(row, 4)?,
            sender_id: packet::dword(row, 8)?,
            sender: field(&row[12..28])?,
            points: packet::dword(row, 28)?,
            text: field(&row[32..112])?.replace('~', " "),
        });
    }
    if offset == 0 {
        rows.clear();
    }
    if usize::from(offset) != rows.len() || rows.iter().any(|r| r.page != page) {
        return Ok(());
    }
    rows.extend(next);
    rows.truncate(10);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn board_wire() {
        assert_eq!(
            request(2201, 10, 2, "").unwrap(),
            [10, 0, 87, 4, 10, 0, 153, 8, 2, 0]
        );
        assert_eq!(
            request(2205, 10, 4, "A").unwrap(),
            [12, 0, 87, 4, 0, 0, 157, 8, 4, 1, 1, 65]
        );
        assert!(request(2205, 10, 1, "").is_err());
        let mut b = [16, 0, 87, 4, 0, 0, 153, 8, 3, 3, 1, 65, 1, 66, 1, 67];
        assert_eq!(board(&b).unwrap().unwrap().rows[0].1, "B");
        b[14] = 2;
        assert!(board(&b).is_err());
    }
    #[test]
    fn queue_wire() {
        assert_eq!(
            query(true, 10),
            [15, 0, 2, 8, 2, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0]
        );
        let mut bytes = vec![0; 124];
        bytes[..12].copy_from_slice(&[124, 0, 3, 8, 1, 0, 0, 0, 0, 0, 1, 0]);
        bytes[24] = 65;
        bytes[44] = 66;
        let mut rows = vec![];
        queue(&bytes, &mut rows).unwrap();
        assert_eq!(
            (&*rows[0].sender, &*rows[0].text, rows[0].page),
            ("A", "B", 1)
        );
        rows[0].id = 13;
        rows[0].sender_id = 9;
        rows[0].position = 7;
        let mut p = Promotion {
            id: 13,
            position: 7,
            first: false,
        };
        assert!(p.packet(1, 50, &rows).is_err());
        assert_eq!(
            p.packet(9, 5, &rows).unwrap()[4..12],
            [5, 0, 0, 0, 13, 0, 0, 0]
        );
        p.first = true;
        assert!(p.packet(9, 14, &rows).is_err());
        assert_eq!(p.packet(9, 15, &rows).unwrap()[4], 4);
        rows[0].position = 6;
        assert!(p.packet(9, 15, &rows).is_err());
        bytes[10] = 2;
        assert!(queue(&bytes, &mut rows).is_err());
    }
}
