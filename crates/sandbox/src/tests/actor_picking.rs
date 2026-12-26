use super::*;
use sandbox_net::actors::Spawn;
use std::time::Duration;

#[test]
fn guard_name_and_bar_match_the_fixed_twin_city_camera() {
    use crate::action::Action;
    // Recording 205800 at the two guard positions beside GhostMaster.
    for (feet, name, bar) in [(416., 314., 327.), (368., 266., 279.)] {
        for action in [Action::Idle, Action::WalkLeft, Action::Attack] {
            assert_eq!(feet - name_offset(1., action), name);
            assert_eq!(feet - role_offset(1., 90) + 1., bar);
        }
    }
    assert_eq!(name_offset(0.6, Action::Idle), 66.);
    assert_eq!(name_offset(1.1, Action::Jump), 155.);
    assert_eq!(name_offset(0.95, Action::Idle), 97.);
}

#[test]
fn death_and_fade_filter_only_the_native_label_ranges() {
    for id in [400_001, 499_999] {
        assert!(!hide_actor_label(id, 0, false));
        assert!(hide_actor_label(id, 0x800, false));
        assert!(!hide_actor_label(id, 0x800, true));
        assert!(hide_actor_label(id, 0x820, true));
    }
    for id in [400_000, 500_000, 999_999, 1_000_000] {
        assert!(!hide_actor_label(id, 0x820, false));
        assert_eq!(hide_actor_label(id, 0x20, true), id < 1_000_000);
    }
}

#[test]
fn invisibility_alpha_follows_status_without_a_timer() {
    assert_eq!(role_alpha(0x0040_0000, false), 0.4);
    assert_eq!(role_alpha(0x0040_0800, false) * 0.5, 0.2);
    assert_eq!(role_alpha(0x800, false), 1.);
    assert_eq!(role_alpha(0x400, true), 0.55);
}

#[test]
fn creature_labels_align_after_scene_zoom_and_display_scaling() {
    let anchor = [683.25, 384.5];
    let origin = [-24.3, 244.65];
    for zoom in [1.0, 1.3, 2.5] {
        for scale in [1.0, 1.25, 2.0] {
            let snapped = snap_label_origin(origin, anchor, zoom, scale);
            for i in 0..2 {
                let project = |v: f32| (anchor[i] + (v - anchor[i]) * zoom) * scale;
                assert!((project(snapped[i]) - project(origin[i]).round()).abs() < 0.001);
            }
        }
    }
}

fn actor(id: u32, now: Instant) -> Actor {
    let mut raw = [0; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&id.to_le_bytes());
    Actor::new(Spawn::decode(&raw).unwrap(), now)
}

fn target(id: u32, depth: f32, fallen: bool) -> ActorPick {
    ActorPick {
        id,
        visible_since: Instant::now(),
        idle: None,
        depth,
        fallen,
        bounds: [100., 200., 132., 260.],
    }
}

#[test]
fn idle_starts_with_the_presented_player_and_resets_after_combat() {
    use crate::action::Action;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let now = Instant::now();
    let id = 1_000_002;
    let mut player = actor(id, now);
    player.spawn.lookface = 11003;
    let model = Character::load_actor(&mut assets, &player.spawn).unwrap();
    // flight54: 21 combat frames and 42 regular frames at 33 ms each.
    assert_eq!(model.duration(Action::CombatIdle).as_millis(), 693);
    assert_eq!(model.duration(Action::Idle).as_millis(), 1386);
    let sample = |previous, who, action, ms| {
        let mut progress = Some(0.75);
        let clock = IdleClock::sample(
            previous,
            who,
            &model,
            action,
            &mut progress,
            now + Duration::from_millis(ms),
        );
        (clock, progress.unwrap())
    };
    let (first, p) = sample(None, id, Action::Idle, 123);
    assert_eq!(p, 0.);
    let (_, p) = sample(first, id, Action::Idle, 123 + 1386 + 693);
    assert!((p - 0.5).abs() < 0.001);
    assert_eq!(sample(first, id + 1, Action::Idle, 800).1, 0.);
    for action in [
        Action::CombatIdle,
        Action::Jump,
        Action::Dead,
        Action::FlyIdle,
    ] {
        let (next, p) = sample(first, id, action, 900);
        assert!(next.is_none());
        assert_eq!(p, 0.75);
        assert_eq!(sample(next, id, Action::Idle, 1800).1, 0.);
    }
}

#[test]
fn presented_actor_does_not_grant_visibility_to_a_reused_id() {
    let picks = [target(15, 2., false), target(19, 1., false)];
    let now = picks[1].visible_since;
    assert!(previous_pick(&picks, &actor(19, now)).is_some());
    assert!(previous_pick(&picks, &actor(18, now)).is_none());
    assert!(previous_pick(&picks, &actor(19, now + Duration::from_secs(1))).is_none());
}

