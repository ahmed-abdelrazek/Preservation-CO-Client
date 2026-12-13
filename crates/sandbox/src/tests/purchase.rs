use super::*;
#[test]
fn affordability_and_inventory_both_bound_the_quantity() {
    assert_eq!(maximum(4_994_918, 220, 26), 14);
    assert_eq!(maximum(440, 220, 0), 2);
    assert_eq!(maximum(100, 220, 0), 0);
    assert_eq!(maximum(u64::MAX, 1, 40), 0);
    assert_eq!(maximum(u64::MAX, 1, 41), 0);
    assert_eq!(maximum(u64::MAX, 0, 0), 0);
    let mut p = Purchase::new(2888, 1000000);
    p.edit("10", false);
    assert_eq!(p.amount(), Some(10));
    p.edit("", true);
    assert_eq!(p.amount(), Some(1));
    p.edit("-1", false);
    assert_eq!(p.amount(), Some(1));
}
