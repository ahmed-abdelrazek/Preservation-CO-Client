use super::*;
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
