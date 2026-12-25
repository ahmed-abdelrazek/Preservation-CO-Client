use super::*;

#[test]
fn combat_wear_updates_the_equipped_blade_tooltip_without_reloading_its_model() {
    use sandbox_net::{items::Action, packet::ItemInfo, packet::UserInfo, state::State};

    let catalog = Catalog {
        professions: HashMap::new(),
        weapon_skills: HashMap::new(),
        floor_paths: HashMap::new(),
        additions: HashMap::new(),
        item_prices: Default::default(),
        items: HashMap::new(),
        shops: HashMap::new(),
        paths: HashMap::new(),
        icons: HashMap::new(),
    };
    let mut state = State::default();
    state
        .initialize(UserInfo {
            identity: 4983956,
            name: "Warrior".into(),
            mate: String::new(),
            lookface: 11003,
            level: 110,
            profession: 25,
            hair: 810,
            health: 700,
            raw: vec![0; 75],
        })
        .unwrap();
    let mut row = [0; 44];
    row[..4].copy_from_slice(&[44, 0, 240, 3]);
    row[4..8].copy_from_slice(&770960_u32.to_le_bytes());
    row[8..12].copy_from_slice(&410219_u32.to_le_bytes());
    row[12..14].copy_from_slice(&7000_u16.to_le_bytes());
    row[14..16].copy_from_slice(&7099_u16.to_le_bytes());
    row[16] = 1;
    row[18] = 4;
    state.item(ItemInfo::decode(&row).unwrap()).unwrap();
    let before = state.snapshot().unwrap();
    let shows = |item, text: &str| {
        catalog
            .tooltip(item, None)
            .iter()
            .any(|line| line.text == text)
    };
    assert!(shows(&before.items[0], "Dura.: 70/70"));

    // Run52 received 1009/17 with the main-hand slot, not the instance ID.
    let wear = Action {
        identity: 4,
        parameter: 6999,
        kind: 17,
        timestamp: 0,
    };
    state.item_action(wear).unwrap();
    let after = state.snapshot_since(Some(before.revision)).unwrap();
    assert_eq!(after.appearance_revision, before.appearance_revision);
    assert_eq!(after.items[0].identity, 770960);
    assert!(shows(&after.items[0], "Dura.: 69/70"));
    state.item_action(wear).unwrap();
    assert!(
        state
            .item_action(Action {
                parameter: 65536,
                ..wear
            })
            .is_err()
    );
    assert!(state.snapshot_since(Some(after.revision)).is_none());
}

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
        subtype: String::new(),
        description: String::new(),
        requirements: [0; 4],
        req_sex: 0,
        req_vitality: 0,
        req_spirit: 0,
        handling: [0; 2],
        recovery: [100, 0],
        flags: 0,
        combat: [0; 5],
        range: 1,
    };
    let c = Catalog {
        professions: HashMap::new(),
        weapon_skills: HashMap::new(),
        floor_paths: HashMap::new(),
        additions: HashMap::new(),
        item_prices: Default::default(),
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

    // Ordinary items outside special/rare rules drop immediately without confirmation.
    raw[28] = 0;
    for kind in [
        1_000_000_u32, // Vanilla potion
        721_080,       // MoonBox
        2_100_097,     // SmallCPCard
        700_001,       // Normal PhoenixGem
        410_015,       // Normal Blade
        410_016,       // Refined Blade
        725_001,       // Skillbook
    ] {
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        assert!(
            !c.confirm_drop(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap()),
            "expected direct drop for {kind}"
        );
    }

    // Rare/special items require drop confirmation.
    for kind in [
        700_002_u32, // Refined gem
        700_003,     // Super gem
        410_017,     // Unique Blade
        410_018,     // Elite Blade
        410_019,     // Super Blade
        710_001,     // 710xxx
        1_088_000,   // DragonBall
        1_088_001,   // Meteor
        1_088_002,   // MeteorTear
        721_509,
        1_100_003, // SashS
    ] {
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        assert!(
            c.confirm_drop(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap()),
            "expected drop confirmation for {kind}"
        );
    }

    // Suspicious or locked items are blocked from dropping outright.
    raw[8..12].copy_from_slice(&410_015_u32.to_le_bytes());
    raw[36] = 1;
    assert!(
        c.drop_blocked_notice(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap())
            .is_some()
    );
    raw[36] = 0;
    raw[38] = 1;
    assert!(
        c.drop_blocked_notice(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap())
            .is_some()
    );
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
    assert_eq!(equip_slot(900109, 25, &[], None).unwrap(), 5);
    assert_eq!(equip_slot(480339, 15, &[], Some(5)).unwrap(), 5);
    assert!(equip_slot(900109, 15, &[], None).is_err());
    assert!(equip_slot(900109, 135, &[], None).is_err());
    assert!(equip_slot(900109, 20, &[], None).is_err());
    assert!(equip_slot(900109, 135, &[], Some(5)).is_err());
    assert!(equip_slot(1050000, 15, &[], None).is_err());
    assert!(equip_slot(130109, 15, &[], Some(4)).is_err());
    assert!(equip_slot(480339, 100, &[], Some(5)).is_err());
}
#[test]
fn dyed_armor_icons_use_native_color_prefixes_and_normal_hat_fallback() {
    let c = Catalog {
        professions: HashMap::new(),
        weapon_skills: HashMap::new(),
        floor_paths: HashMap::new(),
        additions: HashMap::new(),
        item_prices: Default::default(),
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
        subtype: String::new(),
        description: String::new(),
        requirements: [0; 4],
        req_sex: 0,
        req_vitality: 0,
        req_spirit: 0,
        handling: [0; 2],
        recovery: [0; 2],
        flags: 0,
        combat: [0; 5],
        range,
    };
    let c = Catalog {
        professions: HashMap::new(),
        weapon_skills: HashMap::new(),
        floor_paths: HashMap::new(),
        additions: HashMap::new(),
        item_prices: Default::default(),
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
        subtype: String::new(),
        description: String::new(),
        cp_price: 0,
        amount: [0; 2],
        sockets: [0; 2],
        plus: 0,
        requirements: [0; 4],
        req_sex: 0,
        req_vitality: 0,
        req_spirit: 0,
        handling: [0; 2],
        recovery: [0; 2],
        flags: 0,
        combat,
        range: 1,
    };
    let catalog = Catalog {
        professions: HashMap::new(),
        weapon_skills: HashMap::new(),
        floor_paths: HashMap::new(),
        item_prices: Default::default(),
        items: HashMap::from([
            (111003, meta([0, 0, 10, 20, 30])),
            (410005, meta([100, 200, 0, 0, 0])),
            (480005, meta([80, 160, 0, 0, 0])),
        ]),
        additions: HashMap::from([((444000, 3), [0, 10, 20, 30, 40, 0, 0])]),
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
#[test]
fn unmet_requirements_render_red_in_tooltips_and_shields_resolve_dyed_icons() {
    assert!(profession_meets(135, 190));
    assert!(profession_meets(135, 195));
    assert!(!profession_meets(132, 195));
    assert!(profession_meets(100, 190));
    assert!(profession_meets(100, 100));
    assert!(!profession_meets(135, 100));
    assert!(profession_meets(135, 132));
    assert!(!profession_meets(142, 132));
    assert!(!profession_meets(24, 25));
    assert!(!profession_meets(24, 15));
    assert!(profession_meets(25, 25));
    assert!(profession_meets(15, 10));
    assert!(!profession_meets(12, 15));

    let shield = || Item {
        name: "SteelShield".into(),
        level: 40,
        price: 1000,
        cp_price: 0,
        amount: [100, 100],
        sockets: [0; 2],
        plus: 0,
        subtype: String::new(),
        description: "A shield.".into(),
        requirements: [20, 0, 50, 20],
        req_sex: 0,
        req_vitality: 10,
        req_spirit: 0,
        handling: [0; 2],
        recovery: [0; 2],
        flags: 0,
        combat: [0, 0, 10, 0, 0],
        range: 1,
    };
    let gem = Item {
        name: "DragonGem".into(),
        description: "Attack bonus".into(),
        ..shield()
    };
    let catalog = Catalog {
        professions: HashMap::from([(20, "Warrior".into())]),
        weapon_skills: HashMap::new(),
        floor_paths: HashMap::from([(3_900_003, "data/MapItemIcon/3900003.dds".into())]),
        additions: HashMap::new(),
        item_prices: Default::default(),
        items: HashMap::from([(900_003, shield()), (700013, gem)]),
        shops: HashMap::new(),
        paths: HashMap::from([
            (3_900_003, "data/ItemMinIcon/3900003.dds".into()),
            (5_900_003, "data/ItemMinIcon/5900003.dds".into()),
        ]),
        icons: HashMap::new(),
    };
    assert_eq!(catalog.icon_key(900_003, 3), 3_900_003);
    assert_eq!(catalog.icon_key(900_003, 5), 5_900_003);
    assert_eq!(
        catalog.floor_path(900_003, 3),
        "data/MapItemIcon/3900003.dds"
    );

    let mut state = sandbox_net::state::State::default();
    let mut raw = vec![0; 75];
    raw[50..52].copy_from_slice(&50_u16.to_le_bytes()); // STR 50 (met)
    raw[52..54].copy_from_slice(&5_u16.to_le_bytes()); // AGI 5 (unmet < 20)
    raw[54..56].copy_from_slice(&10_u16.to_le_bytes()); // VIT 10 (met)
    state
        .initialize(sandbox_net::packet::UserInfo {
            identity: 1,
            name: "Synthetic".into(),
            mate: String::new(),
            lookface: 1003,
            level: 30,      // unmet < 40
            profession: 15, // unmet != Warrior (20)
            hair: 0,
            health: 100,
            raw,
        })
        .unwrap();
    let snap = state.snapshot().unwrap();
    let gem = catalog.embedded_tooltip(700013, Some(&snap));
    assert!(gem.iter().any(|l| l.text.contains("DragonGem")));
    assert!(
        !gem.iter()
            .any(|l| l.text.starts_with("Price:") || l.text.starts_with("Dura."))
    );
    let lines = catalog.offer_tooltip(900_003, 0, Some(&snap));
    let color_of = |prefix: &str| {
        lines
            .iter()
            .find(|l| l.text.starts_with(prefix))
            .map(|l| l.color)
            .unwrap()
    };
    let red = [255, 0, 0];
    let white = [255, 255, 255];
    assert_eq!(color_of("Class:"), red);
    assert_eq!(color_of("Level:"), red);
    assert_eq!(color_of("Strength:"), white);
    assert_eq!(color_of("Agility:"), red);
    assert_eq!(color_of("Vitality:"), white);
}

#[test]
fn job_center_promo_merchant_shop_has_cp_promotion_items_and_prices() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = Assets::open(&root).unwrap();
    let catalog = Catalog::load(&mut assets).unwrap();
    let shop = catalog.shops.get(&4999).expect("PromoMerchant shop 4999");
    assert_eq!(shop.currency, 1);
    assert_eq!(
        shop.items,
        vec![
            1072031, 1072050, 1080001, 1088001, 721080, 1088000, 721258, 721259
        ]
    );
    for id in &shop.items {
        let item = catalog.items.get(id).expect("promotion item in catalog");
        assert!(item.cp_price > 0, "item {id} should have nonzero CP price");
    }
    assert_eq!(catalog.items[&1088001].cp_price, 13);
    assert_eq!(catalog.items[&1088000].cp_price, 220);
    for id in [1072031, 1072050, 1080001, 721080] {
        let cp = catalog.items[&id].cp_price;
        assert!(
            (215..=2916).contains(&cp),
            "scaled item {id} CP price {cp} should be between DragonBall (215) and +6 Stone (2916)"
        );
    }
}

#[test]
fn native_item_and_hotbar_tooltips_match_5065_colors_and_remaining_rules() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = Assets::open(&root).unwrap();
    let catalog = Catalog::load(&mut assets).unwrap();

    let make = |kind: u32, cur: u16, max: u16, plus: u8, bless: u8, enchant: u8, gems: [u8; 2]| {
        let mut raw = [0_u8; 44];
        raw[..2].copy_from_slice(&44_u16.to_le_bytes());
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[4..8].copy_from_slice(&1_u32.to_le_bytes());
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        raw[12..14].copy_from_slice(&cur.to_le_bytes());
        raw[14..16].copy_from_slice(&max.to_le_bytes());
        raw[16] = 1;
        raw[24..26].copy_from_slice(&gems);
        raw[28] = plus;
        raw[29] = bless;
        raw[30] = enchant;
        sandbox_net::packet::ItemInfo::decode(&raw).unwrap()
    };

    // SuperKingOfSword (+12, -7%, 255 enchant, 2x Super Phoenix)
    let sword = make(420339, 7099, 7099, 12, 7, 255, [3, 3]);
    let lines = catalog.tooltip(&sword, None);
    assert_eq!(lines[0].text, "SuperKingOfSword(+12) (Sword)");
    assert_eq!(lines[0].color, [235, 229, 127]);
    assert!(
        lines
            .iter()
            .any(|l| l.text == "Weapon Skill: SwordLevel 12")
    );
    assert!(
        lines
            .iter()
            .any(|l| l.text == "Socket Gem 1: Super Phoenix" && l.color == [125, 249, 131])
    );
    assert!(
        lines
            .iter()
            .any(|l| l.text == "Damage -7%" && l.color == [248, 116, 9])
    );
    assert!(
        lines
            .iter()
            .any(|l| l.text == "Enchanted HP: 255" && l.color == [243, 226, 80])
    );

    // SmallCPCard (2100097) is not equipment and omits Dura.: 0/0
    let cp_card = make(2100097, 0, 0, 0, 0, 0, [0, 0]);
    let cp_lines = catalog.tooltip(&cp_card, None);
    assert_eq!(cp_lines[0].text, "SmallCPCard");
    assert_eq!(cp_lines[0].color, [255, 255, 255]);
    assert!(!cp_lines.iter().any(|l| l.text.starts_with("Dura.:")));

    // Consumable Ginseng (1002010) on hotbar: Amount: 1, HP: +..., Remaining red < 4 / white >= 4
    let ginseng = make(1002010, 1, 1, 0, 0, 0, [0, 0]);
    let hotbar_one = catalog.tooltip_options(&ginseng, None, true, Some(1));
    assert_eq!(hotbar_one[0].text, "Ginseng (Drug)");
    assert!(hotbar_one.iter().any(|l| l.text.starts_with("HP: +")));
    assert!(hotbar_one.iter().any(|l| l.text == "Amount: 1"));
    assert!(
        hotbar_one
            .iter()
            .any(|l| l.text == "Remaining: 1" && l.color == [255, 0, 0])
    );
    let hotbar_four = catalog.tooltip_options(&ginseng, None, true, Some(4));
    assert!(
        hotbar_four
            .iter()
            .any(|l| l.text == "Remaining: 4" && l.color == [255, 255, 255])
    );

    // Warehouse preview omits Dura. while keeping full stats/colors
    let mut row = vec![0_u8; 24];
    row[..4].copy_from_slice(&99_u32.to_le_bytes());
    row[4..8].copy_from_slice(&420339_u32.to_le_bytes());
    row[13] = 12;
    row[14] = 7;
    row[16] = 255;
    row[23] = 3;
    let stored = sandbox_net::warehouse::Item {
        identity: 99,
        kind: 420339,
        raw: row,
    };
    let wh_lines = catalog.tooltip_options(&stored.preview(), None, false, None);
    assert_eq!(wh_lines[0].text, "SuperKingOfSword(+12) (Sword)");
    assert!(!wh_lines.iter().any(|l| l.text.starts_with("Dura.:")));
    assert!(wh_lines.iter().any(|l| l.text == "Damage -7%"));
}

