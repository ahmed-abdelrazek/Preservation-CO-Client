use super::*;

#[test]
fn silver_action_plays_money_once_on_the_resolved_picker() {
    let mut scene = Entities::default();
    let hero = 4_983_957;
    let peer = hero + 1;
    scene.set_local_identity(hero);
    let raw = crate::actors::tests::spawn_packet(peer);
    scene
        .spawn(crate::actors::Spawn::decode(&raw).unwrap())
        .unwrap();
    let mut action = crate::packet::Action {
        timestamp: 42,
        identity: hero,
        data: 1176,
        x: 705,
        y: 632,
        facing: 0,
        subtype: 121,
    };
    let wire = action.encode();
    assert!(crate::packet::Action::decode(&wire[..23]).is_err());
    for id in [0, peer + 1] {
        action.identity = id;
        scene.action(action);
    }
    assert!(scene.events.is_empty());
    for id in [hero, peer] {
        action.identity = id;
        scene.action(crate::packet::Action::decode(&action.encode()).unwrap());
        assert_eq!(scene.events.len(), 1);
        assert!(matches!(
            scene.events.pop_front().unwrap().2,
            crate::combat::Event::RoleEffect(p) if p.actor == id && p.names == ["money"]
        ));
    }
}

#[test]
fn summoned_pet_ownership_survives_refresh_but_not_identity_reuse() {
    use crate::profile::TextEncoding::Gbk;
    let id = 700_001_u32;
    let mut wire = [0; 36];
    wire[..4].copy_from_slice(&[36, 0, 0xf3, 7]);
    wire[4..8].copy_from_slice(&id.to_le_bytes());
    wire[8..12].copy_from_slice(&900_u32.to_le_bytes());
    wire[16..20].copy_from_slice(&[10, 0, 20, 0]);
    wire[20..25].copy_from_slice(b"Guard");
    let mut scene = Entities::default();
    let mut other = wire;
    other[4..8].copy_from_slice(&400_001_u32.to_le_bytes());
    assert!(scene.spawn_local_pet(&other, Gbk).is_err());
    assert!(scene.spawn_local_pet(&wire[..35], Gbk).is_err());
    scene.spawn_local_pet(&wire, Gbk).unwrap();
    let pet = scene.actor(id).unwrap();
    assert_eq!(pet.position, [10, 20]);
    assert_eq!(pet.spawn.name(), "Guard");
    let spawn = crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap();
    scene.spawn(spawn.clone()).unwrap();
    assert!(scene.actor(id).unwrap().local_pet);
    assert!(scene.combat_target(1002, id).is_none());
    for mode in 0..=3 {
        assert!(!scene.target_mode_permitted(1002, id, mode));
    }
    scene.remove(id);
    scene.spawn(spawn.clone()).unwrap();
    assert!(!scene.actor(id).unwrap().local_pet);
    assert!(scene.combat_target(1002, id).is_some());
    assert!(scene.target_mode_permitted(1002, id, 0));
    assert!(!scene.target_mode_permitted(1002, id, 1));
    assert!(scene.target_mode_permitted(1002, id, 2));
    assert!(!scene.target_mode_permitted(1002, id, 3));
    scene.spawn_local_pet(&wire, Gbk).unwrap();
    assert!(scene.actor(id).unwrap().local_pet);
    assert_eq!(scene.actor(id).unwrap().spawn, spawn);
}

#[test]
fn capture_checks_pet_flags_and_leaves_ordinary_monsters_alone() {
    let mut scene = Entities::default();
    for id in [400_001, 700_001, 799_999] {
        let mut spawn =
            crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap();
        for flags in [0, 1, 0x4000, 0x8000] {
            spawn.flags = flags;
            scene.spawn(spawn.clone()).unwrap();
            assert_eq!(scene.target_mode_permitted(1002, id, 1), id == 400_001);
            assert_eq!(
                scene.target_mode_permitted(1002, id, 3),
                id == 400_001 || flags != 0
            );
        }
    }
}

#[test]
fn guard_name_requires_ctrl_and_free_pk_only_for_non_pet_creatures() {
    for id in [400_001, 700_001, 1_000_001] {
        let mut spawn =
            crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap();
        spawn.names[0] = "Guard1".into();
        for mode in 0..=3 {
            assert_eq!(spawn.guard_click_blocked(mode, false), id == 400_001);
            assert_eq!(
                spawn.guard_click_blocked(mode, true),
                id == 400_001 && mode != 0
            );
        }
        let mut scene = Entities::default();
        scene.spawn(spawn).unwrap();
        assert!(scene.target_mode_permitted(1002, id, 0));
        assert_eq!(scene.target_mode_permitted(1002, id, 2), id != 400_001);
    }
}

