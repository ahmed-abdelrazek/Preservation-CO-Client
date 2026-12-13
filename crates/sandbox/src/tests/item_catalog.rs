use super::*;
#[test]
fn ordinary_drops_are_immediate_but_upgraded_unknown_and_special_profiles_confirm() {
    let meta = Item {
        name: "Synthetic".into(),
        level: 1,
        price: 100000,
        cp_price: 0,
        amount: [0; 2],
        sockets: [0; 2],
        plus: 0,
        description: String::new(),
        requirements: [0; 4],
        handling: [0; 2],
        recovery: [100, 0],
        flags: 0,
        combat: [0; 5],
        range: 1,
    };
    let c = Catalog {
        professions: HashMap::new(),
        floor_paths: HashMap::new(),
        additions: HashMap::new(),
        items: HashMap::from([(1000000, meta)]),
        shops: HashMap::new(),
        paths: HashMap::new(),
        icons: HashMap::new(),
    };
    let mut raw = [0_u8; 44];
    raw[0] = 44;
    raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    raw[4] = 1;
    raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
    raw[16] = 1;
    let ordinary = sandbox_net::packet::ItemInfo::decode(&raw).unwrap();
    assert!(!c.confirm_drop(&ordinary));
    assert_eq!(c.sell_price(&ordinary), Some(0));
    raw[12..14].copy_from_slice(&70_u16.to_le_bytes());
    raw[14..16].copy_from_slice(&70_u16.to_le_bytes());
    assert_eq!(
        c.sell_price(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap()),
        Some(33333)
    );
    raw[12..14].copy_from_slice(&35_u16.to_le_bytes());
    assert_eq!(
        c.sell_price(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap()),
        Some(16666)
    );
    raw[28] = 1;
    let upgraded = sandbox_net::packet::ItemInfo::decode(&raw).unwrap();
    assert!(c.confirm_drop(&upgraded));
    raw[8..12].copy_from_slice(&721080_u32.to_le_bytes());
    let unknown = sandbox_net::packet::ItemInfo::decode(&raw).unwrap();
    assert!(c.confirm_drop(&unknown));
}
#[test]
fn native_offhand_professions_and_explicit_drop_slots_do_not_change_default_use() {
    for prof in [11, 15, 21, 25, 40, 45] {
        assert!(offhand_visible(prof, &[]));
    }
    for prof in [10, 20, 100, 135] {
        assert!(!offhand_visible(prof, &[]));
    }
    assert_eq!(equip_slot(420339, 15, &[], None).unwrap(), 4);
    assert_eq!(equip_slot(1000000, 15, &[], None).unwrap(), 0);
    assert_eq!(equip_slot(1050000, 40, &[], None).unwrap(), 5);
    assert_eq!(equip_slot(480339, 15, &[], Some(5)).unwrap(), 5);
    assert!(equip_slot(130109, 15, &[], Some(4)).is_err());
    assert!(equip_slot(480339, 100, &[], Some(5)).is_err());
}
#[test]
fn dyed_armor_icons_use_native_color_prefixes_and_normal_hat_fallback() {
    let c = Catalog {
        professions: HashMap::new(),
        floor_paths: HashMap::new(),
        additions: HashMap::new(),
        items: HashMap::new(),
        shops: HashMap::new(),
        icons: HashMap::new(),
        paths: HashMap::from([
            (2130109, "black".into()),
            (3130109, "normal".into()),
            (3118109, "hat".into()),
            (480339, "club".into()),
        ]),
    };
    assert_eq!(c.icon_key(130109, 2), 2130109);
    assert_eq!(c.icon_key(130109, 3), 3130109);
    assert_eq!(c.icon_key(130109, 255), 3130109);
    assert_eq!(c.icon_key(118109, 2), 3118109);
    assert_eq!(c.icon_key(480339, 2), 480339);
    assert_eq!(c.icon_key(u32::MAX, 2), u32::MAX);
    assert!(c.floor_path(u32::MAX, 3).ends_with("Default.dds"));
}
#[test]
fn attack_reach_comes_from_the_equipped_bow_and_defaults_to_adjacent() {
    let item = |range| Item {
        name: "Synthetic".into(),
        level: 1,
        price: 0,
        cp_price: 0,
        amount: [0; 2],
        sockets: [0; 2],
        plus: 0,
        description: String::new(),
        requirements: [0; 4],
        handling: [0; 2],
        recovery: [0; 2],
        flags: 0,
        combat: [0; 5],
        range,
    };
    let c = Catalog {
        professions: HashMap::new(),
        floor_paths: HashMap::new(),
        additions: HashMap::new(),
        items: HashMap::from([(500003, item(8)), (420239, item(1)), (500009, item(0))]),
        shops: HashMap::new(),
        paths: HashMap::new(),
        icons: HashMap::new(),
    };
    let make = |kind: u32, slot: u8| {
        let mut raw = [0_u8; 44];
        raw[0] = 44;
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        raw[18] = slot;
        sandbox_net::packet::ItemInfo::decode(&raw).unwrap()
    };
    assert_eq!(c.attack_reach(&[]), 1);
    assert_eq!(c.attack_reach(&[make(420239, 4)]), 1);
    assert_eq!(c.attack_reach(&[make(500003, 4)]), 8);
    // A bow in the bag, or in another slot, does not count.
    assert_eq!(c.attack_reach(&[make(500003, 0)]), 1);
    assert_eq!(c.attack_reach(&[make(500003, 5)]), 1);
    // Unknown bow kinds and a zero table value fall back to adjacent.
    assert_eq!(c.attack_reach(&[make(500777, 4)]), 1);
    assert_eq!(c.attack_reach(&[make(500009, 4)]), 1);
}

