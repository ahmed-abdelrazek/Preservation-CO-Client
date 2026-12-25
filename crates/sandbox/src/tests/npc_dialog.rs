use super::*;
#[test]
fn twelve_choices_use_two_columns_six_rows_without_a_scroll_footer() {
    let page = Snapshot {
        options: (0..12).map(|i| (i, format!("Option {i}"))).collect(),
        ..Default::default()
    };
    let l = layout(&page, "", 542, Some((64, 64, [10, 10])), 0, |_| 7.);
    assert_eq!(l.choices.len(), 12);
    assert_eq!(l.pages, 1);
    for (i, (_, _, r)) in l.choices.iter().enumerate() {
        assert_eq!(r[0], 18. + (i % 2) as f32 * 253.);
        assert_eq!(r[1], 84. + (i / 2) as f32 * 22.);
    }
    let short = layout(
        &Snapshot {
            text: "Hello".into(),
            options: vec![(1, "Yes".into())],
            ..Default::default()
        },
        "",
        542,
        None,
        0,
        |_| 7.,
    );
    assert!(short.size.1 < l.size.1);
}
#[test]
fn completed_text_only_page_offers_local_close() {
    let p = Snapshot {
        text: "Hello".into(),
        ..Default::default()
    };
    let l = layout(&p, "", 542, None, 0, |_| 7.);
    assert_eq!(l.choices[0].0, Hit::Close);
    assert_eq!(l.choices[0].1, "See you later");
}
#[test]
fn oversized_pages_preserve_all_server_links_with_at_most_six_rows() {
    let page = Snapshot {
        options: (0..32).map(|i| (i, format!("Choice {i}"))).collect(),
        ..Default::default()
    };
    let pages = layout(&page, "", 542, None, 0, |_| 7.).pages;
    let mut ids = Vec::new();
    for n in 0..pages {
        let l = layout(&page, "", 542, None, n, |_| 7.);
        assert!(l.choices.len() <= 12);
        for (a, _, _) in l.choices {
            if let Hit::Choice(id) = a {
                ids.push(id)
            }
        }
    }
    assert_eq!(ids, (0..32).collect::<Vec<_>>());
}
#[test]
fn picking_uses_both_axes_and_the_dynamic_panel_transform() {
    let rows = [
        (Hit::Choice(1), [18., 90., 240., 20.]),
        (Hit::Choice(2), [271., 90., 240., 20.]),
    ];
    for v in [[1024., 768.], [1366., 768.], [320., 240.], [600., 900.]] {
        let r = panel((542, 125), v);
        assert!(((r[0] + r[2] * 0.5) - v[0] * 0.5).abs() < 0.01);
        let p = [r[0] + 300. * r[2] / 542., r[1] + 95. * r[3] / 125.];
        assert_eq!(hit(&rows, (542, 125), p, v), Some(Hit::Choice(2)));
        assert_eq!(hit(&rows, (542, 125), [-1., -1.], v), None);
        assert!(r[1] + r[3] <= v[1]);
    }
    assert_eq!(text_color(None, None), [255, 255, 0]);
    assert_eq!(
        text_color(Some(Hit::Choice(2)), Some(Hit::Choice(1))),
        [255, 255, 255]
    );
}
#[test]
fn hovering_choice_keeps_normal_cursor_while_close_uses_button_cursor() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets).unwrap();
    view.replace(
        &mut assets,
        Snapshot {
            revision: 1,
            visible: true,
            text: "Where do you want to go?".into(),
            options: vec![(1, "Twin City".into()), (255, "Just passing by.".into())],
            ..Default::default()
        },
    );
    let viewport = [1024., 768.];
    let rect = view.rect(viewport);
    let (_, choice_rect) = view
        .rows
        .iter()
        .find(|(hit, _)| *hit == Hit::Choice(1))
        .unwrap();
    view.pointer(
        [
            rect[0] + (choice_rect[0] + 4.) * rect[2] / view.size.0 as f32,
            rect[1] + (choice_rect[1] + 4.) * rect[3] / view.size.1 as f32,
        ],
        viewport,
    );
    assert!(view.hovered());
    assert!(!view.close_hovered());
    assert!(!view.text_hovered());

    let (_, close_rect) = view
        .rows
        .iter()
        .find(|(hit, _)| *hit == Hit::Close)
        .unwrap();
    view.pointer(
        [
            rect[0] + (close_rect[0] + 4.) * rect[2] / view.size.0 as f32,
            rect[1] + (close_rect[1] + 4.) * rect[3] / view.size.1 as f32,
        ],
        viewport,
    );
    assert!(view.hovered());
    assert!(view.close_hovered());
}

#[test]
fn portrait_stays_inside_dialog_frame_regardless_of_server_position_data() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets).unwrap();
    view.replace(
        &mut assets,
        Snapshot {
            revision: 1,
            visible: true,
            text: "Welcome!".into(),
            portrait: None,
            options: vec![(1, "Ok".into())],
            ..Default::default()
        },
    );
    let baseline_corner = view.image.get_pixel(4, 4).0;
    for (rev, data) in [(2, 0), (3, 10 | (10 << 16))] {
        view.replace(
            &mut assets,
            Snapshot {
                revision: rev,
                visible: true,
                text: "Welcome!".into(),
                portrait: Some((1, data)),
                options: vec![(1, "Ok".into())],
                ..Default::default()
            },
        );
        // Top-left gold frame (x=2, y=2 -> 4,4 at 2x) must remain untouched.
        assert_eq!(view.image.get_pixel(4, 4).0, baseline_corner);
        // Portrait occupies [18..82, 16..80] in 1x space -> [36..164, 32..160] at 2x.
        let mut non_bg = 0;
        for y in 36..156 {
            for x in 40..160 {
                if view.image.get_pixel(x, y).0[3] > 0 {
                    non_bg += 1;
                }
            }
        }
        assert!(non_bg > 500, "Expected portrait pixels inside dialog");
    }
    let l = layout(
        &Snapshot {
            text: "Welcome!".into(),
            portrait: Some((1, 0)),
            options: vec![(1, "Ok".into())],
            ..Default::default()
        },
        "",
        542,
        Some((64, 64, [18, 16])),
        0,
        |_| 7.,
    );
    assert!(l.text[0].1[0] >= 94.0);
    assert!(l.choices[0].2[1] >= 90.0);
}