#[test]
fn rapid_fire_freezes_target_tile_instead_of_using_unrelated_wire_coordinates() {
    use crate::combat::{Event, SpellEffect};
    let mut scene = Entities::default();
    scene.set_local_identity(4983955);
    scene.set_local_position([51, 64]);
    let mut wire = vec![0_u8; 44];
    wire[..4].copy_from_slice(&[44, 0, 0x51, 4]);
    wire[4..8].copy_from_slice(&4983956_u32.to_le_bytes());
    wire[8..10].copy_from_slice(&3219_u16.to_le_bytes());
    wire[10..12].copy_from_slice(&76_u16.to_le_bytes());
    wire[12..14].copy_from_slice(&8000_u16.to_le_bytes());
    wire[14] = 2;
    wire[16] = 1;
    wire[20..24].copy_from_slice(&4983955_u32.to_le_bytes());
    wire[24] = 7;
    let mut p = SpellEffect::decode(&wire).unwrap();
    p.source_position = Some([47, 64]);
    scene.combat(Event::Spell(p.clone()));
    scene.set_local_position([52, 64]);
    let Event::Spell(hit) = &scene.events.back().unwrap().2 else {
        panic!()
    };
    assert_eq!(hit.position, [51, 64]);
    assert_eq!(hit.raw, wire);
    p.targets[0].0 = 999999;
    scene.combat(Event::Spell(p));
    let Event::Spell(lost) = &scene.events.back().unwrap().2 else {
        panic!()
    };
    assert_eq!(lost.position, [47, 64]);
}

#[test]
fn team_candidates_keep_refresh_order_and_append_returning_players() {
    let mut scene = Entities::default();
    let spawn = |scene: &mut Entities, id, x: u16, flags| {
        let mut player =
            crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap();
        player.position[0] = x;
        player.flags = flags;
        scene.spawn(player).unwrap();
    };
    let ids = |scene: &Entities| scene.team_candidates().map(|c| c.0).collect::<Vec<_>>();
    let [a, b, c] = [1_000_009, 1_000_000, 1_000_005];
    spawn(&mut scene, a, 200, 0);
    spawn(&mut scene, b, 219, 0x20);
    spawn(&mut scene, c, 200, 0);
    spawn(&mut scene, 150_000, 200, 0);
    assert_eq!(ids(&scene), [a, c]);
    spawn(&mut scene, b, 219, 0);
    spawn(&mut scene, a, 201, 0);
    assert_eq!(ids(&scene), [a, b, c]);
    scene.prune_out_of_range([200, 200]);
    assert_eq!(ids(&scene), [a, c]);
    spawn(&mut scene, b, 200, 0);
    assert_eq!(ids(&scene), [a, c, b]);
    scene.remove(a);
    spawn(&mut scene, a, 200, 0);
    assert_eq!(ids(&scene), [c, b, a]);
    scene.clear();
    spawn(&mut scene, b, 200, 0);
    assert_eq!(ids(&scene), [b]);
}

