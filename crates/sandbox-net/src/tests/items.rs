use super::*;
#[test]
fn improve_material_determines_native_action() {
    assert_eq!(improvement_level(1_088_000), Some(false));
    for kind in [1_088_001, 1_088_002] {
        assert_eq!(improvement_level(kind), Some(true));
    }
    for kind in [700013, 1_088_003, 420239] {
        assert_eq!(improvement_level(kind), None);
    }
}
#[test]
fn bulk_buy_uses_one_native_packet_with_a_bounded_quantity() {
    let b = buy(MALL_ID, 181345, 14).unwrap();
    assert_eq!(b.len(), 24);
    assert_eq!(&b[20..24], &14_u32.to_le_bytes());
    let a = Action::decode(&b).unwrap();
    assert_eq!((a.identity, a.parameter, a.kind), (MALL_ID, 181345, 1));
    assert!(buy(MALL_ID, 181345, 0).is_err());
    assert!(buy(MALL_ID, 181345, 41).is_err());
}
#[test]
fn repair_uses_owned_damaged_bag_equipment_without_a_client_price() {
    let mut raw = [0; 44];
    raw[0] = 44;
    raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&1234_u32.to_le_bytes());
    raw[8..12].copy_from_slice(&420239_u32.to_le_bytes());
    raw[12..14].copy_from_slice(&50_u16.to_le_bytes());
    raw[14..16].copy_from_slice(&100_u16.to_le_bytes());
    let mut item = packet::ItemInfo::decode(&raw).unwrap();
    assert!(!item.broken_equipment());
    let mut broken = item.clone();
    broken.raw[12..14].fill(0);
    assert!(broken.broken_equipment());
    let mut bag = vec![broken];
    for id in 1..=5 {
        assert!(!has_repair_meteors(&bag));
        bag.push(packet::ItemInfo {
            kind: 1_088_001,
            identity: id,
            ..item.clone()
        });
    }
    assert!(has_repair_meteors(&bag));
    bag[1].slot = 1;
    assert!(!has_repair_meteors(&bag));
    let action = Action::decode(&repair(&item).unwrap()).unwrap();
    assert_eq!(
        (action.identity, action.kind, action.parameter),
        (1234, 14, 0)
    );
    item.slot = 4;
    assert!(repair(&item).is_err());
    item.slot = 0;
    item.raw[12..14].copy_from_slice(&100_u16.to_le_bytes());
    assert!(repair(&item).is_err());
}
#[test]
fn native_unequip_rejects_main_before_offhand_and_full_inventory() {
    let make = |id: u32, slot: u8| {
        let mut b = [0_u8; 44];
        b[0] = 44;
        b[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        b[4..8].copy_from_slice(&id.to_le_bytes());
        b[8..12].copy_from_slice(&420339_u32.to_le_bytes());
        b[16] = 1;
        b[18] = slot;
        packet::ItemInfo::decode(&b).unwrap()
    };
    let main = make(1, 4);
    let off = make(2, 5);
    assert!(check_unequip(&main, &[main.clone(), off.clone()]).is_err());
    assert!(check_unequip(&off, &[main.clone(), off.clone()]).is_ok());
    assert!(check_unequip(&main, std::slice::from_ref(&main)).is_ok());
    let full: Vec<_> = (10..50).map(|id| make(id, 0)).collect();
    assert!(check_unequip(&main, &full).is_err());
}
#[test]
fn drop_coordinate_overload_is_y_then_x_on_the_wire() {
    let packet = Action {
        identity: 42,
        parameter: drop_position(465, 327),
        kind: 3,
        timestamp: 0,
    }
    .encode();
    assert_eq!(&packet[8..14], &[0x47, 0x01, 0xd1, 0x01, 3, 0]);
}
#[test]
fn native_drop_search_never_wraps_map_edges_or_selects_blocked_cells() {
    assert_eq!(drop_tile([0, 0], |p| p == [0, 1]), Some([0, 1]));
    assert_eq!(drop_tile([465, 327], |p| p == [465, 328]), Some([465, 328]));
    assert_eq!(drop_tile([u16::MAX; 2], |_| false), None);
}
#[test]
fn randomized_drop_covers_only_free_cells_of_the_nine_cell_neighborhood() {
    let mut selected = std::collections::BTreeSet::new();
    for seed in 0..9 {
        selected.insert(drop_tile_random([10, 10], seed, |_| true).unwrap());
    }
    assert_eq!(selected.len(), 9);
    assert!(selected.contains(&[10, 10]));
    assert!(
        selected
            .iter()
            .all(|p| p[0].abs_diff(10) <= 1 && p[1].abs_diff(10) <= 1)
    );
    assert_eq!(
        drop_tile_random([10, 10], 99, |p| p == [10, 10]),
        Some([10, 10])
    );
    assert_eq!(drop_tile_random([0, 0], 0, |p| p == [u16::MAX; 2]), None);
    assert_eq!(drop_tile_random([u16::MAX; 2], 0, |p| p == [0, 0]), None);
    assert_eq!(drop_tile_random([10, 10], 0, |_| false), None);
}
#[test]
fn native_layout_includes_wire_header_and_rejects_truncation() {
    let action = Action {
        identity: 0x12345678,
        parameter: 5,
        kind: 4,
        timestamp: 99,
    };
    let bytes = action.encode();
    assert_eq!(&bytes[4..14], &[0x78, 0x56, 0x34, 0x12, 5, 0, 0, 0, 4, 0]);
    assert_eq!(Action::decode(&bytes).unwrap(), action);
    for end in 0..bytes.len() {
        assert!(Action::decode(&bytes[..end]).is_err());
    }
    let mut extended = bytes;
    extended.extend_from_slice(&[0; 4]);
    extended[0] = 28;
    assert!(Action::decode(&extended).is_err());
}
#[test]
fn allocations_are_bounded_before_queueing_and_do_not_wrap() {
    assert_eq!(
        allocate([1, 2, 3, 4], 10).unwrap(),
        vec![8, 0, 0, 4, 1, 2, 3, 4]
    );
    assert!(allocate([0; 4], 30).is_err());
    assert!(allocate([255; 4], 30).is_err());
    assert!(allocate([1, 0, 0, 0], 0).is_err());
}
