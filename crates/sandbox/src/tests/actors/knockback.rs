use super::*;
#[test]
fn pheasant_knockback_matches_recorded_landings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    // Use the same composed scenery layers as online collision checks.
    let map = crate::map::Map::load(&mut assets, 1038).unwrap().data;
    let open = |[x, y]: [i32; 2]| map.cell(x as u32, y as u32).is_some_and(|c| c.access != 1);
    let blocked = plan_flight(3, 1, 6, [45, 64], &open).unwrap();
    assert_eq!(blocked.to, [43, 64]);
    assert_eq!(blocked.air, Action::FlightAir(Flight::Short));
    let delays =
        sandbox_data::action_delay::Table::parse(&assets.read("ini/ActionDelay.ini").unwrap())
            .unwrap();
    let hero = 1_000_001;
    let victim = 415_152;
    let mut scene = Scene {
        local_identity: hero,
        hero_attacker: Attacker {
            lookface: 11003,
            ..Default::default()
        },
        action_delay: Some(delays.into()),
        ..Default::default()
    };
    let spawn = sandbox_net::actors::Spawn {
        identity: victim,
        lookface: 104,
        flags: 0x20,
        guild: 0,
        rank: 0,
        equipment: [0; 5],
        colors: [0; 3],
        position: [74, 70],
        hair: 0,
        facing: 6,
        action: 100,
        health: 0,
        level: 1,
        names: vec!["Pheasant".into()],
        raw: Vec::new(),
    };
    let model = Character::load_actor(&mut assets, &spawn).unwrap();
    assert_eq!(model.maximum_health, 33);
    let now = Instant::now();
    let mut actor = Actor::new(spawn, now);
    let name = key(&actor);
    scene.appearance_keys.insert(victim, name.clone());
    scene.models.insert(name, model);

    // Sequence 3 is flight54: the map leaves all six cells open, but the NPC
    // TheBeasts at (81,81) closes the sixth, so the original rests one short.
    // Captures 5 and 7 have the same severity. Facing selects the
    // diagonal, and the wall cuts the forward flight short at (43,62).
    assert!(!open([42, 61]));
    assert!(open([80, 82]));
    let beasts = npc(81, 81, 2, 8150);
    assert!(crate::npc::closes_cell(&beasts, [80, 82]));
    for (sequence, attacker, origin, facing, damage, flight, landing) in [
        (1, [75., 70.], [74, 70], 6, 80, Flight::Back, [68., 70.]),
        (3, [73., 75.], [74, 76], 3, 80, Flight::Back, [79., 81.]),
        (5, [75., 70.], [74, 70], 7, 19_800, Flight::Back, [66., 62.]),
        (
            7,
            [46., 64.],
            [45, 64],
            3,
            19_800,
            Flight::Forward,
            [43., 62.],
        ),
    ] {
        actor.position = origin;
        actor.facing = facing;
        scene.records.insert(victim, actor.clone());
        scene
            .events
            .push(event_at(sequence, interaction(hero, victim, 2, damage)));
        scene
            .events
            .push(event_at(sequence + 1, interaction(hero, victim, 14, 0)));
        scene.intake_deaths(attacker, 0, &|tile| {
            open(tile) && !crate::npc::closes_cell(&beasts, tile)
        });
        let fall = scene.death_actions(victim);
        assert_eq!(fall.delay, 0.3);
        let actor = &scene.records[&victim];
        let model = scene.model(actor).unwrap();
        let sample = |ms| {
            pose(
                actor,
                model,
                now + std::time::Duration::from_millis(ms),
                fall,
            )
        };
        assert_eq!(sample(299).position, origin.map(f32::from));
        // The flight clip lasts 41 frames at 33 ms after DieDelay.
        // Signed pixel displacements at 2, 15, 40, 61 and 90 percent.
        // Negative offsets use the native double truncation, not round().
        let offsets = match sequence {
            1 => [[-3, -1], [-28, -13], [-76, -37], [-116, -58], [-172, -85]],
            3 => [[0, 3], [0, 24], [0, 64], [0, 98], [0, 144]],
            5 => [[0, -4], [0, -37], [0, -101], [0, -155], [0, -229]],
            7 => [[0, 0], [0, -9], [0, -25], [0, -38], [0, -57]],
            _ => unreachable!(),
        };
        for (ms, expected) in [570, 612, 774, 977, 1248].into_iter().zip(offsets) {
            let [x, y] = sample(ms).position;
            let dx = x - f32::from(origin[0]);
            let dy = y - f32::from(origin[1]);
            assert_eq!(
                [(dx - dy) * 32., (dx + dy) * 16.],
                expected.map(|p| p as f32),
                "sequence {sequence} at {ms}ms"
            );
        }
        assert_eq!(sample(1652).action, Action::FlightAir(flight));
        if sequence == 3 {
            // Compare the left wing relative to the shadow. See the flight54
            // measurements.
            for (frame, left, height) in [
                (27, -41., 4.5),
                (28, -41., 18.6),
                (32, -56., 0.9),
                (33, -55., 14.5),
                (35, -52., 19.6),
                (41, -53., 19.9),
            ] {
                let pose = sample(300 + frame * 33);
                let vertices =
                    model.vertices(&model.parts[0], 0., pose.action, pose.facing, pose.progress);
                let x = vertices
                    .iter()
                    .map(|(p, _)| p[0])
                    .fold(f32::INFINITY, f32::min);
                let wing = vertices.iter().filter(|(p, _)| p[0] < x + 6.);
                let count = wing.clone().count();
                assert!(count > 0);
                let y = wing.map(|(p, _)| p[1]).sum::<f32>() / count as f32;
                // The textured edge falls inside the projected mesh.
                assert!((x - left).abs() <= 3., "frame {frame} wing x={x}");
                assert!((y - height).abs() <= 5., "frame {frame} wing y={y}");
            }
        }
        for ms in [1654, 5000] {
            let corpse = sample(ms);
            assert_eq!(corpse.action, Action::FlightLanded(flight));
            assert_eq!(corpse.position, landing);
        }
        assert_eq!(actor.position, origin);
    }
}

