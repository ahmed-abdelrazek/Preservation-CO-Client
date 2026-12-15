use super::*;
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
