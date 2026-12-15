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
