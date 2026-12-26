use super::*;

#[test]
fn rankings_replace_append_and_expire_outside_chat() {
    let mut s = State::default();
    let row = |channel, text: &str| crate::creation::Talk {
        sender_lookface: 0,
        sender: "SYSTEM".into(),
        recipient: "ALLUSERS".into(),
        message: text.into(),
        channel,
        color: 0xffffff,
        trailer: vec![],
    };
    s.talk(row(2108, "1.~Guild")).unwrap();
    for _ in 0..6 {
        s.talk(row(2109, "Other")).unwrap();
    }
    assert!(s.messages.is_empty());
    assert_eq!(s.social.score_rows.len(), 5);
    assert_eq!(s.social.score_rows[0], "1. Guild");
    s.talk(row(2108, "New")).unwrap();
    let at = s.scores_updated.unwrap();
    s.expire_scores(at + std::time::Duration::from_secs(60));
    assert_eq!(s.social.score_rows, ["New"]);
    s.expire_scores(at + std::time::Duration::from_millis(60001));
    assert!(s.social.score_rows.is_empty());
    s.talk(row(2108, "Next")).unwrap();
    s.clear_scores();
    assert!(s.scores_updated.is_none() && s.social.score_rows.is_empty());
}
#[test]
fn sent_lines_consume_one_matching_echo_without_hiding_repeated_messages() {
    let mut state = State::default();
    let message = |sender: &str| crate::creation::Talk {
        sender_lookface: 0,
        sender: sender.into(),
        recipient: "ALLUSERS".into(),
        message: "hello".into(),
        channel: 2000,
        color: 0xffffff,
        trailer: vec![],
    };
    state.sent_chat(message("Local")).unwrap();
    state.talk(message("Other")).unwrap();
    state.talk(message("Local")).unwrap();
    assert_eq!(state.messages.len(), 2);
    state.talk(message("Local")).unwrap();
    assert_eq!(state.messages.len(), 3);
}
#[test]
fn personal_system_message_preserves_style_and_colour() {
    let mut s = State::default();
    s.initialize(packet::UserInfo {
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
    s.received_chat(
        crate::creation::Talk {
            sender_lookface: 0,
            sender: "SYSTEM".into(),
            recipient: "Fixture".into(),
            channel: 2005,
            color: 0xff0000,
            message: "PK mode".into(),
            trailer: vec![],
        },
        2,
    )
    .unwrap();
    let notice = &s.system_notices[0];
    assert!(notice.personal);
    assert_eq!(notice.color, 0xff0000);
    assert_eq!(
        notice.flash_until.unwrap() - notice.created,
        std::time::Duration::from_secs(3)
    );
}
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
fn xp_hero() -> State {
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
    state
}

#[test]
fn confirmed_cyclone_recast_refreshes_the_fire_without_banking_the_streak() {
    let mut state = xp_hero();
    state.receive(&update(42, &[(26, 0x800010)])).unwrap();
    let old = std::time::Instant::now() - std::time::Duration::from_secs(19);
    state.xp_active_started = Some(old);
    state.xp_active_since = Some(old);
    state.xp_ko_count = 80;
    state.receive(&update(42, &[(26, 0x800000)])).unwrap();
    let mut spell = crate::combat::SpellEffect {
        source_position: None,
        actor: 43,
        position: [0, 0],
        skill: 1110,
        level: 0,
        targets: vec![(43, 0, 0)],
        raw: Vec::new(),
    };
    state.observe_spell(&spell);
    spell.actor = 42;
    state.observe_spell(&spell);
    assert_eq!(state.xp_active_started, Some(old));
    spell.targets[0].0 = 42;
    state.observe_spell(&spell);
    assert!(state.xp_active_started.unwrap() > old);
    assert_eq!(state.xp_active_since, state.xp_active_started);
    assert_eq!((state.xp_ko_count, state.normal_ko_count), (80, 0));
    state.receive(&update(42, &[(26, 0)])).unwrap();
    state.observe_spell(&spell);
    assert!(state.xp_active_started.is_none());
    assert_eq!((state.xp_ko_count, state.normal_ko_count), (0, 80));
}

#[test]
fn ranked_superman_keeps_the_block_clock_and_transfers_a_kill_once_on_server_clear() {
    use std::time::Duration;
    let mut state = xp_hero();
    // The top-three bonus arrives at login, before charge and activation.
    state.receive(&update(42, &[(22, 3)])).unwrap();
    assert!(state.xp_active_since.is_none());
    state
        .receive(&update(42, &[(28, 100), (26, 0x10)]))
        .unwrap();
    state.receive(&update(42, &[(26, 0x40000)])).unwrap();
    let start = state.xp_active_since.unwrap();
    assert_eq!(state.xp_active_started, Some(start));
    let kill = crate::combat::Interaction {
        swing: Default::default(),
        server_swing: false,
        actor: 42,
        target: 415_145,
        kind: 14,
        value: 0x0001_0001,
        timestamp: 0,
        position: [0, 0],
        extra: 0,
        raw: Vec::new(),
    };
    state.combat_at(&kill, start + Duration::from_secs(4));
    assert_eq!(state.xp_active_since, Some(start));
    assert_eq!(
        state.xp_active_started,
        Some(start + Duration::from_millis(800))
    );
    assert_eq!((state.xp_ko_count, state.normal_ko_count), (1, 0));
    state.receive(&update(42, &[(26, 0)])).unwrap();
    let bonus = state.xp_ko_bonus;
    assert!(matches!(bonus, Some((0, 1, _))));
    state.receive(&update(42, &[(26, 0)])).unwrap();
    assert_eq!(state.xp_ko_bonus, bonus);
    assert_eq!((state.xp_ko_count, state.normal_ko_count), (0, 1));
    assert!(state.xp_active_since.is_none() && state.xp_active_started.is_none());
    assert_eq!(state.attributes.get(&22), Some(&3));
}

#[test]
fn six_superman_kills_transfer_once_and_a_second_cycle_starts_empty() {
    use std::time::Duration;
    let mut state = xp_hero();
    state.normal_ko_count = 8;
    state.receive(&update(42, &[(26, 0x40000)])).unwrap();
    let start = state.xp_active_since.unwrap();
    for count in 1..=6 {
        let kill = crate::combat::Interaction {
            swing: Default::default(),
            server_swing: false,
            actor: 42,
            target: 415_145 + count,
            kind: 14,
            value: (count << 16) | 1,
            timestamp: 0,
            position: [0, 0],
            extra: 0,
            raw: Vec::new(),
        };
        state.combat_at(&kill, start + Duration::from_secs(u64::from(count)));
        assert_eq!(state.xp_ko_count, count);
        assert_eq!(state.xp_active_since, Some(start));
    }
    assert_eq!(
        state.xp_active_started,
        Some(start + Duration::from_millis(4800))
    );
    state.receive(&update(42, &[(26, 0)])).unwrap();
    assert!(matches!(state.xp_ko_bonus, Some((8, 6, _))));
    state.receive(&update(42, &[(26, 0x10)])).unwrap();
    state.receive(&update(42, &[(26, 0x40000)])).unwrap();
    assert_eq!((state.xp_ko_count, state.normal_ko_count), (0, 14));
    assert!(state.xp_ko_bonus.is_none());
    // An immediate server clear interrupts the second activation.
    for _ in 0..2 {
        state.receive(&update(42, &[(26, 0)])).unwrap();
        assert!(state.xp_active_started.is_none() && state.xp_ko_bonus.is_none());
        assert_eq!((state.xp_ko_count, state.normal_ko_count), (0, 14));
    }
}

#[test]
fn hero_kills_refill_the_active_xp_bar_by_the_native_amount_and_clamp_at_full() {
    use std::time::Duration;
    let mut state = xp_hero();
    let kill = |actor: u32, target: u32, kind: u16| crate::combat::Interaction {
        swing: Default::default(),
        server_swing: false,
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
    assert_eq!(s.drops.len(), 1, "a re-sent item stays silent");
    raw[18] = 3;
    s.ground(crate::ground::Item::decode(&raw).unwrap())
        .unwrap();
    assert_eq!(s.ground.len(), 1);
    raw[18] = 2;
    s.ground(crate::ground::Item::decode(&raw).unwrap())
        .unwrap();
    assert!(s.ground.is_empty());
    assert_eq!(s.drops.len(), 1, "updates and removal queue no drop");
    for id in 0..80_u32 {
        raw[4..8].copy_from_slice(&(100 + id).to_le_bytes());
        raw[18] = 1;
        s.ground(crate::ground::Item::decode(&raw).unwrap())
            .unwrap();
    }
    assert_eq!(s.drops.len(), 64);
    assert_eq!(s.drops.back().unwrap().0, 81);
    s.storage_clear();
    assert!(s.drops.is_empty());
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
#[test]
fn mentor_power_uses_ordered_attributes_and_replaces_only_an_active_share() {
    let mut state = State::default();
    let hero = packet::UserInfo {
        identity: 42,
        name: "Pupil".into(),
        mate: String::new(),
        lookface: 1003,
        level: 100,
        profession: 10,
        hair: 0,
        health: 100,
        raw: vec![0; 75],
    };
    state.initialize(hero.clone()).unwrap();
    let score = |s: &State| crate::battle_power::calculate(&s.snapshot().unwrap()).total();
    let mut pair = update(42, &[(37, 9), (37, 282)]);
    pair.extend([0; 12]);
    pair[..2].copy_from_slice(&48u16.to_le_bytes());
    let mut change = [0u8; 72];
    change[0] = 72;
    change[2..4].copy_from_slice(&2066u16.to_le_bytes());
    change[4] = 6;
    change[8] = 77;
    change[12] = 42;
    change[20] = 12;
    change[24..28].copy_from_slice(&291u32.to_le_bytes());
    state.mentor_share(&change).unwrap();
    assert_eq!(score(&state), 100);
    state.receive(&update(43, &[(37, 9), (37, 282)])).unwrap();
    state.receive(&update(42, &[(0, 100), (37, 282)])).unwrap();
    assert_eq!(score(&state), 100);
    state.receive(&pair).unwrap();
    assert_eq!(state.attributes[&37], 9);
    assert_eq!(state.social.mentor_power, Some((282, 9)));
    assert!(
        state
            .system_notices
            .iter()
            .any(|row| row.text.contains("share 9 points"))
    );
    assert_eq!(score(&state), 109);
    let revision = state.revision;
    state.receive(&pair).unwrap();
    assert_eq!(state.revision, revision);
    assert!(
        state
            .receive(&update(42, &[(37, 21), (37, u64::from(u32::MAX))]))
            .is_err()
    );
    assert_eq!(score(&state), 109);
    state.mentor_share(&change).unwrap();
    state.mentor_share(&change).unwrap();
    assert_eq!(score(&state), 112);
    state.receive(&update(42, &[(37, 0), (37, 291)])).unwrap();
    state.mentor_share(&change).unwrap();
    assert_eq!(score(&state), 100);
    assert_eq!(state.social.shared_power(), 0);
    assert!(!state.status_icons.contains_key(&44));
    state.receive(&pair).unwrap();
    let mut leave = [0u8; 24];
    leave[0] = 24;
    leave[2..4].copy_from_slice(&2065u16.to_le_bytes());
    leave[4] = 16;
    leave[8] = 77;
    leave[12] = 42;
    state.guide_packet(&leave).unwrap();
    assert_eq!(score(&state), 100);
    state.initialize(hero.clone()).unwrap();
    state.receive(&pair).unwrap();
    state.initialize(hero).unwrap();
    assert_eq!(score(&state), 100);

    // Login can deliver the grant before the mentor's identity is known.
    state.receive(&pair).unwrap();
    let mut roster = [0u8; 76];
    roster[..16].copy_from_slice(&change[..16]);
    roster[0] = 76;
    roster[4] = 1;
    roster[48] = 1;
    roster[68..74].copy_from_slice(b"\x01\x04Peer");
    state.guide_packet(&roster).unwrap();
    assert_eq!(state.social.guide.share_source, Some(77));
    assert_eq!(score(&state), 109);
    change[8] = 0;
    state.guide_packet(&change).unwrap();
    assert_eq!(score(&state), 112);
    roster[8] = 78;
    state.guide_packet(&roster).unwrap();
    assert_eq!(score(&state), 100);
    assert!(!state.attributes.contains_key(&37));
    assert!(!state.status_icons.contains_key(&44));
    assert_eq!(state.social.mentor_power, None);
    change[8] = 77;
    state.guide_packet(&change).unwrap();
    assert_eq!(state.social.shared_power(), 0);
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
fn arrow_state() -> State {
    let mut state = State::default();
    state
        .initialize(packet::UserInfo {
            identity: 4983956,
            name: "Archer".into(),
            mate: String::new(),
            lookface: 11003,
            level: 110,
            profession: 41,
            hair: 810,
            health: 700,
            raw: vec![0; 75],
        })
        .unwrap();
    state
}

fn arrows(id: u32, amount: u16, slot: u8) -> packet::ItemInfo {
    let mut pack = item(id, 1050001, slot);
    pack.raw[12..14].copy_from_slice(&amount.to_le_bytes());
    pack.raw[14..16].copy_from_slice(&100_u16.to_le_bytes());
    pack
}

#[test]
fn arrow_add_fills_the_new_pack_from_the_smallest_matching_partial_pack_once() {
    let mut state = arrow_state();
    state.item(arrows(10, 44, 0)).unwrap();
    state.item(arrows(11, 3, 0)).unwrap();
    state.item(arrows(12, 1, 5)).unwrap();
    let mut other = arrows(13, 1, 0);
    other.kind = 1050002;
    other.raw[8..12].copy_from_slice(&other.kind.to_le_bytes());
    state.item(other).unwrap();
    let pack = arrows(14, 45, 0);
    let bytes = state
        .receive_owned_item(pack.clone(), 8192)
        .unwrap()
        .unwrap();
    let action = crate::items::Action::decode(&bytes).unwrap();
    assert_eq!(
        (action.kind, action.identity, action.parameter),
        (8, 14, 11)
    );
    assert_eq!(action.timestamp, 8192 ^ 4983956);
    assert_eq!(state.items[&14].raw, pack.raw);
    assert_eq!(state.items[&11].raw[12], 3);
    assert!(state.receive_owned_item(pack, 8193).unwrap().is_none());
    for (kind, identity, parameter) in [(3, 11, 255), (25, 14, 48)] {
        let reply = crate::items::Action {
            kind,
            identity,
            parameter,
            timestamp: 0,
        };
        assert!(
            state
                .receive_equipment_action(reply, 8194)
                .unwrap()
                .is_none()
        );
    }
    assert!(!state.items.contains_key(&11));
    assert_eq!(state.items[&14].raw[12], 48);
}

#[test]
fn unequipped_arrows_wait_for_both_server_overflow_updates() {
    let mut state = arrow_state();
    state.item(arrows(770967, 98, 5)).unwrap();
    state.item(arrows(770969, 44, 0)).unwrap();
    let ack = crate::items::Action {
        kind: 6,
        identity: 0,
        parameter: 5,
        timestamp: 0,
    };
    let request = state.receive_equipment_action(ack, 1).unwrap().unwrap();
    let action = crate::items::Action::decode(&request).unwrap();
    assert_eq!(
        (action.kind, action.identity, action.parameter),
        (8, 770967, 770969)
    );
    assert!(state.receive_equipment_action(ack, 2).unwrap().is_none());
    assert_eq!(state.items[&770967].raw[12], 98);
    for (identity, parameter) in [(770969, 42), (770967, 100)] {
        let reply = crate::items::Action {
            kind: 25,
            identity,
            parameter,
            timestamp: 0,
        };
        assert!(state.receive_equipment_action(reply, 3).unwrap().is_none());
    }
    assert_eq!(state.items[&770969].raw[12], 42);
    assert_eq!(state.items[&770967].raw[12], 100);
}

#[test]
fn invalid_full_or_protected_arrows_never_trigger_a_merge() {
    for (amount, slot, mode, plunder, lock) in [
        (0, 0, 1, 0, 0),
        (100, 0, 1, 0, 0),
        (101, 0, 1, 0, 0),
        (4, 5, 1, 0, 0),
        (4, 0, 3, 0, 0),
        (4, 0, 1, 1, 0),
        (4, 0, 1, 0, 1),
    ] {
        let mut state = arrow_state();
        state.item(arrows(1, 15, 0)).unwrap();
        let mut pack = arrows(2, amount, slot);
        pack.mode = mode;
        pack.raw[16] = mode;
        pack.raw[36] = plunder;
        pack.raw[38] = lock;
        assert!(state.receive_owned_item(pack, 0).unwrap().is_none());
    }
}

#[test]
fn worn_blade_stays_damaged_until_the_server_replaces_its_bag_row() {
    let mut state = State::default();
    let id = 770960;
    let mut raw = item(id, 410219, 4).raw;
    raw[12..14].copy_from_slice(&7096_u16.to_le_bytes());
    raw[14..16].copy_from_slice(&7099_u16.to_le_bytes());
    state.item(packet::ItemInfo::decode(&raw).unwrap()).unwrap();
    assert!(crate::items::repair(&state.items[&id]).is_err());
    state
        .item_action(crate::items::Action {
            identity: id,
            parameter: 4,
            kind: 6,
            timestamp: 0,
        })
        .unwrap();
    let before = state.revision;
    let request = crate::items::repair(&state.items[&id]).unwrap();
    let action = crate::items::Action::decode(&request).unwrap();
    assert_eq!(
        (action.kind, action.identity, action.parameter),
        (14, id, 0)
    );
    // A late slot update must not affect a blade already in the bag.
    state
        .item_action(crate::items::Action {
            identity: 4,
            parameter: 7095,
            kind: 17,
            timestamp: 0,
        })
        .unwrap();
    assert_eq!(state.revision, before);
    assert_eq!(packet::word(&state.items[&id].raw, 12).unwrap(), 7096);

    raw[16] = 3;
    raw[18] = 0;
    raw[12..14].copy_from_slice(&7099_u16.to_le_bytes());
    for _ in 0..2 {
        state.item(packet::ItemInfo::decode(&raw).unwrap()).unwrap();
    }
    assert_eq!(state.revision, before + 1);
    assert_eq!(state.items.len(), 1);
    assert_eq!(state.items[&id].raw, raw);
    assert!(crate::items::repair(&state.items[&id]).is_err());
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
    // Native 1009/3 (0x4bc08c -> 0x4b0a1c) only deletes bag items (slot == 0);
    // equipped items ignore 1009/3 and are only removed by 1009/18.
    let before_rev = (s.revision, s.appearance_revision);
    s.item_action(action(100, 0, 3)).unwrap();
    assert_eq!((s.revision, s.appearance_revision), before_rev);
    assert_eq!(s.items[&100].slot, 4);
    s.item_action(action(100, 4, 18)).unwrap();
    assert!(!s.items.contains_key(&100));
    s.item_action(action(101, 0, 3)).unwrap();
    assert!(s.items.is_empty());
    let revision = s.revision;
    s.item_action(action(101, 0, 3)).unwrap();
    assert_eq!(s.revision, revision);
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
fn gm_channel_2011_uses_single_center_slot_outside_chat_history() {
    let mut s = State::default();
    s.initialize(packet::UserInfo {
        identity: 42,
        name: "TestTrojan".into(),
        mate: String::new(),
        lookface: 1003,
        level: 128,
        profession: 15,
        hair: 0,
        health: 100,
        raw: vec![0; 75],
    })
    .unwrap();
    s.received_chat(
        crate::creation::Talk {
            sender_lookface: 0,
            sender: "SYSTEM".into(),
            recipient: "ALLUSERS".into(),
            channel: 2011,
            color: 0xffff00,
            message: "Damage~2357-2840".into(),
            trailer: vec![],
        },
        0,
    )
    .unwrap();
    assert!(s.messages.is_empty());
    let gm = s.snapshot().unwrap().gm_notice.unwrap();
    assert_eq!(gm.text, "Damage 2357-2840");
    assert_eq!(gm.color, 0xffff00);
    assert!(!gm.flash);
    assert!(!gm.personal);

    s.received_chat(
        crate::creation::Talk {
            sender_lookface: 0,
            sender: "GM".into(),
            recipient: "TestTrojan".into(),
            channel: 2011,
            color: 0x00ff00,
            message: "Welcome".into(),
            trailer: vec![],
        },
        2,
    )
    .unwrap();
    assert!(s.messages.is_empty());
    let gm2 = s.snapshot().unwrap().gm_notice.unwrap();
    assert_eq!(gm2.text, "Welcome");
    assert!(gm2.flash);
    assert!(gm2.personal);
    assert_ne!(gm2.id, gm.id);

    s.initialize(packet::UserInfo {
        identity: 42,
        name: "TestTrojan".into(),
        mate: String::new(),
        lookface: 1003,
        level: 128,
        profession: 15,
        hair: 0,
        health: 100,
        raw: vec![0; 75],
    })
    .unwrap();
    assert!(s.snapshot().unwrap().gm_notice.is_none());
}
#[test]
fn proposals_require_a_named_peer_and_local_recipient() {
    let mut s = State::default();
    s.initialize(packet::UserInfo {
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
    s.proposal(13, 99, "Other");
    s.proposal(13, 42, "");
    s.proposal(42, 42, "Fixture");
    assert!(s.pending_prompt.is_none());
    s.proposal(13, 42, "Other");
    assert!(matches!(
        s.pending_prompt,
        Some(PendingPrompt::Proposal { id: 13, .. })
    ));
    s.dismiss_proposer(15);
    assert!(s.pending_prompt.is_some());
    s.dismiss_proposer(13);
    assert!(s.pending_prompt.is_none());
    s.proposal(13, 42, "Other");
    s.spouse(13, "Fixture");
    assert!(s.pending_prompt.is_some());
    s.whisper_profile(&["Other".into(), "13 130 282 #NewGuild # Nobody 12 1".into()]);
    s.spouse(42, "Other");
    assert_eq!(s.social.whisper_profiles["other"].spouse, "Fixture");
    assert_eq!(s.snapshot().unwrap().character.mate, "Other");
    assert!(s.pending_prompt.is_none());
    s.spouse(42, "无");
    assert_eq!(s.social.whisper_profiles["other"].spouse, "");
    assert_eq!(s.social.whisper_profiles["other"].battle_power, 282);
    assert_eq!(s.snapshot().unwrap().character.mate, "无");
    s.pending_prompt = Some(PendingPrompt::FriendRequest {
        id: 13,
        name: "Other".into(),
    });
    s.clear_proposal();
    assert!(s.pending_prompt.is_some());
}
#[path = "state/attributes.rs"]
mod attributes;
#[path = "state/progression.rs"]
mod progression;

#[test]
fn enchant_and_firework_replies_queue_bounded_cues() {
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
    let mut state = State::default();
    state.initialize(hero.clone()).unwrap();
    state.item(item(7, 1_000_000, 0)).unwrap();
    let reply = |identity, kind| crate::items::Action {
        identity,
        parameter: 0,
        kind,
        timestamp: 0,
    };
    state.item_action(reply(8, 28)).unwrap();
    assert!(state.snapshot().unwrap().cues.is_empty(), "unowned item");
    state.item_action(reply(7, 28)).unwrap();
    state.item_action(reply(1, 26)).unwrap();
    let cues = state.snapshot().unwrap().cues;
    assert_eq!(
        cues.iter().map(|cue| (cue.0, cue.2)).collect::<Vec<_>>(),
        [(1, ServiceCue::Enchanted), (2, ServiceCue::Fireworks)]
    );
    for _ in 0..20 {
        state.item_action(reply(1, 26)).unwrap();
    }
    assert_eq!(state.snapshot().unwrap().cues.len(), CUE_CAPACITY);
    state.initialize(hero).unwrap();
    assert!(state.snapshot().unwrap().cues.is_empty());
}
