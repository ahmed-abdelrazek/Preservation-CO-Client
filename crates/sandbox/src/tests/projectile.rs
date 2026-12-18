use super::*;

#[test]
fn steps_follow_the_native_speed_law() {
    // t = 0.033 s: speed trunc(109.9) = 109, step trunc(109 * 0.033) = 3.
    assert_eq!(step(1), 3.);
    // t = 0.330 s: speed 199, step trunc(199 * 0.33) = 65.
    assert_eq!(step(10), 65.);
    // The step grows with time (no constant velocity).
    assert!(step(20) > step(10) && step(10) > step(1));
}

#[test]
fn flight_arrives_later_for_farther_targets_and_is_monotonic() {
    let near = arrival(150.);
    let far = arrival(600.);
    assert!(near > 0. && far > near);
    let mut last = 0.;
    let mut seconds = 0.;
    while let Some(p) = progress(600., seconds) {
        assert!(p >= last && p < 1., "{p} after {last}");
        last = p;
        seconds += 0.004;
    }
    // The flight ends within one frame of the closed-form arrival time.
    assert!((seconds - far).abs() < 0.04, "{seconds} vs {far}");
}

#[test]
fn degenerate_distances_and_times_are_bounded() {
    assert_eq!(progress(0., 0.5), None);
    assert_eq!(progress(300., -1.), Some(0.));
    assert_eq!(progress(300., 0.), Some(0.));
    assert_eq!(progress(300., 1000.), None);
    // An unreachable distance still ends within the frame bound.
    assert!(arrival(f32::MAX) <= 10.);
    assert_eq!(rotation([0., 0.]), 0.);
}

#[test]
fn rotation_uses_native_screen_quadrants_and_vertical_fallback() {
    for (delta, expected) in [
        ([32., 32.], 2.355397),
        ([32., -32.], 3.926193),
        ([-32., 32.], 0.784603),
        ([-32., -32.], -0.786193),
        ([32., 0.], 3.140795),
        ([-32., 0.], -0.000795),
        ([0., 1.], 2.355397),
        ([0., -1.], 2.355397),
    ] {
        assert!((rotation(delta) - expected).abs() < 0.000002, "{delta:?}");
    }
}

#[test]
fn identical_tile_directions_have_different_launch_angles_at_different_ranges() {
    let near = screen_delta([10., 10.], [11., 10.]);
    let far = screen_delta([10., 10.], [20., 10.]);
    assert_eq!(near, [32., 66.]);
    assert_eq!(far, [320., 210.]);
    assert!(rotation(near) < rotation(far));
}
