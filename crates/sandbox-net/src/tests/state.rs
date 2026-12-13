use super::*;
#[test]
fn xp_timeout_sends_one_native_clear_and_preserves_received_flags() {
    let mut state = State::default();
    state
        .initialize(packet::UserInfo {
            identity: 42,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 130,
            profession: 15,
            hair: 0,
            health: 100,
            raw: vec![0; 75],
        })
        .unwrap();
    let mut bytes = vec![0; 36];
    bytes[..2].copy_from_slice(&36u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1017u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&42u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&1u32.to_le_bytes());
    bytes[12..16].copy_from_slice(&26u32.to_le_bytes());
    bytes[16..24].copy_from_slice(&16u64.to_le_bytes());
    state.receive(&bytes).unwrap();
    let start = state.xp_started.unwrap();
    assert!(state.snapshot().unwrap().xp_ready());
    state.receive(&bytes).unwrap();
    assert_eq!(state.xp_started, Some(start));
    assert!(
        state
            .expire_xp(start + std::time::Duration::from_millis(19999))
            .is_none()
    );
    let clear = state
        .expire_xp(start + std::time::Duration::from_secs(20))
        .unwrap();
    assert_eq!(
        (clear.identity, clear.subtype, clear.data, clear.x, clear.y),
        (42, 93, 0, 0, 0)
    );
    assert_eq!(state.attributes[&26], 16);
    assert!(!state.snapshot().unwrap().xp_ready());
    assert!(
        state
            .expire_xp(start + std::time::Duration::from_secs(40))
            .is_none()
    );
    bytes[16..24].fill(0);
    state.receive(&bytes).unwrap();
    bytes[16..24].copy_from_slice(&16u64.to_le_bytes());
    state.receive(&bytes).unwrap();
    assert!(state.snapshot().unwrap().xp_ready());
    assert!(!state.xp_clear_sent);
    // A ready window can overlap a received active buff. Expiring the
    // ready prompt must leave the separate active presentation clock alone.
    bytes[16..24].copy_from_slice(&0x800010u64.to_le_bytes());
    state.receive(&bytes).unwrap();
    let active = state.snapshot().unwrap().xp_active_started.unwrap();
    let ready = state.xp_started.unwrap();
    assert!(
        state
            .expire_xp(ready + std::time::Duration::from_secs(20))
            .is_some()
    );
    assert_eq!(state.snapshot().unwrap().xp_active_started, Some(active));
    assert_eq!(state.status_flags(), 0x800010);
    bytes[16..24].copy_from_slice(&0x800000u64.to_le_bytes());
    state.receive(&bytes).unwrap();
    let active = state.snapshot().unwrap().xp_active_started.unwrap();
    state.receive(&bytes).unwrap();
    assert_eq!(state.snapshot().unwrap().xp_active_started, Some(active));
    // The ready-window timeout must never clear an active server buff.
    assert!(
        state
            .expire_xp(active + std::time::Duration::from_secs(60))
            .is_none()
    );
    assert_eq!(state.status_flags(), 0x800000);
    // The block clock starts with the activation and ignores the repeated echo.
    let since = state.snapshot().unwrap().xp_active_since;
    assert_eq!(since, Some(active));
    bytes[16..24].fill(0);
    state.receive(&bytes).unwrap();
    assert!(state.snapshot().unwrap().xp_active_started.is_none());
    assert!(state.snapshot().unwrap().xp_active_since.is_none());
    bytes[16..24].copy_from_slice(&0x800000u64.to_le_bytes());
    state.receive(&bytes).unwrap();
    assert!(state.snapshot().unwrap().xp_active_started.is_some());
    assert!(state.snapshot().unwrap().xp_active_since.is_some());
    let character = state.snapshot().unwrap().character;
    state.initialize(character).unwrap();
    assert!(state.snapshot().unwrap().xp_active_started.is_none());
    assert!(state.snapshot().unwrap().xp_active_since.is_none());
}
#[test]
fn hero_kills_refill_the_active_xp_bar_by_the_native_amount_and_clamp_at_full() {
    use std::time::Duration;
    let mut state = State::default();
    state
        .initialize(packet::UserInfo {
            identity: 42,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 130,
            profession: 15,
            hair: 0,
            health: 100,
            raw: vec![0; 75],
        })
        .unwrap();
    let kill = |actor: u32, target: u32, kind: u16| crate::combat::Interaction {
        timestamp: 0,
        actor,
        target,
        position: [0, 0],
        kind,
        value: 0,
        extra: 0,
        raw: Vec::new(),
    };
    let t0 = std::time::Instant::now();
    let now = t0 + Duration::from_secs(10);
    // Cyclone (0x800000): +1000 ms of remaining time per kill.
    state.attributes.insert(26, 0x800000);
    state.xp_active_started = Some(t0);
    state.xp_active_since = Some(t0);
    state.combat_at(&kill(42, 450_000, 14), now);
    assert_eq!(
        state.xp_active_started,
        Some(t0 + Duration::from_millis(1000))
    );
    // The activation time (used by the extra-time blocks) never moves on kills.
    assert_eq!(state.xp_active_since, Some(t0));
    // Super (0x40000) wins over Cyclone and adds 800 ms.
    state.attributes.insert(26, 0x840000);
    state.combat_at(&kill(42, 550_000, 14), now);
    assert_eq!(
        state.xp_active_started,
        Some(t0 + Duration::from_millis(1800))
    );
    // Not a hero kill, not a creature id (boundaries excluded), or not kind 14.
    let before = state.xp_active_started;
    for e in [
        kill(7, 450_000, 14),
        kill(42, 400_000, 14),
        kill(42, 500_000, 14),
        kill(42, 600_000, 14),
        kill(42, 1_000_100, 14),
        kill(42, 450_000, 2),
    ] {
        state.combat_at(&e, now);
    }
    assert_eq!(state.xp_active_started, before);
    // The anchor never passes "now": a full bar stays full.
    state.xp_active_started = Some(now - Duration::from_millis(300));
    state.combat_at(&kill(42, 450_000, 14), now);
    assert_eq!(state.xp_active_started, Some(now));
    // No active buff: nothing to extend, and without either flag nothing moves.
    state.xp_active_started = None;
    state.combat_at(&kill(42, 450_000, 14), now);
    assert!(state.xp_active_started.is_none());
    state.attributes.insert(26, 0x10);
    state.xp_active_started = Some(t0);
    state.combat_at(&kill(42, 450_000, 14), now);
    assert_eq!(state.xp_active_started, Some(t0));
}
#[test]
fn removal_actions_cannot_remove_another_characters_skills() {
    let mut state = State::default();
    state
        .initialize(packet::UserInfo {
            identity: 42,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 1,
            profession: 10,
            hair: 0,
            health: 100,
            raw: vec![0; 75],
        })
        .unwrap();
    state
        .skill(crate::combat::Skill {
            identity: 1115,
            level: 0,
            experience: 0,
            raw: [0; 12],
        })
        .unwrap();
    let mut action = packet::Action {
        timestamp: 0,
        identity: 43,
        data: 1115,
        x: 0,
        y: 0,
        facing: 0,
        subtype: 109,
    };
    state.forget(action);
    assert_eq!(state.snapshot().unwrap().skills.len(), 1);
    action.identity = 42;
    state.forget(action);
    assert!(state.snapshot().unwrap().skills.is_empty());
    let revision = state.revision;
    state.forget(action);
    assert_eq!(state.revision, revision);
}
#[test]
fn ground_lifecycle_and_server_messages_are_bounded_and_coalesced() {
    let mut s = State::default();
    let mut raw = [0; 20];
    raw[0] = 20;
    raw[2..4].copy_from_slice(&1101_u16.to_le_bytes());
    raw[4] = 42;
    raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
    raw[18] = 1;
    let item = crate::ground::Item::decode(&raw).unwrap();
    s.ground(item.clone()).unwrap();
    let revision = s.revision;
    s.ground(item).unwrap();
    assert_eq!(s.revision, revision);
    raw[18] = 3;
    s.ground(crate::ground::Item::decode(&raw).unwrap())
        .unwrap();
    assert_eq!(s.ground.len(), 1);
    raw[18] = 2;
    s.ground(crate::ground::Item::decode(&raw).unwrap())
        .unwrap();
    assert!(s.ground.is_empty());
    for n in 0..40 {
        s.message(n.to_string()).unwrap();
    }
    assert_eq!(s.messages.len(), 32);
    assert_eq!(s.messages[0].channel, 2005);
    assert_eq!(s.messages[0].text, "8");
    let revision = s.revision;
    assert!(s.message("x".repeat(2049)).is_err());
    assert_eq!(s.revision, revision);
}
fn item(id: u32, kind: u32, slot: u8) -> packet::ItemInfo {
    let mut raw = [0; 44];
    raw[0] = 44;
    raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&id.to_le_bytes());
    raw[8..12].copy_from_slice(&kind.to_le_bytes());
    raw[16] = 1;
    raw[18] = slot;
    raw[12..14].copy_from_slice(&1000_u16.to_le_bytes());
    packet::ItemInfo::decode(&raw).unwrap()
}
#[test]
fn item_acknowledgements_use_native_slots_and_durability_contexts() {
    let mut s = State::default();
    s.item(item(100, 420239, 4)).unwrap();
    s.item(item(101, 480239, 0)).unwrap();
    let action = |identity, parameter, kind| crate::items::Action {
        identity,
        parameter,
        kind,
        timestamp: 0,
    };
    s.item_action(action(101, 4, 5)).unwrap();
    assert_eq!(s.items[&100].slot, 0);
    assert_eq!(s.items[&101].slot, 4);
    // Native unequip resolves the parameter slot even if the identity field is zero.
    s.item_action(action(0, 4, 6)).unwrap();
    assert_eq!(s.items[&101].slot, 0);
    s.item_action(action(100, 4, 5)).unwrap();
    s.item_action(action(4, 900, 17)).unwrap();
    assert_eq!(packet::word(&s.items[&100].raw, 12).unwrap(), 900);
    s.item_action(action(101, 800, 25)).unwrap();
    assert_eq!(packet::word(&s.items[&101].raw, 12).unwrap(), 800);
    let revision = s.revision;
    assert!(s.item_action(action(101, 99, 5)).is_err());
    assert_eq!(s.revision, revision);
    // An unequip naming slot 0 must not rewrite an unrelated bag item.
    s.item(item(102, 410339, 0)).unwrap();
    let revision = s.revision;
    assert!(s.item_action(action(0, 0, 6)).is_err());
    assert!(s.item_action(action(0, 10, 6)).is_err());
    assert_eq!(
        (s.items[&102].slot, s.items[&102].mode, s.revision),
        (0, 1, revision)
    );
    s.item_action(action(102, 0, 3)).unwrap();
    s.item_action(action(100, 4, 18)).unwrap();
    assert!(!s.items.contains_key(&100));
    s.item_action(action(101, 0, 3)).unwrap();
    assert!(s.items.is_empty());
    let revision = s.revision;
    s.item_action(action(101, 0, 3)).unwrap();
    assert_eq!(s.revision, revision);
}
fn update(id: u32, entries: &[(u32, u64)]) -> Vec<u8> {
    let mut b = vec![0; 12];
    b[2..4].copy_from_slice(&1017_u16.to_le_bytes());
    b[4..8].copy_from_slice(&id.to_le_bytes());
    b[8..12].copy_from_slice(&(entries.len() as u32).to_le_bytes());
    for (k, v) in entries {
        b.extend_from_slice(&k.to_le_bytes());
        b.extend_from_slice(&v.to_le_bytes());
    }
    let length = b.len() as u16;
    b[..2].copy_from_slice(&length.to_le_bytes());
    b
}
#[test]
fn attribute_batches_reject_every_truncation_and_bad_count() {
    let valid = update(42, &[(0, 90), (1, 100), (26, 7)]);
    assert_eq!(decode(&valid).unwrap().updates.len(), 3);
    for n in 0..valid.len() {
        assert!(decode(&valid[..n]).is_err(), "prefix of {n} bytes");
    }
    let mut longer = valid.clone();
    longer.push(0);
    let length = longer.len() as u16;
    longer[..2].copy_from_slice(&length.to_le_bytes());
    assert!(decode(&longer).is_err());
    for count in [0_u32, 85, u32::MAX] {
        let mut bad = valid.clone();
        bad[8..12].copy_from_slice(&count.to_le_bytes());
        assert!(decode(&bad).is_err(), "count {count}");
    }
}
#[test]
fn only_a_confirmed_level_rise_flags_a_level_up_once() {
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
    s.receive(&update(42, &[(13, 50)])).unwrap();
    assert!(!s.take_level_up(), "equal level");
    s.receive(&update(42, &[(13, 49)])).unwrap();
    assert!(!s.take_level_up(), "lower level");
    s.receive(&update(42, &[(13, 50)])).unwrap();
    s.receive(&update(42, &[(13, 51)])).unwrap();
    assert!(s.take_level_up());
    assert!(!s.take_level_up(), "flag drains once");
    s.receive(&update(77, &[(13, 99)])).unwrap();
    assert!(!s.take_level_up(), "another actor");
}
#[test]
fn status_attributes_feed_icons_that_count_down_from_receipt() {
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
    s.receive(&update(42, &[(19, 3600), (18, 90_000), (21, 5)]))
        .unwrap();
    let icons = s.snapshot().unwrap().status_icons;
    let ids: Vec<_> = icons.iter().map(|i| (i.id, i.mode, i.seconds)).collect();
    assert_eq!(ids, [(18, 1, 90_000), (19, 2, 3600), (21, 2, 5)]);
    let later = icons[2].received + std::time::Duration::from_secs(8);
    assert_eq!(icons[2].remaining(later), 0);
    assert_eq!(icons[1].remaining(later), 3592);
    // The server clearing a status removes its icon.
    s.receive(&update(42, &[(19, 0)])).unwrap();
    assert_eq!(s.snapshot().unwrap().status_icons.len(), 2);
    // Lucky: milliseconds, kept alive by its flags, removed when both are gone.
    s.receive(&update(42, &[(29, 120_000)])).unwrap();
    assert_eq!(
        s.snapshot().unwrap().status_icons.last().unwrap().seconds,
        120
    );
    s.receive(&update(42, &[(26, 0x4000_0000), (29, 0)]))
        .unwrap();
    assert!(
        s.snapshot()
            .unwrap()
            .status_icons
            .iter()
            .any(|i| i.id == 29)
    );
    s.receive(&update(42, &[(26, 0)])).unwrap();
    assert!(
        s.snapshot()
            .unwrap()
            .status_icons
            .iter()
            .all(|i| i.id != 29)
    );
    // Another actor's attributes never create local icons.
    s.receive(&update(77, &[(19, 50)])).unwrap();
    assert!(
        s.snapshot()
            .unwrap()
            .status_icons
            .iter()
            .all(|i| i.id != 19)
    );
}
#[test]
fn unknown_64_bit_values_survive_and_bad_batches_never_partially_apply() {
    let mut s = State::default();
    let c = packet::UserInfo {
        identity: 42,
        name: "Fixture".into(),
        mate: String::new(),
        lookface: 1003,
        level: 1,
        profession: 10,
        hair: 0,
        health: 100,
        raw: vec![0; 75],
    };
    s.initialize(c).unwrap();
    assert!(!s.snapshot().unwrap().attributes.contains_key(&1));
    s.receive(&update(77, &[(1, 999)])).unwrap();
    assert!(!s.attributes.contains_key(&1));
    s.receive(&update(
        42,
        &[(0, 90), (1, 100), (26, 1_u64 << 60), (999, 123)],
    ))
    .unwrap();
    assert_eq!(s.attributes[&26], 1_u64 << 60);
    assert_eq!(s.attributes[&999], 123);
    let rev = s.revision;
    s.receive(&update(42, &[(0, 90)])).unwrap();
    assert_eq!(s.revision, rev);
    assert!(s.receive(&update(42, &[(0, 50), (13, 999)])).is_err());
    assert_eq!(s.attributes[&0], 90);
    let mut malformed = update(42, &[(0, 1)]);
    malformed.pop();
    assert!(decode(&malformed).is_err());
    let mut padded = update(42, &[(0, 88), (3, 100)]);
    padded.extend_from_slice(&[0xa5; 12]);
    let len = padded.len() as u16;
    padded[..2].copy_from_slice(&len.to_le_bytes());
    s.receive(&padded).unwrap();
    assert_eq!(s.attributes[&0], 88);
    assert_eq!(s.snapshot().unwrap().attribute_trailer, vec![0xa5; 12]);
    padded.push(0);
    let len = padded.len() as u16;
    padded[..2].copy_from_slice(&len.to_le_bytes());
    assert!(s.receive(&padded).is_err());
    assert_eq!(s.attributes[&0], 88);
}
#[test]
fn system_notices_deduplicate_with_three_second_flash_and_expire_at_fifteen_seconds() {
    let mut s = State::default();
    let t0 = std::time::Instant::now();
    s.push_system_notice_at("You can't stop here!".into(), t0)
        .unwrap();
    s.push_system_notice_at("Another tip".into(), t0 + std::time::Duration::from_secs(1))
        .unwrap();
    assert_eq!(s.system_notices.len(), 2);
    assert!(s.system_notices[0].flash_until.is_none());
    let t2 = t0 + std::time::Duration::from_secs(2);
    s.push_system_notice_at("You can't stop here!".into(), t2)
        .unwrap();
    assert_eq!(s.system_notices.len(), 2);
    assert_eq!(s.system_notices[0].created, t2);
    assert_eq!(
        s.system_notices[0].flash_until,
        Some(t2 + std::time::Duration::from_secs(3))
    );
    s.push_system_notice_at("Third".into(), t2).unwrap();
    s.push_system_notice_at("Fourth".into(), t2).unwrap();
    assert_eq!(s.system_notices.len(), 3);
    assert_eq!(s.system_notices[2].text, "Fourth");
    s.push_system_notice_at("Fresh".into(), t2 + std::time::Duration::from_secs(16))
        .unwrap();
    assert_eq!(s.system_notices.len(), 1);
    assert_eq!(s.system_notices[0].text, "Fresh");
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
    s.begin_inspect_equipment(99, "Target".into());
    s.inspected_item(foreign.clone());
    s.item(foreign).unwrap();
    assert!(s.items.is_empty());
    assert_eq!(s.inspected_equipment.as_ref().unwrap().items.len(), 1);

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
}
