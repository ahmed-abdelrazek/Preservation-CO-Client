use super::*;
#[test]
fn cyclone_halves_odd_intervals_before_counting_jump_and_walk_frames() {
    let mut m = state();
    let start = Instant::now();
    let from = m.snapshot.unwrap().destination();
    let to = [from[0] + 1, from[1]];
    m.plan(Plan::Jump {
        epoch: m.snapshot.unwrap().epoch,
        from,
        to,
        duration: StepTiming::from_frames(25, 33),
        facing: 6,
    })
    .unwrap();
    m.set_status_flags(0x800000);
    m.advance(start, 0).unwrap();
    assert_eq!(
        m.snapshot.unwrap().step.unwrap().duration,
        Duration::from_millis(400)
    );
    m.plan(Plan::Route {
        epoch: m.snapshot.unwrap().epoch,
        from: to,
        cells: vec![from],
        running: false,
        durations: [StepTiming::from_frames(15, 35); 4],
    })
    .unwrap();
    assert!(
        m.advance(start + Duration::from_millis(399), 399)
            .unwrap()
            .is_none()
    );
    m.advance(start + Duration::from_millis(400), 400).unwrap();
    assert_eq!(
        m.snapshot.unwrap().step.unwrap().duration,
        Duration::from_millis(255)
    );
}

#[test]
fn player_stop_faces_once_after_a_sent_attack_but_internal_stops_stay_local() {
    let mut m = state();
    let now = Instant::now();
    let stop = || Plan::Disengage { epoch: 0 };
    m.plan(stop()).unwrap();
    assert!(m.advance(now, 1).unwrap().is_none());
    m.attack_sent();
    m.face_attack_target(1002, 42, [101, 99]);
    m.plan(Plan::Stop { epoch: 0 }).unwrap();
    assert!(m.advance(now, 2).unwrap().is_none());
    m.plan(Plan::Disengage { epoch: 1 }).unwrap();
    assert!(m.advance(now, 3).unwrap().is_none());
    m.plan(stop()).unwrap();
    let a = Action::decode(&m.advance(now, 4).unwrap().unwrap()).unwrap();
    assert_eq!((a.subtype, a.identity, a.data, a.facing), (79, 42, 0, 5));
    assert_eq!([a.x, a.y], [100, 100]);
    m.plan(stop()).unwrap();
    assert!(m.advance(now, 5).unwrap().is_none());
}

#[test]
fn movement_and_life_changes_discard_the_old_battle() {
    let mut m = state();
    let now = Instant::now();
    m.attack_sent();
    m.plan(route()).unwrap();
    m.advance(now, 1).unwrap().unwrap();
    let step = m.snapshot.unwrap().step.unwrap();
    m.plan(Plan::Disengage { epoch: 0 }).unwrap();
    assert!(m.advance(now, 2).unwrap().is_none());
    assert_eq!(m.snapshot.unwrap().step.unwrap().to, step.to);
    assert!(m.advance(now + step.duration, 3).unwrap().is_none());
    m.attack_sent();
    m.update_life(Life::Fallen);
    m.update_life(Life::Alive);
    let epoch = m.snapshot.unwrap().epoch;
    m.plan(Plan::Disengage { epoch }).unwrap();
    assert!(m.advance(now + step.duration, 4).unwrap().is_none());
}

#[test]
fn confirmed_attack_turn_survives_death_without_sending_a_face_request() {
    let mut m = state();
    m.face_attack_target(1002, 42, [101, 99]);
    assert_eq!(m.snapshot.unwrap().location.facing, 5);
    assert!(m.advance(Instant::now(), 1).unwrap().is_none());
    m.face_attack_target(1002, 42, [100, 100]);
    m.face_attack_target(1002, 43, [100, 101]);
    m.face_attack_target(1038, 42, [100, 101]);
    assert_eq!(m.snapshot.unwrap().location.facing, 5);
    m.update_life(Life::Fallen);
    m.face_attack_target(1002, 42, [100, 101]);
    assert_eq!(m.snapshot.unwrap().location.facing, 5);
}

