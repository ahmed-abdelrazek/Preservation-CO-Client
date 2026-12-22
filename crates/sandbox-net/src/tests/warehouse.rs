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
fn native_empty_sash_reply_uses_the_container_id_and_zero_storage_type() {
    let mut sash = Warehouse {
        npc: 770967,
        sash_slots: Some(3),
        ..Default::default()
    };
    let mut reply = [16, 0, 78, 4, 151, 195, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    reply[4] -= 1;
    assert!(!sash.receive(&reply).unwrap());
    reply[4] += 1;
    reply[9] = 10;
    assert!(!sash.receive(&reply).unwrap());
    assert!(!sash.ready);
    reply[9] = 0;
    assert!(sash.receive(&reply).unwrap());
    assert!(sash.ready && sash.items.is_empty());
    reply[12] = 1;
    assert!(sash.receive(&reply).is_err());
    assert!(sash.items.is_empty());

    // The same zero discriminator occurs on deposit, refresh and withdrawal.
    let mut row = sash_request(sash.npc, 1, 1).unwrap();
    row[9] = 0;
    row[16..20].copy_from_slice(&770975u32.to_le_bytes());
    row[20..24].copy_from_slice(&1000000u32.to_le_bytes());
    assert!(sash.receive(&row).unwrap());
    assert!(sash.receive(&row).is_err());
    row[8] = 0;
    assert!(sash.receive(&row).unwrap());
    assert_eq!(sash.items.len(), 1);
    assert_eq!(sash.items[0].identity, 770975);
    let mut remove = sash_request(sash.npc, 2, 770975).unwrap();
    remove[9] = 0;
    assert!(sash.receive(&remove).unwrap());
    assert!(sash.items.is_empty());
}

#[test]
fn sash_lists_are_isolated_and_bounded() {
    for n in [3, 6, 9] {
        assert_eq!(sash_capacity(1100000 + n), Some(n as usize));
    }
    assert_eq!(sash_capacity(1100004), None);
    let mut w = Warehouse {
        npc: 123,
        sash_slots: Some(3),
        ..Default::default()
    };
    let mut b = sash_request(123, 0, 0).unwrap();
    assert_eq!(b[9], 30);
    b[12] = 1;
    b[16] = 55;
    b[20] = 33;
    assert!(
        !Warehouse {
            npc: 123,
            ..Default::default()
        }
        .receive(&b)
        .unwrap()
    );
    assert!(w.receive(&b).unwrap());
    b[8] = 1;
    for id in [56, 57] {
        b[16] = id;
        assert!(w.receive(&b).unwrap());
    }
    b[16] = 58;
    assert!(w.receive(&b).is_err());
    assert!(!w.receive(&request(123, 2, 55).unwrap()).unwrap());
    assert_eq!(w.items.len(), 3);
    assert!(w.receive(&sash_request(123, 2, 55).unwrap()).unwrap());
    assert_eq!(w.items.len(), 2);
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
