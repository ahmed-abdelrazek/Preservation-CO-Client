use super::*;
#[test]
fn native_withdrawal_can_echo_the_original_forty_byte_request() {
    let mut w = Warehouse {
        npc: 8,
        items: vec![Item {
            identity: 42,
            kind: 500005,
            raw: vec![0; 24],
        }],
        ..Default::default()
    };
    let bytes = request(8, 2, 42).unwrap();
    assert!(w.receive(&bytes).unwrap());
    assert!(w.items.is_empty());
    assert_eq!(w.raw.len(), 40);
    let mut short = bytes[..16].to_vec();
    short[0] = 16;
    assert!(w.receive(&short).unwrap());
    let mut bad = bytes[..20].to_vec();
    bad[0] = 20;
    assert!(w.receive(&bad).is_err());
}
#[test]
fn request_uses_native_allocation_and_storage_type() {
    let b = request(8, 1, 42).unwrap();
    assert_eq!(b.len(), 40);
    assert_eq!(&b[8..16], &[1, 10, 0, 0, 42, 0, 0, 0]);
    assert!(request(0, 0, 0).is_err());
    assert!(request(8, 0, 42).is_err());
    assert!(request(8, 3, 42).is_err());
}
#[test]
fn lists_are_atomic_and_include_the_wire_header() {
    let mut b = vec![0; 40];
    b[..2].copy_from_slice(&40_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1102_u16.to_le_bytes());
    b[4..8].copy_from_slice(&8_u32.to_le_bytes());
    b[12] = 1;
    b[16] = 42;
    b[20..24].copy_from_slice(&420239_u32.to_le_bytes());
    b[39] = 2;
    let mut w = Warehouse {
        npc: 8,
        ..Default::default()
    };
    assert!(w.receive(&b).unwrap());
    assert_eq!(w.items[0].raw.len(), 24);
    assert_eq!(w.items[0].color(), 2);
    let saved = w.raw.clone();
    b[12] = 2;
    assert!(w.receive(&b).is_err());
    assert_eq!(w.raw, saved);
    for end in 0..b.len() {
        assert!(w.receive(&b[..end]).is_err());
    }
}