#[test]
fn kill_preserves_attackers_motion_and_clock() {
    use crate::combat::{Event, Interaction};
    let (actor, target) = (1_000_123, 1_000_124);
    let mut scene = Entities::default();
    for id in [actor, target] {
        scene
            .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap())
            .unwrap();
    }
    let mut hit =
        Interaction::decode(&crate::combat::attack(actor, target, [200, 200]).unwrap()).unwrap();
    scene.combat(Event::Interaction(hit.clone()));
    let motion = |scene: &Entities| {
        let a = scene.actor(actor).unwrap();
        (a.motion, a.sequence, a.changed)
    };
    let before = motion(&scene);
    assert_eq!(scene.actor(actor).unwrap().last_swing, Some(before.2));
    hit.kind = 14;
    scene.combat(Event::Interaction(hit.clone()));
    let death = scene.actor(target).unwrap().changed;
    // A late attack still carries a damage result, but cannot revive its sender.
    std::mem::swap(&mut hit.actor, &mut hit.target);
    for kind in [2, 25] {
        hit.kind = kind;
        scene.combat(Event::Interaction(hit.clone()));
        assert_eq!(scene.actor(target).unwrap().changed, death);
    }
    assert_eq!(motion(&scene), before);
    assert_eq!(scene.actor(actor).unwrap().last_swing, Some(before.2));
    assert_eq!(scene.actor(target).unwrap().last_swing, None);
    assert_eq!(
        scene.actor(target).unwrap().motion,
        crate::actors::Motion::Dead
    );
}
#[test]
fn late_combat_and_pickup_preserve_ghost_motion_but_keep_damage() {
    use crate::combat::{Event, Interaction, SpellEffect};
    for (flags, look) in [(0x400u64, 1003u32), (0, 990_012_002)] {
        let (actor, target) = (1_000_055, 400_001);
        let mut world = Entities::default();
        let mut raw = crate::actors::tests::spawn_packet(actor);
        raw[8..12].copy_from_slice(&look.to_le_bytes());
        raw[12..20].copy_from_slice(&flags.to_le_bytes());
        world
            .spawn(crate::actors::Spawn::decode(&raw).unwrap())
            .unwrap();
        let mut other = crate::actors::tests::spawn_packet(target);
        other[48..50].copy_from_slice(&500u16.to_le_bytes());
        other[52..54].copy_from_slice(&195u16.to_le_bytes());
        world
            .spawn(crate::actors::Spawn::decode(&other).unwrap())
            .unwrap();
        let pose = |w: &Entities| {
            let a = w.actor(actor).unwrap();
            (a.position, a.motion, a.facing, a.sequence, a.changed)
        };
        let before = pose(&world);
        world.combat(Event::Pickup {
            actor,
            position: [101, 100],
        });
        let mut hit =
            Interaction::decode(&crate::combat::attack(actor, target, [195, 200]).unwrap())
                .unwrap();
        hit.value = 10;
        world.combat(Event::Interaction(hit));
        world.combat(Event::Spell(SpellEffect {
            actor,
            position: [195, 200],
            source_position: None,
            skill: 1000,
            level: 0,
            targets: vec![(target, 20, 0)],
            raw: Vec::new(),
        }));
        assert_eq!(pose(&world), before);
        assert_eq!(
            world.actor(target).unwrap().displayed_health(|_| false),
            470
        );
    }
}

#[test]
fn health_projection_only_holds_the_actual_in_flight_delta() {
    let mut actor = crate::actors::Actor::new(
        crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(400001)).unwrap(),
        std::time::Instant::now(),
    );
    actor.max_health = 100;
    actor.attributes.insert(0, 70);
    let key = (1, actor.changed);
    actor.apply_spell_health(key, 90, true);
    assert_eq!(actor.attributes[&0], 100);
    assert_eq!(actor.displayed_health(|k| k == key), 70);
    actor.apply_spell_health((2, actor.changed), 30, false);
    assert_eq!(actor.displayed_health(|k| k == key), 40);
    assert_eq!(actor.displayed_health(|_| false), 70);
    actor.reset_spell_changes();
    actor.apply_spell_health(key, 900, false);
    assert_eq!(actor.displayed_health(|_| true), 70);
    actor.reset_spell_changes();
    assert_eq!(actor.displayed_health(|_| true), 0);
}
#[test]
fn hawk_refresh_uses_visible_seller_and_stops_on_close() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let id = 1_000_123;
    let mut scene = Entities::default();
    scene
        .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap())
        .unwrap();
    assert_eq!(scene.due_hawk(now), None);
    scene
        .upsert(NpcInfo {
            siege_hp: None,
            impacts: Default::default(),
            identity: 444,
            x: 201,
            y: 200,
            kind: 14,
            lookface: 406,
            sort: 0,
            name: Some("Actor".into()),
            raw: vec![],
        })
        .unwrap();
    let at = |s| now + Duration::from_secs(s);
    assert_eq!(scene.due_hawk(at(1)), Some(id));
    assert_eq!(scene.due_hawk(at(2)), None);
    assert_eq!(scene.due_hawk(at(4)), Some(id));
    scene.hawk("Actor", "Shop".into());
    assert_eq!(scene.actor(id).unwrap().hawk, "Shop");
    assert_eq!(scene.due_hawk(at(7)), None);
    assert_eq!(scene.due_hawk(at(14)), Some(id));
    scene.remove_npc(444);
    assert!(scene.actor(id).unwrap().hawk.is_empty());
    assert_eq!(scene.due_hawk(at(30)), None);
}
#[test]
fn wire_mat_wins_a_race_in_either_order() {
    let ack = crate::packet::Action {
        identity: 42,
        data: 777,
        x: 301,
        y: 400,
        facing: 6,
        subtype: 111,
        timestamp: 0,
    };
    for first in [true, false] {
        let mut entities = Entities::default();
        if first {
            entities.ensure_booth(ack, "Me".into()).unwrap();
        }
        entities
            .upsert(NpcInfo {
                siege_hp: None,
                impacts: Default::default(),
                identity: 888,
                x: 301,
                y: 400,
                lookface: 406,
                kind: 14,
                sort: 0,
                name: Some("Seller".into()),
                raw: vec![1],
            })
            .unwrap();
        if !first {
            entities.ensure_booth(ack, "Me".into()).unwrap();
        }
        assert!(!entities.visible_booth(777));
        assert!(entities.visible_booth(888));
        entities.prune_out_of_range([282, 400]);
        assert!(!entities.visible_booth(888));
    }
}
#[test]
fn queued_improvement_requires_a_current_type_six_artisan() {
    let mut e = Entities::default();
    e.upsert(crate::packet::NpcInfo::fixture(17, 300, 400, 350, 2))
        .unwrap();
    assert!(!e.near_upgrade_npc(300, 400));
    e.upsert(crate::packet::NpcInfo::fixture(18, 320, 420, 350, 6))
        .unwrap();
    assert!(e.near_upgrade_npc(300, 400));
    assert!(!e.near_upgrade_npc(299, 400));
    e.remove(18);
    assert!(!e.near_upgrade_npc(300, 400));
}
#[test]
fn fading_creature_leaves_at_nineteen_cells_and_needs_a_new_spawn_to_return() {
    let id = 400_001;
    let raw = crate::actors::tests::spawn_packet(id);
    let mut spawn = crate::actors::Spawn::decode(&raw).unwrap();
    spawn.position = [200, 200];
    for outside in [[181, 200], [219, 200], [200, 181], [200, 219]] {
        let mut scene = Entities::default();
        spawn.flags = 0x820;
        scene.spawn(spawn.clone()).unwrap();
        let initial = scene.actor(id).unwrap().fade_started.unwrap();
        scene.spawn(spawn.clone()).unwrap();
        let revision = scene.snapshot(None).unwrap().revision;
        // Both axes may be 18 cells away at once. Crossing either edge evicts.
        scene.prune_out_of_range([218, 182]);
        assert_eq!(scene.actor(id).unwrap().fade_started, Some(initial));
        assert!(scene.snapshot(Some(revision)).is_none());
        scene.prune_out_of_range(outside);
        assert!(scene.snapshot(Some(revision)).unwrap().actors.is_empty());
        scene.prune_out_of_range([200, 200]);
        assert!(scene.actor(id).is_none());
        spawn.flags = 0;
        scene.spawn(spawn.clone()).unwrap();
        assert!(scene.actor(id).unwrap().fade_started.is_none());
    }
}