#[test]
fn spell_overlap_respects_target_path_depth_and_pk_exceptions() {
    let now = Instant::now();
    let mut scene = crate::actors::Scene::default();
    let (player, creature) = (1_000_000, 150_001);
    let mut monster = actor(creature, now);
    assert!(monster.spawn.human()); // Native overlap uses ID alone, even for human models.
    monster.spawn.flags = 0x4000;
    scene.replace(vec![actor(player, now), monster]);
    let mut catalog = sandbox_data::magic::Catalog {
        records: Default::default(),
    };
    for (identity, flags, attack) in [(1000u16, 0, 1), (1005, 1, 0), (1100, 0, 0)] {
        let mut raw = vec![0; 1584];
        raw[36] = flags;
        raw[24] = attack;
        catalog.records.insert(
            (identity.into(), 2),
            sandbox_data::magic::Definition {
                identity: identity.into(),
                level: 2,
                name: String::new(),
                raw,
            },
        );
        scene.learned.push(sandbox_net::combat::Skill {
            identity,
            level: 2,
            experience: 0,
            raw: [0; 12],
        });
    }
    scene.magic = Some(std::sync::Arc::new(catalog));
    let pick = |frame: &[ActorPick], skill, mode| {
        pick_displayed(frame, &scene, [110., 230.], Some(skill), mode, now)
    };
    let behind = [target(creature, 5., false), target(player, 7., false)];
    assert_eq!(pick(&behind, 1000, 0), Some(player));
    assert_eq!(pick(&behind, 1000, 1), Some(creature));
    assert_eq!(pick(&behind, 1000, 2), Some(player));
    assert_eq!(pick(&behind, 1000, 3), Some(creature));
    let reverse = [target(player, 7., false), target(creature, 5., false)];
    assert_eq!(pick(&reverse, 1000, 0), Some(creature));
    assert_eq!(pick(&reverse, 1005, 0), Some(player));
    assert_eq!(pick(&reverse, 9999, 0), Some(player));
    let tied = [target(creature, 7., false), target(player, 7., false)];
    assert_eq!(pick(&tied, 1000, 0), Some(creature));
    assert!(matches!(preference(&scene, 1100), Preference::Player));
}

#[test]
fn only_live_creatures_can_cast_a_shadow_before_their_first_mesh() {
    let now = Instant::now();
    let mut guard = actor(400001, now);
    guard.spawn.lookface = 900;
    assert!(shadow_while_loading(&guard));
    assert_eq!(simple_shadow(&guard, now, true), 0.);
    guard.status_flags(0x20, now);
    assert!(!shadow_while_loading(&guard));
    for id in [100001, 4_983_956] {
        let mut player = actor(id, now);
        for look in [11003, 980_011_003, 2_670_011_003] {
            player.spawn.lookface = look;
            assert!(!shadow_while_loading(&player));
        }
    }
}

#[test]
fn simple_shadow_uses_the_status_clock_and_resets_on_revive() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut a = actor(400001, start);
    a.status_flags(0x20, start);
    assert_eq!(simple_shadow(&a, at(6000), false), 178. / 255.);
    a.status_flags(0x820, at(6000));
    a.status_flags(0x820, at(7000));
    assert_eq!(simple_shadow(&a, at(7000), false), 143. / 255.);
    assert_eq!(a.opacity(at(9750)), 0.);
    assert_eq!(simple_shadow(&a, at(9750), false), 47. / 255.);
    assert_eq!(simple_shadow(&a, at(9750), true), 0.);
    assert_eq!(simple_shadow(&a, at(11079), false), 1. / 255.);
    assert_eq!(simple_shadow(&a, at(11080), false), 0.);
    assert_eq!(simple_shadow(&a, at(60000), false), 0.);
    a.status_flags(0, at(60001));
    assert_eq!(simple_shadow(&a, at(60001), false), 178. / 255.);
    a.spawn.lookface = 980_001_003;
    assert_eq!(simple_shadow(&a, at(60001), false), 0.);
}

#[test]
fn picks_use_displayed_positions_and_depth_but_recheck_presence_and_fade() {
    let now = Instant::now();
    let mut scene = crate::actors::Scene::default();
    let (front, back) = (400001, 400002);
    let mut moving = actor(front, now);
    moving.position = [1, 1];
    moving.motion = Motion::Jump;
    let mut other = actor(back, now);
    other.position = [80, 80];
    scene.replace(vec![moving, other]);
    let picks = [target(front, 120., false), target(back, 90., false)];
    let point = [116., 220.];
    assert_eq!(
        pick_displayed(&picks, &scene, point, None, 0, now),
        Some(front)
    );
    assert_eq!(
        pick_displayed(&picks, &scene, [133., 220.], None, 0, now),
        None
    );
    scene.records.get_mut(&front).unwrap().fade_started = Some(now);
    let later = now + Duration::from_millis(3750);
    assert!(simple_shadow(&scene.records[&front], later, false) > 0.);
    assert_eq!(
        pick_displayed(&picks, &scene, point, Some(1000), 0, later),
        Some(back)
    );
    scene.records.remove(&back);
    assert_eq!(pick_displayed(&picks, &scene, point, None, 0, later), None);
}

#[test]
fn revival_requires_a_fallen_player_in_both_the_frame_and_current_state() {
    let now = Instant::now();
    let mut scene = crate::actors::Scene::default();
    let (player, monster) = (1_000_042, 400001);
    let mut ghost = actor(player, now);
    ghost.spawn.lookface = 980_001_003;
    let mut dead = actor(monster, now);
    dead.motion = Motion::Dead;
    scene.replace(vec![ghost, dead]);
    let point = [110., 230.];
    let live_frame = [target(player, 10., false)];
    let fallen_frame = [target(player, 10., true), target(monster, 11., true)];
    let pick = |frame: &[ActorPick], actors: &crate::actors::Scene, skill| {
        pick_displayed(frame, actors, point, Some(skill), 0, now)
    };
    assert_eq!(pick(&live_frame, &scene, 1000), None);
    assert_eq!(pick(&fallen_frame, &scene, 1000), None);
    for skill in [1050, 1100] {
        assert_eq!(pick(&live_frame, &scene, skill), None);
        assert_eq!(pick(&fallen_frame, &scene, skill), Some(player));
    }
    scene.records.get_mut(&player).unwrap().spawn.lookface = 1003;
    assert_eq!(pick(&fallen_frame, &scene, 1050), None);
    assert_eq!(pick(&fallen_frame, &scene, 1000), None);
    assert_eq!(pick(&live_frame, &scene, 1000), Some(player));
}
