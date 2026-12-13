use super::*;

#[test]
fn grid_bounds_and_cells_are_exact() {
    let grid = Grid::new(70, 3, |x, y| (x + y) % 2 == 0).unwrap();
    assert!(grid.open([0, 0]) && !grid.open([1, 0]) && grid.open([1, 1]));
    // Crosses a 64-bit word boundary.
    assert!(grid.open([68, 0]) && !grid.open([69, 0]));
    assert!(!grid.open([-1, 0]) && !grid.open([0, -1]));
    assert!(!grid.open([70, 0]) && !grid.open([0, 3]));
    assert!(Grid::new(0, 5, |_, _| true).is_none());
    assert!(Grid::new(4097, 1, |_, _| true).is_none());
}

#[test]
fn routes_go_around_walls_and_refuse_closed_goals() {
    let wall = |p: [i32; 2]| !(p[0] == 2 && (0..3).contains(&p[1]));
    let open = |p: [i32; 2]| (0..6).contains(&p[0]) && (0..6).contains(&p[1]) && wall(p);
    let path = route([0, 0], [4, 0], open).unwrap();
    assert_eq!(path.last(), Some(&[4, 0]));
    assert!(path.iter().all(|p| open(*p)));
    assert!(route([0, 0], [2, 1], open).is_none());
}

#[test]
fn network_routes_are_bounded_and_unsigned() {
    assert_eq!(
        network_route([0, 0], [2, 0], |p| p[1] == 0 && p[0] >= 0),
        Some(vec![[1, 0], [2, 0]])
    );
    assert!(network_route([0, 0], [-1, 0], |_| true).is_none());
    assert!(network_route([0, 0], [300, 0], |p| p[1] == 0 && p[0] >= 0).is_none());
}