fn npc(x: u16, y: u16, kind: u16, lookface: u16) -> sandbox_net::packet::NpcInfo {
    let mut raw = vec![0; 20];
    raw[..4].copy_from_slice(&[20, 0, 0xee, 7]);
    raw[4..8].copy_from_slice(&819u32.to_le_bytes());
    raw[8..10].copy_from_slice(&x.to_le_bytes());
    raw[10..12].copy_from_slice(&y.to_le_bytes());
    raw[12..14].copy_from_slice(&lookface.to_le_bytes());
    raw[14..16].copy_from_slice(&kind.to_le_bytes());
    sandbox_net::packet::NpcInfo::decode(&raw).unwrap()
}

#[test]
fn npcs_close_the_cells_the_original_marks() {
    let closed = |kind, lookface| {
        let n = npc(10, 10, kind, lookface);
        let mut cells = Vec::new();
        for y in 8..=12 {
            for x in 8..=12 {
                if crate::npc::closes_cell(&n, [x, y]) {
                    cells.push([x - 10, y - 10]);
                }
            }
        }
        cells
    };
    for kind in [1, 2, 7, 10, 29] {
        assert_eq!(closed(kind, 0).len(), 9, "{kind}");
    }
    for kind in [9, 15, 16, 21, 23] {
        assert_eq!(closed(kind, 0), [[0, 0]], "{kind}");
    }
    // Booths turn with their facing, the last digit of the lookface.
    assert_eq!(closed(14, 4060), [[-1, 0], [0, 0], [1, 0]]);
    assert_eq!(closed(14, 4066), [[0, -1], [0, 0], [0, 1]]);
    for odd in [4061, 4067] {
        assert_eq!(closed(14, odd), [[0, -1], [-1, 0], [0, 0], [1, 0], [0, 1]]);
    }
    // Gates and other types leave the map alone.
    for kind in [0, 8, 11, 17, 25, 26] {
        assert!(closed(kind, 0).is_empty(), "{kind}");
    }
}

