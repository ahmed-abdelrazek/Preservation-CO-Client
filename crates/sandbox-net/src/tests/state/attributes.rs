use super::*;

#[test]
fn remote_revive_restores_targeting_without_a_health_packet() {
    use crate::actors::{Motion, Spawn, tests::spawn_packet};
    use crate::combat::{Event, Interaction};
    use crate::entities::Entities;

    let (hero, id) = (1_000_001, 1_000_002);
    let check = |world: &Entities, alive: bool| {
        assert_eq!(world.attack_target(1038, id), alive);
        assert_eq!(world.spell_target(1038, hero, id, 1005), alive);
        for skill in [1050, 1100] {
            assert_eq!(world.spell_target(1038, hero, id, skill), !alive);
        }
    };
    for [first, last] in [[(26, 0), (12, 11003)], [(12, 11003), (26, 0)]] {
        let mut world = Entities::default();
        let mut player = Spawn::decode(&spawn_packet(id)).unwrap();
        player.health = 0;
        player.lookface = 11003;
        world.spawn(player).unwrap();
        check(&world, true);

        let attack = crate::combat::attack(hero, id, [200, 200]).unwrap();
        let mut kill = Interaction::decode(&attack).unwrap();
        kill.kind = 14;
        world.combat(Event::Interaction(kill));
        check(&world, false);
        world.attributes(&update(id, &[(26, 0x20)])).unwrap();
        let ghost = update(id, &[(26, 0x420), (12, 980_011_003)]);
        world.attributes(&ghost).unwrap();
        check(&world, false);
        world.attributes(&update(id, &[first])).unwrap();
        check(&world, false);
        world.attributes(&update(id, &[last])).unwrap();
        check(&world, true);

        let actor = world.actor(id).unwrap();
        assert_eq!(actor.motion, Motion::Revive);
        assert_eq!(actor.displayed_health(|_| false), 0);
        world.attributes(&update(id, &[(0, 93)])).unwrap();
        assert_eq!(world.actor(id).unwrap().displayed_health(|_| false), 93);
    }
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
fn repeated_timed_attributes_refresh_without_restarting_revival() {
    use std::time::{Duration, Instant};
    let mut s = State::default();
    s.initialize(packet::UserInfo {
        identity: 42,
        name: "Fixture".into(),
        mate: String::new(),
        lookface: 1003,
        level: 50,
        profession: 10,
        hair: 0,
        health: 0,
        raw: vec![0; 75],
    })
    .unwrap();
    let packet = update(42, &[(26, 0x420), (18, 5), (19, 5), (21, 5)]);
    s.receive(&packet).unwrap();
    let started = s.revive_started.unwrap();
    let now = Instant::now();
    for icon in s.status_icons.values_mut() {
        icon.received = now - Duration::from_secs(6);
        assert_eq!(icon.remaining(now), 0);
    }
    let old = s.snapshot().unwrap();
    assert!(old.has_heaven_blessing());
    let ready = started + Duration::from_secs(20);
    assert!(!old.can_revive(42, true, ready - Duration::from_millis(1)));
    assert!(old.can_revive(42, true, ready));
    assert!(!old.can_revive(43, true, ready));
    s.receive(&packet).unwrap();
    let refreshed = s.snapshot().unwrap();
    assert_ne!(old.revision, refreshed.revision);
    for id in [18, 19, 21] {
        assert!(s.status_icons[&id].received >= now);
    }
    s.receive(&update(42, &[(18, 0)])).unwrap();
    let cleared = s.snapshot().unwrap();
    assert!(!cleared.has_heaven_blessing());
    assert!(!s.status_icons.contains_key(&18));
    assert_eq!(cleared.revive_started, Some(started));
    assert!(cleared.revive_ready_at(started + Duration::from_secs(20)));
    assert!(cleared.can_revive(42, false, ready));
    assert!(!cleared.can_revive(42, true, ready));
    s.receive(&update(42, &[(26, 0)])).unwrap();
    assert!(!s.snapshot().unwrap().can_revive(42, false, ready));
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
