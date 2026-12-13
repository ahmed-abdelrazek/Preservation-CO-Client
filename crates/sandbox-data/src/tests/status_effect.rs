use super::*;
#[test]
fn native_masks_select_role_effects_without_inventing_sprite_art() {
    let c = Catalog::parse(
        b"00000040 NULL TeamLeader\n00800000 Tornado NULL\n00040000 SuperSoldier NULL",
    )
    .unwrap();
    assert_eq!(c.effects[&0x800000], "Tornado");
    assert_eq!(c.effects[&0x40000], "SuperSoldier");
    assert!(!c.effects.contains_key(&0x40));
    assert!(Catalog::parse(b"3 invalid NULL").is_err());
}
