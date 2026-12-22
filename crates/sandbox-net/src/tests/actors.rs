use super::*;
#[test]
fn combat_stance_survives_a_refresh_but_not_a_new_life_or_spawn() {
    let now = Instant::now();
    let spawn = Spawn::decode(&spawn_packet(1_000_050)).unwrap();
    let mut previous = Actor::new(spawn.clone(), now);
    previous.last_swing = Some(now);
    let mut current = Actor::new(spawn, now);
    assert_eq!(current.last_swing, None);
    current.refresh_presentation(&previous);
    assert_eq!(current.last_swing, Some(now));
    current.status_flags(0x20, now);
    current.status_flags(0, now);
    assert_eq!(current.last_swing, None);
}

#[test]
fn removing_the_dead_status_revives_once_and_only_from_a_status_death() {
    let now = Instant::now();
    let mut a = Actor::new(Spawn::decode(&spawn_packet(1_000_050)).unwrap(), now);
    a.status_flags(0x20, now);
    assert_eq!(a.motion, Motion::Dead);
    a.status_flags(0x20 | 0x2, now);
    assert_eq!(a.motion, Motion::Dead);
    let later = now + std::time::Duration::from_secs(5);
    a.status_flags(0x2, later);
    assert_eq!((a.motion, a.changed), (Motion::Revive, later));
    // A second update without the bit changes nothing.
    a.status_flags(0, later + std::time::Duration::from_secs(1));
    assert_eq!((a.motion, a.changed), (Motion::Revive, later));
    // Killed by a 1022 kind-14 (no status bit ever received): clearing flags is no revive.
    let mut b = Actor::new(Spawn::decode(&spawn_packet(400002)).unwrap(), now);
    b.motion = Motion::Dead;
    b.status_flags(0, later);
    assert_eq!(b.motion, Motion::Dead);
}
#[test]
fn remote_revival_filters_old_reactions_through_movement_and_refresh() {
    use std::time::Duration;
    let start = Instant::now();
    let revived = start + Duration::from_secs(1);
    let later = revived + Duration::from_secs(1);
    let spawn = Spawn::decode(&spawn_packet(1_000_050)).unwrap();
    let mut actor = Actor::new(spawn.clone(), start);
    actor.status_flags(0x20, start);
    assert!(!actor.can_react(start));
    let mut refreshed = Actor::new(spawn.clone(), revived);
    refreshed.refresh_presentation(&actor);
    assert!(!refreshed.can_react(revived));
    assert!(refreshed.can_react(later));

    actor.update_form(0x400, 980_001_003, start);
    actor.status_flags(0, start);
    assert!(!actor.can_react(start));
    actor.update_form(0, spawn.lookface, revived);
    actor.motion = Motion::Idle;
    actor.changed = later;
    let mut refreshed = Actor::new(spawn, later);
    refreshed.refresh_presentation(&actor);
    assert!(!refreshed.can_react(start));
    assert!(!refreshed.can_react(revived));
    assert!(refreshed.can_react(revived + Duration::from_millis(1)));
}

