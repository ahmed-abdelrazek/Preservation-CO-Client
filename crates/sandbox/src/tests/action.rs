use super::Action;

#[test]
fn cool_lie_and_sit_hold_without_wrapping() {
    use sandbox_net::social::Social;
    let cool = Action::Social(Social::Cool);
    let lie = Action::Social(Social::Lie);
    assert_eq!(cool.presentation(0.5, 1.0), (cool, Some(0.5)));
    assert_eq!(cool.presentation(1.0, 1.0), (cool, Some(1.0)));
    assert_eq!(cool.presentation(5.0, 1.0), (cool, Some(1.0)));
    assert_eq!(lie.presentation(5.0, 1.0), (lie, Some(1.0)));
    let sit = Action::Social(Social::Sit);
    assert_eq!(sit.presentation(5.0, 1.0), (sit, Some(1.0)));
    let dance = Action::Social(Social::Dance);
    assert_eq!(dance.presentation(5.5, 1.0), (dance, Some(0.5)));
}

#[test]
fn hits_do_not_replace_moving_swinging_or_hit_poses() {
    use super::reaction_allowed as allowed;
    for moving in [
        Action::WalkLeft,
        Action::WalkRight,
        Action::RunLeft,
        Action::RunRight,
        Action::Jump,
    ] {
        assert!(!allowed(moving, Action::Hit), "{moving:?}");
        assert!(!allowed(moving, Action::Hurt), "{moving:?}");
        assert!(!allowed(moving, Action::Pickup), "{moving:?}");
        assert!(!allowed(moving, Action::Attack), "{moving:?}");
    }
    assert!(!allowed(Action::Attack, Action::Hit));
    assert!(!allowed(Action::Spin, Action::Hurt));
    assert!(!allowed(Action::Hit, Action::Hurt));
    // Standing still, a hit or a swing is shown.
    assert!(allowed(Action::Idle, Action::Hit));
    assert!(allowed(Action::Idle, Action::Hurt));
    assert!(allowed(Action::Idle, Action::Attack));
    assert!(allowed(Action::Idle, Action::Pickup));
    // The native predicate list has no entry for a miss (310), so one may
    // follow a swing's recovery but not interrupt a swing.
    assert!(allowed(Action::Hurt, Action::Hit));
}

#[test]
fn actions_keep_their_catalog_and_storage_order() {
    assert_eq!(Action::ALL.map(Action::index), std::array::from_fn(|i| i));
    assert_eq!(
        Action::ALL.map(Action::catalog_id),
        [
            100, 110, 111, 120, 121, 130, 230, 210, 170, 150, 160, 270, 1, 190, 200, 250, 401, 310,
            330, 331, 280, 320, 903, 403, 336, 337, 332, 333, 334, 335, 180, 340, 341, 342, 343,
            344, 345, 346, 347, 370, 371, 620, 300, 402, 404, 501, 502, 510, 520, 560, 550, 540,
            530
        ]
    );
}
