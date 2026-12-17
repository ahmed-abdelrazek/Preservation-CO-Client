use super::*;

fn me(position: [u16; 2]) -> Me {
    Me {
        map: 1002,
        epoch: 7,
        position,
        facing: 0,
        stepping: false,
        attacking: false,
        alive: true,
    }
}
fn chase(now: Instant) -> Chase {
    Chase::new(400001, 1002, 7, Duration::from_millis(600), now)
}
fn target(position: [u16; 2]) -> Target {
    Target {
        position,
        aim: position,
        alive: true,
    }
}
fn open_grid() -> Grid {
    Grid::new(64, 64, |_, _| true).unwrap()
}

#[test]
fn gate_attack_faces_the_seam_while_range_uses_the_server_anchor() {
    let now = Instant::now();
    let mut c = chase(now);
    c.map = 1038;
    c.reach = 3;
    let mut hero = me([165, 211]);
    hero.map = c.map;
    let gate = Target {
        position: [163, 210],
        aim: [165, 210],
        alive: true,
    };
    hero.facing = u16::from(facing_towards(hero.position, gate.position).unwrap());
    let facing = u16::from(facing_towards(hero.position, gate.aim).unwrap());
    assert_ne!(hero.facing, facing);
    assert_eq!(
        decide(&c, now, &hero, Some(&gate), None),
        Decision::Engage {
            facing: Some(facing)
        }
    );
    hero.position = [167, 211];
    assert!(!matches!(
        decide(&c, now, &hero, Some(&gate), None),
        Decision::Engage { .. }
    ));
}

#[test]
fn missing_dead_or_stale_participants_cancel_the_intent() {
    let now = Instant::now();
    let grid = open_grid();
    let c = chase(now);
    let t = target([12, 10]);
    assert_eq!(
        decide(&c, now, &me([10, 10]), None, Some(&grid)),
        Decision::Cancel
    );
    let dead = Target { alive: false, ..t };
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&dead), Some(&grid)),
        Decision::Cancel
    );
    let mut hurt = me([10, 10]);
    hurt.alive = false;
    assert_eq!(
        decide(&c, now, &hurt, Some(&t), Some(&grid)),
        Decision::Cancel
    );
    let mut moved_map = me([10, 10]);
    moved_map.epoch = 8;
    assert_eq!(
        decide(&c, now, &moved_map, Some(&t), Some(&grid)),
        Decision::Cancel
    );
    moved_map.epoch = 7;
    moved_map.map = 1036;
    assert_eq!(
        decide(&c, now, &moved_map, Some(&t), Some(&grid)),
        Decision::Cancel
    );
}

#[test]
fn adjacent_target_is_engaged_once_the_character_is_idle() {
    let now = Instant::now();
    let c = chase(now);
    // Target is to the right of us: native facing 6.
    let t = target([11, 10]);
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&t), None),
        Decision::Engage { facing: Some(6) }
    );
    let mut already = me([10, 10]);
    already.facing = 6;
    assert_eq!(
        decide(&c, now, &already, Some(&t), None),
        Decision::Engage { facing: None }
    );
    let mut stepping = me([10, 10]);
    stepping.stepping = true;
    assert_eq!(decide(&c, now, &stepping, Some(&t), None), Decision::Stop);
    let mut attacking = me([10, 10]);
    attacking.attacking = true;
    assert_eq!(decide(&c, now, &attacking, Some(&t), None), Decision::Wait);
    let mut engaged = c.clone();
    engaged.engaged = true;
    assert_eq!(
        decide(&engaged, now, &me([10, 10]), Some(&t), None),
        Decision::Wait
    );
}

#[test]
fn waits_while_attack_clip_is_still_active() {
    let now = Instant::now();
    let c = chase(now);
    let t = target([11, 10]);
    let mut busy = me([10, 10]);
    busy.attacking = true;
    assert_eq!(decide(&c, now, &busy, Some(&t), None), Decision::Wait);
    busy.attacking = false;
    assert_eq!(
        decide(&c, now, &busy, Some(&t), None),
        Decision::Engage { facing: Some(6) }
    );
}

#[test]
fn a_ranged_weapon_engages_from_its_reach_and_faces_the_target() {
    let now = Instant::now();
    let mut c = chase(now);
    c.reach = 8;
    // Eight cells to the right: in reach, so no approach is planned.
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&target([18, 10])), None),
        Decision::Engage { facing: Some(6) }
    );
    // Diagonal at the edge of reach faces the diagonal.
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&target([18, 18])), None),
        Decision::Engage { facing: Some(7) }
    );
    // One cell too far still needs an approach.
    let grid = open_grid();
    match decide(&c, now, &me([10, 10]), Some(&target([19, 10])), Some(&grid)) {
        Decision::Approach { goal, .. } => {
            assert!(distance([goal[0] as u16, goal[1] as u16], [19, 10]) <= 8);
            assert_ne!(goal, [19, 10]);
        }
        other => panic!("expected an approach, got {other:?}"),
    }
    // Walking out of reach disengages an engaged attack.
    c.engaged = true;
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&target([19, 10])), Some(&grid)),
        Decision::Disengage
    );
}

