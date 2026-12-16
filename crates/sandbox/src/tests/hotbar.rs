use super::*;
#[test]
fn native_item_use_has_nine_fifty_millisecond_frames_and_then_stops() {
    for (ms, want) in [
        (0, Some(0)),
        (49, Some(0)),
        (50, Some(1)),
        (400, Some(8)),
        (449, Some(8)),
        (450, None),
        (1000, None),
    ] {
        assert_eq!(use_frame(std::time::Duration::from_millis(ms)), want);
    }
}
#[test]
fn copying_moving_swapping_and_unbinding_never_changes_inventory() {
    let mut b = Bar::default();
    let sit = Binding::Social(Social::Sit);
    let potion = Binding::Consumable(1000000);
    b.drop_binding(None, sit, Some(0)).unwrap();
    b.drop_binding(None, potion, Some(1)).unwrap();
    b.drop_binding(Some(0), sit, Some(1)).unwrap();
    assert_eq!(&b.slots[..2], &[Some(potion), Some(sit)]);
    assert!(b.drop_binding(Some(0), sit, None).is_err());
    b.drop_binding(Some(1), sit, None).unwrap();
    assert_eq!(b.slots[1], None);
    assert!(b.drop_binding(None, potion, Some(10)).is_err());
}
#[test]
fn cached_actions_and_slot_counts_are_validated() {
    assert!(decode(br#"{"schema":1,"slots":[{"action":220},null,null,null,null,null,null,null,null,null]}"#).is_err());
    assert!(decode(br#"{"schema":1,"slots":[]}"#).is_err());
    let b=decode(br#"{"schema":1,"slots":[{"action":250},{"item":1000000},{"skill":1001},null,null,null,null,null,null,null]}"#).unwrap();
    assert_eq!(b[2], Some(Binding::Skill(1001)));
    assert_eq!(b[0], Some(Binding::Social(Social::Sit)));
}