#[test]
fn severity_follows_the_native_thresholds_and_exclusions() {
    let t = |damage, life, roll| death_type(450_000, damage, life, false, 0, roll);
    assert_eq!(t(0, 100, 0), 1);
    assert_eq!(t(29, 100, 0), 1);
    // 30..70 percent: a 30% chance of 2.
    assert_eq!((t(30, 100, 29), t(30, 100, 30)), (2, 1));
    assert_eq!((t(69, 100, 0), t(69, 100, 99)), (2, 1));
    // 70..100 percent: a 50% chance of 2.
    assert_eq!((t(70, 100, 49), t(70, 100, 50)), (2, 1));
    assert_eq!((t(99, 100, 0), t(99, 100, 99)), (2, 1));
    // 100..200 -> 2, 200..400 -> 3, 400+ -> 4, whatever the roll.
    assert_eq!((t(100, 100, 99), t(199, 100, 99)), (2, 2));
    assert_eq!((t(200, 100, 0), t(399, 100, 0)), (3, 3));
    assert_eq!((t(400, 100, 0), t(10_000, 100, 0)), (4, 4));
    // Percent uses integer division by the maximum life.
    assert_eq!((t(1, 3, 29), t(1, 3, 99)), (2, 1));
    // A value word of 2 forces 2; flagged or non-creature victims stay plain.
    assert_eq!(death_type(450_000, 0, 100, false, 2, 0), 2);
    assert_eq!(death_type(450_000, 500, 100, true, 0, 0), 1);
    assert_eq!(death_type(450_000, 500, 100, true, 2, 0), 1);
    for victim in [400_000, 500_000, 600_000, 1_000_050] {
        assert_eq!(death_type(victim, 500, 100, false, 2, 0), 1, "{victim}");
    }
    // A zero maximum divides by one, like the native guard.
    assert_eq!(death_type(450_000, 1, 0, false, 0, 0), 2);
    assert_eq!(death_type(450_000, 4, 0, false, 0, 0), 4);
}
#[test]
fn flights_travel_along_the_native_heading_and_stop_before_walls() {
    let open = |_: [i32; 2]| true;
    // Direction 1 (attacker in front) throws the body backwards: facing 0 -> heading 4.
    let p = plan_flight(4, 1, 0, [20, 20], &open).unwrap();
    assert_eq!(p.air, Action::FlightAir(Flight::Back));
    assert_eq!(p.landed, Action::FlightLanded(Flight::Back));
    assert_eq!((p.from, p.to), ([20, 20], [20, 12]));
    // Direction 2 flies along the facing, 3 and 4 sideways.
    assert_eq!(
        plan_flight(2, 2, 6, [20, 20], &open).unwrap().to,
        [24, 20],
        "facing 6 steps +x for four cells"
    );
    assert_eq!(
        plan_flight(2, 3, 0, [20, 20], &open).unwrap().air,
        Action::FlightAir(Flight::Left)
    );
    assert_eq!(
        plan_flight(3, 4, 0, [20, 20], &open).unwrap().air,
        Action::FlightAir(Flight::Right)
    );
    // The kind chooses 4/6/8 cells: kind 3 along facing 6.
    assert_eq!(plan_flight(3, 2, 6, [20, 20], &open).unwrap().to, [26, 20]);
    // A wall at the third cell leaves two cells, and a back-thrown body stopped
    // within half its range (counter <= 4) uses the short clip (370).
    let third = |p: [i32; 2]| p[1] != 17;
    let short = plan_flight(4, 1, 0, [20, 20], &third).unwrap();
    assert_eq!(short.to, [20, 18]);
    assert_eq!(short.air, Action::FlightAir(Flight::Short));
    assert_eq!(short.landed, Action::FlightLanded(Flight::Short));
    // A wall at the sixth cell is beyond half the range: the normal clip, five cells.
    let sixth = |p: [i32; 2]| p[1] != 14;
    let far = plan_flight(4, 1, 0, [20, 20], &sixth).unwrap();
    assert_eq!(far.to, [20, 15]);
    assert_eq!(far.air, Action::FlightAir(Flight::Back));
    // A wall at once leaves the body in place with the short clip.
    let adjacent = |p: [i32; 2]| p[1] != 19;
    let none = plan_flight(4, 1, 0, [20, 20], &adjacent).unwrap();
    assert_eq!(
        (none.to, none.air),
        ([20, 20], Action::FlightAir(Flight::Short))
    );
    // Only the back-thrown clip shortens; sideways and forward keep theirs.
    let side = plan_flight(4, 4, 0, [20, 20], &|p| p[0] != 15).unwrap();
    assert_eq!(side.air, Action::FlightAir(Flight::Right));
    // Ordinary severity and an unknown fall direction have no flight.
    assert!(plan_flight(1, 1, 0, [20, 20], &open).is_none());
    assert!(plan_flight(2, 0, 0, [20, 20], &open).is_none());
    // Map edges stop the body; a path that would leave the coordinate range is dropped.
    let inside = |p: [i32; 2]| p[0] >= 0 && p[1] >= 0;
    assert_eq!(plan_flight(4, 2, 4, [2, 2], &inside).unwrap().to, [2, 0]);
    assert!(plan_flight(4, 2, 4, [2, 2], &open).is_none());
}
#[test]
fn a_thrown_body_slides_over_the_flight_clip_and_then_stays() {
    let plan = FlightPlan {
        air: Action::FlightAir(Flight::Back),
        landed: Action::FlightLanded(Flight::Back),
        from: [20, 20],
        to: [20, 12],
    };
    let mut scene = Scene::default();
    scene.deaths.insert(
        7,
        Death {
            facing: None,
            direction: 1,
            flight: Some(plan),
            delay_ms: 200,
        },
    );
    let fall = scene.death_actions(7);
    assert_eq!(fall.air, plan.air);
    assert_eq!(fall.landed, plan.landed);
    assert_eq!(fall.travel, Some(([20., 20.], [20., 12.])));
    // Without a plan nothing travels.
    scene.deaths.insert(
        8,
        Death {
            facing: None,
            direction: 3,
            flight: None,
            delay_ms: 200,
        },
    );
    assert_eq!(scene.death_actions(8).travel, None);
}
fn hit_event(sequence: u64, target: u32, value: u32) -> (u64, Instant, sandbox_net::combat::Event) {
    (
        sequence,
        Instant::now(),
        sandbox_net::combat::Event::Interaction(sandbox_net::combat::Interaction {
            swing: Default::default(),
            server_swing: false,
            timestamp: 0,
            actor: 9,
            target,
            position: [0, 0],
            kind: 2,
            value,
            extra: 0,
            raw: Vec::new(),
        }),
    )
}
#[test]
fn damage_interrupts_bless_without_spending_lucky_time_or_clearing_other_effects() {
    let mut scene = Scene {
        status_catalog: Some(std::sync::Arc::new(
            sandbox_data::status_effect::Catalog::parse(
                b"40000000 LuckDiffuse NULL\n80000000 LuckAbsorb NULL\n",
            )
            .unwrap(),
        )),
        ..Default::default()
    };
    scene.sync_status(42, 0xc000_0000);
    scene.events.push(hit_event(1, 42, 0));
    scene.events.push(hit_event(2, 43, 1));
    scene.intake_with(|_| Action::Idle);
    assert_eq!(scene.visuals().len(), 2);
    scene.events.push(hit_event(3, 42, 1));
    scene.intake_with(|_| Action::Idle);
    scene.sync_status(42, 0xc000_0000);
    assert_eq!(scene.local_flags, 0xc000_0000);
    assert_eq!(scene.visuals().len(), 1);
    assert_eq!(scene.visuals()[0].name, "LuckAbsorb");
    scene.sync_status(42, 0);
    scene.sync_status(42, 0x4000_0000);
    assert_eq!(scene.visuals()[0].name, "LuckDiffuse");
}
#[test]
fn a_hit_received_mid_step_is_dropped_for_good() {
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    // Received while the hero is stepping: never shown, even once the step ends.
    scene.events.push(hit_event(1, 42, 10));
    scene.intake_with(|_| Action::RunRight);
    assert!(scene.suppressed.contains(&1));
    scene.intake_with(|_| Action::Idle);
    assert!(
        scene.suppressed.contains(&1),
        "later idle must not revive it"
    );
    // Received while idle: shown.
    scene.events.push(hit_event(2, 42, 10));
    scene.intake_with(|_| Action::Idle);
    assert!(!scene.suppressed.contains(&2));
    // Hits on other targets are not evaluated against the hero.
    scene.events.push(hit_event(3, 7, 10));
    scene.intake_with(|_| Action::Jump);
    assert!(!scene.suppressed.contains(&3));
}
#[test]
fn a_hit_received_during_a_hit_or_swing_is_dropped_and_sequence_reset_recovers() {
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    scene.events.push(hit_event(5, 42, 0));
    scene.intake_with(|_| Action::Attack);
    assert!(scene.suppressed.contains(&5));
    scene.events.push(hit_event(6, 42, 3));
    scene.intake_with(|_| Action::Hit);
    assert!(scene.suppressed.contains(&6));
    // A new session restarts sequence numbers; old suppressions are discarded.
    scene.events = vec![hit_event(1, 42, 3)];
    scene.intake_with(|_| Action::Idle);
    assert!(scene.suppressed.is_empty());
}
