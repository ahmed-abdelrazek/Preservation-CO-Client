use super::*;
use std::time::Duration;

#[test]
fn jump_interval_is_scaled_in_projected_pixels_before_multiplying_frames() {
    let clip = JumpClip {
        frames: 25,
        interval_ms: 33,
    };
    let start = [100., 100.];
    for (target, interval, peak) in [
        ([101., 100.], 33, 31.),
        ([110., 110.], 36, 126.),
        ([110., 90.], 71, 233.),
        ([116., 104.], 55, 186.),
    ] {
        let duration = Duration::from_millis(25 * interval);
        assert_eq!(clip.timing(start, target).duration(0), duration);
        assert_eq!(clip.timing(target, start).duration(0), duration);
        let arc = JumpArc::flat(start, target);
        assert_eq!(arc.height(0.), 0.);
        assert_eq!(arc.height(0.5), peak);
        assert_eq!(arc.height(1.), 0.);
    }
    let other = JumpClip {
        frames: 15,
        interval_ms: 55,
    };
    assert_eq!(
        other.timing(start, [110., 110.]).duration(0),
        Duration::from_millis(15 * 59)
    );
}

#[test]
fn direction_math_matches_the_eight_way_wire_order() {
    assert_eq!(direction_towards([10.0, 10.0], [10.0, 11.0]), 0);
    assert_eq!(direction_towards([10.0, 10.0], [9.0, 9.0]), 3);
    assert_eq!(direction_towards([10.0, 10.0], [11.0, 10.0]), 6);
    assert_eq!(direction_towards([10.0, 10.0], [20.0, 11.0]), 6);
    assert_eq!(direction_towards([10.0, 10.0], [10.0, 10.0]), 3);
}

#[test]
fn player_turn_uses_tile_and_skips_redundant_facing() {
    assert_eq!(turn_to_player([10, 10], [10, 10], 0), None);
    assert_eq!(turn_to_player([10, 10], [13, 10], 6), None);
    assert_eq!(turn_to_player([10, 10], [13, 10], 2), Some(6));
    assert_eq!(turn_to_player([10, 10], [9, 9], 6), Some(3));
}
#[test]
fn arbitrary_clicks_quantize_in_visible_isometric_space() {
    let start = [100.0, 100.0];
    let cases = [
        ([92.0, 92.0], 3),
        ([100.0, 92.0], 4),
        ([108.0, 92.0], 5),
        ([108.0, 100.0], 6),
        ([108.0, 108.0], 7),
        ([100.0, 108.0], 0),
        ([92.0, 108.0], 1),
        ([92.0, 100.0], 2),
    ];
    for (target, expected) in cases {
        assert_eq!(direction_towards(start, target), expected);
    }
}

#[test]
fn direction_math_preserves_redux_tangent_boundaries() {
    let start = [100.0, 100.0];
    assert_eq!(direction_towards(start, [117.0, 93.0]), 5);
    assert_eq!(direction_towards(start, [117.0, 107.0]), 7);
    assert_eq!(direction_towards(start, [83.0, 93.0]), 3);
    assert_eq!(direction_towards(start, [83.0, 107.0]), 1);
}

#[test]
fn jump_facing_preserves_angles_between_wire_sectors() {
    let north = jump_facing([0.0, 0.0], [-1.0, -1.0]).unwrap();
    let between_north_and_east = jump_facing([0.0, 0.0], [1.0, -3.0]).unwrap();
    let east = jump_facing([0.0, 0.0], [1.0, -1.0]).unwrap();

    assert!((north.abs() - PI).abs() < 0.001);
    assert!(between_north_and_east > east);
    assert!(between_north_and_east < north);
    assert!(jump_facing([4.0, 4.0], [4.0, 4.0]).is_none());
}
