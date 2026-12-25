use super::*;
#[test]
fn promotion_and_rebirth_use_only_the_current_characters_server_updates() {
    let mut state = State::default();
    let hero = packet::UserInfo {
        identity: 42,
        name: "Hero".into(),
        mate: String::new(),
        lookface: 2001,
        level: 70,
        profession: 10,
        hair: 0,
        health: 100,
        raw: vec![0; 75],
    };
    state.initialize(hero.clone()).unwrap();
    let initial = state.snapshot().unwrap();
    state
        .receive(&update(43, &[(7, 15), (23, 2), (13, 100)]))
        .unwrap();
    assert_eq!(state.snapshot().unwrap().character.profession, 10);
    state.receive(&update(42, &[(7, 11), (13, 71)])).unwrap();
    let promoted = state.snapshot().unwrap();
    assert_eq!(promoted.character.profession, 11);
    assert!(promoted.appearance_revision > initial.appearance_revision);
    assert!(state.take_level_up());
    state
        .receive(&update(42, &[(7, 40), (23, 1), (13, 15)]))
        .unwrap();
    let reborn = state.snapshot().unwrap();
    assert_eq!(
        (
            reborn.character.level,
            reborn.character.profession,
            reborn.attributes[&23]
        ),
        (15, 40, 1)
    );
    assert!(!state.take_level_up());
    state.receive(&update(42, &[(13, 16)])).unwrap();
    state.initialize(hero).unwrap();
    assert!(!state.take_level_up());
}
#[test]
fn online_training_nobility_ko_counter_and_inspected_equipment_behave_natively() {
    let mut s = State::default();
    s.initialize(packet::UserInfo {
        identity: 42,
        name: "Hero".into(),
        mate: String::new(),
        lookface: 2001,
        level: 70,
        profession: 10,
        hair: 0,
        health: 100,
        raw: vec![0; 75],
    })
    .unwrap();
    assert!(
        s.snapshot()
            .unwrap()
            .status_icons
            .iter()
            .any(|i| i.id == 36)
    );
    s.receive(&update(42, &[(32, 0)])).unwrap();
    assert_eq!(s.online_training_points, 0);
    assert!(s.status_icons.contains_key(&32));
    s.receive(&update(42, &[(32, 3)])).unwrap();
    s.receive(&update(42, &[(32, 3)])).unwrap();
    assert_eq!(s.online_training_points, 20);
    s.receive(&update(42, &[(32, 5)])).unwrap();
    assert!(!s.status_icons.contains_key(&32));
    assert_eq!(s.online_training_points, 0);

    let kill_monster = crate::combat::Interaction {
        swing: Default::default(),
        server_swing: false,
        kind: 14,
        actor: 42,
        target: 400_100,
        timestamp: 0,
        position: [0, 0],
        value: 0,
        extra: 0,
        raw: Vec::new(),
    };
    s.combat(&kill_monster);
    assert_eq!(s.xp_ko_count, 0);
    assert_eq!(s.normal_ko_count, 1);
    s.receive(&update(42, &[(28, 100), (26, 0x10)])).unwrap();
    assert_eq!(s.attributes.get(&28), Some(&100));
    s.receive(&update(42, &[(26, 0x40000)])).unwrap();
    assert_eq!(s.attributes.get(&28), Some(&0));
    s.combat(&kill_monster);
    s.combat(&kill_monster);
    assert_eq!(s.xp_ko_count, 2);
    assert_eq!(s.normal_ko_count, 1);
    s.receive(&update(42, &[(26, 0)])).unwrap();
    assert_eq!(s.xp_ko_count, 0);
    assert_eq!(s.normal_ko_count, 3);
    assert!(matches!(s.xp_ko_bonus, Some((1, 2, _))));
    s.receive(&update(42, &[(28, 100), (26, 0x10)])).unwrap();
    let started = s.xp_started.unwrap();
    assert!(
        s.expire_xp(started + std::time::Duration::from_secs(20))
            .is_some()
    );
    assert_eq!(s.attributes.get(&28), Some(&0));

    let mut foreign = item(777, 420239, 4);
    foreign.mode = 4;
    foreign.raw[16] = 4;
    s.begin_inspect_equipment(777, "Target".into());
    s.inspected_item(foreign.clone());
    s.item(foreign).unwrap();
    assert!(s.items.is_empty());
    assert_eq!(s.inspected_equipment.as_ref().unwrap().items.len(), 1);
    for (id, slot, kind) in [
        (777, 3, 130009),
        (777, 4, 410009),
        (99, 1, 110009),
        (777, 0, 120009),
    ] {
        let mut reply = item(id, kind, slot);
        reply.mode = 4;
        reply.raw[16] = 4;
        s.inspected_item(reply);
    }
    let slots = &s.inspected_equipment.as_ref().unwrap().items;
    assert_eq!(slots.len(), 2);
    assert_eq!(slots[0].kind, 410009);
    assert_eq!(slots[1].slot, 3);
    assert!(!s.refresh_inspection(99));
    assert_eq!(s.inspected_equipment.as_ref().unwrap().items.len(), 2);
    let revision = s.revision;
    assert!(s.refresh_inspection(777));
    let panel = s.inspected_equipment.as_ref().unwrap();
    assert_eq!(panel.target_name, "Target");
    assert!(panel.items.is_empty());
    assert_ne!(s.revision, revision);
    assert!(s.refresh_inspection(777));
    s.storage_clear();
    assert!(s.inspected_equipment.is_none());
    assert!(!s.refresh_inspection(777));

    let ground_at = |id: u32, x: u16, y: u16| {
        let mut b = [0_u8; 20];
        b[..2].copy_from_slice(&20_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1101_u16.to_le_bytes());
        b[4..8].copy_from_slice(&id.to_le_bytes());
        b[8..12].copy_from_slice(&1090000_u32.to_le_bytes());
        b[12..14].copy_from_slice(&x.to_le_bytes());
        b[14..16].copy_from_slice(&y.to_le_bytes());
        b[18] = 1;
        crate::ground::Item::decode(&b).unwrap()
    };
    s.ground(ground_at(1, 218, 200)).unwrap();
    s.ground(ground_at(2, 219, 200)).unwrap();
    s.prune_ground_out_of_range([200, 200]);
    assert!(s.ground.contains_key(&1));
    assert!(!s.ground.contains_key(&2));
}

