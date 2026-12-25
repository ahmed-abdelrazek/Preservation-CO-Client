//! Bounded native wire fields; no UI or socket ownership.
use crate::Result;
use crate::profile::TextEncoding;
use encoding_rs::GBK;

pub const EMBEDDED_P: &str = "E7A69EBDF105F2A6BBDEAD7E798F76A209AD73FB466431E2E7352ED262F8C558F10BEFEA977DE9E21DCEE9B04D245F300ECCBBA03E72630556D011023F9E857F";
pub const NATIVE_P: &str = "C87E3BD3B770698EFC62DFD3EA5D80814E07301A564B2271410A349574866DC69EE44E523E85BA371CC5772C97B202B519638962E2EF8CAB127F866929845B43";
pub fn encode_short(text: &str, max_bytes: usize, encoding: TextEncoding) -> Result<Vec<u8>> {
    match encoding {
        TextEncoding::Gbk => {
            let (bytes, _, failed) = GBK.encode(text);
            if failed || bytes.len() > max_bytes || bytes.iter().any(|b| *b == 0 || *b < 32) {
                return Err("Text exceeds original byte limit or encoding".into());
            }
            Ok(bytes.into_owned())
        }
        TextEncoding::Utf8 => {
            let bytes = text.as_bytes();
            if bytes.len() > max_bytes || text.chars().any(char::is_control) {
                return Err("Text exceeds UTF-8 byte limit or contains control characters".into());
            }
            Ok(bytes.to_vec())
        }
    }
}
pub fn legacy(text: &str) -> Result<Vec<u8>> {
    encode_short(text, 15, TextEncoding::Gbk)
}
pub fn word(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        bytes
            .get(offset..offset + 2)
            .ok_or("Truncated packet word")?
            .try_into()?,
    ))
}
pub fn dword(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or("Truncated packet dword")?
            .try_into()?,
    ))
}
pub fn fixed(bytes: &[u8], offset: usize) -> Result<&[u8]> {
    let field = bytes
        .get(offset..offset + 16)
        .ok_or("Truncated fixed text")?;
    Ok(&field[..field
        .iter()
        .position(|b| *b == 0)
        .ok_or("Unterminated fixed text")?])
}
pub fn decode_text(bytes: &[u8], encoding: TextEncoding) -> Result<String> {
    match encoding {
        TextEncoding::Gbk => GBK
            .decode_without_bom_handling_and_without_replacement(bytes)
            .map(|s| s.into_owned())
            .ok_or("Invalid original text encoding".into()),
        TextEncoding::Utf8 => std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| "Invalid UTF-8 wire text".into()),
    }
}
pub fn text(bytes: &[u8]) -> Result<String> {
    decode_text(bytes, TextEncoding::Gbk)
}
pub fn frame(bytes: &[u8], footer: &[u8; 8]) -> Result<Option<usize>> {
    if bytes.len() < 4 {
        return Ok(None);
    }
    let length = usize::from(word(bytes, 0)?);
    if !(4..=1024).contains(&length) {
        return Err("Invalid bounded game packet size".into());
    }
    if bytes.len() < length + 8 {
        return Ok(None);
    }
    if &bytes[length..length + 8] != footer {
        return Err("Game packet footer mismatch".into());
    }
    Ok(Some(length + 8))
}
pub fn sized(bytes: &[u8], kind: u16, min: usize) -> Result<()> {
    if bytes.len() < min
        || bytes.len() > 1024
        || usize::from(word(bytes, 0)?) != bytes.len()
        || word(bytes, 2)? != kind
    {
        return Err("Unexpected packet type/size".into());
    }
    Ok(())
}
fn field<'a>(bytes: &mut &'a [u8], max: usize) -> Result<&'a [u8]> {
    let count = dword(bytes, 0)? as usize;
    if count == 0 || count > max {
        return Err("Invalid exchange field size".into());
    }
    let value = bytes.get(4..4 + count).ok_or("Truncated exchange field")?;
    *bytes = &bytes[4 + count..];
    Ok(value)
}
pub struct Greeting {
    pub prime: String,
    pub public: String,
    pub server_iv: [u8; 8],
    pub client_iv: [u8; 8],
}
fn hex_text(bytes: &[u8]) -> Result<String> {
    if !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err("Invalid DH hex field".into());
    }
    Ok(std::str::from_utf8(bytes)?.to_ascii_uppercase())
}
pub fn greeting(plain: &[u8]) -> Result<Greeting> {
    if plain.len() < 15 || plain.len() > 1035 || dword(plain, 11)? as usize + 11 != plain.len() {
        return Err("Invalid server exchange envelope".into());
    }
    let mut rest = &plain[15..];
    let explicit = field(&mut rest, 256)?.len() % 2 == 0;
    let server_iv = field(&mut rest, 8)?
        .try_into()
        .map_err(|_| "Expected server IV")?;
    let client_iv = field(&mut rest, 8)?
        .try_into()
        .map_err(|_| "Expected client IV")?;
    let prime = if explicit {
        hex_text(field(&mut rest, 128)?)?
    } else {
        EMBEDDED_P.into()
    };
    let generator = if explicit {
        hex_text(field(&mut rest, 8)?)?
    } else {
        "05".into()
    };
    let public = hex_text(field(&mut rest, 128)?)?;
    if rest != b"TQServer"
        || ![NATIVE_P, EMBEDDED_P].contains(&prime.as_str())
        || generator.trim_start_matches('0') != "5"
    {
        return Err("Unsupported native DH parameter profile or marker".into());
    }
    Ok(Greeting {
        prime,
        public,
        server_iv,
        client_iv,
    })
}
pub fn reply(prefix: [u8; 7], junk: &[u8], public: &[u8]) -> Result<Vec<u8>> {
    if junk.is_empty()
        || junk.len() > 256
        || public.is_empty()
        || public.len() > 128
        || !public.iter().all(u8::is_ascii_hexdigit)
    {
        return Err("Invalid client exchange fields".into());
    }
    let mut bytes = prefix.to_vec();
    bytes.extend_from_slice(&[0; 4]);
    for value in [junk, public] {
        bytes.extend_from_slice(&(value.len() as u32).to_le_bytes());
        bytes.extend_from_slice(value);
    }
    bytes.extend_from_slice(b"TQClient");
    let declared = (bytes.len() - 7) as u32;
    bytes[7..11].copy_from_slice(&declared.to_le_bytes());
    Ok(bytes)
}
#[derive(Clone, Debug)]
pub struct UserInfo {
    pub identity: u32,
    pub name: String,
    pub mate: String,
    pub lookface: u32,
    pub level: u8,
    pub profession: u8,
    pub hair: u16,
    pub health: u16,
    pub raw: Vec<u8>,
}

