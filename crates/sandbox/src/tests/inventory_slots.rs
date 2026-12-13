use super::*;
#[test]
fn removal_shifts_later_cells_without_sorting_the_survivors() {
    let mut slots = Slots::default();
    slots.sync([30, 40, 50]);
    slots.sync([10, 30, 50]);
    assert_eq!(&slots.0[..4], &[Some(30), Some(50), Some(10), None]);
    slots.move_to(30, 7);
    slots.sync([50, 30, 10]);
    assert_eq!(slots.0[7], Some(30));
    assert_eq!(slots.0[0], None);
    slots.move_to(50, 2);
    assert_eq!(&slots.0[1..3], &[Some(10), Some(50)]);
}
#[test]
fn bag_coordinates_follow_right_edge() {
    assert_eq!(Slots::cell([1124.0, 28.0], 1366), Some(0));
    assert_eq!(Slots::cell([1338.0, 371.0], 1366), Some(39));
    assert_eq!(Slots::cell([1123.0, 28.0], 1366), None);
}
