use super::*;
fn fixture() -> Snapshot {
    Snapshot {
        xp_started: None,
        status_icons: Vec::new(),
        xp_active_started: None,
        xp_active_since: None,
        proficiencies: Vec::new(),
        skills: Vec::new(),
        guild: None,
        ground: Vec::new(),
        drops: Vec::new(),
        cues: Vec::new(),
        messages: Vec::new(),
        warehouse: None,
        revision: 1,
        appearance_revision: 1,
        character: packet::UserInfo {
            identity: 1234567,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 130,
            profession: 15,
            hair: 0,
            health: 1,
            raw: vec![0; 71],
        },
        attributes: std::collections::BTreeMap::from([(23, 0)]),
        items: Vec::new(),
        attribute_trailer: Vec::new(),
        nobility: None,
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
fn gear(slot: u8, kind: u32) -> packet::ItemInfo {
    let mut b = [0; 44];
    b[..2].copy_from_slice(&44_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    b[4..8].copy_from_slice(&u32::from(slot).to_le_bytes());
    b[8..12].copy_from_slice(&kind.to_le_bytes());
    b[12] = 1;
    b[16] = 1;
    b[18] = slot;
    b[24] = 13;
    b[25] = 13;
    b[28] = 12;
    packet::ItemInfo::decode(&b).unwrap()
}
#[test]
fn detail_rows_use_native_order_repeat_two_handed_items_and_exclude_damage() {
    let mut items = [1, 2, 3, 4, 5, 6, 7, 8].map(|slot| gear(slot, 410339));
    items[4] = gear(5, 1050000);
    items[2].raw[12] = 0;
    assert_eq!(
        equipment_rows(&items).map(|i| i.map_or(0, |i| i.slot)),
        [1, 2, 6, 3, 4, 0, 8]
    );
    assert!(item_points(&items[2]).is_none());
    assert_eq!(equipment(&items).quality, 20);
    items[3] = gear(4, 500339);
    assert_eq!(
        equipment_rows(&items).map(|i| i.map_or(0, |i| i.slot)),
        [1, 2, 6, 3, 4, 4, 8]
    );
    assert_eq!(equipment(&items).quality, 24);
}

#[test]
fn native_components_count_equipment_and_doubling_without_bottle_or_arrows() {
    let mut s = fixture();
    s.items = vec![
        gear(1, 118109),
        gear(2, 120249),
        gear(3, 130109),
        gear(4, 480339),
        gear(5, 420339),
        gear(6, 150249),
        gear(8, 160249),
        gear(7, 2100025),
        gear(9, 181309),
    ];
    s.nobility = Some(Nobility {
        identity: 1234567,
        donation: 500000000,
        bonus: 12,
        ranking: 0,
        raw: Vec::new(),
    });
    assert_eq!(
        calculate(&s),
        Components {
            level: 130,
            rebirth: 0,
            quality: 28,
            sockets: 14,
            gems: 14,
            upgrades: 84,
            other: 12
        }
    );
    assert_eq!(equipment(&s.items).total(), 140);
    assert_eq!(calculate(&s).total(), 282);
    s.items[3] = gear(4, 421339); // Native backsword doubles; left slot excluded.
    assert_eq!(calculate(&s).total(), 282);
    s.items[3] = gear(4, 500329);
    s.items[4] = gear(5, 1050000);
    assert_eq!(calculate(&s).total(), 282);
    s.items.clear();
    s.nobility = None;
    s.attributes.insert(23, 2);
    assert_eq!(calculate(&s).total(), 140);
}
#[test]
fn peerage_is_bounded_and_preserves_the_native_allocation_tail() {
    let text = b"1234567 500000000 12 0";
    let mut b = vec![0; 25 + text.len()];
    let length = b.len() as u16;
    b[..2].copy_from_slice(&length.to_le_bytes());
    b[2..4].copy_from_slice(&2064_u16.to_le_bytes());
    b[4] = 3;
    b[8..12].copy_from_slice(&1234567_u32.to_le_bytes());
    b[16] = 1;
    b[17] = text.len() as u8;
    b[18..18 + text.len()].copy_from_slice(text);
    let n = Nobility::decode(&b).unwrap().unwrap();
    assert_eq!(n.bonus, 12);
    assert_eq!(n.ranking, 0);
    assert_eq!(n.raw, b);
    let mut state = crate::state::State::default();
    state.initialize(fixture().character).unwrap();
    state.nobility(&b).unwrap();
    let revision = state.snapshot().unwrap().revision;
    state.nobility(&b).unwrap();
    assert_eq!(state.snapshot().unwrap().revision, revision);
    let mut foreign = b.clone();
    foreign[8..12].copy_from_slice(&2234567_u32.to_le_bytes());
    foreign[18] = b'2';
    state.nobility(&foreign).unwrap();
    assert_eq!(
        state.snapshot().unwrap().nobility.unwrap().identity,
        1234567
    );
    b[8] = 0;
    assert!(Nobility::decode(&b).is_err());
    assert!(state.nobility(&b).is_err());
    assert_eq!(state.snapshot().unwrap().revision, revision);
    for size in 0..24 {
        assert!(Nobility::decode(&b[..size]).is_err());
    }
}
