use super::{WeaponSlot, resolve_weapon_action, weapon_socket};
#[test]
fn bow_keeps_main_slot_actions_while_using_the_left_visual_hand() {
    assert_eq!(resolve_weapon_action(Some(500_329), None), 500);
    assert_eq!(weapon_socket(500_329, WeaponSlot::Main), "v_l_weapon");
    assert_eq!(weapon_socket(421_339, WeaponSlot::Main), "v_r_weapon");
    assert_eq!(weapon_socket(410_339, WeaponSlot::Main), "v_r_weapon");
    assert_eq!(weapon_socket(410_339, WeaponSlot::Off), "v_l_weapon");
    assert_eq!(weapon_socket(900_109, WeaponSlot::Off), "v_l_weapon");
    assert_eq!(weapon_socket(1_050_000, WeaponSlot::Off), "v_r_weapon");
    assert_eq!(resolve_weapon_action(Some(500_329), Some(1_050_000)), 500);
}

#[test]
fn exact_dual_weapon_families_are_stable() {
    assert_eq!(resolve_weapon_action(Some(410_339), None), 410);
    assert_eq!(resolve_weapon_action(Some(410_339), Some(900_000)), 741);
    assert_eq!(resolve_weapon_action(Some(410_339), Some(420_339)), 612);
    assert_eq!(resolve_weapon_action(Some(500_329), None), 500);
}