#[test]
fn flush_exp_updates_existing_weapon_and_skill_experience_without_inventing_entries() {
    let mut s = State::default();
    let mut w = [0_u8; 16];
    w[..2].copy_from_slice(&16_u16.to_le_bytes());
    w[2..4].copy_from_slice(&1025_u16.to_le_bytes());
    w[4..8].copy_from_slice(&410_u32.to_le_bytes());
    w[8..10].copy_from_slice(&3_u16.to_le_bytes());
    w[12..16].copy_from_slice(&100_u32.to_le_bytes());
    s.proficiency(crate::combat::Proficiency::decode(&w).unwrap())
        .unwrap();

    let mut m = [0_u8; 12];
    m[..2].copy_from_slice(&12_u16.to_le_bytes());
    m[2..4].copy_from_slice(&1103_u16.to_le_bytes());
    m[4..8].copy_from_slice(&200_u32.to_le_bytes());
    m[8..10].copy_from_slice(&1046_u16.to_le_bytes());
    m[10..12].copy_from_slice(&1_u16.to_le_bytes());
    s.skill(crate::combat::Skill::decode(&m).unwrap()).unwrap();

    let flush = |action: u8, id: u16, exp: u32| {
        let mut b = [0_u8; 12];
        b[..2].copy_from_slice(&12_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1104_u16.to_le_bytes());
        b[4..8].copy_from_slice(&exp.to_le_bytes());
        b[8..10].copy_from_slice(&id.to_le_bytes());
        b[10] = action;
        crate::combat::FlushExp::decode(&b).unwrap()
    };

    let rev0 = s.revision;
    s.flush_exp(flush(0, 410, 555));
    assert_eq!(s.proficiencies[&410].experience, 555);
    assert_eq!(s.revision, rev0 + 1);

    s.flush_exp(flush(1, 1046, 777));
    assert_eq!(s.skills[&1046].experience, 777);
    assert_eq!(s.revision, rev0 + 2);

    // Unknown weapon/skill IDs must not fabricate new entries or bump revision.
    s.flush_exp(flush(0, 420, 999));
    s.flush_exp(flush(1, 1045, 999));
    assert!(!s.proficiencies.contains_key(&420));
    assert!(!s.skills.contains_key(&1045));
    assert_eq!(s.revision, rev0 + 2);

    // A 1104/0 update for Boxing needs an existing 1025 proficiency record.
    s.flush_exp(flush(0, 0, 1));
    assert!(!s.proficiencies.contains_key(&0));
    w[4..8].fill(0);
    s.proficiency(crate::combat::Proficiency::decode(&w).unwrap())
        .unwrap();
    s.flush_exp(flush(0, 0, 2));
    assert_eq!(s.proficiencies[&0].experience, 2);
    assert_eq!(s.proficiencies[&410].experience, 555);
}