#[test]
fn melee_reach_stays_adjacent_and_unknown_reach_falls_back_to_one() {
    let now = Instant::now();
    let grid = open_grid();
    let mut c = chase(now);
    assert_eq!(c.reach, 1);
    assert!(matches!(
        decide(&c, now, &me([10, 10]), Some(&target([12, 10])), Some(&grid)),
        Decision::Approach { .. }
    ));
    c.reach = 0;
    assert!(matches!(
        decide(&c, now, &me([10, 10]), Some(&target([12, 10])), Some(&grid)),
        Decision::Approach { .. }
    ));
    // An absurd reach is clamped to the planner bound, never trusted.
    c.reach = u16::MAX;
    assert!(matches!(
        decide(&c, now, &me([10, 10]), Some(&target([50, 10])), Some(&grid)),
        Decision::Approach { .. }
    ));
}

#[test]
fn far_target_is_approached_through_the_nearest_reachable_neighbour() {
    let now = Instant::now();
    let grid = open_grid();
    let c = chase(now);
    let decision = decide(&c, now, &me([10, 10]), Some(&target([16, 10])), Some(&grid));
    let Decision::Approach { goal, cells } = decision else {
        panic!("expected an approach, got {decision:?}");
    };
    // The tile on our side of the target is closest.
    assert_eq!(goal, [15, 10]);
    assert_eq!(cells.last(), Some(&[15, 10]));
    assert!(cells.len() <= 5);
}

#[test]
fn approach_waits_for_the_replan_interval_and_a_grid() {
    let now = Instant::now();
    let grid = open_grid();
    let mut c = chase(now);
    c.next = now + REPLAN_INTERVAL;
    let far = target([20, 10]);
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&far), Some(&grid)),
        Decision::Wait
    );
    c.next = now;
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&far), None),
        Decision::Wait
    );
}

#[test]
fn unreachable_target_cancels_instead_of_waiting_forever() {
    let now = Instant::now();
    // Only our own cell is open.
    let grid = Grid::new(64, 64, |x, y| (x, y) == (10, 10)).unwrap();
    assert_eq!(
        decide(
            &chase(now),
            now,
            &me([10, 10]),
            Some(&target([20, 10])),
            Some(&grid)
        ),
        Decision::Cancel
    );
}

#[test]
fn stopping_or_engaging_forgets_the_old_goal_so_a_repeat_approach_is_replanned() {
    let now = Instant::now();
    let mut c = chase(now);
    c.goal = Some([15, 10]);
    let approach = Decision::Approach {
        goal: [15, 10],
        cells: vec![[11, 10]],
    };
    // A route to the same goal is issued again after a stop, because the
    // stop cancelled the route that was in flight.
    let stopped = c.after(&Decision::Stop, now).unwrap();
    assert_eq!(stopped.goal, None);
    let again = stopped.after(&approach, now).unwrap();
    assert_eq!(again.goal, Some([15, 10]));
    assert_eq!(again.next, now + REPLAN_INTERVAL);
    assert_eq!(c.after(&Decision::Disengage, now).unwrap().goal, None);
}

#[test]
fn engaging_ends_a_single_attack_and_latches_a_repeating_one() {
    let now = Instant::now();
    let engage = Decision::Engage { facing: None };
    let single = chase(now);
    assert!(single.after(&engage, now).is_none());
    let mut repeating = chase(now);
    repeating.repeating = true;
    let engaged = repeating.after(&engage, now).unwrap();
    assert!(engaged.engaged && engaged.goal.is_none());
    assert!(repeating.after(&Decision::Cancel, now).is_none());
    assert_eq!(
        repeating.after(&Decision::Wait, now),
        Some(repeating.clone())
    );
}

#[test]
fn open_but_unreachable_neighbours_stop_after_a_bounded_number_of_searches() {
    let now = Instant::now();
    // We stand alone on the left; the target is walled into an open pocket.
    let grid = Grid::new(64, 64, |x, y| {
        (x, y) == (10, 10) || ((19..=21).contains(&x) && (9..=11).contains(&y))
    })
    .unwrap();
    assert_eq!(
        decide(
            &chase(now),
            now,
            &me([10, 10]),
            Some(&target([20, 10])),
            Some(&grid)
        ),
        Decision::Cancel
    );
}

#[test]
fn engaged_chase_disengages_when_the_target_walks_away() {
    let now = Instant::now();
    let grid = open_grid();
    let mut c = chase(now);
    c.engaged = true;
    assert_eq!(
        decide(&c, now, &me([10, 10]), Some(&target([14, 10])), Some(&grid)),
        Decision::Disengage
    );
}
