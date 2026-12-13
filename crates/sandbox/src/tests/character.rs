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
