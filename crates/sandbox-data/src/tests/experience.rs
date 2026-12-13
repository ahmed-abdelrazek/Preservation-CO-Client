use super::*;
#[test]
fn experience_preserves_wide_thresholds_and_rejects_gaps_duplicates_and_truncated_caps() {
    let t = Table::text("1 8589134588 2\n2 0 0\n").unwrap();
    assert_eq!(t.maximum(1), Some(8589134588));
    assert_eq!(t.maximum(2), Some(0));
    assert_eq!(t.maximum(200), None);
    assert_eq!(t.maximum(0), None);
    assert_eq!(t.level_count(), 2);
    for text in [
        "",
        "1 10 2",
        "1 10 2\n1 0 0",
        "2 0 0",
        "1 0 0\n2 0 0",
        "1 10 2 3\n2 0 0",
    ] {
        assert!(Table::text(text).is_err());
    }
    for bytes in [&[][..], &[0][..], &[255; 16][..]] {
        assert!(Table::parse(bytes).is_err());
    }
}