#[test]
fn native_status_starts_fade_and_fresh_spawn_clears_it() {
    let mut entities = Entities::default();
    let raw = crate::actors::tests::spawn_packet(400001);
    entities
        .spawn(crate::actors::Spawn::decode(&raw).unwrap())
        .unwrap();
    let mut bytes = vec![0; 36];
    bytes[..2].copy_from_slice(&36u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1017u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&400001u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&1u32.to_le_bytes());
    bytes[12..16].copy_from_slice(&26u32.to_le_bytes());
    bytes[16..24].copy_from_slice(&0x820u64.to_le_bytes());
    entities.attributes(&bytes).unwrap();
    let actor = entities.actor(400001).unwrap();
    let end = actor.fade_started.unwrap() + std::time::Duration::from_millis(3750);
    assert_eq!(actor.motion, crate::actors::Motion::Dead);
    assert_eq!(actor.opacity(end), 0.);
    // Presentation expiry never fabricates a server despawn.
    assert_eq!(entities.snapshot(None).unwrap().actors.len(), 1);
    entities
        .spawn(crate::actors::Spawn::decode(&raw).unwrap())
        .unwrap();
    assert_eq!(
        entities.actor(400001).unwrap().motion,
        crate::actors::Motion::Idle
    );
    assert!(entities.actor(400001).unwrap().fade_started.is_none());
    entities.remove(400001);
    assert!(entities.snapshot(None).unwrap().actors.is_empty());
}
#[test]
fn active_swing_tracks_cyclone_without_reopening_a_finished_clip() {
    use std::time::{Duration, Instant};
    let mut world = Entities::default();
    let start = Instant::now() + Duration::from_secs(1);
    let at = |ms| start + Duration::from_millis(ms);
    let clip = Duration::from_millis(600);
    world.attack_window = Some((start, clip));
    world.set_attack_duration(Duration::from_millis(900));
    world.set_local_flags(0x800000);
    assert!(world.attack_active(at(399)));
    assert!(!world.attack_active(at(400)));
    world.set_local_flags(0xa40000);
    assert!(world.attack_active(at(399)));
    world.set_local_flags(0);
    assert!(world.attack_active(at(599)));
    assert!(!world.attack_active(at(600)));

    world.set_local_flags(0x800000);
    let expired = Instant::now() - Duration::from_millis(500);
    world.attack_window = Some((expired, clip));
    world.set_local_flags(0);
    assert!(!world.attack_active(expired + Duration::from_millis(500)));
}

