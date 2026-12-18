#[test]
fn animated_map_tiles_prefetch_the_next_authored_frame_and_wrap() {
    let sprite = super::Sprite {
        frames: vec!["a".into(), "b".into(), "c".into()],
        origin: [0.; 2],
        depth: 0.,
        tile: [0.; 2],
        base: [1.; 2],
        interval: 125,
        scene_part: true,
    };
    assert_eq!(sprite.frame(0.124, 0), "a");
    assert_eq!(sprite.frame(0.125, 0), "b");
    assert_eq!(sprite.frame(0.125, 1), "c");
    assert_eq!(sprite.frame(0.25, 1), "a");
}

#[test]
fn camera_stops_at_each_puzzle_edge_and_centers_small_maps() {
    use super::camera_origin;
    let size = [4096., 2048.];
    let view = [1366., 768.];
    assert_eq!(camera_origin([0., 0.], size, view), [0., 0.]);
    assert_eq!(camera_origin(size, size, view), [2730., 1280.]);
    assert_eq!(camera_origin([2000., 1000.], size, view), [1317., 616.]);
    assert_eq!(
        camera_origin([20., 100.], [512., 512.], [1024., 768.]),
        [-256., -128.]
    );
}

#[test]
fn parallax_origin_scales_camera_by_move_rate() {
    use super::parallax_origin;
    assert_eq!(parallax_origin([400.0, 200.0], 50, 25), [200.0, 50.0]);
    assert_eq!(parallax_origin([400.0, 200.0], 0, 100), [0.0, 200.0]);
}