#[test]
fn fade_requires_native_status_and_uses_monotonic_time() {
    let now = Instant::now();
    let mut a = Actor::new(Spawn::decode(&spawn_packet(400001)).unwrap(), now);
    a.motion = Motion::Dead;
    assert_eq!(a.opacity(now + std::time::Duration::from_secs(60)), 1.);
    a.status_flags(0x820, now);
    assert_eq!(a.motion, Motion::Dead);
    assert_eq!(a.spawn.flags, 0x820);
    assert!((a.opacity(now + std::time::Duration::from_millis(1875)) - 0.5).abs() < 0.001);
    assert_eq!(a.opacity(now + std::time::Duration::from_millis(3750)), 0.);
    let mut raw = spawn_packet(400001);
    raw[12..20].copy_from_slice(&0x820u64.to_le_bytes());
    let dead = Actor::new(Spawn::decode(&raw).unwrap(), now);
    assert_eq!(dead.motion, Motion::Dead);
    assert_eq!(dead.fade_started, Some(now));
    let fresh = Actor::new(Spawn::decode(&spawn_packet(400001)).unwrap(), now);
    assert_eq!(fresh.motion, Motion::Idle);
    assert_eq!(fresh.fade_started, None);
}
pub fn spawn_packet(identity: u32) -> Vec<u8> {
    let mut b = vec![0; 98];
    b[..2].copy_from_slice(&98_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1014_u16.to_le_bytes());
    b[4..8].copy_from_slice(&identity.to_le_bytes());
    b[8..12].copy_from_slice(&1003_u32.to_le_bytes());
    b[52..54].copy_from_slice(&200_u16.to_le_bytes());
    b[54..56].copy_from_slice(&200_u16.to_le_bytes());
    b[59] = 100;
    b[90] = 1;
    b[91] = 5;
    b[92..97].copy_from_slice(b"Actor");
    b
}
#[test]
fn inspection_refresh_tracks_equipment_and_dye_only_on_the_same_player() {
    let mut bytes = spawn_packet(1_000_001);
    let bare = Spawn::decode(&bytes).unwrap();
    bytes[58] = 5;
    assert!(!Spawn::decode(&bytes).unwrap().equipment_changed_from(&bare));
    bytes[36..40].copy_from_slice(&410003u32.to_le_bytes());
    let armed = Spawn::decode(&bytes).unwrap();
    assert!(armed.equipment_changed_from(&bare));
    assert!(bare.equipment_changed_from(&armed));
    bytes[86] = 4;
    assert!(
        Spawn::decode(&bytes)
            .unwrap()
            .equipment_changed_from(&armed)
    );
    bytes[92] = b'B';
    assert!(
        !Spawn::decode(&bytes)
            .unwrap()
            .equipment_changed_from(&armed)
    );
}
#[test]
fn native_spawn_fields_names_and_truncation() {
    let mut b = spawn_packet(1_000_001);
    b[20..24].copy_from_slice(&0x64ff_fffe_u32.to_le_bytes());
    b[86..88].copy_from_slice(&2_u16.to_le_bytes());
    let s = Spawn::decode(&b).unwrap();
    assert_eq!(
        (s.guild, s.rank, s.colors[1], s.name()),
        (0xff_fffe, 100, 2, "Actor")
    );
    for n in 0..b.len() {
        assert!(Spawn::decode(&b[..n]).is_err());
    }
    b.push(0);
    b[..2].copy_from_slice(&99_u16.to_le_bytes());
    assert!(Spawn::decode(&b).is_err());
}
#[test]
fn walks_accumulate_authoritative_tiles_and_preserve_unknown_modes() {
    let now = Instant::now();
    let mut a = Actor::new(Spawn::decode(&spawn_packet(100)).unwrap(), now);
    let mut b = vec![0; 12];
    b[..2].copy_from_slice(&12_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1005_u16.to_le_bytes());
    b[8] = 245;
    b[9] = 1;
    a.walk(&b, now).unwrap();
    assert_eq!(a.position, [201, 199]);
    assert_eq!(a.from, [200, 200]);
    assert_eq!(a.facing, 5);
}
#[test]
fn walk_off_the_coordinate_grid_is_ignored_instead_of_failing_the_session() {
    let now = Instant::now();
    let mut a = Actor::new(Spawn::decode(&spawn_packet(100)).unwrap(), now);
    a.position = [0, 0];
    let mut b = vec![0; 12];
    b[..2].copy_from_slice(&12_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1005_u16.to_le_bytes());
    b[8] = 245; // facing 5 steps to y - 1
    b[9] = 1;
    assert!(a.walk(&b, now).is_ok());
    assert_eq!(a.position, [0, 0]);
}
#[test]
fn late_walk_cannot_restart_a_killed_creature() {
    let now = Instant::now();
    let mut a = Actor::new(Spawn::decode(&spawn_packet(400001)).unwrap(), now);
    a.motion = Motion::Dead;
    let mut b = vec![0; 12];
    b[..2].copy_from_slice(&12_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1005_u16.to_le_bytes());
    b[9] = 1;
    a.walk(&b, now).unwrap();
    assert_eq!(a.motion, Motion::Dead);
    assert_eq!(a.position, [200, 200]);
    for subtype in [74, 108] {
        a.action(
            crate::packet::Action {
                timestamp: 0,
                identity: 400001,
                x: 201,
                y: 199,
                facing: 0,
                data: 0,
                subtype,
            },
            now + std::time::Duration::from_secs(1),
        );
        assert_eq!(a.position, [201, 199]);
        assert_eq!((a.motion, a.changed), (Motion::Dead, now));
    }
}
#[test]
fn remote_revival_waits_for_both_human_form_and_living_flags() {
    let start = Instant::now();
    for clear_flags_first in [true, false] {
        let mut a = Actor::new(Spawn::decode(&spawn_packet(1_000_055)).unwrap(), start);
        a.status_flags(0x20, start);
        a.status_flags(0x400, start);
        assert_eq!(a.motion, Motion::Idle);
        a.update_form(0x400, 980_001_003, start);
        if clear_flags_first {
            a.status_flags(0, start);
        } else {
            a.update_form(0x400, 1003, start);
        }
        assert!(a.is_ghost());
        assert_ne!(a.motion, Motion::Revive);
        let end = start + std::time::Duration::from_secs(25);
        a.update_form(0, 1003, end);
        assert_eq!(a.motion, Motion::Revive);
        let seq = a.sequence;
        a.status_flags(0, end + std::time::Duration::from_secs(1));
        a.action(
            crate::packet::Action {
                timestamp: 0,
                identity: a.spawn.identity,
                data: 0,
                x: 200,
                y: 200,
                facing: 6,
                subtype: 79,
            },
            end + std::time::Duration::from_secs(2),
        );
        assert_eq!((a.facing, a.motion), (6, Motion::Revive));
        assert_eq!((a.sequence, a.changed), (seq, end));
    }
}
#[test]
fn ghost_status_and_transform_float_instead_of_lying_dead() {
    let now = Instant::now();
    let mut raw = spawn_packet(1_000_055);
    raw[8..12].copy_from_slice(&980_001_003_u32.to_le_bytes());
    raw[12..20].copy_from_slice(&0x420_u64.to_le_bytes());
    let mut ghost = Actor::new(Spawn::decode(&raw).unwrap(), now);
    assert!(ghost.is_ghost());
    assert_eq!(transform_id(ghost.spawn.lookface), 98);
    assert_eq!(ghost.motion, Motion::Idle);
    let mut walk = vec![0; 12];
    walk[..2].copy_from_slice(&12_u16.to_le_bytes());
    walk[2..4].copy_from_slice(&1005_u16.to_le_bytes());
    walk[8] = 6;
    walk[9] = 0;
    ghost.walk(&walk, now).unwrap();
    assert_eq!(ghost.position, [201, 200]);
    ghost.spawn.lookface = 1003;
    ghost.status_flags(0, now + std::time::Duration::from_secs(2));
    assert_eq!(ghost.motion, Motion::Revive);
}
#[test]
fn repeated_fade_status_preserves_initial_fade_timestamp() {
    let t0 = Instant::now();
    let t1 = t0 + std::time::Duration::from_secs(2);
    let mut a = Actor::new(Spawn::decode(&spawn_packet(400_002)).unwrap(), t0);
    a.status_flags(0x20 | 0x800, t0);
    assert_eq!(a.fade_started, Some(t0));
    a.status_flags(0x20 | 0x800, t1);
    assert_eq!(a.fade_started, Some(t0));
}
