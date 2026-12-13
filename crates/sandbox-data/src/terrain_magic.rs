//! Native Conquer TME sequence records (0x48745e / 0x4875d4).
#[derive(Clone, Debug)]
pub struct Entry {
    pub effect: String,
    pub delay_ms: u32,
    pub parameter: i32,
    pub offset: [f32; 2],
    pub raw: [u8; 144],
}
#[derive(Clone, Debug)]
pub struct Sequence {
    pub entries: Vec<Entry>,
}
impl Entry {
    /// Native 0x491b55 quantizes the direction before scaling the distance.
    pub fn directed_offset(&self, delta: [f32; 2]) -> [f32; 2] {
        let length = delta[0].hypot(delta[1]);
        if length < 0.001 {
            return [0.; 2];
        }
        let ratio = if delta[1].abs() < 0.001 {
            2.
        } else {
            (delta[0] / delta[1]).abs().min(2.)
        };
        let scale = 16. + ratio * 8.;
        delta.map(|n| ((n / length * scale).trunc() * (self.offset[0] / 32.).abs()).trunc())
    }
}
impl Sequence {
    pub fn parse(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        let count =
            u32::from_le_bytes(bytes.get(..4).ok_or("Truncated TME header")?.try_into()?) as usize;
        if count > 256 || bytes.len() != 4 + count * 144 {
            return Err("Invalid native TME count/size".into());
        }
        let mut entries = Vec::with_capacity(count);
        for row in bytes[4..].as_chunks::<144>().0.iter() {
            let end = row[..128]
                .iter()
                .position(|b| *b == 0)
                .ok_or("Unterminated TME name")?;
            let effect = std::str::from_utf8(&row[..end])?;
            if effect.is_empty() || effect.len() > 127 || effect.chars().any(char::is_control) {
                return Err("Invalid TME effect name".into());
            }
            let word = |o| i32::from_le_bytes(row[o..o + 4].try_into().expect("checked TME row"));
            let delay = word(128);
            let x = word(136);
            let y = word(140);
            if !(0..=60_000).contains(&delay)
                || !(0..=60_000).contains(&word(132))
                || x.unsigned_abs() > 32_768
                || y.unsigned_abs() > 32_768
            {
                return Err("TME timing/offset outside bounded profile".into());
            }
            entries.push(Entry {
                effect: effect.to_owned(),
                delay_ms: delay as u32,
                parameter: word(132),
                offset: [-(x as f32), y as f32],
                raw: *row,
            });
        }
        Ok(Self { entries })
    }
}

#[cfg(test)]
#[path = "tests/terrain_magic.rs"]
mod tests;
