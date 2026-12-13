use super::*;
#[test]
fn native_sequence_keeps_padding_and_negates_authored_x() {
    let mut b = vec![0xcc; 148];
    b[..4].copy_from_slice(&1u32.to_le_bytes());
    b[4..15].copy_from_slice(b"swordgas-m\0");
    b[132..136].copy_from_slice(&50i32.to_le_bytes());
    b[136..140].copy_from_slice(&0i32.to_le_bytes());
    b[140..144].copy_from_slice(&60i32.to_le_bytes());
    b[144..148].copy_from_slice(&25i32.to_le_bytes());
    let s = Sequence::parse(&b).unwrap();
    assert_eq!(s.entries[0].effect, "swordgas-m");
    assert_eq!(s.entries[0].offset, [-60., 25.]);
    assert_eq!(s.entries[0].delay_ms, 50);
    assert_eq!(s.entries[0].raw[127], 0xcc);
    assert!(Sequence::parse(&b[..147]).is_err());
    let row = &s.entries[0];
    assert_eq!(row.directed_offset([64., 0.]), [60., 0.]);
    assert_eq!(row.directed_offset([0., -64.]), [0., -30.]);
    assert_eq!(row.directed_offset([64., 32.]), [52., 26.]);
    assert_eq!(row.directed_offset([0., 0.]), [0., 0.]);
    b[136..140].copy_from_slice(&(-1i32).to_le_bytes());
    assert!(Sequence::parse(&b).is_err());
}
