use super::*;
#[test]
fn classic_capacities_use_stats_and_promotion_before_equipment() {
    assert_eq!(base(40, [2, 7, 1, 0]), Some([51, 0]));
    assert_eq!(base(15, [189, 75, 110, 0]), Some([3946, 0]));
    assert_eq!(base(145, [0, 75, 47, 245]), Some([2088, 7350]));
    assert_eq!(base(999, [1; 4]), None);
    assert_eq!(base(10, [u64::MAX; 4]), None);
}
fn unequipped_trojan() -> Snapshot {
    let character = sandbox_net::packet::UserInfo {
        identity: 1,
        name: "Fixture".into(),
        mate: String::new(),
        lookface: 1003,
        level: 130,
        profession: 15,
        hair: 0,
        health: 0,
        raw: vec![0; 71],
    };
    Snapshot {
        xp_started: None,
        status_icons: Vec::new(),
        xp_active_started: None,
        xp_active_since: None,
        skills: Vec::new(),
        proficiencies: Vec::new(),
        guild: None,
        ground: Vec::new(),
        drops: Vec::new(),
        cues: Vec::new(),
        messages: Vec::new(),
        warehouse: None,
        nobility: None,
        revision: 1,
        appearance_revision: 1,
        character,
        attributes: std::collections::BTreeMap::from([
            (7, 15),
            (16, 189),
            (17, 75),
            (15, 110),
            (14, 0),
        ]),
        items: Vec::new(),
        attribute_trailer: Vec::new(),
        online_training_points: 0,
        system_notices: Vec::new(),
        gm_notice: None,
        xp_ko_count: 0,
        xp_ko_bonus: None,
        normal_ko_count: 0,
        form_cast: None,
        form_observed: None,
        revive_started: None,
        broadcasts: Vec::new(),
        unlocking: Default::default(),
        inspected_equipment: None,
        weather: None,
        weather_packets: 0,
        social: Default::default(),
        team: Default::default(),
        trade: Default::default(),
        booth: Default::default(),
        pk_mode: 3,
        board: Default::default(),
        queue: Vec::new(),
        whispers: Vec::new(),
        broadcast_rank: None,
        blacklist: Vec::new(),
        pending_prompt: None,
    }
}

#[test]
fn level_up_capacity_tracks_allocated_stats_but_ignores_unspent_points() {
    let catalog = Catalog {
        items: HashMap::new(),
        additions: HashMap::new(),
    };
    let mut status = unequipped_trojan();
    // Both run46 characters had no explicit max HP in their snapshots.
    for (profession, level, strength, agility, vitality, points, hp) in [
        (10, 10, 20, 7, 10, 0, 321),
        (10, 11, 20, 8, 12, 0, 372),
        (15, 120, 185, 72, 110, 0, 3922),
        (15, 121, 185, 72, 110, 3, 3922),
    ] {
        status.character.level = level;
        status.character.profession = profession;
        status.attributes.extend([
            (7, u64::from(profession)),
            (13, u64::from(level)),
            (16, strength),
            (17, agility),
            (15, vitality),
            (11, points),
        ]);
        assert_eq!(catalog.maxima(&status), [Some(hp), Some(0)]);
    }
}

#[test]
fn server_maxima_override_catalog_and_unknown_gear_does_not_invent_capacity() {
    let catalog = Catalog {
        items: HashMap::from([(120249, [508, 0])]),
        additions: HashMap::from([((120240, 12), 1854)]),
    };
    let mut status = unequipped_trojan();
    assert_eq!(catalog.maxima(&status), [Some(3946), Some(0)]);
    let mut bytes = [0; 44];
    bytes[..2].copy_from_slice(&44_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&1_u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&120249_u32.to_le_bytes());
    bytes[12] = 1;
    bytes[16] = 1;
    bytes[18] = 2;
    bytes[28] = 12;
    bytes[30] = 255;
    status
        .items
        .push(sandbox_net::packet::ItemInfo::decode(&bytes).unwrap());
    assert_eq!(catalog.maxima(&status), [Some(6563), Some(0)]);
    let mut catalog = catalog;
    catalog.items.insert(2100025, [508, 800]);
    let mut bottle = bytes;
    bottle[8..12].copy_from_slice(&2100025_u32.to_le_bytes());
    bottle[18] = 7;
    bottle[28] = 0;
    bottle[30] = 0;
    status
        .items
        .push(sandbox_net::packet::ItemInfo::decode(&bottle).unwrap());
    assert_eq!(catalog.maxima(&status), [Some(7071), Some(800)]);
    status.items[0].kind = 999999;
    assert_eq!(catalog.maxima(&status), [None, None]);
    status.attributes.extend([(1, 9000), (3, 1000)]);
    assert_eq!(catalog.maxima(&status), [Some(9000), Some(1000)]);
}
