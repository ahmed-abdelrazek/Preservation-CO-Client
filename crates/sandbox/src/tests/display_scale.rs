use super::*;

#[test]
fn full_hd_at_125_percent_has_the_logical_size_of_a_smaller_screen() {
    assert_eq!(logical_size([1920, 1200], 1.25), [1536.0, 960.0]);
    assert_eq!(logical_size([1920, 1080], 1.0), [1920.0, 1080.0]);
    assert_eq!(logical_size([3840, 2160], 2.0), [1920.0, 1080.0]);
}

#[test]
fn pointer_positions_use_the_same_scale_as_the_viewport() {
    assert_eq!(to_logical([1250.0, 625.0], 1.25), [1000.0, 500.0]);
    assert_eq!(to_logical([10.0, 20.0], 1.0), [10.0, 20.0]);
    // A click at the right/bottom edge of the physical window maps to the
    // right/bottom edge of the logical viewport.
    let physical = [1707_u32, 960];
    let viewport = logical_size(physical, 1.25);
    let corner = to_logical([f64::from(physical[0]), f64::from(physical[1])], 1.25);
    assert_eq!(corner, viewport);
}

#[test]
fn invalid_scale_factors_fall_back_safely() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(clamp_scale(bad), 1.0, "{bad}");
        assert_eq!(logical_size([800, 600], bad), [800.0, 600.0]);
    }
    assert_eq!(clamp_scale(0.01), 0.5);
    assert_eq!(clamp_scale(100.0), 8.0);
    assert_eq!(clamp_scale(1.5), 1.5);
}
