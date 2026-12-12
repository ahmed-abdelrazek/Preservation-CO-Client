//! Worker-owned "walk up to a target, then attack" intent.
//!
//! The UI submits one `Chase`; the session worker re-plans between completed
//! steps and starts the attack itself, so approach pacing never depends on the
//! frame rate. `decide` is a pure function of the observed state so every
//! branch is unit-testable without a socket.
use crate::{
    movement::{DIRECTIONS, direction},
    pathing::{Grid, network_route},
};
use std::time::{Duration, Instant};

/// Minimum spacing between route re-plans while approaching.
pub const REPLAN_INTERVAL: Duration = Duration::from_millis(200);
/// Open neighbours that may fail a full search before the target counts as unreachable.
const MAXIMUM_FAILED_SEARCHES: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Chase {
    pub target: u32,
    pub map: u32,
    pub epoch: u64,
    /// Keep attacking at the clip interval once adjacent (Ctrl-click).
    pub repeating: bool,
    pub running: bool,
    pub durations: [Duration; 4],
    /// Authored attack clip; also the repeat interval.
    pub attack_clip: Duration,
    /// An attack has been issued and the repeat machinery owns the hits.
    pub engaged: bool,
    /// Attack reach in cells (Chebyshev); 1 is adjacent. Bows use the item's atk_range.
    pub reach: u16,
    /// Last tile chosen within reach of the target.
    pub goal: Option<[i32; 2]>,
    pub next: Instant,
}
impl Chase {
    /// An approach on foot; set `repeating`, `running` and `durations` as needed.
    pub fn new(target: u32, map: u32, epoch: u64, attack_clip: Duration, now: Instant) -> Self {
        Self {
            target,
            map,
            epoch,
            repeating: false,
            running: false,
            durations: [Duration::from_millis(600); 4],
            attack_clip,
            engaged: false,
            reach: 1,
            goal: None,
            next: now,
        }
    }
}

impl Chase {
    /// The intent once `decision` has been carried out; `None` when it is over.
    /// Pure, so the bookkeeping is testable apart from the side effects.
    pub fn after(&self, decision: &Decision, now: Instant) -> Option<Chase> {
        let mut next = self.clone();
        match decision {
            Decision::Wait => {}
            Decision::Cancel => return None,
            // Stop and Engage replace any route in flight, so the remembered
            // goal no longer describes where the character is heading.
            Decision::Stop => next.goal = None,
            Decision::Engage { .. } => {
                if !self.repeating {
                    return None;
                }
                next.goal = None;
                next.engaged = true;
            }
            Decision::Disengage => {
                next.goal = None;
                next.engaged = false;
                next.next = now;
            }
            Decision::Approach { goal, .. } => {
                next.goal = Some(*goal);
                next.next = now + REPLAN_INTERVAL;
            }
        }
        Some(next)
    }
}

/// What the local character is doing, as the worker sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Me {
    pub map: u32,
    pub epoch: u64,
    /// Destination of the last planned step.
    pub position: [u16; 2],
    pub facing: u16,
    /// A walk step is still in flight.
    pub stepping: bool,
    pub alive: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub position: [u16; 2],
    pub alive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// The intent can no longer be satisfied: drop it and cancel attacks.
    Cancel,
    Wait,
    /// Adjacent but still stepping: halt future steps and wait.
    Stop,
    /// Adjacent and idle: stop, face the target and attack.
    Engage {
        facing: Option<u16>,
    },
    /// Engaged but the target moved away: cancel the attack and re-approach.
    Disengage,
    /// Walk toward `goal` (a free tile next to the target) along `cells`.
    Approach {
        goal: [i32; 2],
        cells: Vec<[u16; 2]>,
    },
}

/// Farthest reach the worker will plan for; bounds the candidate square.
pub const MAXIMUM_REACH: u16 = 32;

