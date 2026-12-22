use super::*;
#[test]
fn received_status_controls_native_intervals_without_stacking_modifiers() {
    use std::time::Duration;
    let base = Duration::from_millis(600);
    assert_eq!(
        locomotion_duration(base, 0x800000),
        Duration::from_millis(300)
    );
    assert_eq!(locomotion_duration(base, 0x40000), base);
    assert_eq!(attack_duration(base, 0x40000), Duration::from_millis(400));
    assert_eq!(attack_duration(base, 0xa40000), Duration::from_millis(400));
    assert_eq!(attack_duration(base, 0), base);
}
/// Worker-owned repeat clock. A late poll sends one request, never a catch-up burst.
#[test]
fn sent_pickup_uses_local_actor_not_floor_identity_and_needs_no_echo() {
    let mut floor = [0; 20];
    floor[0] = 20;
    floor[2..4].copy_from_slice(&1101u16.to_le_bytes());
    floor[4..8].copy_from_slice(&987u32.to_le_bytes());
    floor[8..12].copy_from_slice(&1000000u32.to_le_bytes());
    floor[12..14].copy_from_slice(&444u16.to_le_bytes());
    floor[14..16].copy_from_slice(&453u16.to_le_bytes());
    floor[18] = 1;
    let item = crate::ground::Item::decode(&floor).unwrap();
    let request = item.pickup();
    assert!(matches!(
        Event::sent(&request, Some(42)).unwrap(),
        Some(Event::PickupStarted {
            actor: 42,
            position: [444, 453]
        })
    ));
    assert!(Event::sent(&request, None).unwrap().is_none());
    assert!(Event::sent(&floor, Some(42)).unwrap().is_none());
    assert_eq!(crate::ground::Item::decode(&floor).unwrap(), item);
    assert_eq!(packet::dword(&request, 4).unwrap(), 987);
    let attack = attack(1_000_001, 123, [444, 453]).unwrap();
    assert!(matches!(
        Event::sent(&attack, None).unwrap(),
        Some(Event::AttackStarted(_))
    ));
    assert!(Event::sent(&request[..19], Some(42)).is_err());
}
#[test]
fn native_proficiency_keeps_reserved_bytes_and_requires_the_complete_packet() {
    let b = [
        16, 0, 1, 4, 224, 1, 0, 0, 12, 0, 0xab, 0xcd, 0x78, 0x56, 0x34, 0x12,
    ];
    let p = Proficiency::decode(&b).unwrap();
    assert_eq!((p.identity, p.level, p.experience), (480, 12, 0x12345678));
    assert_eq!(p.raw, b);
    for n in 0..b.len() {
        assert!(Proficiency::decode(&b[..n]).is_err());
    }
}
#[test]
fn repeated_attack_deadline_never_bursts_after_a_stall() {
    let start = std::time::Instant::now();
    let interval = std::time::Duration::from_millis(600);
    let mut repeat = Repeat {
        target: 400001,
        map: 1002,
        epoch: 7,
        reach: 1,
        interval,
        last_sent: start,
        next: start + interval,
    };
    assert!(!repeat.due(start + std::time::Duration::from_millis(599)));
    assert!(repeat.due(start + std::time::Duration::from_secs(10)));
    assert!(!repeat.due(start + std::time::Duration::from_secs(10)));
    assert!(repeat.due(start + std::time::Duration::from_millis(10600)));

    // Activating Cyclone (0x800000) mid-chain immediately shortens the pending deadline to 2/3.
    let mid = start + std::time::Duration::from_secs(20);
    assert!(repeat.due_with(mid, 0));
    assert!(!repeat.due_with(mid + std::time::Duration::from_millis(399), 0x800000));
    assert!(repeat.due_with(mid + std::time::Duration::from_millis(400), 0x800000));
    let hit = repeat.last_sent;
    let at = |ms| hit + std::time::Duration::from_millis(ms);
    assert!(!repeat.due_with(at(200), 0));
    assert!(!repeat.due_with(at(400), 0));
    assert!(repeat.due_with(at(600), 0));
    assert!(repeat.due_with(at(1000), 0x800000));
    // A stall spanning expiration must not postpone or duplicate a due attack.
    assert!(repeat.due_with(at(1450), 0));
    assert!(!repeat.due_with(at(1450), 0));
}
#[test]
fn hercules_requires_matching_weapon_types_in_both_hands() {
    let item = |kind, slot| packet::ItemInfo {
        identity: u32::from(slot),
        kind,
        slot,
        mode: 1,
        color: 0,
        raw: [0; 44],
    };
    assert!(validate_equipment(1115, &[item(480339, 4), item(420339, 5)]).is_err());
    assert!(validate_equipment(1115, &[item(480339, 4)]).is_err());
    assert!(validate_equipment(1115, &[item(480339, 4), item(480239, 5)]).is_ok());
    assert!(validate_equipment(1015, &[]).is_ok());
}
#[test]
fn encoded_skill_collision_keeps_native_extra_level_xor() {
    let skill = 1115_u16;
    let actor =
        u32::from(1000_u16 ^ skill.wrapping_sub(0x14be).rotate_right(3) ^ 0x915d) + 0x10_0000;
    let mut bytes = cast(actor, 0, [20, 30], skill, 4).unwrap();
    stamp_request(&mut bytes, 0xab).unwrap();
    assert_eq!(packet::word(&bytes, 24).unwrap(), 1000);
    let restored = packet::word(&bytes, 26).unwrap() ^ 0x6279 ^ 0x3721;
    assert_eq!(restored, 0xab04);
}
#[test]
fn native_role_effect_strings_retain_two_trailing_allocation_bytes() {
    let mut bytes = vec![0; 19];
    bytes[..2].copy_from_slice(&19_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1015_u16.to_le_bytes());
    bytes[8] = 10;
    bytes[9] = 1;
    bytes[10] = 6;
    bytes[11..17].copy_from_slice(b"Aegis4");
    bytes[18] = 0x7f;
    let effect = RoleEffect::decode(&bytes).unwrap();
    assert_eq!(effect.names, ["Aegis4"]);
    assert_eq!(effect.raw[18], 0x7f);
    bytes[10] = 7;
    assert!(RoleEffect::decode(&bytes).is_err());
}
#[test]
fn request_has_native_size_and_no_fabricated_damage() {
    let b = attack(1_000_001, 100, [444, 453]).unwrap();
    let p = Interaction::decode(&b).unwrap();
    assert_eq!((p.kind, p.value, p.extra), (2, 0, 0));
    for i in 0..b.len() {
        assert!(Interaction::decode(&b[..i]).is_err());
    }
    assert!(attack(1, 1, [0, 0]).is_err());
}
#[test]
fn a_written_cast_request_yields_its_skill_and_level_for_the_intone_cue() {
    // Includes the skills whose level field takes the extra 0x6279 mask, and a
    // timestamp whose low byte is nonzero.
    for (skill, level, timestamp) in [
        (1045_u16, 3_u16, 0xab_u32),
        (1150, 4, 0x1234),
        (1000, 0, 255),
        (1125, 9, 0),
        (8000, 5, 70_000),
        (1, 255, 1),
    ] {
        let mut b = cast(1_000_001, 400_001, [444, 453], skill, level).unwrap();
        stamp_request(&mut b, timestamp).unwrap();
        match Event::sent(&b, None).unwrap() {
            Some(Event::CastStarted {
                actor,
                skill: s,
                level: l,
            }) => assert_eq!((actor, s, l), (1_000_001, skill, level), "{skill}"),
            other => panic!("expected a cast cue for {skill}, got {other:?}"),
        }
    }
    // An unstamped request has no recoverable skill and is never mistaken for one.
    let plain = cast(1_000_001, 7, [1, 2], 1045, 3).unwrap();
    assert!(matches!(
        Event::sent(&plain, None).unwrap(),
        None | Some(Event::CastStarted { .. })
    ));
}
#[test]
fn magic_encoding_inverts_native_server_rotations_and_stamp_guard() {
    let actor = 1_000_001;
    let mut b = cast(actor, 12345, [444, 453], 1045, 3).unwrap();
    stamp_request(&mut b, 0xab).unwrap();
    let p = Interaction::decode(&b).unwrap();
    assert_eq!(
        (p.target.rotate_right(13) ^ actor ^ 0x5f2d2463).wrapping_add(0x8b90b51a),
        12345
    );
    assert_eq!(
        ((p.value as u16) ^ actor as u16 ^ 0x915d)
            .rotate_left(3)
            .wrapping_add(0x14be),
        1045
    );
    assert_eq!(
        (p.position[0] ^ actor as u16 ^ 0x2ed6)
            .rotate_left(1)
            .wrapping_add(0xdd12),
        444
    );
    assert_eq!(
        (p.position[1] ^ actor as u16 ^ 0xb99b)
            .rotate_left(5)
            .wrapping_add(0x76de),
        453
    );
    assert_eq!(((p.value >> 24) as u8) ^ 0x37, 0xab);
    assert_eq!(((p.value >> 16) as u8) ^ 0x21, 3);
}
#[test]
fn spell_effect_keeps_native_twelve_byte_allocation_tail() {
    let mut b = vec![0; 44];
    b[..2].copy_from_slice(&44_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1105_u16.to_le_bytes());
    b[16] = 1;
    b[20..24].copy_from_slice(&100_u32.to_le_bytes());
    let p = SpellEffect::decode(&b).unwrap();
    assert_eq!(p.targets, [(100, 0, 0)]);
    assert_eq!(p.raw.len(), 44);
    b[16] = 2;
    assert!(SpellEffect::decode(&b).is_err());
}
#[test]
fn flush_exp_decodes_native_weapon_and_skill_exp_updates() {
    let mut raw = [0_u8; 12];
    raw[0..2].copy_from_slice(&12_u16.to_le_bytes());
    raw[2..4].copy_from_slice(&1104_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&98_765_u32.to_le_bytes());
    raw[8..10].copy_from_slice(&410_u16.to_le_bytes());
    raw[10] = 0;
    let weapon = FlushExp::decode(&raw).unwrap();
    assert_eq!(
        (weapon.experience, weapon.identity, weapon.action),
        (98_765, 410, 0)
    );

    raw[4..8].copy_from_slice(&43_210_u32.to_le_bytes());
    raw[8..10].copy_from_slice(&1046_u16.to_le_bytes());
    raw[10] = 1;
    let skill = FlushExp::decode(&raw).unwrap();
    assert_eq!(
        (skill.experience, skill.identity, skill.action),
        (43_210, 1046, 1)
    );

    assert!(FlushExp::decode(&raw[..11]).is_err());
    raw[8..10].copy_from_slice(&0_u16.to_le_bytes());
    assert!(FlushExp::decode(&raw).is_err());
}
