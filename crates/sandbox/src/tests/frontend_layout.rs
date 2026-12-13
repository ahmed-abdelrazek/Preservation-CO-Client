use super::*;
#[test]
fn intro_fills_wide_tall_and_small_windows_without_stretching_the_dragons() {
    for viewport in [[1366., 768.], [1920., 1080.], [1024., 900.], [800., 600.]] {
        let layout = Layout::new(viewport);
        let r = layout.intro_movie();
        assert!(r.0 <= 0. && r.1 <= 0.);
        assert!(r.0 + r.2 >= layout.width as f32 && r.1 + r.3 >= layout.height as f32);
        assert!((r.2 / r.3 - 4. / 3.).abs() < 0.002);
        let (top, bottom) = layout.intro_handoff(27);
        assert_eq!(top, 0.);
        assert_eq!(bottom, layout.dy());
    }
    let r = Layout::new([1366., 768.]).intro_movie();
    assert_eq!((r.0, r.2), (0., 1366.));
    assert!(r.1 < 0.);
}
#[test]
fn wide_and_tall_views_use_the_whole_viewport() {
    for viewport in [[1366., 768.], [1920., 1080.], [1024., 900.], [800., 600.]] {
        let l = Layout::new(viewport);
        let p = l.point(viewport);
        assert!((p[0] - l.width as f32).abs() < 1.0);
        assert!((p[1] - l.height as f32).abs() < 1.0);
    }
}
#[test]
fn reflow_preserves_foreground_dimensions_and_anchors() {
    let l = Layout::new([1366., 768.]);
    let a = l.rect(Page::Class, Action::Card(7), Rect(0., 0., 120., 410.));
    assert_eq!((a.0, a.2, a.3), (342., 120., 410.));
    let b = l.rect(Page::Login, Action::Group(0), Rect(10., 20., 158., 58.));
    assert_eq!(b.0, 10.);
}
