//! The looping clip behind a `1016` weather packet, as Conquer.exe 5065
//! chooses it. Native evidence: docs/actors-combat.md.

pub const RAIN: &str = "sound/rain.wav";
pub const SAND: &str = "sound/sand.wav";
pub const LEAF: &str = "sound/leaf.wav";
pub const WORM: &str = "sound/worm.wav";
pub const ALL: [&str; 4] = [RAIN, SAND, LEAF, WORM];

/// The effect number the client dispatches (`0x4e7814`), or `None` when the
/// packet clears the weather or is rejected.
pub fn effect(weather_type: i32, appearance: u32) -> Option<u32> {
    match weather_type {
        2 => Some(1),
        3 => Some(2),
        4 => Some(13),
        5 => appearance.checked_add(3),
        7 => appearance.checked_add(10),
        8 => appearance.checked_add(14),
        9 => Some(18),
        10 => Some(19),
        11 => Some(20),
        _ => None,
    }
}

/// The clip and its native volume (100 is the nominal level).
///
/// `intensity` is what the drawn weather reports: its live particle count, or
/// for the fliers (14, 18) their loop level. Sand (13) and fireflies keep
/// their starting level.
pub fn looping(
    weather_type: i32,
    intensity: i32,
    direction: i32,
    appearance: u32,
) -> Option<(&'static str, u32)> {
    if !(1..0x3ff).contains(&intensity) || !(0..360).contains(&direction) {
        return None;
    }
    let level = intensity as u32;
    Some(match effect(weather_type, appearance)? {
        1 => {
            let level = if level < 2 { 20 } else { level.min(512) };
            (RAIN, (level * 300 / 512).clamp(55, 140))
        }
        2 => (SAND, (level.min(512) * 400 / 200).clamp(20, 120)),
        3..=10 => (LEAF, (level.clamp(5, 200) * 300 / 200).clamp(20, 120)),
        13 => (SAND, 20),
        14 | 18 => (SAND, level.clamp(30, 120)),
        19 => (WORM, 30),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "tests/weather_sound.rs"]
mod tests;