#[test]
fn ghost_transform_and_revive_timer_follow_native_protocol() {
    let mut s = State::default();
    s.initialize(packet::UserInfo {
        identity: 1001,
        name: "Hero".into(),
        mate: String::new(),
        lookface: 1003,
        level: 1,
        profession: 10,
        hair: 10,
        health: 100,
        raw: vec![0; 75],
    })
    .unwrap();

    // Dead (0x20) without Ghost (0x400) starts the 3,000 ms ghost-request timer.
    let mut dead_only = [0_u8; 36];
    dead_only[..2].copy_from_slice(&36_u16.to_le_bytes());
    dead_only[2..4].copy_from_slice(&1017_u16.to_le_bytes());
    dead_only[4..8].copy_from_slice(&1001_u32.to_le_bytes());
    dead_only[8..12].copy_from_slice(&1_u32.to_le_bytes());
    dead_only[12..16].copy_from_slice(&26_u32.to_le_bytes());
    dead_only[16..24].copy_from_slice(&0x20_u64.to_le_bytes());
    s.receive(&dead_only).unwrap();

    assert!(s.snapshot().unwrap().revive_started.is_none());
    let start = s.dead_since.unwrap();
    assert!(
        s.due_ghost_request(start + std::time::Duration::from_millis(2999))
            .is_none()
    );
    let action = s
        .due_ghost_request(start + std::time::Duration::from_millis(3005))
        .expect("ghost transform request due at 3s");
    assert_eq!((action.identity, action.subtype), (1001, 137));
    assert!(
        s.due_ghost_request(start + std::time::Duration::from_millis(4000))
            .is_none()
    );

    // Server sets Ghost (0x400) -> starts 20s revive timer, increments appearance_revision, pushes notice.
    let app_rev0 = s.snapshot().unwrap().appearance_revision;
    let mut ghost = dead_only;
    ghost[16..24].copy_from_slice(&0x420_u64.to_le_bytes());
    s.receive(&ghost).unwrap();
    let snap = s.snapshot().unwrap();
    assert!(snap.appearance_revision > app_rev0);
    let start = snap.revive_started.unwrap();
    let ready = start + std::time::Duration::from_secs(20);
    assert!(!snap.revive_ready_at(ready - std::time::Duration::from_nanos(1)));
    assert!(snap.revive_ready_at(ready));
    let mut missing_clock = snap.clone();
    missing_clock.revive_started = None;
    assert!(missing_clock.revive_controls_visible());
    assert!(!missing_clock.revive_ready_at(ready));
    assert!(
        snap.system_notices
            .iter()
            .any(|n| n.text == "You have to wait for 20 seconds to revive!")
    );

    // Server clears dead & ghost flags on revive -> clears revive_started and increments appearance_revision.
    let app_rev1 = snap.appearance_revision;
    let mut alive = dead_only;
    alive[16..24].copy_from_slice(&0_u64.to_le_bytes());
    s.receive(&alive).unwrap();
    let snap = s.snapshot().unwrap();
    assert!(snap.appearance_revision > app_rev1);
    assert!(snap.revive_started.is_none());
    assert!(!snap.revive_controls_visible());
    assert!(!snap.revive_ready_at(ready));
    assert!(s.dead_since.is_none());
}

#[test]
fn ghost_appearance_and_flags_can_arrive_separately() {
    let mut s = State::default();
    s.initialize(packet::UserInfo {
        identity: 42,
        name: "Fixture".into(),
        mate: String::new(),
        lookface: 1003,
        level: 50,
        profession: 10,
        hair: 0,
        health: 100,
        raw: vec![0; 75],
    })
    .unwrap();
    for form in [980_001_003, 990_001_003] {
        s.receive(&update(42, &[(26, 0x20)])).unwrap();
        let due = s.dead_since.unwrap() + std::time::Duration::from_secs(4);
        s.receive(&update(42, &[(12, form)])).unwrap();
        assert!(s.due_ghost_request(due).is_none());
        let ghost = s.snapshot().unwrap();
        assert!(ghost.is_ghost());
        assert!(ghost.revive_started.is_none());
        s.receive(&update(42, &[(26, 0x420)])).unwrap();
        let timer = s.snapshot().unwrap().revive_started.unwrap();
        s.receive(&update(42, &[(26, 0x400)])).unwrap();
        assert_eq!(s.snapshot().unwrap().revive_started, Some(timer));
        s.receive(&update(42, &[(26, 0), (0, 100)])).unwrap();
        assert!(s.snapshot().unwrap().is_ghost());
        s.receive(&update(42, &[(12, 1003)])).unwrap();
        assert!(!s.snapshot().unwrap().is_ghost());
    }
}

