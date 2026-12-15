use super::*;
#[test]
fn completed_foot_and_attachment_tracks_never_wrap_to_the_first_frame() {
    for count in [0, 1, 2, 8, 16, 32, 120, 1024] {
        assert_eq!(step_frame(0.0, count), 0.0);
        assert_eq!(step_frame(1.0, count), count.saturating_sub(1) as f32);
        assert!(step_frame(0.99999, count) < count.max(1) as f32);
    }
}
#[test]
fn ghost_transform_lookface_and_flag_pick_native_ghost_bodies() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    assert_eq!(
        Character::transform_look(&mut assets, 980_001_003, 0x420),
        Some((98, 1.0))
    );
    assert_eq!(
        Character::transform_look(&mut assets, 990_002_001, 0x420),
        Some((99, 1.0))
    );
    assert_eq!(
        Character::transform_look(&mut assets, 2001, 0x400),
        Some((99, 1.0))
    );
    assert_eq!(
        Character::transform_look(&mut assets, 1003, 0x400),
        Some((98, 1.0))
    );
    assert_eq!(Character::transform_look(&mut assets, 1003, 0), None);
}

#[test]
fn resolve_head_key_matches_roleview_armet_and_garment_rules() {
    // Normal helmet uses its kind rounded to 10.
    assert_eq!(
        resolve_head_key(Some(111_009), None, Some(130_109), 10),
        Some(111_000)
    );
    // Native fallback armet families (117/118/177/178/141/142) and 112x8x fall back to hair.
    for family in [117, 118, 177, 178, 141, 142] {
        assert_eq!(
            resolve_head_key(Some(family * 1000 + 19), None, None, 25),
            Some(119_025)
        );
    }
    assert_eq!(
        resolve_head_key(Some(112_089), None, None, 25),
        Some(119_025)
    );
    assert_eq!(
        resolve_head_key(Some(112_009), None, None, 25),
        Some(112_000)
    );
    // Garment 19xxxx forces hair instead of equipped armet.
    assert_eq!(
        resolve_head_key(Some(111_009), Some(191_000), None, 25),
        Some(119_025)
    );
    // Garment 18xxxx and armor 137(20..=90) suppress both armet and hair.
    assert_eq!(
        resolve_head_key(Some(111_009), Some(181_000), None, 25),
        None
    );
    assert_eq!(
        resolve_head_key(Some(111_009), None, Some(137_020), 25),
        None
    );
    assert_eq!(
        resolve_head_key(Some(111_009), None, Some(137_090), 25),
        None
    );
    // No armet and hair == 0 yields None.
    assert_eq!(resolve_head_key(None, None, None, 0), None);
}
