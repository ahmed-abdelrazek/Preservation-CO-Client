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
fn fallback_closes_locally_and_no_old_options_survive_awaiting() {
    let p = Snapshot {
        text: "Hello".into(),
        ..Default::default()
    };
    let l = layout(&p, "", 542, None, 0, |_| 7.);
    assert_eq!(l.choices[0].0, Hit::Close);
    assert_eq!(l.choices[0].1, "See you later");
    let p = Snapshot {
        awaiting: true,
        options: vec![(7, "Old".into())],
        ..Default::default()
    };
    assert!(layout(&p, "", 542, None, 0, |_| 7.).choices.is_empty());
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
