use super::*;

fn line(x: f32) -> Line {
    [[x, 10., 0.], [x, 0., 0.]]
}

#[test]
fn the_ribbon_takes_five_steps_between_lines_and_keeps_the_blade_length() {
    // A quarter turn about the hilt: the straight path between tips cuts the
    // arc, and the native step pushes it back out.
    let lines = [[[10., 0., 0.], [0., 0., 0.]], [[0., 10., 0.], [0., 0., 0.]]];
    let vertices = ribbon(&lines);
    assert_eq!(vertices.len(), 5 * 6);
    for (p, uv, _) in &vertices {
        let radius = distance(*p, [0.; 3]);
        let expected = if uv[1] == 0. { 10. } else { 0. };
        assert!((radius - expected).abs() < 1e-3);
    }
    assert_eq!(vertices[0].1, [0., 0.]);
    assert_eq!(vertices[vertices.len() - 1].1, [0.95, 1.]);
    assert!(ribbon(&[]).is_empty());
}

#[test]
fn earlier_positions_are_read_between_the_draws_around_them() {
    let start = Instant::now();
    let at = |ms| start + std::time::Duration::from_millis(ms);
    let history: VecDeque<_> = [(at(0), line(0.)), (at(100), line(10.))].into();
    let x = |back| sample(&history, at(100), back)[0][0];
    assert!((x(0.) - 10.).abs() < 1e-3);
    assert!((x(0.025) - 7.5).abs() < 1e-3);
    assert!(x(0.1).abs() < 1e-3);
    assert!(x(5.).abs() < 1e-3);
}

#[test]
fn action_effects_table_is_cached_on_assets() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/Action3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let first = assets.action_effects().unwrap();
    let second = assets.action_effects().unwrap();
    assert!(Arc::ptr_eq(&first, &second));
}
