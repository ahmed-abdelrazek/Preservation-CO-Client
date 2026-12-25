use super::*;

#[test]
fn an_item_finds_its_row_by_type_and_suffix_then_by_wildcard() {
    let table = Table::parse(
        b"999.401.410.006=Flash4101\r\n\
          999.401.410.999=AnySuffix\r\n\
          999.402.999.007=AnyType\r\n\
          0.401.410.006=OwnLook\r\n\
          999.300.510.009=NONE\r\n\
          999.999.410.009=410009\r\n",
    );
    // Item 410006: look 0, type 410, suffix 006. An exact look wins.
    assert_eq!(table.get(410_006, 401), Some(Effect::Play("OwnLook")));
    assert_eq!(table.get(1_410_006, 401), Some(Effect::Play("Flash4101")));
    assert_eq!(table.get(410_119, 401), Some(Effect::Play("AnySuffix")));
    assert_eq!(table.get(480_007, 402), Some(Effect::Play("AnyType")));
    assert_eq!(table.get(510_009, 300), Some(Effect::Clear));
    // The every-action glow row is not an action effect.
    assert_eq!(table.get(410_009, 100), None);
    assert_eq!(table.get(410_006, 404), None);
}

#[test]
fn malformed_and_oversized_tables_give_no_rows() {
    let table =
        Table::parse(b"999.401.410=x\n999.401.410.006.1=x\na.b.c.d=x\n999.401.410.006=\n=\n");
    assert!(table.is_empty());
    let huge = b"999.401.410.006=x\n".repeat(MAXIMUM_BYTES / 16);
    assert!(Table::parse(&huge).is_empty());
}
