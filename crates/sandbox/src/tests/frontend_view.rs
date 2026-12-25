use super::*;
#[test]
fn loading_bar_eases_changes_without_getting_ahead_of_real_progress_at_any_fps() {
    for fps in [30, 60, 144, 240] {
        let mut motion = LoadingMotion::default();
        assert_eq!(motion.sample(0.2, Duration::ZERO), 0.2);
        let first = motion.sample(0.8, Duration::from_millis(16));
        assert!(first > 0.2 && first < 0.8);
        let mut previous = first;
        for frame in 1..=fps {
            let value = motion.sample(
                0.8,
                Duration::from_secs_f64(0.016 + f64::from(frame) / f64::from(fps)),
            );
            assert!(value >= previous && value <= 0.8);
            previous = value;
        }
        assert!((previous - 0.8).abs() < 0.0001);
        assert!(motion.sample(1.0, Duration::from_millis(1100)) < 1.0);
        assert_eq!(motion.sample(1.0, Duration::from_millis(1900)), 1.0);
        assert_eq!(motion.sample(0.1, Duration::from_secs(2)), 0.1);
    }
}
#[test]
fn native_loading_dots_keep_cycling_while_online_progress_is_stationary() {
    let mut f = front();
    f.online = true;
    f.online_progress = Some((0.75, "Internal preparation status".into()));
    for (ms, width) in [
        (0, 68),
        (333, 68),
        (334, 72),
        (667, 76),
        (1000, 80),
        (1334, 68),
        (1667, 72),
        (5000, 80),
    ] {
        let now = Duration::from_millis(ms);
        assert_eq!(f.progress(now), 0.75);
        assert_eq!(loading_label_width(now), width);
    }
}
#[test]
fn loading_glow_pulses_independently_of_progress() {
    for (tick, alpha) in [256, 213, 171, 128, 171, 213, 256, 256]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            loading_glow(Duration::from_nanos(
                (tick as u64 * 1_000_000_000).div_ceil(30)
            )),
            alpha
        );
    }
}
#[test]
fn padded_group_effect_maps_to_the_visible_frame_not_the_hit_canvas() {
    let bounds = Rect(21.0, 21.0, 157.0, 58.0);
    let target = Rect(215.0, 220.0, 152.0, 48.0);
    let r = fit_registration(bounds, [200, 100], target);
    let mapped = Rect(
        r.0 + bounds.0 * r.2 / 200.0,
        r.1 + bounds.1 * r.3 / 100.0,
        bounds.2 * r.2 / 200.0,
        bounds.3 * r.3 / 100.0,
    );
    for (actual, expected) in [mapped.0, mapped.1, mapped.2, mapped.3]
        .into_iter()
        .zip([target.0, target.1, target.2, target.3])
    {
        assert!((actual - expected).abs() < 0.001);
    }
}
#[test]
fn clipped_effect_cannot_paint_the_name_strip_or_neighboring_card() {
    let mut dst = RgbaImage::from_pixel(12, 12, Rgba([10, 20, 30, 255]));
    let effect = RgbaImage::from_pixel(10, 10, Rgba([255, 0, 0, 255]));
    blit_in(&mut dst, &effect, -1, 1, Rect(2.0, 2.0, 5.0, 5.0));
    for (x, y, pixel) in dst.enumerate_pixels() {
        assert_eq!(
            *pixel,
            if (2..7).contains(&x) && (2..7).contains(&y) {
                Rgba([255, 0, 0, 255])
            } else {
                Rgba([10, 20, 30, 255])
            }
        );
    }
}
use sandbox_data::servers::{Group, Server, ServerCatalog};
fn front() -> Frontend {
    let server = Server {
        game_endpoint: None,
        name: "Dynamic".into(),
        wire_name: "Wire".into(),
        address: "192.0.2.1".into(),
        port: 9958,
        hint: String::new(),
        picture: String::new(),
    };
    Frontend::new(
        ServerCatalog {
            groups: (0..33)
                .map(|i| Group {
                    name: format!("Group {i}"),
                    movie: format!("Group{i}.swf"),
                    servers: vec![server.clone(); 25],
                })
                .collect(),
        },
        false,
    )
}
#[test]
fn login_buttons_use_full_bitmaps_and_follow_the_right_edge() {
    let f = front();
    for (action, x) in [(Action::Login, 650.), (Action::Exit, 859.)] {
        let button = widgets(&f)
            .into_iter()
            .find(|w| w.action == action)
            .unwrap();
        assert_eq!(
            (button.rect.0, button.rect.2, button.rect.3),
            (x, 132., 40.)
        );
        let point = [x + 342. + 66., 710.];
        assert_eq!(hit(&f, point, [1366., 768.]), Some(action));
    }
}

