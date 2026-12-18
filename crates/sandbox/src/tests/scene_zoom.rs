use super::*;

#[test]
fn screen_movement_uses_native_bands_and_asymmetric_limits() {
    let viewport = [1024., 768.];
    let mut pan = [0.; 2];
    let tick = std::time::Duration::from_secs_f64(1. / 38.);
    for p in [
        [120., 120.],
        [904., 598.],
        [-1., 0.],
        [1024., 0.],
        [0., 768.],
    ] {
        pan_camera(&mut pan, p, viewport, tick);
        assert_eq!(pan, [0., 0.]);
    }
    for (p, expected) in [
        ([0., 0.], [-6., -6.]),
        ([20., 119.], [-5., -1.]),
        ([905., 599.], [1., 1.]),
        ([1023., 767.], [6., 8.]),
    ] {
        pan = [0.; 2];
        pan_camera(&mut pan, p, viewport, tick);
        assert_eq!(pan.map(f32::round), expected);
    }
    for (p, limit) in [([0., 0.], [-356., -172.]), ([1023., 767.], [356., 192.])] {
        for _ in 0..140 {
            pan_camera(&mut pan, p, viewport, tick);
        }
        assert_eq!(pan, limit);
    }
}

#[test]
fn screen_movement_is_independent_of_redraw_rate_and_skips_suspension() {
    for fps in [30, 38, 60, 144, 240] {
        let mut pan = [0.; 2];
        let mut advance = |dt| pan_camera(&mut pan, [21., 47.], [1366., 768.], dt);
        for _ in 0..fps {
            advance(std::time::Duration::from_secs_f64(1. / f64::from(fps)));
        }
        advance(std::time::Duration::from_secs(2));
        assert_eq!(pan.map(f32::round), [-190., -152.]);
    }
}

#[test]
fn wheel_limits_fractional_input_and_return_to_original() {
    let mut zoom = SceneZoom::default();
    assert_eq!(zoom.factor(), 1.0);
    zoom.scroll(0.5);
    assert_eq!(zoom.factor(), 1.05);
    zoom.scroll(100.0);
    assert_eq!(zoom.factor(), 2.5);
    zoom.scroll(f32::NAN);
    zoom.scroll(f32::INFINITY);
    assert_eq!(zoom.factor(), 2.5);
    zoom.scroll(-100.0);
    assert_eq!(zoom.factor(), 1.0);
}

#[test]
fn inverse_preserves_world_targets_and_center_at_each_viewport() {
    let mut zoom = SceneZoom::default();
    for lines in [0.0, 3.0, 7.0, 10.0] {
        zoom.scroll(lines);
        for viewport in [[1366.0, 768.0], [800.0, 1000.0]] {
            let center = viewport.map(|v| v * 0.5);
            assert_eq!(zoom.unzoom_about(center, center), center);
            let original = [center[0] + 123.0, center[1] - 87.0];
            let displayed =
                std::array::from_fn(|i| center[i] + (original[i] - center[i]) * zoom.factor());
            let restored = zoom.unzoom_about(displayed, center);
            for i in 0..2 {
                assert!((restored[i] - original[i]).abs() < 0.001);
            }
        }
    }
}
#[test]
fn clamped_camera_keeps_the_off_center_player_as_zoom_anchor() {
    let mut zoom = SceneZoom::default();
    zoom.scroll(15.);
    let anchor = [40., 710.];
    let original = [240., 510.];
    let displayed =
        [0, 1].map(|axis| anchor[axis] + (original[axis] - anchor[axis]) * zoom.factor());
    assert_eq!(zoom.unzoom_about(displayed, anchor), original);
    assert_eq!(zoom.unzoom_about(anchor, anchor), anchor);
}

#[test]
fn displayed_camera_picks_the_same_world_point_during_shake_and_pending_zoom() {
    let viewport = [1366., 768.];
    for hero in [[44., 80.], [2000., 1500.], [3980., 2910.]] {
        let base = crate::map::camera_origin(hero, [4000., 3000.], viewport);
        for shift in [[-8., 0.], [8., 0.], [0., -8.], [0., 8.]] {
            let camera = [base[0] + shift[0], base[1] + shift[1]];
            let anchor = [hero[0] - camera[0], hero[1] - camera[1]];
            for steps in [0., 4.5, 15.] {
                let mut zoom = SceneZoom::default();
                zoom.scroll(steps);
                let displayed = PresentedView {
                    map: 1038,
                    zoom,
                    camera,
                    anchor,
                    hero_bounds: [anchor[0] - 15., anchor[1] - 80., anchor[0] + 15., anchor[1]],
                };
                let point = [
                    anchor[0] + 32. * zoom.factor(),
                    anchor[1] - 16. * zoom.factor(),
                ];
                zoom.scroll(if steps == 0. { 15. } else { -steps });
                assert_ne!(zoom.factor(), displayed.zoom.factor());
                assert_eq!(displayed.map_point(anchor), hero);
                assert_eq!(displayed.map_point(point), [hero[0] + 32., hero[1] - 16.]);
            }
        }
    }
}