#[test]
fn bow_repeats_animate_each_shot_once_on_ground_and_in_flight() {
    use crate::combat::{Event, Interaction};
    let hero = 1_000_001;
    for flags in [0, 0x0800_0000] {
        let mut scene = Entities::default();
        scene.set_local_identity(hero);
        scene.set_local_flags(flags);
        scene.set_attack_duration(std::time::Duration::from_millis(1023));
        let mut shot =
            Interaction::decode(&crate::combat::attack(hero, 400001, [20, 30]).unwrap()).unwrap();
        shot.kind = 25;
        for _ in 0..2 {
            scene.combat(Event::AttackStarted(shot.clone()));
            let window = scene.attack_window;
            assert!(scene.events.back().unwrap().2.hero_swing(hero).is_some());
            for (i, damage) in [10, 0, 11, 14, 0].into_iter().enumerate() {
                shot.value = damage;
                scene.combat(Event::Interaction(shot.clone()));
                assert_eq!(
                    scene.events.back().unwrap().2.hero_swing(hero).is_some(),
                    i > 0
                );
                assert_eq!(scene.attack_window, window);
            }
        }
        scene.set_local_flags(flags | 0x20);
        scene.combat(Event::Interaction(shot));
        assert!(scene.events.back().unwrap().2.hero_swing(hero).is_none());
    }
}

#[test]
fn melee_result_only_starts_a_swing_after_the_prior_clip_ends() {
    use crate::combat::{Event, Interaction, Swing};
    use std::time::{Duration, Instant};
    let hero = 1_000_001;
    let mut scene = Entities::default();
    scene.set_local_identity(hero);
    let hit = Interaction::decode(&crate::combat::attack(hero, 400001, [20, 30]).unwrap()).unwrap();
    let first = Duration::from_millis(1023);
    let second = Duration::from_millis(990);
    scene.set_attack_durations([first, second, first, first]);
    scene.combat(Event::AttackStarted(hit.clone()));
    let window = scene.attack_window;
    scene.combat(Event::Interaction(hit.clone()));
    assert!(scene.events.back().unwrap().2.hero_swing(hero).is_none());
    scene.local_swing.as_mut().unwrap().0 = Instant::now() - first;
    let mut shot = hit.clone();
    shot.kind = 25;
    scene.combat(Event::Interaction(shot));
    assert!(scene.events.back().unwrap().2.hero_swing(hero).is_none());
    scene.combat(Event::Interaction(hit.clone()));
    let result = scene.events.back().unwrap().2.hero_swing(hero).unwrap();
    assert_eq!(
        (result.swing, result.raw.as_slice()),
        (Swing::Second, hit.raw.as_slice())
    );
    assert_eq!(scene.local_swing.unwrap().2, second);
    assert_eq!(scene.attack_window, window);
    scene.combat(Event::Interaction(hit));
    assert!(scene.events.back().unwrap().2.hero_swing(hero).is_none());
}

#[test]
fn local_and_remote_swing_cycles_count_once_and_reset() {
    use crate::combat::{Event, Interaction, Swing};
    use Swing::{First, Fourth, Second, Third};
    use std::time::Duration;
    let mut scene = Entities::default();
    let (hero, other) = (1_000_001, 1_000_002);
    scene.set_local_identity(hero);
    scene
        .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(other)).unwrap())
        .unwrap();
    let hit =
        |id| Interaction::decode(&crate::combat::attack(id, 400001, [20, 30]).unwrap()).unwrap();
    for expected in [First, Second, Third, Fourth, First, Second] {
        scene.combat(Event::AttackStarted(hit(hero)));
        scene.combat(Event::Interaction(hit(hero)));
        scene.combat(Event::Interaction(hit(other)));
        for (_, _, event) in scene.events.iter().rev().take(3) {
            let (Event::AttackStarted(p) | Event::Interaction(p)) = event else {
                panic!()
            };
            assert_eq!(p.swing, expected);
            assert_eq!(Interaction::decode(&p.raw).unwrap().swing, First);
        }
        assert_eq!(scene.actor(other).unwrap().swing, expected);
    }
    assert_eq!(Second.next(Some(Duration::from_millis(9999))), Third);
    assert_eq!(Second.next(Some(Duration::from_secs(10))), First);
    scene.set_local_flags(0x20);
    scene.set_local_flags(0);
    scene.combat(Event::AttackStarted(hit(hero)));
    assert_eq!(scene.local_swing.unwrap().1, First);
    scene.combat(Event::Interaction(hit(other)));
    assert_eq!(scene.actor(other).unwrap().swing, Third);
    scene.clear();
    assert!(scene.local_swing.is_none());
}

