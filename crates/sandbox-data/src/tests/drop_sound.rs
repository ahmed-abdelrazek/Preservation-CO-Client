use super::*;

#[test]
fn every_native_drop_branch() {
    let cases = [
        // Silver piles: only the >5000 pile (1091020) uses the coin clip.
        (1_090_000, SILVER),
        (1_090_020, SILVER),
        (1_091_010, SILVER),
        (1_091_020, SILVER_LARGE),
        // DragonBall, Meteor, MeteorTear.
        (1_088_000, STONE),
        (1_088_001, STONE),
        (1_088_002, STONE),
        (1_088_003, DEFAULT),
        // Weapons (sorts 4 and 5).
        (410_003, WEAPON),
        (410_339, WEAPON),
        (500_301, WEAPON),
        // Armor, helmet, necklace, ring, boots, shield.
        (111_303, ARMOR),
        (130_003, ARMOR),
        (150_003, ARMOR),
        (160_013, ARMOR),
        (900_003, ARMOR),
        (120_003, ARMOR),
        // Garment (position 11) and gem are outside the equipment range.
        (181_305, DEFAULT),
        (700_003, DEFAULT),
        // Sort 10: medicine buckets, book bucket, others.
        (1_000_000, MEDICINE),
        (1_010_000, MEDICINE),
        (1_060_020, DEFAULT),
        (1_030_000, BOOK),
        (1_050_000, DEFAULT),
        (0, DEFAULT),
        (u32::MAX, DEFAULT),
    ];
    for (kind, expected) in cases {
        assert_eq!(clip(kind), expected, "item type {kind}");
        assert!(ALL.contains(&clip(kind)));
    }
}

#[test]
fn quality_digit_never_changes_the_clip() {
    for base in [410_000, 111_300, 160_010] {
        let clips: Vec<_> = (0..10).map(|quality| clip(base + quality)).collect();
        assert!(clips.iter().all(|c| *c == clips[0]));
    }
}
