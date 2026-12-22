use super::*;
#[path = "jump_walls.rs"]
mod jump_walls;

#[test]
fn training_ground_accepts_the_server_entry_and_nearby_stakes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/GameMap.dat").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = Map::load(&mut assets, 1039).unwrap();
    assert_eq!((map.data.width, map.data.height), (560, 560));
    let steps = [std::time::Duration::from_millis(300); 4];
    let spawn = [544, 475];
    let player = Player::new(&map, Some(spawn), steps).unwrap();
    assert_eq!(player.cell(), spawn);
    for (x, y) in [(532, 462), (514, 460)] {
        assert!(map.data.cell(x, y).is_some());
    }
    assert!(Player::new(&map, Some([560, 475]), steps).is_err());
}

fn flat_map(side: u32) -> Map {
    use sandbox_data::{
        VirtualPath,
        map::{DMap, MapCell},
    };
    Map {
        base_elevations: Vec::new(),
        gates: Default::default(),
        id: 1002,
        extent: [128., 128.],
        sprites: Vec::new(),
        sprite_grid: crate::map::SpriteGrid::build(&[]),
        parallax_layers: Vec::new(),
        data: DMap {
            header: [0; 2],
            puzzle_path: VirtualPath::try_from("synthetic.pul").unwrap(),
            width: side,
            height: side,
            cells: vec![
                MapCell {
                    access: 0,
                    surface: 0,
                    elevation: 0
                };
                (side * side) as usize
            ],
            row_checksums: Vec::new(),
            portals: Vec::new(),
            scene_objects: Vec::new(),
            terrain_objects: Vec::new(),
            effect_objects: Vec::new(),
            sound_objects: Vec::new(),
            transformed_effect_objects: Vec::new(),
            additional_layer_prefix: None,
            additional_puzzle_layers: Vec::new(),
            trailing_bytes: Vec::new(),
        },
    }
}