/// Supplied native server's 40-byte payload plus the four-byte wire header.
/// Keep the complete packet: unknown fields are not inferred from other patches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemInfo {
    pub identity: u32,
    pub kind: u32,
    pub mode: u8,
    pub slot: u8,
    pub color: u16,
    pub raw: [u8; 44],
}
impl ItemInfo {
    /// MsgServer 0x47dfdd attribute 18 (plunder), distinct from SpecialFlag.
    pub fn suspicious(&self) -> bool {
        u16::from_le_bytes([self.raw[36], self.raw[37]]) != 0
    }
    /// Native damaged flag requires exactly zero durability, before display rounding.
    pub fn broken_equipment(&self) -> bool {
        self.raw[12..14] == [0, 0] && self.raw[14..16] != [0, 0]
    }
    pub fn locked(&self) -> bool {
        self.raw[38] & 3 != 0
    }
    pub fn unlocking(&self) -> bool {
        self.raw[38] & 2 != 0
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        sized(bytes, 1008, 44)?;
        Ok(Self {
            identity: dword(bytes, 4)?,
            kind: dword(bytes, 8)?,
            mode: bytes[16],
            slot: bytes[18],
            color: word(bytes, 40)?,
            raw: bytes
                .try_into()
                .map_err(|_| "Unexpected native item-info size")?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct World {
    pub character: UserInfo,
    pub location: WorldLocation,
    pub items: Vec<ItemInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcInfo {
    /// Current and maximum HP, separate from the original 1109 bytes.
    pub siege_hp: Option<(u32, u32)>,
    pub(crate) impacts: std::collections::VecDeque<((u64, std::time::Instant), i64)>,
    pub identity: u32,
    pub x: u16,
    pub y: u16,
    pub lookface: u16,
    pub kind: u16,
    pub sort: u16,
    pub name: Option<String>,
    pub raw: Vec<u8>,
}
impl NpcInfo {
    #[cfg(test)]
    pub(crate) fn fixture(identity: u32, x: u16, y: u16, lookface: u16, kind: u16) -> Self {
        Self {
            identity,
            x,
            y,
            lookface,
            kind,
            sort: 0,
            name: None,
            raw: vec![],
            siege_hp: None,
            impacts: Default::default(),
        }
    }
    pub fn extended_kind(kind: u16) -> bool {
        matches!(kind, 10 | 14 | 16 | 21 | 22 | 25 | 26)
    }
    pub fn combat_object(&self, map: u32, pk_mode: u8) -> bool {
        self.training_target(map)
            || (map == 1038
                && matches!(pk_mode, 0 | 2)
                && matches!(self.kind, 10 | 26)
                && self.siege_hp.is_some_and(|(hp, _)| hp > 0))
    }
    pub fn training_target(&self, map: u32) -> bool {
        map == 1039 && matches!(self.kind, 21 | 22) && self.siege_hp.is_some_and(|(hp, _)| hp > 0)
    }
    /// Dynamic object health for poles, gates and training targets. Booth fields are listing data.
    pub fn display_health(
        &self,
        pending: impl Fn((u64, std::time::Instant)) -> bool,
    ) -> Option<(u32, u32)> {
        let (hp, max) = self.siege_hp?;
        let shown = self
            .impacts
            .iter()
            .filter(|(key, _)| pending(*key))
            .fold(i64::from(hp), |sum, (_, delta)| sum + delta);
        Some((shown.clamp(0, i64::from(max)) as u32, max))
    }
    pub fn siege_health(&self) -> Option<(u32, u32)> {
        self.siege_hp
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::decode_with(bytes, TextEncoding::Gbk)
    }

    pub fn decode_with(bytes: &[u8], encoding: TextEncoding) -> Result<Self> {
        // The in-view 2030 and the entry 1109 use the same booth fields,
        // but the latter has two additional u32s after identity (0x484083).
        let kind = word(bytes, 2)?;
        let shift = if kind == 1109 { 8 } else { 0 };
        sized(bytes, if shift == 0 { 2030 } else { 1109 }, 20 + shift)?;
        let npc_kind = word(bytes, 14 + shift)?;
        if shift != 0 && !Self::extended_kind(npc_kind) {
            return Err("Unsupported extended NPC profile".into());
        }
        // Packed 1109 names and booth names have one allocation byte after
        // the name. Ordinary 2030 packets can have the count one byte later.
        let packed = (shift != 0 || matches!(npc_kind, 14 | 25 | 26))
            && bytes[18 + shift] == 1
            && bytes.len() == 21 + shift + usize::from(bytes[19 + shift]);
        let count = shift + if packed { 18 } else { 19 };
        let name = match bytes[count] {
            0 if bytes.len() == 20 + shift => None,
            1 if bytes.len() >= 21 + shift
                && bytes.len() == 21 + shift + usize::from(bytes[count + 1]) =>
            {
                let raw = &bytes[count + 2..bytes.len() - usize::from(packed)];
                if raw.contains(&0) {
                    return Err("Embedded NUL in NPC name".into());
                }
                Some(decode_text(raw, encoding)?)
            }
            _ => return Err("Invalid native NPC name layout".into()),
        };
        let identity = dword(bytes, 4)?;
        if identity == 0 {
            return Err("Invalid NPC identity".into());
        }
        let sort = word(bytes, 16 + shift)?;
        let siege_hp = if shift != 0 && matches!((npc_kind, sort), (10 | 21 | 22, 17) | (26, 21)) {
            let maximum = dword(bytes, 8)?;
            let current = dword(bytes, 12)?;
            (maximum > 0 && current <= maximum).then_some((current, maximum))
        } else {
            None
        };
        Ok(Self {
            identity,
            siege_hp,
            impacts: Default::default(),
            x: word(bytes, 8 + shift)?,
            y: word(bytes, 10 + shift)?,
            lookface: word(bytes, 12 + shift)?,
            kind: npc_kind,
            sort,
            name,
            raw: bytes.to_vec(),
        })
    }
}

/// Native 24-byte MsgAction. Its meaning depends on the subtype and direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub timestamp: u32,
    pub identity: u32,
    pub data: u32,
    pub x: u16,
    pub y: u16,
    pub facing: u16,
    pub subtype: u16,
}
impl Action {
    // Map 700 sends a longer notification after a prize. It has no
    // established movement or inventory semantics. Keep decode strict.
    pub(crate) fn lottery_notice(bytes: &[u8], hero: u32) -> bool {
        bytes.len() == 28
            && sized(bytes, 1010, 28).is_ok()
            && hero != 0
            && dword(bytes, 8).ok() == Some(hero)
            && word(bytes, 22).ok() == Some(242)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        sized(bytes, 1010, 24)?;
        if bytes.len() != 24 {
            return Err("Unexpected native action size".into());
        }
        Ok(Self {
            timestamp: dword(bytes, 4)?,
            identity: dword(bytes, 8)?,
            data: dword(bytes, 12)?,
            x: word(bytes, 16)?,
            y: word(bytes, 18)?,
            facing: word(bytes, 20)?,
            subtype: word(bytes, 22)?,
        })
    }
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(24);
        for value in [24_u16, 1010] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for value in [self.timestamp, self.identity, self.data] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for value in [self.x, self.y, self.facing, self.subtype] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldLocation {
    pub map: u32,
    pub x: u16,
    pub y: u16,
    pub facing: u16,
}
pub fn user_info(bytes: &[u8]) -> Result<UserInfo> {
    user_info_with(bytes, TextEncoding::Gbk)
}
pub fn user_info_with(bytes: &[u8], encoding: TextEncoding) -> Result<UserInfo> {
    let max_len = match encoding {
        TextEncoding::Gbk => 104,
        TextEncoding::Utf8 => 1024,
    };
    let max_name = match encoding {
        TextEncoding::Gbk => 15,
        TextEncoding::Utf8 => 63,
    };
    sized(bytes, 1006, 74)?;
    if bytes.len() > max_len || bytes[71] != 2 {
        return Err("Invalid user-info string layout".into());
    }
    let mut offset = 72;
    let mut names = Vec::new();
    for _ in 0..2 {
        let count = usize::from(*bytes.get(offset).ok_or("Missing name length")?);
        offset += 1;
        let value = bytes
            .get(offset..offset + count)
            .ok_or("Truncated user name")?;
        if count > max_name || value.contains(&0) {
            return Err("Invalid original name bound".into());
        }
        names.push(decode_text(value, encoding)?);
        offset += count;
    }
    if offset != bytes.len() {
        return Err("Trailing user-info bytes".into());
    }
    Ok(UserInfo {
        identity: dword(bytes, 4)?,
        name: names.remove(0),
        mate: names.remove(0),
        lookface: dword(bytes, 8)?,
        level: bytes[66],
        profession: bytes[67],
        hair: word(bytes, 12)?,
        health: word(bytes, 60)?,
        raw: bytes.to_vec(),
    })
}

/// Native `CMsgWeather` (type `1016`, 20 bytes, `MsgServer.exe 0x485b62`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weather {
    pub weather_type: i32,
    pub intensity: i32,
    pub direction: i32,
    pub appearance: u32,
}

impl Weather {
    /// Conquer.exe 0x4e7814 ignores invalid updates, including invalid clears.
    pub fn valid(&self) -> bool {
        matches!(self.weather_type, 1..=5 | 7..=11)
            && (0..0x3ff).contains(&self.intensity)
            && (0..360).contains(&self.direction)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 20 || word(bytes, 2)? != 1016 {
            return Err("Invalid 1016 weather packet".into());
        }
        let i32_at = |offset: usize| -> Result<i32> {
            Ok(i32::from_le_bytes(
                bytes
                    .get(offset..offset + 4)
                    .ok_or("Truncated weather field")?
                    .try_into()
                    .map_err(|_| "Truncated weather field")?,
            ))
        };
        Ok(Self {
            weather_type: i32_at(4)?,
            intensity: i32_at(8)?,
            direction: i32_at(12)?,
            appearance: dword(bytes, 16)?,
        })
    }
}

#[cfg(test)]
#[path = "tests/packet.rs"]
mod tests;