#[test]
fn death_invalidates_unsent_steps_and_ghost_walks_only_until_revived() {
    let mut m = state();
    let now = Instant::now();
    m.plan(route()).unwrap();
    m.advance(now, 1).unwrap();
    let sent = m.snapshot.unwrap().step.unwrap();
    m.update_life(Life::received(1003, 0x20));
    assert_eq!(m.snapshot.unwrap().step.unwrap().to, sent.to);
    let end = sent.started + sent.duration;
    assert!(m.advance(end, 2).unwrap().is_none());
    m.update_life(Life::received(980_001_003, 0x20));
    let epoch = m.snapshot.unwrap().epoch;
    m.plan(Plan::Jump {
        epoch,
        from: sent.to,
        to: [104, 100],
        duration: Duration::from_millis(200).into(),
        facing: 1,
    })
    .unwrap();
    assert!(m.advance(end, 3).unwrap().is_none());
    m.plan(Plan::Route {
        epoch,
        from: sent.to,
        cells: vec![[102, 100], [103, 100]],
        running: true,
        durations: [Duration::from_millis(200).into(); 4],
    })
    .unwrap();
    m.update_life(Life::received(980_001_003, 0x420));
    m.advance(end, 4).unwrap();
    let walk = m.snapshot.unwrap().step.unwrap();
    assert!(matches!(walk.kind, Kind::Walk { running: false, .. }));
    m.update_life(Life::received(1003, 0));
    assert!(
        m.advance(walk.started + walk.duration, 5)
            .unwrap()
            .is_none()
    );
    assert_ne!(m.snapshot.unwrap().epoch, epoch);
}
#[test]
fn booth_acceptance_stops_routes_and_sits_once() {
    let mut m = state();
    let now = Instant::now();
    m.plan(route()).unwrap();
    m.vending(Some(100), 6);
    let bytes = m.advance(now, 1).unwrap().unwrap();
    let a = Action::decode(&bytes).unwrap();
    assert_eq!((a.subtype, a.data), (81, 250));
    m.vending(Some(100), 6);
    let mut walk = route();
    if let Plan::Route { epoch, .. } = &mut walk {
        *epoch = m.snapshot.unwrap().epoch;
    }
    m.plan(walk).unwrap();
    assert!(m.advance(now, 2).unwrap().is_none());
    let pose = m.snapshot.unwrap().social.unwrap().started;
    m.plan(Plan::Face {
        epoch: m.snapshot.unwrap().epoch,
        facing: 2,
    })
    .unwrap();
    let turn = Action::decode(&m.advance(now, 3).unwrap().unwrap()).unwrap();
    assert_eq!((turn.subtype, turn.facing), (79, 2));
    assert_eq!(m.snapshot.unwrap().social.unwrap().started, pose);
    m.vending(None, 6);
    assert_eq!(m.snapshot.unwrap().social.unwrap().started, pose);
    assert!(m.advance(now, 4).unwrap().is_none());
    let mut walk = route();
    if let Plan::Route { epoch, .. } = &mut walk {
        *epoch = m.snapshot.unwrap().epoch;
    }
    m.plan(walk).unwrap();
    assert!(m.advance(now, 5).unwrap().is_some());
    assert!(m.snapshot.unwrap().social.is_none());
}
#[test]
fn closing_before_the_sit_is_sent_cancels_it() {
    let mut m = state();
    m.vending(Some(100), 6);
    m.vending(None, 6);
    assert!(m.advance(Instant::now(), 1).unwrap().is_none());
    assert!(m.snapshot.unwrap().social.is_none());
}
#[test]
fn hit_retires_only_the_target_heroes_sit() {
    let mut m = state();
    m.plan(Plan::Social {
        epoch: 0,
        action: crate::social::Social::Sit,
    })
    .unwrap();
    let bytes = m.advance(Instant::now(), 1).unwrap().unwrap();
    m.receive(Action::decode(&bytes).unwrap(), 2).unwrap();
    m.hit_while_sitting(43);
    assert!(m.snapshot.unwrap().social.is_some());
    m.hit_while_sitting(42);
    assert!(m.snapshot.unwrap().social.is_none());
    assert!(m.snapshot.unwrap().social_echo.is_none());
    assert!(m.advance(Instant::now(), 3).unwrap().is_none());
}
#[test]
fn social_action_finishes_a_step_and_its_own_echo_does_not_restart_it() {
    let mut m = state();
    let now = Instant::now();
    m.plan(route()).unwrap();
    m.advance(now, 1).unwrap();
    let step = m.snapshot.unwrap().step.unwrap();
    m.plan(Plan::Social {
        epoch: 0,
        action: crate::social::Social::Sit,
    })
    .unwrap();
    assert!(m.advance(now, 2).unwrap().is_none());
    let bytes = m.advance(step.started + step.duration, 3).unwrap().unwrap();
    let action = Action::decode(&bytes).unwrap();
    assert_eq!((action.subtype, action.data), (81, 250));
    let social = m.snapshot.unwrap().social.unwrap();
    m.receive(action, 4).unwrap();
    assert_eq!(m.snapshot.unwrap().social.unwrap().started, social.started);
    let from = m.snapshot.unwrap().destination();
    m.plan(Plan::Route {
        epoch: 0,
        from,
        cells: vec![[from[0] + 1, from[1]]],
        running: true,
        durations: [Duration::from_millis(200).into(); 4],
    })
    .unwrap();
    m.advance(step.started + step.duration, 5).unwrap();
    assert!(m.snapshot.unwrap().social.is_none());
}
#[test]
fn facing_waits_for_the_current_step_and_changes_no_position() {
    let mut movement = state();
    let now = Instant::now();
    movement.plan(route()).unwrap();
    movement.advance(now, 1).unwrap().unwrap();
    let step = movement.snapshot.unwrap().step.unwrap();
    let destination = movement.snapshot.unwrap().destination();
    movement
        .plan(Plan::Face {
            epoch: 0,
            facing: 5,
        })
        .unwrap();
    assert!(movement.advance(now, 2).unwrap().is_none());
    let bytes = movement
        .advance(step.started + step.duration, 3)
        .unwrap()
        .unwrap();
    let action = Action::decode(&bytes).unwrap();
    assert_eq!((action.subtype, action.facing), (79, 5));
    assert_eq!([action.x, action.y], destination);
    assert_eq!(movement.snapshot.unwrap().destination(), destination);
    assert_eq!(movement.snapshot.unwrap().location.facing, 5);
    assert!(movement.snapshot.unwrap().step.is_none());
    assert!(
        movement
            .plan(Plan::Face {
                epoch: 0,
                facing: 8
            })
            .is_err()
    );
}
#[test]
fn packed_cool_echo_selects_server_variant_without_restarting_or_repeating() {
    let mut movement = state();
    movement
        .plan(Plan::Social {
            epoch: 0,
            action: crate::social::Social::Cool,
        })
        .unwrap();
    let packet = movement.advance(Instant::now(), 1).unwrap().unwrap();
    let mut action = Action::decode(&packet).unwrap();
    let pose_started = movement.snapshot.unwrap().social.unwrap().started;
    action.data = 230 | 15 << 16 | 1 << 24;
    movement.receive(action, 2).unwrap();
    let pose = movement.snapshot.unwrap().social.unwrap();
    assert_eq!(pose.started, pose_started);
    let echo = pose.cool.unwrap();
    assert_eq!(echo.profession, 15);
    assert!(echo.full_set);
    movement.receive(action, 3).unwrap();
    assert_eq!(
        movement
            .snapshot
            .unwrap()
            .social
            .unwrap()
            .cool
            .unwrap()
            .started,
        echo.started
    );
    movement
        .plan(Plan::Social {
            epoch: 0,
            action: crate::social::Social::Cool,
        })
        .unwrap();
    let packet = movement.advance(Instant::now(), 4).unwrap().unwrap();
    let action = Action::decode(&packet).unwrap();
    movement.receive(action, 5).unwrap();
    assert!(movement.snapshot.unwrap().social.unwrap().cool.is_none()); // Native cooldown: no packed effect grant.
}
fn state() -> Movement {
    let mut state = Movement::default();
    state.activate(
        42,
        WorldLocation {
            map: 1002,
            x: 100,
            y: 100,
            facing: 0,
        },
    );
    state
}
fn route() -> Plan {
    Plan::Route {
        epoch: 0,
        from: [100, 100],
        cells: vec![[101, 100], [102, 100], [103, 100]],
        running: true,
        durations: [Duration::from_millis(200).into(); 4],
    }
}
#[test]
fn real_time_steps_do_not_depend_on_redraws_or_burst_after_a_stall() {
    let start = Instant::now();
    for fps in [30, 60, 144, 240] {
        let mut state = state();
        state.plan(route()).unwrap();
        for frame in 0..fps {
            state
                .advance(
                    start + Duration::from_secs_f64(f64::from(frame) / f64::from(fps)),
                    0,
                )
                .unwrap();
        }
        assert_eq!(state.snapshot.unwrap().destination(), [103, 100]);
        assert_eq!(state.snapshot.unwrap().sent, 3);
    }
    let mut state = state();
    state.plan(route()).unwrap();
    let packet = state.advance(start, 0).unwrap().unwrap();
    assert_eq!(&packet[8..10], &[6, 1]);
    assert!(
        state
            .advance(start + Duration::from_millis(199), 0)
            .unwrap()
            .is_none()
    );
    state
        .advance(start + Duration::from_secs(5), 0)
        .unwrap()
        .unwrap();
    assert!(
        state
            .advance(start + Duration::from_secs(5), 0)
            .unwrap()
            .is_none()
    );
    assert_eq!(state.snapshot.unwrap().sent, 2);
}
#[test]
fn correction_cancels_routes_invalidates_old_intents_and_acknowledges_native_coordinates() {
    let start = Instant::now();
    let mut state = state();
    state.plan(route()).unwrap();
    state.advance(start, 1).unwrap();
    let action = Action {
        timestamp: 0,
        identity: 42,
        data: 0,
        x: 90,
        y: 91,
        facing: 3,
        subtype: 108,
    };
    let ack = Action::decode(&state.receive(action, 7).unwrap().unwrap()).unwrap();
    assert_eq!(
        (ack.subtype, ack.data, ack.x, ack.y, ack.facing),
        (138, 90 | (91 << 16), 0, 0, 6)
    );
    let snapshot = state.snapshot.unwrap();
    assert_eq!(snapshot.epoch, 1);
    assert_eq!(snapshot.destination(), [90, 91]);
    assert!(snapshot.step.is_none());
    state.plan(route()).unwrap();
    assert!(
        state
            .advance(start + Duration::from_secs(10), 0)
            .unwrap()
            .is_none()
    );
}
#[test]
fn jump_range_matches_native_rounded_distance_before_sending() {
    for (to, allowed) in [
        ([116, 104], true),
        ([84, 96], true),
        ([116, 105], false),
        ([117, 100], false),
        ([100, 100], false),
        ([u16::MAX; 2], false),
    ] {
        let mut m = state();
        let result = m.plan(Plan::Jump {
            epoch: 0,
            from: [100, 100],
            to,
            duration: Duration::from_millis(500).into(),
            facing: 6,
        });
        assert_eq!(result.is_ok(), allowed, "{to:?}");
        assert_eq!(m.advance(Instant::now(), 123).unwrap().is_some(), allowed);
    }
    assert!(!in_jump_range([i32::MIN; 2], [i32::MAX; 2]));
}