#[test]
fn sent_attack_gates_locomotion_without_inventing_damage() {
    let mut entities = Entities::default();
    entities.set_local_identity(1_000_001);
    entities.set_attack_duration(std::time::Duration::from_millis(600));
    let mut raw = crate::actors::tests::spawn_packet(400001);
    raw[48..50].copy_from_slice(&33u16.to_le_bytes());
    entities
        .spawn(crate::actors::Spawn::decode(&raw).unwrap())
        .unwrap();
    let request = crate::combat::Interaction::decode(
        &crate::combat::attack(1_000_001, 400001, [20, 30]).unwrap(),
    )
    .unwrap();
    let start = std::time::Instant::now();
    entities.combat(crate::combat::Event::AttackStarted(request));
    assert!(entities.attack_active(start + std::time::Duration::from_millis(500)));
    assert!(!entities.attack_active(start + std::time::Duration::from_secs(1)));
    assert_eq!(entities.actor(400001).unwrap().spawn.health, 33);
    assert!(!entities.actor(400001).unwrap().attributes.contains_key(&0));
    entities.clear();
    assert!(!entities.attack_active(start));
}
#[test]
fn busy_creature_fights_preserve_local_results_between_polls() {
    let mut entities = Entities::default();
    entities.set_local_identity(1_000_001);
    let result = |actor, target| {
        crate::combat::Event::Interaction(
            crate::combat::Interaction::decode(
                &crate::combat::attack(actor, target, [20, 30]).unwrap(),
            )
            .unwrap(),
        )
    };
    entities.combat(result(1_000_001, 400001));
    for _ in 0..512 {
        entities.combat(result(400002, 400003));
    }
    let events = entities.snapshot(None).unwrap().events;
    assert_eq!(events.len(), 64);
    assert!(events.iter().any(
        |(_, _, event)| matches!(event,crate::combat::Event::Interaction(p) if p.actor==1_000_001)
    ));
}
#[test]
fn pickup_acknowledgement_animates_picker_without_deleting_actor() {
    let mut entities = Entities::default();
    entities
        .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(400001)).unwrap())
        .unwrap();
    entities.combat(crate::combat::Event::Pickup {
        actor: 400001,
        position: [22, 33],
    });
    let actor = entities.actor(400001).unwrap();
    assert_eq!(actor.position, [22, 33]);
    assert_eq!(actor.from, [22, 33]);
    assert_eq!(actor.motion, crate::actors::Motion::Pickup);
    assert_eq!(entities.snapshot(None).unwrap().actors.len(), 1);
}
#[test]
fn actors_and_events_are_bounded_and_map_clear_discards_both() {
    let mut entities = Entities::default();
    for id in 1..=512 {
        entities
            .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap())
            .unwrap();
    }
    entities
        .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(513)).unwrap())
        .unwrap();
    assert!(entities.actor(513).is_none());
    for _ in 0..80 {
        entities.combat(crate::combat::Event::Interaction(
            crate::combat::Interaction::decode(&crate::combat::attack(1, 2, [200, 200]).unwrap())
                .unwrap(),
        ));
    }
    assert_eq!(entities.snapshot(None).unwrap().events.len(), 64);
    entities.remove(1);
    assert_eq!(entities.snapshot(None).unwrap().actors.len(), 511);
    entities.clear();
    let snapshot = entities.snapshot(None).unwrap();
    assert!(snapshot.actors.is_empty() && snapshot.events.is_empty());
}
#[test]
fn malformed_actor_attribute_batch_does_not_partially_mutate_appearance() {
    let mut entities = Entities::default();
    entities
        .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(1)).unwrap())
        .unwrap();
    let mut bytes = vec![0; 36];
    bytes[..2].copy_from_slice(&36_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1017_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&1_u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&1_u32.to_le_bytes());
    bytes[12..16].copy_from_slice(&12_u32.to_le_bytes());
    bytes[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(entities.attributes(&bytes).is_err());
    let actor = entities.actor(1).unwrap();
    assert_eq!(actor.spawn.lookface, 1003);
    assert!(actor.attributes.is_empty());
    let before = actor.max_health;
    bytes.resize(48, 0);
    bytes[0] = 48;
    bytes[8] = 2;
    bytes[12] = 0;
    bytes[24] = 27;
    bytes[28..36].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(entities.attributes(&bytes).is_err());
    assert_eq!(entities.actor(1).unwrap().max_health, before);
}
fn npc(identity: u32) -> NpcInfo {
    let mut raw = vec![0; 20];
    raw[..2].copy_from_slice(&20_u16.to_le_bytes());
    raw[2..4].copy_from_slice(&2030_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&identity.to_le_bytes());
    NpcInfo::decode(&raw).unwrap()
}
#[test]
fn booth_turn_keeps_remote_sit_and_its_clock() {
    let mut entities = Entities::default();
    let identity = 1_000_123;
    let raw = crate::actors::tests::spawn_packet(identity);
    entities
        .spawn(crate::actors::Spawn::decode(&raw).unwrap())
        .unwrap();
    let face = crate::packet::Action {
        identity,
        x: 301,
        y: 400,
        facing: 6,
        data: 0,
        subtype: 79,
        timestamp: 0,
    };
    entities.action(face);
    entities.action(crate::packet::Action {
        subtype: 81,
        data: 250,
        ..face
    });
    let seller = entities.actor(identity).unwrap();
    assert_eq!(seller.facing, 6);
    let started = seller.changed;
    entities.action(crate::packet::Action { facing: 2, ..face });
    let seller = entities.actor(identity).unwrap();
    assert_eq!(seller.facing, 2);
    assert_eq!(seller.motion, crate::actors::Motion::Social(250));
    assert_eq!(seller.changed, started);
}
#[test]
fn visibility_updates_are_coalesced_bounded_and_removed_by_identity() {
    let mut entities = Entities::default();
    assert!(entities.snapshot(None).unwrap().npcs.is_empty());
    assert!(entities.snapshot(Some(0)).is_none());
    for id in 1..=512 {
        entities.upsert(npc(id)).unwrap();
    }
    let snapshot = entities.snapshot(None).unwrap();
    assert_eq!(snapshot.npcs.len(), 512);
    entities.upsert(npc(1)).unwrap();
    assert!(entities.snapshot(Some(snapshot.revision)).is_none());
    entities.upsert(npc(513)).unwrap();
    assert!(
        entities
            .snapshot(None)
            .unwrap()
            .npcs
            .iter()
            .all(|n| n.identity != 513)
    );
    let mut moved = npc(1);
    moved.x = 123;
    entities.upsert(moved).unwrap();
    assert_eq!(entities.snapshot(None).unwrap().npcs[0].x, 123);
    entities.remove(1);
    entities.upsert(npc(513)).unwrap();
    let snapshot = entities.snapshot(None).unwrap();
    entities.remove(999);
    assert!(entities.snapshot(Some(snapshot.revision)).is_none());
    assert_eq!(snapshot.npcs.first().unwrap().identity, 2);
    assert_eq!(snapshot.npcs.last().unwrap().identity, 513);
}
#[test]
fn out_of_range_culls_actors_and_npcs_at_19_cells_and_keeps_18() {
    let mut entities = Entities::default();
    for (id, pos) in [
        (400_001, [218_u16, 218]),
        (400_002, [219, 200]),
        (400_003, [200, 219]),
    ] {
        let mut raw = crate::actors::tests::spawn_packet(id);
        raw[52..54].copy_from_slice(&pos[0].to_le_bytes());
        raw[54..56].copy_from_slice(&pos[1].to_le_bytes());
        entities
            .spawn(crate::actors::Spawn::decode(&raw).unwrap())
            .unwrap();
    }
    let mut kept_npc = npc(10);
    kept_npc.x = 182;
    kept_npc.y = 200;
    let mut far_npc = npc(11);
    far_npc.x = 181;
    far_npc.y = 200;
    entities.upsert(kept_npc).unwrap();
    entities.upsert(far_npc).unwrap();

    let rev = entities.snapshot(None).unwrap().revision;
    entities.prune_out_of_range([200, 200]);
    let snap = entities.snapshot(Some(rev)).unwrap();
    assert_eq!(
        snap.actors
            .iter()
            .map(|a| a.spawn.identity)
            .collect::<Vec<_>>(),
        vec![400_001]
    );
    assert_eq!(
        snap.npcs.iter().map(|n| n.identity).collect::<Vec<_>>(),
        vec![10]
    );
}
#[test]
fn fresh_monster_spawn_reconciles_walk_and_damage_before_id_reuse() {
    let mut world = Entities::default();
    let id = 400_002u32;
    let mut bytes = crate::actors::tests::spawn_packet(id);
    bytes[48..50].copy_from_slice(&500u16.to_le_bytes());
    let spawn = crate::actors::Spawn::decode(&bytes).unwrap();
    world.spawn(spawn.clone()).unwrap();
    let mut walk = [12, 0, 237, 3, 0, 0, 0, 0, 1, 0, 0, 0];
    walk[4..8].copy_from_slice(&id.to_le_bytes());
    world.walk(&walk).unwrap();
    assert_ne!(world.actor(id).unwrap().position, spawn.position);
    world.spawn(spawn.clone()).unwrap();
    assert_eq!(world.actor(id).unwrap().position, spawn.position);
    world.combat(crate::combat::Event::Spell(crate::combat::SpellEffect {
        source_position: Some([201, 201]),
        actor: 400_003,
        position: spawn.position,
        skill: 1000,
        level: 0,
        targets: vec![(id, 200, 0)],
        raw: vec![],
    }));
    assert_eq!(world.actor(id).unwrap().displayed_health(|_| false), 300);
    world.spawn(spawn).unwrap();
    assert_eq!(world.actor(id).unwrap().displayed_health(|_| true), 500);
    assert_eq!(world.actor(id).unwrap().displayed_health(|_| false), 500);
    bytes[48..50].copy_from_slice(&60u16.to_le_bytes());
    bytes[8..12].copy_from_slice(&1012u32.to_le_bytes());
    world
        .spawn(crate::actors::Spawn::decode(&bytes).unwrap())
        .unwrap();
    assert_eq!(world.actor(id).unwrap().max_health, 60);
}

