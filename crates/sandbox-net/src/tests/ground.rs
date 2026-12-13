use super::*;
#[test]
fn floor_packet_has_native_byte_action_and_complete_bounds() {
    let mut b = vec![0; 20];
    b[0] = 20;
    b[2..4].copy_from_slice(&1101_u16.to_le_bytes());
    b[4] = 42;
    b[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
    b[12] = 20;
    b[14] = 30;
    b[18] = 1;
    b[19] = 0xab;
    let i = Item::decode(&b).unwrap();
    assert_eq!(i.raw[19], 0xab);
    let pickup = i.pickup();
    assert_eq!(pickup[18], 3);
    assert_eq!(packet::dword(&pickup, 8).unwrap(), 0);
    for end in 0..b.len() {
        assert!(Item::decode(&b[..end]).is_err());
    }
    b[0] = 21;
    b.push(0);
    assert!(Item::decode(&b).is_err());
}