#[test]
fn jump_uses_packed_destination_and_origin_fields_and_echo_does_not_replay_it() {
    let start = Instant::now();
    let mut state = state();
    state
        .plan(Plan::Jump {
            epoch: 0,
            from: [100, 100],
            to: [102, 103],
            duration: Duration::from_millis(500).into(),
            facing: 7,
        })
        .unwrap();
    let packet = state.advance(start, 123).unwrap().unwrap();
    let mut action = Action::decode(&packet).unwrap();
    assert_eq!(
        (action.subtype, action.data, action.x, action.y),
        (133, 102 | (103 << 16), 100, 100)
    );
    assert!(state.receive(action, 124).unwrap().is_none());
    assert!(state.receive(action, 124).unwrap().is_none());
    assert_eq!(state.snapshot.unwrap().epoch, 0);
    assert_eq!(state.snapshot.unwrap().confirmed, Some([102, 103]));
    action.identity = 99;
    action.subtype = 108;
    assert!(state.receive(action, 125).unwrap().is_none());
    assert_eq!(state.snapshot.unwrap().epoch, 0);
    assert!(
        Plan::Jump {
            epoch: 0,
            from: [0, 0],
            to: [65535, 65535],
            duration: Duration::from_secs(1).into(),
            facing: 0
        }
        .validate()
        .is_err()
    );
}
#[test]
fn small_polling_delays_preserve_step_deadlines_and_history_without_catchup_bursts() {
    let start = Instant::now();
    let mut state = state();
    state.plan(route()).unwrap();
    state.advance(start, 0).unwrap();
    state
        .advance(start + Duration::from_millis(207), 0)
        .unwrap();
    let s = state.snapshot.unwrap();
    assert_eq!(s.step.unwrap().started, start + Duration::from_millis(200));
    assert_eq!(s.previous_step.unwrap().to, [101, 100]);
    state
        .advance(start + Duration::from_millis(416), 0)
        .unwrap();
    assert_eq!(
        state.snapshot.unwrap().step.unwrap().started,
        start + Duration::from_millis(400)
    );
    let mut tiny = self::state(); // Separate minimum-duration route: never emit a burst.
    tiny.plan(Plan::Route {
        epoch: 0,
        from: [100, 100],
        cells: vec![[101, 100], [102, 100], [103, 100]],
        running: true,
        durations: [Duration::from_millis(5).into(); 4],
    })
    .unwrap();
    tiny.advance(start, 0).unwrap();
    tiny.advance(start + Duration::from_millis(40), 0).unwrap();
    assert!(
        tiny.advance(start + Duration::from_millis(40), 0)
            .unwrap()
            .is_none()
    );
}
#[test]
fn stopping_finishes_only_the_already_sent_step() {
    let start = Instant::now();
    let mut state = state();
    state.plan(route()).unwrap();
    state.advance(start, 0).unwrap();
    state.plan(Plan::Stop { epoch: 0 }).unwrap();
    assert!(
        state
            .advance(start + Duration::from_secs(1), 0)
            .unwrap()
            .is_none()
    );
    assert_eq!(state.snapshot.unwrap().sent, 1);
    assert_eq!(state.snapshot.unwrap().destination(), [101, 100]);
    assert!(state.snapshot.unwrap().step.is_none());
}
#[test]
fn cyclone_changes_future_steps_and_clear_restores_authored_duration() {
    let start = Instant::now();
    let mut state = state();
    state.plan(route()).unwrap();
    state.advance(start, 0).unwrap();
    assert_eq!(
        state.snapshot.unwrap().step.unwrap().duration,
        Duration::from_millis(200)
    );
    state.set_status_flags(0x800000);
    // The committed step finishes on its existing deadline.
    assert!(
        state
            .advance(start + Duration::from_millis(100), 0)
            .unwrap()
            .is_none()
    );
    state
        .advance(start + Duration::from_millis(200), 0)
        .unwrap();
    assert_eq!(
        state.snapshot.unwrap().step.unwrap().duration,
        Duration::from_millis(100)
    );
    state.set_status_flags(0);
    state
        .advance(start + Duration::from_millis(300), 0)
        .unwrap();
    assert_eq!(
        state.snapshot.unwrap().step.unwrap().duration,
        Duration::from_millis(200)
    );
}
#[test]
fn stun_stop_clears_queued_route_without_teleporting_in_flight_step() {
    let start = Instant::now();
    let mut state = state();
    state.plan(route()).unwrap();
    state.advance(start, 0).unwrap();
    let active_step = state.snapshot.unwrap().step;
    assert!(active_step.is_some());
    state.stun_stop();
    let snap = state.snapshot.unwrap();
    assert_eq!(
        snap.step.as_ref().map(|s| (s.sequence, s.from, s.to)),
        active_step.as_ref().map(|s| (s.sequence, s.from, s.to))
    );
    // Subsequent advance after the in-flight step finishes must clear step
    // and must not start another step from the cleared route.
    assert!(
        state
            .advance(start + Duration::from_millis(600), 0)
            .unwrap()
            .is_none()
    );
    assert!(state.snapshot.unwrap().step.is_none());
}
#[test]
fn receive_without_active_snapshot_ignores_all_subtypes_without_panicking() {
    let mut movement = Movement::default();
    for subtype in [79, 81, 108, 133, 74, 86] {
        let action = Action {
            timestamp: 1,
            identity: 100,
            data: 230,
            x: 100,
            y: 100,
            facing: 2,
            subtype,
        };
        assert_eq!(movement.receive(action, 1).unwrap(), None);
    }
}
