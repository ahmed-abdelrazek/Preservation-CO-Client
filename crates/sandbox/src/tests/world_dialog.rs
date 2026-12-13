use super::*;
#[test]
fn world_buttons_scale_and_stay_in_the_game_viewport() {
    let catalog = sandbox_data::servers::ServerCatalog { groups: Vec::new() };
    let mut f = Frontend::new(catalog, true);
    f.apply(Action::Exit, std::time::Duration::ZERO);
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
        for (action, r) in buttons(&f) {
            let point = [
                p[0] + (r[0] + r[2] * 0.5) * p[2] / SIZE[0],
                p[1] + (r[1] + r[3] * 0.5) * p[3] / SIZE[1],
            ];
            assert_eq!(hit(&f, point, viewport), Some(action));
        }
        assert_eq!(hit(&f, [0.0, 0.0], viewport), None);
    }
}
