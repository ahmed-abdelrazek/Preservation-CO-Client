//! Native message board and broadcast list packets.
use crate::{Result, packet};
#[derive(Clone, Debug, Default)]
pub struct Board {
    pub index: u16,
    pub channel: u16,
    pub rows: Vec<(String, String, String)>,
}
pub(crate) fn request(channel: u16, index: u16, action: u8, name: &str) -> Result<Vec<u8>> {
    let name = packet::legacy(name)?;
    if !(2201..=2205).contains(&channel)
        || !matches!(action, 1 | 2 | 4)
        || name.len() > 15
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
pub(crate) fn board(b: &[u8]) -> Result<Option<Board>> {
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
    let mut pos = 10;
    let mut part = |max: usize| -> Result<String> {
        let n = *b.get(pos).ok_or("Missing board string")? as usize;
        pos += 1;
        if n > max {
            return Err("Oversized board field".into());
        }
        let s = packet::text(b.get(pos..pos + n).ok_or("Truncated board string")?)?;
        pos += n;
        Ok(s.replace('~', " "))
    };
    let mut rows = Vec::new();
    for _ in 0..b[9] / 3 {
        rows.push((part(16)?, part(64)?, part(16)?));
    }
    Ok(Some(Board {
        index: packet::word(b, 4)?,
        channel,
        rows,
    }))
}
pub(crate) fn query(mine: bool, index: u32) -> Vec<u8> {
    let mut b = vec![0; 15];
    b[0] = 15;
    b[2..4].copy_from_slice(&2050u16.to_le_bytes());
    b[4] = 1 + u8::from(mine);
    b[8..12].copy_from_slice(&index.to_le_bytes());
    b
}
pub(crate) fn queue(b: &[u8], rows: &mut Vec<(u8, String, String)>) -> Result<()> {
    packet::sized(b, 2051, 12)?;
    let kind = packet::dword(b, 4)?;
    let offset = packet::word(b, 8)?;
    let count = packet::word(b, 10)? as usize;
    if count > 10 || b.len() < 12 + 112 * count {
        return Err("Invalid broadcast row count".into());
    }
    let mut next = Vec::new();
    for row in b[12..].as_chunks::<112>().0.iter().take(count) {
        let field =
            |bytes: &[u8]| packet::text(bytes.split(|v| *v == 0).next().unwrap_or_default());
        next.push((
            kind as u8,
            field(&row[12..28])?,
            field(&row[32..112])?.replace('~', " "),
        ));
    }
    if offset == 0 {
        rows.clear();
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
        assert_eq!(rows[0], (1, "A".into(), "B".into()));
        bytes[10] = 2;
        assert!(queue(&bytes, &mut rows).is_err());
    }
}