#[test]
fn pagination_and_modal_hit_testing() {
    let mut f = front();
    assert_eq!(
        widgets(&f)
            .iter()
            .filter(|w| matches!(w.action, Action::Group(_)))
            .count(),
        16
    );
    assert_eq!(
        widgets(&f)
            .iter()
            .filter(|w| matches!(w.action, Action::Server(_)))
            .count(),
        12
    );
    f.apply(Action::ServerPage(true), Duration::ZERO);
    assert!(widgets(&f).iter().any(|w| w.action == Action::Server(12)));
    f.apply(Action::GroupPage(true), Duration::ZERO);
    assert!(widgets(&f).iter().any(|w| w.action == Action::Group(16)));
    f.page = Page::Confirm;
    assert!(hit(&f, [90.0, 220.0], [1024.0, 768.0]).is_none());
    assert_eq!(
        hit(&f, [400.0, 475.0], [1024.0, 768.0]),
        Some(Action::Accept)
    );
}
#[test]
fn error_and_confirmation_hit_targets_stay_inside_resized_game_viewports() {
    let mut f = front();
    f.error = Some("Error".into());
    for viewport in [
        [1024.0, 768.0],
        [1366.0, 768.0],
        [600.0, 900.0],
        [480.0, 320.0],
    ] {
        let layout = crate::frontend_layout::Layout::new(viewport);
        assert!(hit(&f, [20.0, 20.0], viewport).is_none());
        let r = layout.rect(f.page, Action::Dismiss, widgets(&f)[0].rect);
        assert_eq!(
            hit(
                &f,
                [
                    (r.0 + r.2 / 2.0) * layout.scale,
                    (r.1 + r.3 / 2.0) * layout.scale
                ],
                viewport
            ),
            Some(Action::Dismiss)
        );
        assert!(
            r.0 >= 0.0
                && r.1 >= 0.0
                && r.0 + r.2 <= layout.width as f32
                && r.1 + r.3 <= layout.height as f32
        );
    }
    f.error = None;
    f.apply(Action::Exit, Duration::ZERO);
    assert_eq!(widgets(&f).len(), 2);
    assert!(
        widgets(&f)
            .iter()
            .all(|w| matches!(w.action, Action::DialogAccept | Action::DialogCancel))
    );
}
#[test]
fn eight_cards_select_profession_and_gender() {
    let mut f = front();
    f.page = Page::Class;
    assert_eq!(
        widgets(&f)
            .iter()
            .filter(|w| matches!(w.action, Action::Card(_)))
            .count(),
        8
    );
    for i in 0..8 {
        let r = card_rect(i);
        let action = hit(&f, [r.0 + 20.0, r.1 + 20.0], [1024.0, 768.0]).unwrap();
        f.apply(action, Duration::ZERO);
        assert_eq!(selected_card(&f), i);
    }
}
#[test]
fn responsive_coordinates_cover_wide_windows() {
    assert_eq!(
        stage_position([171.0, 0.0], [1366.0, 768.0]),
        Some([171.0, 0.0])
    );
    assert!(stage_position([0.0, 100.0], [1366.0, 768.0]).is_some());
    assert!(stage_position([-1.0, 100.0], [1366.0, 768.0]).is_none());
    assert!(stage_position([1.0, 1.0], [0.0, 0.0]).is_none());
    let mut f = front();
    f.page = Page::Class;
    let l = crate::frontend_layout::Layout::new([1366.0, 768.0]);
    let r = l.rect(f.page, Action::Card(7), card_rect(7));
    assert_eq!(
        hit(&f, [r.0 + 20.0, r.1 + 20.0], [1366.0, 768.0]),
        Some(Action::Card(7))
    );
}
#[test]
fn alpha_blit_clips_and_preserves_colors() {
    let mut dst = RgbaImage::from_pixel(2, 1, Rgba([100, 100, 100, 255]));
    let src = RgbaImage::from_pixel(2, 1, Rgba([200, 0, 0, 128]));
    blit(&mut dst, &src, -1, 0);
    assert_eq!(dst.get_pixel(0, 0), &Rgba([150, 50, 50, 255]));
    assert_eq!(dst.get_pixel(1, 0), &Rgba([100, 100, 100, 255]));
}