#[test]
fn spirit_healing_releases_only_the_seated_caster_without_inventing_hp() {
    use crate::actors::{Motion, Spawn, tests::spawn_packet};
    use crate::combat::{Event, SpellEffect};
    let mut world = Entities::default();
    let (caster, other) = (1_000_001, 1_000_002);
    for id in [caster, other] {
        let mut player = Spawn::decode(&spawn_packet(id)).unwrap();
        player.action = 250;
        world.spawn(player).unwrap();
    }
    let heal = |target| {
        Event::Spell(SpellEffect {
            source_position: Some([200, 200]),
            actor: caster,
            position: [200, 200],
            skill: 1190,
            level: 0,
            targets: vec![(target, 500, 0)],
            raw: Vec::new(),
        })
    };
    world.combat(heal(other));
    assert_eq!(world.actor(caster).unwrap().motion, Motion::Social(250));
    assert_eq!(world.actor(other).unwrap().motion, Motion::Social(250));
    world.combat(heal(caster));
    let player = world.actor(caster).unwrap();
    assert_eq!(player.motion, Motion::Idle);
    assert!(!player.attributes.contains_key(&0));
    assert_eq!(player.displayed_health(|_| false), 0);
    assert_eq!(world.actor(other).unwrap().motion, Motion::Social(250));
    world.attack_skills.insert((1000, 0));
    let Event::Spell(mut hit) = heal(other) else {
        unreachable!()
    };
    hit.skill = 1000;
    world.combat(Event::Spell(hit));
    assert_eq!(world.actor(other).unwrap().motion, Motion::Idle);
}

