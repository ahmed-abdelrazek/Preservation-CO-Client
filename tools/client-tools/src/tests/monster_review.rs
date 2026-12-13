use super::*;
#[test]
fn sql_catalog_parser_preserves_quotes_and_rejects_partial_rows() {
    let sql = "INSERT INTO monster_definitions (\"id\",\"name\") VALUES ('1','King''sGuard');";
    assert_eq!(
        inserts(sql, "monster_definitions").unwrap()[0]["name"],
        "King'sGuard"
    );
    assert!(
        inserts(
            "INSERT INTO monster_definitions (\"id\") VALUES ('1','extra');",
            "monster_definitions"
        )
        .is_err()
    );
}
#[test]
fn same_map_without_area_overlap_does_not_match() {
    let s = Spawn {
        map: 1002,
        x: 10,
        y: 10,
        w: 5,
        h: 5,
        kind: 1,
    };
    let mut other = s.clone();
    other.x = 100;
    assert!(!s.overlaps(&other));
    other.x = 12;
    assert!(s.overlaps(&other));
    other.map = 1000;
    assert!(!s.overlaps(&other));
}