#[test]
fn check_equip_enforces_5065_qualifications_reborn_bypass_and_tooltip_colors() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/itemtype.dat").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let catalog = Catalog::load(&mut assets).unwrap();

    let make_item = |kind: u32| {
        let mut raw = [0_u8; 44];
        raw[..2].copy_from_slice(&44_u16.to_le_bytes());
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[4..8].copy_from_slice(&1_u32.to_le_bytes());
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        raw[16] = 1;
        sandbox_net::packet::ItemInfo::decode(&raw).unwrap()
    };
    let make_status = |level: u8,
                       profession: u8,
                       reborn: u8,
                       lookface: u32,
                       str_stat: u16,
                       agi: u16,
                       vit: u16,
                       spi: u16,
                       flags: u64,
                       prof_id: Option<(u32, u16)>| {
        let mut state = sandbox_net::state::State::default();
        let mut raw = vec![0_u8; 75];
        raw[50..52].copy_from_slice(&str_stat.to_le_bytes());
        raw[52..54].copy_from_slice(&agi.to_le_bytes());
        raw[54..56].copy_from_slice(&vit.to_le_bytes());
        raw[56..58].copy_from_slice(&spi.to_le_bytes());
        raw[69] = reborn;
        state
            .initialize(sandbox_net::packet::UserInfo {
                identity: 1,
                name: "Tester".into(),
                mate: String::new(),
                lookface,
                level,
                profession,
                hair: 0,
                health: 100,
                raw,
            })
            .unwrap();
        let mut snap = state.snapshot().unwrap();
        if flags != 0 {
            snap.attributes.insert(26, flags);
        }
        if let Some((identity, prof_level)) = prof_id {
            snap.proficiencies.push(sandbox_net::combat::Proficiency {
                identity,
                level: prof_level,
                experience: 0,
                raw: [0; 16],
            });
        }
        snap
    };

    let war_armor = make_item(130089); // Trojan WarArmor (lvl > 70)
    let phoenix_armor = make_item(131109); // WarriorMaster PhoenixArmor (prof 25, lvl > 70)
    let pine_robe = make_item(134109); // Taoist PineRobe (prof 190, lvl > 70)
    let leather_armor = make_item(130009); // Trojan LeatherArmor (lvl 15, prof 11)
    let peach_bracelet = make_item(152019); // Taoist PeachBracelet (lvl <= 70)
    let dragon_shield = make_item(900109); // Shield (lvl > 70, prof 21)
    let bow = make_item(500009); // Bow (lvl 15, prof 40)
    let blade = make_item(410009); // Blade (lvl 15, prof 20)

    // Reborn GoldWarrior at level 130: rejects WarArmor/PhoenixArmor/PineRobe, allows <= 70 cross-class items.
    let reborn_130 = make_status(130, 24, 1, 1003, 250, 250, 250, 250, 0, None);
    assert!(catalog.check_equip(&war_armor, &reborn_130, None).is_err());
    assert!(
        catalog
            .check_equip(&phoenix_armor, &reborn_130, None)
            .is_err()
    );
    assert!(catalog.check_equip(&pine_robe, &reborn_130, None).is_err());
    assert_eq!(
        catalog
            .check_equip(&leather_armor, &reborn_130, None)
            .unwrap(),
        3
    );
    assert_eq!(
        catalog
            .check_equip(&peach_bracelet, &reborn_130, None)
            .unwrap(),
        6
    );
    let white = [255, 255, 255];
    let red = [255, 0, 0];
    let leather_lines = catalog.tooltip(&leather_armor, Some(&reborn_130));
    assert_eq!(
        leather_lines
            .iter()
            .find(|l| l.text.starts_with("Class:"))
            .unwrap()
            .color,
        white
    );

    // Reborn GoldWarrior at level 15: no <= 15 bypass below level 70.
    let reborn_15 = make_status(15, 24, 1, 1003, 50, 50, 50, 50, 0, None);
    assert!(
        catalog
            .check_equip(&leather_armor, &reborn_15, None)
            .is_err()
    );
    assert!(
        catalog
            .check_equip(&peach_bracelet, &reborn_15, None)
            .is_err()
    );
    let leather_15_lines = catalog.tooltip(&leather_armor, Some(&reborn_15));
    assert_eq!(
        leather_15_lines
            .iter()
            .find(|l| l.text.starts_with("Class:"))
            .unwrap()
            .color,
        red
    );

    // Non-reborn WarriorMaster at 130: accepts PhoenixArmor, rejects WarArmor.
    let warrior_master = make_status(130, 25, 0, 1003, 250, 250, 250, 250, 0, None);
    assert_eq!(
        catalog
            .check_equip(&phoenix_armor, &warrior_master, None)
            .unwrap(),
        3
    );
    assert!(
        catalog
            .check_equip(&war_armor, &warrior_master, None)
            .is_err()
    );

    // Taoist WaterSaint at 130: accepts 190 PineRobe, rejects Shield.
    let water_saint = make_status(130, 135, 1, 1003, 250, 250, 250, 250, 0, None);
    assert_eq!(
        catalog.check_equip(&pine_robe, &water_saint, None).unwrap(),
        3
    );
    assert!(
        catalog
            .check_equip(&dragon_shield, &water_saint, None)
            .is_err()
    );

    // STATUS_FLY allows bows/arrows, rejects melee weapons.
    let flying_archer = make_status(130, 45, 1, 1003, 250, 250, 250, 250, 0x0800_0000, None);
    assert_eq!(catalog.check_equip(&bow, &flying_archer, None).unwrap(), 4);
    assert!(catalog.check_equip(&blade, &flying_archer, None).is_err());

    // VitalityReq, ProficiencyReq, and SexReq enforcement outside reborn bypass.
    let male_blade_user = make_status(130, 24, 0, 1003, 250, 250, 250, 250, 0, None);
    let high_blade = make_item(410239); // Blade req prof > 0, str/agi
    let high_blade_meta = &catalog.items[&410239];
    if high_blade_meta.requirements[1] > 0 {
        assert!(
            catalog
                .check_equip(&high_blade, &male_blade_user, None)
                .is_err()
        );
        let with_prof = make_status(
            130,
            24,
            0,
            1003,
            250,
            250,
            250,
            250,
            0,
            Some((410, high_blade_meta.requirements[1] as u16)),
        );
        assert_eq!(
            catalog.check_equip(&high_blade, &with_prof, None).unwrap(),
            4
        );
    }
    if let Some((female_kind, _)) = catalog
        .items
        .iter()
        .find(|&(id, meta)| meta.req_sex == 2 && slot(*id) > 0 && meta.level <= 130)
    {
        let female_item = make_item(*female_kind);
        assert!(
            catalog
                .check_equip(&female_item, &reborn_130, None)
                .is_err()
        );
    }
}