#[test]
fn destination_snapshot_before_map_install_keeps_the_old_pose_but_bad_same_map_coordinates_fail() {
    let map = flat_map(2);
    let mut player = straight_route(false);
    let mut network = sandbox_net::movement::Movement::default();
    network.activate(
        42,
        sandbox_net::packet::WorldLocation {
            map: 1036,
            x: 193,
            y: 195,
            facing: 0,
        },
    );
    let now = std::time::Instant::now();
    assert!(
        player
            .present_network(&map, network.snapshot.unwrap(), now)
            .is_ok()
    );
    assert_eq!(player.position, [0., 0.]);
    network.transfer(sandbox_net::packet::WorldLocation {
        map: 1002,
        x: 9,
        y: 9,
        facing: 0,
    });
    assert!(
        player
            .present_network(&map, network.snapshot.unwrap(), now)
            .is_err()
    );
    network.transfer(sandbox_net::packet::WorldLocation {
        map: 1002,
        x: 1,
        y: 1,
        facing: 0,
    });
    assert!(
        player
            .present_network(&map, network.snapshot.unwrap(), now)
            .is_ok()
    );
    assert_eq!(player.position, [1., 1.]);
}
#[test]
fn buffered_pose_crosses_jittered_step_boundaries_at_constant_speed_and_snaps_corrections() {
    let map = flat_map(128);
    use sandbox_net::{
        movement::{Movement, Plan},
        packet::{Action as NetAction, WorldLocation},
    };
    let start = std::time::Instant::now();
    let mut network = Movement::default();
    network.activate(
        42,
        WorldLocation {
            map: 1002,
            x: 100,
            y: 100,
            facing: 3,
        },
    );
    network
        .plan(Plan::Route {
            epoch: 0,
            from: [100, 100],
            cells: vec![[101, 100], [102, 100], [103, 100]],
            running: true,
            durations: [Duration::from_millis(200).into(); 4],
        })
        .unwrap();
    let mut player = straight_route(true);
    for ms in 0..=620 {
        let now = start + Duration::from_millis(ms);
        if [0, 207, 416, 616].contains(&ms) {
            network.advance(now, 0).unwrap();
        }
        player.sample_network(
            &map,
            network.snapshot.unwrap(),
            now.checked_sub(Duration::from_millis(20)).unwrap(),
        );
        let expected = 100.0 + ms.saturating_sub(20).min(600) as f32 / 200.0;
        let facing = if ms < 20 { 3. } else { 6. };
        assert_eq!(player.facing, -(facing + 1.) * std::f32::consts::FRAC_PI_4);
        assert!(
            (player.position[0] - expected).abs() < 0.0001,
            "ms {ms}: {:?} expected {expected}",
            player.position
        );
    }
    assert_eq!(player.action, Action::Idle);
    network
        .receive(
            NetAction {
                timestamp: 0,
                identity: 42,
                data: 0,
                x: 90,
                y: 91,
                facing: 6,
                subtype: 108,
            },
            0,
        )
        .unwrap();
    player.sample_network(
        &map,
        network.snapshot.unwrap(),
        start + Duration::from_millis(601),
    );
    assert_eq!(player.position, [90.0, 91.0]);
    assert!(network.snapshot.unwrap().previous_step.is_none());
}
#[test]
fn online_pose_samples_real_time_without_redraw_dependent_advancement() {
    let map = flat_map(128);
    use sandbox_net::{
        movement::{Kind, Snapshot, Step},
        packet::WorldLocation,
    };
    let start = std::time::Instant::now();
    let mut snapshot = Snapshot {
        identity: 42,
        location: WorldLocation {
            map: 1002,
            x: 101,
            y: 100,
            facing: 6,
        },
        epoch: 0,
        sent: 1,
        confirmed: Some([100, 100]),
        social: None,
        social_echo: None,
        previous_step: None,
        step: Some(Step {
            from: [100, 100],
            from_facing: 3,
            to: [101, 100],
            kind: Kind::Walk {
                running: true,
                right_foot: false,
            },
            started: start,
            duration: Duration::from_millis(200),
            sequence: 1,
        }),
    };
    for fps in [30, 60, 144, 240] {
        let mut player = straight_route(true);
        for frame in 0..fps {
            player.sample_network(
                &map,
                snapshot,
                start + Duration::from_secs_f64(f64::from(frame) / f64::from(fps)),
            );
        }
        player.sample_network(&map, snapshot, start + Duration::from_millis(100));
        assert_eq!(player.position, [100.5, 100.0]);
        assert_eq!(player.action, Action::RunLeft);
        assert!(player.route.is_empty());
        assert_eq!(player.progress(), Some(0.5));
        player.sample_network(&map, snapshot, start + Duration::from_millis(205));
        assert_eq!(player.action, Action::RunLeft);
        assert_eq!(player.progress(), Some(1.0));
        let mut stopped = snapshot;
        stopped.step = None;
        player.sample_network(&map, stopped, start + Duration::from_millis(206));
        assert_eq!(player.action, Action::Idle);
    }
    let mut player = straight_route(true);
    snapshot.location.x = 104;
    snapshot.step = Some(Step {
        from: [100, 100],
        from_facing: 3,
        to: [104, 100],
        kind: Kind::Jump,
        started: start,
        duration: Duration::from_millis(600),
        sequence: 2,
    });
    player
        .present_network(&map, snapshot, start + Duration::from_millis(19))
        .unwrap();
    assert_eq!(player.action, Action::Idle);
    assert_eq!(player.facing, -std::f32::consts::PI);
    player
        .present_network(&map, snapshot, start + Duration::from_millis(20))
        .unwrap();
    assert_eq!(player.action, Action::Jump);
    assert_eq!(player.facing, 2_f32.atan2(1.));
    player.sample_network(&map, snapshot, start + Duration::from_millis(300));
    assert_eq!(player.position, [102.0, 100.0]);
    assert!((player.height - 67. * std::f32::consts::SQRT_2).abs() < 0.01);
    assert_eq!(player.action, Action::Jump);
    player.sample_network(&map, snapshot, start + Duration::from_millis(600));
    assert_eq!(player.position, [104.0, 100.0]);
    assert_eq!(player.action, Action::Jump);
    assert_eq!(player.facing, 2_f32.atan2(1.));
    assert_eq!(player.height, 0.0);
    snapshot.step = None;
    player.sample_network(&map, snapshot, start + Duration::from_millis(601));
    assert_eq!(player.action, Action::Idle);
    assert_eq!(player.facing, -7. * std::f32::consts::FRAC_PI_4);
    snapshot.location.x = 90;
    snapshot.epoch = 1;
    player.sample_network(&map, snapshot, start + Duration::from_millis(610));
    assert_eq!(player.position, [90.0, 100.0]);
    assert!(!player.moving());
}
fn straight_route(running: bool) -> Player {
    Player {
        position: [0.0, 0.0],
        facing: 0.0,
        running,
        height: 0.0,
        action: Action::Idle,
        action_instance: 0,
        right_foot: false,
        step_durations: [
            Duration::from_millis(525),
            Duration::from_millis(525),
            Duration::from_millis(200),
            Duration::from_millis(200),
        ],
        route: (1..=100).map(|x| [x, 0]).collect(),
        segment: None,
        social: None,
        pending_social: None,
    }
}
#[test]
fn equal_elapsed_time_moves_the_same_distance_at_different_frame_rates() {
    let map = flat_map(1);
    for running in [false, true] {
        for fps in [30, 60, 144, 240] {
            let mut player = straight_route(running);
            for _ in 0..fps * 4 {
                player.tick(&map, 1.0 / fps as f32);
            }
            let expected = if running { 20.0 } else { 4.0 / 0.525 };
            assert!(
                (player.position[0] - expected).abs() < 0.001,
                "running={running}, fps={fps}, x={}",
                player.position[0]
            );
        }
    }
}
#[test]
fn stalled_frames_and_invalid_time_do_not_distort_movement() {
    let map = flat_map(1);
    let mut player = straight_route(true);
    player.tick(&map, 0.25);
    assert!((player.position[0] - 1.25).abs() < 0.0001);
    for dt in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
        player.tick(&map, dt);
    }
    assert!((player.position[0] - 1.25).abs() < 0.0001);
}
#[test]
fn paired_foot_actions_use_their_own_authored_durations() {
    let map = flat_map(1);
    let mut player = straight_route(true);
    player.step_durations[2] = Duration::from_millis(150);
    player.step_durations[3] = Duration::from_millis(250);
    player.tick(&map, 0.15);
    assert!((player.position[0] - 1.0).abs() < 0.0001);
    assert_eq!(player.action, Action::RunRight);
    player.tick(&map, 0.25);
    assert!((player.position[0] - 2.0).abs() < 0.0001);
    assert_eq!(player.action, Action::RunLeft);
    assert_eq!(player.action_instance, 3);
}
#[test]
fn mixed_actions_and_held_restarts_are_independent_of_render_batches() {
    let map = flat_map(1);
    use crate::simulation_clock::{STEP, SimulationClock};
    let mut reference = None;
    for fps in [5u64, 30, 60, 144, 240] {
        let mut player = straight_route(false);
        player.route.clear();
        let mut clock = SimulationClock::default();
        let mut previous = Duration::ZERO;
        let mut ticks = 0;
        let mut events = Vec::new();
        let mut last_action = (player.action, player.action_instance);
        for frame in 1..=fps * 6 {
            let now = Duration::from_nanos(frame * 1_000_000_000 / fps);
            for _ in 0..clock.advance(now - previous) {
                player.running = (100..200).contains(&ticks);
                if !player.moving() {
                    if !(200..450).contains(&ticks) {
                        if ticks >= 450 {
                            player.face([player.cell()[0], 1]);
                        }
                        player.route.push_back([player.cell()[0] + 1, 0]);
                    } else if ticks < 400 {
                        player.action = Action::Jump;
                        player.action_instance += 1;
                        player.segment = Some(Segment {
                            start: player.position,
                            target: [player.position[0] + 4.0, 0.0],
                            elapsed: Duration::ZERO,
                            duration: Duration::from_millis(500),
                            arc: Some(JumpArc::flat(
                                player.position,
                                [player.position[0] + 4., 0.],
                            )),
                        });
                    }
                }
                player.tick(&map, STEP.as_secs_f32());
                let action = (player.action, player.action_instance);
                if action != last_action {
                    events.push((
                        ticks,
                        action,
                        player.position[0].to_bits(),
                        player.height.to_bits(),
                    ));
                    last_action = action;
                }
                ticks += 1;
            }
            previous = now;
        }
        assert_eq!(ticks, 600);
        assert!(events.iter().any(|e| e.1.0 == Action::WalkLeft));
        assert!(events.iter().any(|e| e.1.0 == Action::RunLeft));
        assert!(events.iter().any(|e| e.1.0 == Action::Jump));
        assert!(events.iter().any(|e| e.1.0 == Action::Idle));
        let result = (
            events,
            player.position[0].to_bits(),
            player.facing.to_bits(),
        );
        if let Some(reference) = &reference {
            assert_eq!(&result, reference, "fps={fps}");
        } else {
            reference = Some(result);
        }
    }
}
#[test]
fn presentation_interpolates_position_without_blending_different_actions() {
    let map = flat_map(1);
    let mut player = straight_route(false);
    player.tick(&map, 0.01);
    let before = player.pose();
    player.tick(&map, 0.01);
    let after = player.pose();
    let middle = Pose::interpolate(before, after, 0.5);
    assert!((middle.position[0] - (before.position[0] + after.position[0]) * 0.5).abs() < 0.00001);
    assert!(middle.progress.unwrap() > before.progress.unwrap());
    let next = Pose {
        progress: Some(0.0),
        instance: after.instance + 1,
        action: Action::Jump,
        ..after
    };
    assert_eq!(Pose::interpolate(after, next, 0.5).progress, Some(0.0));
    assert_eq!(Pose::interpolate(after, next, 0.5).action, Action::Jump);
}
#[test]
fn routes_around_wall() {
    let open =
        |p: [i32; 2]| p[0] >= 0 && p[1] >= 0 && p[0] < 6 && p[1] < 6 && !(p[0] == 2 && p[1] < 4);
    let path = route([0, 0], [4, 0], open).unwrap();
    assert!(path.iter().all(|p| open(*p)));
    assert!(path.iter().any(|p| p[1] >= 4));
}
#[test]
fn rejects_corner_cut_and_blocked_target() {
    assert!(route([0, 0], [1, 1], |p| p == [0, 0] || p == [1, 1]).is_none());
    assert!(route([0, 0], [2, 2], |p| p == [0, 0]).is_none());
}
