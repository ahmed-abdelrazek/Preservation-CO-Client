use super::*;
#[test]
fn world_buttons_scale_and_stay_in_the_game_viewport() {
    let catalog = sandbox_data::servers::ServerCatalog { groups: Vec::new() };
    let mut f = Frontend::new(catalog, true);
    f.apply(Action::Exit, std::time::Duration::ZERO);
    let rects = buttons(&f);
    assert!(rects.iter().any(|(a, _)| *a == Action::Logout));
    // Verify all 4 buttons stay strictly inside the 290x110 frame and do not overlap.
    for (i, (_, a)) in rects.iter().enumerate() {
        assert!(a[0] >= 0.0 && a[1] >= 0.0 && a[0] + a[2] <= SIZE[0] && a[1] + a[3] <= SIZE[1]);
        for (_, b) in rects.iter().skip(i + 1) {
            let disjoint = a[0] + a[2] <= b[0]
                || b[0] + b[2] <= a[0]
                || a[1] + a[3] <= b[1]
                || b[1] + b[3] <= a[1];
            assert!(disjoint, "Overlapping world dialog buttons: {a:?} vs {b:?}");
        }
    }
    for viewport in [
        [1024.0, 768.0],
        [1366.0, 768.0],
        [600.0, 900.0],
        [320.0, 240.0],
    ] {
        let p = panel(viewport);
        assert!(
            p[0] >= 0.0 && p[1] >= 0.0 && p[0] + p[2] <= viewport[0] && p[1] + p[3] <= viewport[1]
        );
        for (action, r) in &rects {
            let point = [
                p[0] + (r[0] + r[2] * 0.5) * p[2] / SIZE[0],
                p[1] + (r[1] + r[3] * 0.5) * p[3] / SIZE[1],
            ];
            assert_eq!(hit(&f, point, viewport), Some(*action));
        }
        assert_eq!(hit(&f, [0.0, 0.0], viewport), None);
    }
}
#[test]
fn logout_button_frames_match_native_ok_button_frame_at_58x23() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = Assets::open(&root).unwrap();
    let catalog = SectionCatalog::parse(&assets.read("ani/Control.Ani").unwrap());
    let ok_sec = catalog.section("Button0").unwrap();
    let ok_frames = vec![
        assets.image(ok_sec.first("Frame0").unwrap()).unwrap(),
        assets.image(ok_sec.first("Frame1").unwrap()).unwrap(),
    ];
    let Ok(font) = crate::labels::serif_font().or_else(|_| crate::labels::font()) else {
        return;
    };
    let frames = build_logout_frames(&ok_frames, &font);
    assert_eq!(frames.len(), 2);
    assert_ne!(frames[0].as_raw(), frames[1].as_raw());
    for (frame, ok) in frames.iter().zip(ok_frames.iter()) {
        let mut opaque_w = 0_u32;
        let mut opaque_h = 0_u32;
        for y in 0..ok.height() {
            for x in 0..ok.width() {
                if ok.get_pixel(x, y)[3] > 0 {
                    opaque_w = opaque_w.max(x + 1);
                    opaque_h = opaque_h.max(y + 1);
                }
            }
        }
        assert_eq!(frame.dimensions(), (58, opaque_h));
        // The pressed frame has transparent trim, checked against the source below.
        for x in 8..58 - 9 {
            assert_eq!(
                frame.get_pixel(x, opaque_h / 2)[3],
                255,
                "middle row pixel x={x} should be opaque"
            );
        }
        for y in 0..opaque_h {
            for x in 0..8 {
                assert_eq!(frame.get_pixel(x, y), ok.get_pixel(x, y));
            }
            for x in 0..9 {
                assert_eq!(
                    frame.get_pixel(58 - 9 + x, y),
                    ok.get_pixel(opaque_w - 9 + x, y)
                );
            }
        }
    }
}

#[test]
fn exit_dialog_buttons_do_not_highlight_on_hover() {
    let catalog = sandbox_data::servers::ServerCatalog { groups: Vec::new() };
    let mut f = Frontend::new(catalog, true);
    f.apply(Action::Exit, std::time::Duration::ZERO);
    for action in [
        Action::OfflineTraining,
        Action::Logout,
        Action::DialogAccept,
        Action::DialogCancel,
    ] {
        f.hover = Some(action);
        f.pressed = None;
        assert_eq!(button_frame_index(&f, action), 0);
        f.pressed = Some(action);
        assert_eq!(button_frame_index(&f, action), 1);
    }
}
