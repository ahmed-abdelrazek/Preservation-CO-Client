use super::depth_passes;
#[test]
fn quality_animation_uses_elapsed_100ms_ticks_and_wraps_at_eight_frames() {
    for (seconds, frame) in [
        (0.0, 0),
        (0.099, 0),
        (0.1, 1),
        (0.799, 7),
        (0.8, 0),
        (1.0, 2),
    ] {
        assert_eq!(super::quality_frame(seconds, 8), frame);
    }
    assert_eq!(super::quality_frame(f32::NAN, 8), 0);
    assert_eq!(super::quality_frame(10.0, 0), 0);
    assert_eq!(super::quality_frame(-1.0, 8), 0);
}
#[test]
fn portrait_depth_is_separate_from_every_native_entity_id() {
    assert_eq!(
        depth_passes(
            [
                Some(u64::from(u32::MAX)),
                None,
                Some(1_u64 << 32),
                Some(1_u64 << 32),
                None
            ]
            .into_iter()
        ),
        vec![0..2, 2..5]
    );
}
#[test]
fn logical_scissors_become_physical_pixels_at_every_scale() {
    // Unscaled: unchanged.
    assert_eq!(
        super::scaled_scissor([45.0, 125.0, 140.0, 205.0], 1.0, [1366, 768]),
        super::scissor_rect([45.0, 125.0, 140.0, 205.0], [1366, 768])
    );
    // 125%: the same logical panel covers 1.25x as many physical pixels.
    assert_eq!(
        super::scaled_scissor([40.0, 80.0, 80.0, 40.0], 1.25, [1920, 1200]),
        Some([50, 100, 100, 50])
    );
    // A rectangle partly outside the logical window is still clamped to the surface.
    let clipped = super::scaled_scissor([1500.0, 900.0, 200.0, 200.0], 1.25, [1920, 1200]).unwrap();
    assert_eq!(clipped[0] + clipped[2], 1920);
    assert_eq!(clipped[1] + clipped[3], 1200);
    assert_eq!(
        super::scaled_scissor([0.0, 0.0, 0.0, 10.0], 1.5, [100, 100]),
        None
    );
}
#[test]
fn portrait_scissor_cannot_spill_outside_the_panel_or_window() {
    assert_eq!(
        super::scissor_rect([45.0, 125.0, 140.0, 205.0], [1366, 768]),
        Some([45, 125, 140, 205])
    );
    assert_eq!(
        super::scissor_rect([-2.5, 3.5, 5.0, 6.0], [100, 100]),
        Some([0, 3, 3, 7])
    );
    for r in [
        [200.0, 0.0, 5.0, 5.0],
        [0.0, 0.0, 0.0, 5.0],
        [f32::NAN, 0.0, 5.0, 5.0],
    ] {
        assert_eq!(super::scissor_rect(r, [100, 100]), None);
    }
}
#[test]
fn actor_depth_is_reset_without_disturbing_interleaved_painter_order() {
    assert_eq!(
        depth_passes(
            [
                None,
                Some(1),
                Some(1),
                None,
                Some(2),
                None,
                Some(0),
                Some(0)
            ]
            .into_iter()
        ),
        vec![0..4, 4..6, 6..8]
    );
    assert_eq!(depth_passes([None, None].into_iter()), vec![0..2]);
    assert_eq!(depth_passes(std::iter::empty()), vec![0..0]);
}
#[test]
fn loads_supplied_count_b_and_ko_emblem_assets() {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/5065"));
    if !root.is_dir() {
        return;
    }
    let mut assets = crate::assets::Assets::open(root).unwrap();
    for path in [
        "c3/effect/CountB/CountB0.dds",
        "c3/effect/CountB/CountBZ.dds",
        "c3/effect/CountR/CountR0.dds",
        "c3/effect/CountR/CountRZ.dds",
        "data/pic/ko/ko.dds",
    ] {
        let img = assets.image(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(img.width() > 0 && img.height() > 0, "{path}");
    }
}
#[test]
fn count_b_glyphs_crop_transparent_margins_for_tight_kerning_and_scale() {
    let mut padded = image::RgbaImage::new(64, 64);
    for y in 10..50 {
        for x in 20..36 {
            padded.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
        }
    }
    let cropped = super::crop_opaque(&padded);
    assert_eq!(cropped.width(), 18);
    assert_eq!(cropped.height(), 42);
}
#[test]
fn multi_tile_noticeboard_sorts_behind_ghostmaster_and_in_front_of_rear_actor() {
    let obj = |tag: &str, tile: [f32; 2], base: [f32; 2]| super::WorldObject {
        tile,
        base,
        scene_part: false,
        draws: vec![super::Draw {
            texture: tag.into(),
            vertices: Vec::new(),
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: crate::weapon_effects::Blend::Alpha,
        }],
        children: Vec::new(),
    };
    let ordered = super::order_world_objects(vec![
        obj("noticeboard", [435.0, 446.0], [2.0, 5.0]),
        obj("ghostmaster", [436.0, 443.0], [1.0, 1.0]),
        obj("rear-actor", [434.0, 443.0], [1.0, 1.0]),
    ]);
    let tags: Vec<&str> = ordered
        .iter()
        .map(|o| o.draws[0].texture.as_str())
        .collect();
    assert_eq!(tags, ["rear-actor", "noticeboard", "ghostmaster"]);
}
#[test]
fn ui_depth_passes_keep_portrait_after_hud_background() {
    let passes = depth_passes([Some(0), None, Some(1_u64 << 32), None].into_iter());
    // World hero + @hud stay before portrait's isolated depth pass (index 2).
    assert_eq!(passes, vec![0..2, 2..4]);
}
#[test]
fn trail_ribbon_feathers_outer_edges_to_transparent_and_tapers_center() {
    let verts = super::trail_ribbon_vertices(
        &[[0.0, 0.0], [0.0, -20.0], [0.0, -40.0]],
        [400.0, 300.0],
        [1024.0, 768.0],
        5.2,
    );
    assert_eq!(verts.len(), 24);
    let edge_zero = verts
        .iter()
        .filter(|v| v.uv[1] == 0.0 || v.uv[1] == 1.0)
        .all(|v| v.opacity == 0.0);
    assert!(edge_zero, "outer ribbon edges must feather to opacity 0.0");
    let head_center = verts
        .iter()
        .find(|v| (v.uv[1] - 0.5).abs() < 1e-6 && v.uv[0] > 0.9)
        .unwrap()
        .opacity;
    let tail_center = verts
        .iter()
        .find(|v| (v.uv[1] - 0.5).abs() < 1e-6 && v.uv[0] < 0.1)
        .unwrap()
        .opacity;
    assert!(head_center > 0.65 && head_center < 0.75);
    assert!(tail_center < 0.01);
}
