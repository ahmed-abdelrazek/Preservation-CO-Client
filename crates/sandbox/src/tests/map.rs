#[test]
fn newbie_sky_covers_the_whole_camera_travel_without_rescaling_native_views() {
    let layer = super::ParallaxLayer {
        extent: [1536.; 2],
        move_rate_x: 18,
        move_rate_y: 35,
        sprites: vec![],
    };
    let map = [3840., 2304.];
    for view in [[800., 600.], [1024., 768.], [1366., 768.], [1920., 1080.]] {
        let scale = layer.cover_scale(map, view);
        if view[0] <= 1024. {
            assert_eq!(scale, 1.);
        }
        let camera = super::camera_origin(map, map, view);
        let origin = super::parallax_origin(camera, 18, 35);
        for i in 0..2 {
            assert!(layer.extent[i] * scale - origin[i] >= view[i] - 0.001);
        }
    }
}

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

#[test]
fn sprite_grid_matches_linear_scan_across_ground_objects_and_bounds() {
    use super::{Sprite, SpriteGrid};
    let empty = SpriteGrid::build(&[]);
    let mut hits = Vec::new();
    empty.query_rect(true, [-1000.0, -1000.0], [1000.0, 1000.0], |i| hits.push(i));
    assert!(hits.is_empty());

    let mk = |origin: [f32; 2], depth: f32| Sprite {
        frames: vec!["t".into()],
        origin,
        depth,
        tile: [0.0, 0.0],
        base: [1.0, 1.0],
        interval: 100,
        scene_part: false,
    };
    let sprites = vec![
        mk([-600.0, -100.0], f32::NEG_INFINITY),
        mk([0.0, 0.0], f32::NEG_INFINITY),
        mk([511.9, 511.9], f32::NEG_INFINITY),
        mk([1200.0, 900.0], f32::NEG_INFINITY),
        mk([-200.0, 300.0], 10.0),
        mk([600.0, 600.0], 20.0),
        mk([2000.0, 2000.0], 30.0),
    ];
    let grid = SpriteGrid::build(&sprites);

    // Query covering [-512..1024] x [-512..1024]
    let min = [-256.0, -256.0];
    let max = [900.0, 900.0];
    for ground in [true, false] {
        let mut got = Vec::new();
        grid.query_rect(ground, min, max, |i| got.push(i));
        got.sort_unstable();
        let expected: Vec<usize> = sprites
            .iter()
            .enumerate()
            .filter(|(_, s)| (s.depth == f32::NEG_INFINITY) == ground)
            .filter(|(_, s)| {
                let cx = (s.origin[0] / 512.0).floor();
                let cy = (s.origin[1] / 512.0).floor();
                cx >= (min[0] / 512.0).floor()
                    && cx <= (max[0] / 512.0).floor()
                    && cy >= (min[1] / 512.0).floor()
                    && cy <= (max[1] / 512.0).floor()
            })
            .map(|(i, _)| i)
            .collect();
        assert_eq!(got, expected);
    }

    // Completely out-of-bounds query returns nothing.
    let mut oob = Vec::new();
    grid.query_rect(true, [5000.0, 5000.0], [6000.0, 6000.0], |i| oob.push(i));
    assert!(oob.is_empty());
}