#[test]
fn combat_updates_attacker_facing_and_spell_monster_health() {
    let mut entities = Entities::default();
    entities.set_local_identity(1_000_001);
    entities.set_local_position([100, 100]);
    let mut raw = crate::actors::tests::spawn_packet(400_001);
    raw[48..50].copy_from_slice(&500_u16.to_le_bytes());
    raw[52..54].copy_from_slice(&100_u16.to_le_bytes());
    raw[54..56].copy_from_slice(&103_u16.to_le_bytes());
    raw[58] = 0; // South, opposite to hero at (100, 100) which is North (4)
    entities
        .spawn(crate::actors::Spawn::decode(&raw).unwrap())
        .unwrap();
    let attack = crate::combat::Interaction::decode(
        &crate::combat::attack(400_001, 1_000_001, [100, 100]).unwrap(),
    )
    .unwrap();
    entities.combat(crate::combat::Event::Interaction(attack));
    assert_eq!(entities.actor(400_001).unwrap().facing, 4);

    // Non-heal spell (e.g. Thunder 1000) reduces monster health; SpiritHealing (1190) heals capped at max_health.
    entities.combat(crate::combat::Event::Spell(crate::combat::SpellEffect {
        source_position: Some([100, 100]),
        actor: 1_000_001,
        position: [100, 103],
        skill: 1000,
        level: 0,
        targets: vec![(400_001, 175, 0)],
        raw: Vec::new(),
    }));
    let monster = entities.actor(400_001).unwrap();
    assert_eq!(monster.attributes.get(&0).copied(), Some(325));
    assert_eq!(monster.max_health, 500);

    entities.combat(crate::combat::Event::Spell(crate::combat::SpellEffect {
        source_position: None,
        actor: 400_001,
        position: [100, 103],
        skill: 1190,
        level: 0,
        targets: vec![(400_001, 999, 0)],
        raw: Vec::new(),
    }));
    assert_eq!(
        entities.actor(400_001).unwrap().attributes.get(&0).copied(),
        Some(500)
    );
}