#[test]
fn upgrade_families_keep_bows_backswords_and_authored_level_digits() {
    assert_eq!(upgrade_key(480239), 444230);
    assert_eq!(upgrade_key(420239), 444230);
    assert_eq!(upgrade_key(500339), 500330);
    assert_eq!(upgrade_key(421239), 421230);
    assert_eq!(upgrade_key(510339), 555330);
    assert_eq!(upgrade_key(130109), 130100);
}
#[test]
fn combat_display_halves_base_offhand_before_full_upgrade_and_gem_bonuses() {
    let meta = |combat| Item {
        name: "Synthetic".into(),
        level: 1,
        price: 0,
        description: String::new(),
        cp_price: 0,
        amount: [0; 2],
        sockets: [0; 2],
        plus: 0,
        requirements: [0; 4],
        handling: [0; 2],
        recovery: [0; 2],
        flags: 0,
        combat,
        range: 1,
    };
    let catalog = Catalog {
        professions: HashMap::new(),
        floor_paths: HashMap::new(),
        items: HashMap::from([
            (111003, meta([0, 0, 10, 20, 30])),
            (410005, meta([100, 200, 0, 0, 0])),
            (480005, meta([80, 160, 0, 0, 0])),
        ]),
        additions: HashMap::from([((444000, 3), [10, 20, 30, 40])]),
        shops: HashMap::new(),
        paths: HashMap::new(),
        icons: HashMap::new(),
    };
    let mut state = sandbox_net::state::State::default();
    let mut raw = vec![0; 75];
    raw[50..52].copy_from_slice(&10_u16.to_le_bytes());
    state
        .initialize(sandbox_net::packet::UserInfo {
            identity: 1,
            name: "Synthetic".into(),
            mate: String::new(),
            lookface: 1003,
            level: 130,
            profession: 15,
            hair: 0,
            health: 100,
            raw,
        })
        .unwrap();
    for (id, kind, slot, plus, gems) in [
        (1, 111003_u32, 1, 0, [0, 0]),
        (2, 410005, 4, 3, [13, 3]),
        (3, 480005, 5, 0, [0, 0]),
    ] {
        let mut b = [0; 44];
        b[0] = 44;
        b[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        b[4] = id;
        b[8..12].copy_from_slice(&kind.to_le_bytes());
        b[12] = 1;
        b[16] = 1;
        b[18] = slot;
        b[28] = plus;
        b[24] = gems[0];
        b[25] = gems[1];
        state
            .item(sandbox_net::packet::ItemInfo::decode(&b).unwrap())
            .unwrap();
    }
    assert_eq!(
        catalog.combat(&state.snapshot().unwrap()),
        Some(["184-345".into(), "30".into(), "57".into(), "70".into()])
    );
}
