//! Floor-item drop clips, chosen from the item type alone.
//! Conquer.exe 5065 `0x4dd134..0x4dd223`, with `0x4b2a3b` (equipment
//! position) and `0x4b2afb` (item bucket). Quality never changes the clip.

pub const DEFAULT: &str = "sound/DropItem.wav";
const SILVER: &str = "sound/dropMed.wav";
const SILVER_LARGE: &str = "sound/dropMoney.wav";
const STONE: &str = "sound/bell.wav";
const ARMOR: &str = "sound/dropequip1.wav";
const WEAPON: &str = "sound/dropequip.wav";
const MEDICINE: &str = "sound/DropMedicine.wav";
const BOOK: &str = "sound/DropBook.wav";

/// Every clip `clip` can return, for preloading.
pub const ALL: [&str; 8] = [
    DEFAULT,
    SILVER,
    SILVER_LARGE,
    STONE,
    ARMOR,
    WEAPON,
    MEDICINE,
    BOOK,
];

/// Native `0x4b2a3b`: equipment position, `-1` for unmapped subtypes.
fn position(kind: u32) -> i32 {
    match kind % 10_000_000 / 100_000 {
        1 => match kind % 1_000_000 / 10_000 {
            11 | 14 | 17 => 1,
            12 => 2,
            13 => 3,
            15 => 7,
            16 => 8,
            18 | 19 => 11,
            _ => -1,
        },
        4 => 4,
        5 => 5,
        7 => 9,
        9 => 6,
        10 => 0,
        20..=29 => 10,
        _ => -1,
    }
}

/// Clip played when an item of this type appears on the floor.
pub fn clip(kind: u32) -> &'static str {
    match kind {
        1_090_000..1_091_020 => SILVER,
        1_091_020 => SILVER_LARGE,
        1_088_000..=1_088_002 => STONE,
        _ => match position(kind) {
            1..=3 | 6..=8 => ARMOR,
            4 | 5 => WEAPON,
            // Native `0x4b2afb` bucket, only for the 10x item sort.
            0 => match kind % 100_000 / 10_000 {
                0 | 1 => MEDICINE,
                3 => BOOK,
                _ => DEFAULT,
            },
            _ => DEFAULT,
        },
    }
}

#[cfg(test)]
#[path = "tests/drop_sound.rs"]
mod tests;