/// Tiles from which `target` is attackable: its eight neighbours at reach 1,
/// otherwise every tile within `reach` (Chebyshev), excluding the target tile.
fn goals(target: [u16; 2], reach: u16) -> Vec<[i32; 2]> {
    if reach <= 1 {
        return DIRECTIONS
            .iter()
            .map(|d| [i32::from(target[0]) + d[0], i32::from(target[1]) + d[1]])
            .collect();
    }
    let r = i32::from(reach);
    let (x, y) = (i32::from(target[0]), i32::from(target[1]));
    (-r..=r)
        .flat_map(|dx| (-r..=r).map(move |dy| [x + dx, y + dy]))
        .filter(|g| *g != [x, y] && g[0] >= 0 && g[1] >= 0)
        .collect()
}

fn distance(a: [u16; 2], b: [u16; 2]) -> u16 {
    a[0].abs_diff(b[0]).max(a[1].abs_diff(b[1]))
}

/// Native facing index toward `to`; beyond one tile the nearest of the eight
/// directions by sign, so a ranged attacker still turns to face its target.
fn facing_towards(from: [u16; 2], to: [u16; 2]) -> Option<u8> {
    let sign = |a: u16, b: u16| (i32::from(b) - i32::from(a)).signum();
    direction(
        from,
        [
            (i32::from(from[0]) + sign(from[0], to[0])) as u16,
            (i32::from(from[1]) + sign(from[1], to[1])) as u16,
        ],
    )
    .ok()
}

pub fn decide(
    chase: &Chase,
    now: Instant,
    me: &Me,
    target: Option<&Target>,
    grid: Option<&Grid>,
) -> Decision {
    let Some(target) = target.filter(|t| t.alive) else {
        return Decision::Cancel;
    };
    if !me.alive || (me.map, me.epoch) != (chase.map, chase.epoch) {
        return Decision::Cancel;
    }
    let reach = chase.reach.clamp(1, MAXIMUM_REACH);
    if distance(me.position, target.position) <= reach {
        if chase.engaged {
            return Decision::Wait;
        }
        if me.stepping {
            return Decision::Stop;
        }
        let facing = facing_towards(me.position, target.position)
            .map(u16::from)
            .filter(|facing| *facing != me.facing);
        return Decision::Engage { facing };
    }
    if chase.engaged {
        return Decision::Disengage;
    }
    if now < chase.next {
        return Decision::Wait;
    }
    let Some(grid) = grid else {
        return Decision::Wait;
    };
    let from = me.position;
    let to = target.position;
    let mut candidates = goals(to, reach);
    candidates.sort_by_key(|goal| {
        goal[0].abs_diff(i32::from(from[0])) + goal[1].abs_diff(i32::from(from[1]))
    });
    // Closed neighbours cost nothing. An open neighbour whose search fails is
    // in an unreachable region, so a couple of failures are enough: do not
    // spend eight full A* budgets on the network worker.
    let mut failed_searches = 0;
    for goal in candidates {
        if !grid.open(goal) {
            continue;
        }
        if let Some(cells) = network_route(from, goal, |p| grid.open(p)) {
            return Decision::Approach { goal, cells };
        }
        failed_searches += 1;
        if failed_searches >= MAXIMUM_FAILED_SEARCHES {
            break;
        }
    }
    Decision::Cancel
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me(position: [u16; 2]) -> Me {
        Me {
            map: 1002,
            epoch: 7,
            position,
            facing: 0,
            stepping: false,
            alive: true,
        }
    }
    fn chase(now: Instant) -> Chase {
        Chase::new(400001, 1002, 7, Duration::from_millis(600), now)
    }
    fn target(position: [u16; 2]) -> Target {
        Target {
            position,
            alive: true,
        }
    }
    fn open_grid() -> Grid {
        Grid::new(64, 64, |_, _| true).unwrap()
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
        let mut engaged = c.clone();
        engaged.engaged = true;
        assert_eq!(
            decide(&engaged, now, &me([10, 10]), Some(&t), None),
            Decision::Wait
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
}
