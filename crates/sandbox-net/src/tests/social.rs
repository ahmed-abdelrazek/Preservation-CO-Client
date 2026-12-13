use super::*;
#[test]
fn native_actions_keep_the_ui_ids_instead_of_emulator_aliases() {
    assert_eq!(
        Social::ALL.map(Social::id),
        [230, 210, 170, 150, 160, 270, 1, 190, 200, 250]
    );
    assert_eq!(Social::from_id(220), None);
    for a in Social::ALL {
        assert_eq!(Social::from_id(a.id()), Some(a));
    }
}
