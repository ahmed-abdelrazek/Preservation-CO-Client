use super::*;
use sandbox_net::actors::Spawn;
use std::time::Duration;

fn actor(id: u32, now: Instant) -> Actor {
    let mut raw = [0; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&id.to_le_bytes());
    Actor::new(Spawn::decode(&raw).unwrap(), now)
}

fn target(id: u32, depth: f32, fallen: bool) -> ActorPick {
    ActorPick {
        id,
        depth,
        fallen,
        bounds: [100., 200., 132., 260.],
    }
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
