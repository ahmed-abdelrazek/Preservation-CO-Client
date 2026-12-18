use super::*;
#[test]
fn expanded_map_fits_above_the_footer_and_clicks_track_resize() {
    let mut map = Minimap::new(Vec::new(), [753., 512.], false);
    let small = [640., 480.];
    assert_eq!(map.bounds(small), [470., 0., 170., 128.]);
    for down in [true, false] {
        assert!(map.pointer([630., 10.], down, small));
    }
    for viewport in [small, [800., 500.], [1366., 768.], [900.5, 610.25]] {
        let [x, _, w, h] = map.bounds(viewport);
        assert!(x >= -0.001 && h <= crate::world_ui::footer_top(viewport) + 0.001);
        assert!((w / h - 753. / 512.).abs() < 0.001);
        assert!(map.contains([x, h - 0.01], viewport));
        assert!(!map.contains([x - 0.01, h - 0.01], viewport));
        assert!(!map.contains([x, h], viewport));
    }
    assert_eq!(map.bounds([1366., 768.]), [613., 0., 753., 512.]);
}

#[test]
fn region_name_avoids_buttons_and_stays_inside_small_maps() {
    assert_eq!(
        region_rect([854., 0., 170., 128.], [88., 20.], [460., 16.]),
        Some([860., 4., 88., 20.])
    );
    let [_, top, _, _] = region_rect([1., 0., 639., 434.], [64., 20.], [460., 16.]).unwrap();
    assert!(top >= 24.);
    let [x, y, w, h] = region_rect([954., 0., 70., 120.], [88., 20.], [460., 16.]).unwrap();
    assert!(y >= 20. && x + w <= 1024. && y + h <= 120.);
    assert!((w / h - 88. / 20.).abs() < 0.001);
}
#[test]
fn guild_map_blocks_world_clicks_and_discards_interrupted_controls() {
    let mut map = Minimap::new(Vec::new(), [70., 120.], true);
    for width in [1024., 1366., 1920.] {
        let viewport = [width, 768.];
        let body = [width - 70., 60.];
        let zoom = [width - 34., 9.];
        let expand = [width - 14., 9.];
        assert!(map.pointer(body, true, viewport));
        assert!(!map.pointer(zoom, false, viewport));
        assert!(!map.pointer([width - 71., 60.], true, viewport));
        assert!(!map.pointer([width - 60., 120.], true, viewport));
        assert!(map.pointer(zoom, true, viewport));
        assert!(map.captured());
        map.cancel_pointer();
        assert!(!map.captured());
        assert!(!map.pointer(zoom, false, viewport));
        assert!(map.pointer(expand, true, viewport));
        assert!(map.pointer(zoom, false, viewport));
        assert!(!map.captured());
        assert!(map.fitted && !map.expanded);
        assert!(map.pointer(zoom, true, viewport));
        assert!(map.pointer(zoom, false, viewport));
        assert!(!map.fitted);
        map.pointer(zoom, true, viewport);
        map.pointer(zoom, false, viewport);
    }
}

#[test]
fn installed_team_markers_load_with_the_map() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let map = Minimap::load(&mut assets, 1002).unwrap().unwrap();
    for key in FLASH.into_iter().chain(["@team-captain", "@team-mate"]) {
        assert!(map.images.iter().any(|(name, _)| *name == key), "{key}");
    }
}
#[test]
fn minimap_starts_on_the_whole_map_not_the_zoomed_crop() {
    let minimap = Minimap::new(Vec::new(), [753.0, 512.0], false);
    assert!(minimap.fitted, "default must show the full map");
    assert!(!minimap.expanded);
}
#[test]
fn twin_city_projection_matches_client() {
    let point = project_cell(
        [425.0, 367.0],
        [972, 972],
        [26368.0, 17920.0],
        [753.0, 512.0],
    );
    assert!((point[0] - 429.5024).abs() < 0.001);
    assert!((point[1] - 174.1714).abs() < 0.001);
}
#[test]
fn frames_are_row_major_with_unequal_widths() {
    let frames = [377, 376, 377, 376]
        .into_iter()
        .enumerate()
        .map(|(i, w)| image::RgbaImage::from_pixel(w, 256, image::Rgba([i as u8, 0, 0, 255])))
        .collect::<Vec<_>>();
    let image = stitch(&frames);
    assert_eq!(image.dimensions(), (753, 512));
    for (i, [x, y]) in [[0, 0], [377, 0], [0, 256], [377, 256]]
        .into_iter()
        .enumerate()
    {
        assert_eq!(image.get_pixel(x, y)[0], i as u8);
    }
}
#[test]
fn crop_clamps_but_does_not_pin_markers() {
    assert_eq!(
        crop([0.0, 0.0], [753.0, 512.0], [170.0, 128.0]),
        [0.0, 0.0, 170.0, 128.0]
    );
    assert!(clipped("hero", [-30.0, 0.0, 16.0, 16.0], [0.0, 0.0, 170.0, 128.0]).is_none());
    assert_eq!(
        clipped("hero", [-8.0, 0.0, 16.0, 16.0], [0.0, 0.0, 170.0, 128.0])
            .unwrap()
            .uv,
        [0.5, 0.0, 0.5, 1.0]
    );
}