#[test]
fn weather_1016_decode_and_map_clear() {
    let mut bytes = [0_u8; 20];
    bytes[..2].copy_from_slice(&20_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1016_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&2_i32.to_le_bytes());
    bytes[8..12].copy_from_slice(&500_i32.to_le_bytes());
    bytes[12..16].copy_from_slice(&45_i32.to_le_bytes());
    bytes[16..20].copy_from_slice(&0_u32.to_le_bytes());

    let w = packet::Weather::decode(&bytes).unwrap();
    assert_eq!((w.weather_type, w.intensity, w.direction), (2, 500, 45));
    assert!(packet::Weather::decode(&bytes[..19]).is_err());

    let mut s = State::default();
    s.initialize(packet::UserInfo {
        identity: 1001,
        name: "Hero".into(),
        mate: String::new(),
        lookface: 1003,
        level: 1,
        profession: 10,
        hair: 10,
        health: 100,
        raw: vec![0; 75],
    })
    .unwrap();
    s.set_weather(w);
    assert_eq!(s.snapshot().unwrap().weather, Some(w));
    let revision = s.revision;
    for (weather_type, intensity, direction) in [
        (0, 1, 0),
        (6, 1, 0),
        (12, 1, 0),
        (2, -1, 0),
        (2, 1023, 0),
        (1, 0, -1),
        (2, 0, 360),
    ] {
        s.set_weather(packet::Weather {
            weather_type,
            intensity,
            direction,
            ..w
        });
        assert_eq!(s.weather, Some(w));
        assert_eq!(s.weather_packets, 1);
        assert_eq!(s.revision, revision);
    }
    s.set_weather(packet::Weather { intensity: 0, ..w });
    assert_eq!(s.weather, None);
    s.set_weather(w);
    for flags in [0x10, 0x800000, 0x20, 0x420, 0] {
        s.receive(&update(1001, &[(26, flags)])).unwrap();
        assert_eq!(s.snapshot().unwrap().weather, Some(w));
    }

    // Weather type 1 (clear) clears active weather.
    let mut clear = w;
    clear.weather_type = 1;
    s.set_weather(clear);
    assert!(s.snapshot().unwrap().weather.is_none());

    // Map transfer (storage_clear) clears active weather.
    s.set_weather(w);
    assert!(s.snapshot().unwrap().weather.is_some());
    s.storage_clear();
    assert!(s.snapshot().unwrap().weather.is_none());
}

#[test]
fn heaven_blessing_checks_status_bits_and_attribute_18() {
    let mut s = State::default();
    s.initialize(crate::packet::UserInfo {
        identity: 1,
        name: "Hero".into(),
        mate: String::new(),
        lookface: 1003,
        level: 1,
        profession: 10,
        hair: 10,
        health: 100,
        raw: vec![0; 75],
    })
    .unwrap();
    assert!(!s.snapshot().unwrap().has_heaven_blessing());

    let encode_1017 = |entries: &[(u32, u64)]| -> Vec<u8> {
        let mut b = vec![0_u8; 12];
        b[2..4].copy_from_slice(&1017_u16.to_le_bytes());
        b[4..8].copy_from_slice(&1_u32.to_le_bytes());
        b[8..12].copy_from_slice(&(entries.len() as u32).to_le_bytes());
        for (k, v) in entries {
            b.extend_from_slice(&k.to_le_bytes());
            b.extend_from_slice(&v.to_le_bytes());
        }
        let len = b.len() as u16;
        b[..2].copy_from_slice(&len.to_le_bytes());
        b
    };

    s.receive(&encode_1017(&[(18, 1_700_000_000)])).unwrap();
    assert!(s.snapshot().unwrap().has_heaven_blessing());
    s.receive(&encode_1017(&[(18, 0)])).unwrap();
    assert!(!s.snapshot().unwrap().has_heaven_blessing());

    s.receive(&encode_1017(&[(26, 1_u64 << 28)])).unwrap();
    assert!(s.snapshot().unwrap().has_heaven_blessing());

    s.receive(&encode_1017(&[(26, 1_u64 << 33)])).unwrap();
    assert!(s.snapshot().unwrap().has_heaven_blessing());
}
