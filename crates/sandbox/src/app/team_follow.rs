use super::*;

// Clip the actual route, including detours through entrances on the way to a safe goal.
pub(super) fn stop_before_portals(
    cells: &mut Vec<[u16; 2]>,
    portals: &[sandbox_data::map::MapPortal],
) {
    for portal in portals {
        let (Ok(x), Ok(y)) = (u16::try_from(portal.x), u16::try_from(portal.y)) else {
            continue;
        };
        if let Some(index) = cells
            .iter()
            .position(|&cell| sandbox_net::portals::in_range(cell, [x, y]))
        {
            cells.truncate(index);
        }
    }
}

#[derive(Debug, PartialEq)]
enum Follow {
    Lost,
    Wait,
    Move([i32; 2]),
}

fn follow(from: [u16; 2], captain: Option<[u16; 2]>, slot: i32) -> Follow {
    use sandbox_net::entities::{OUT_OF_RANGE_DISTANCE, direction_towards};
    let Some(target) = captain else {
        return Follow::Lost;
    };
    if from[0].abs_diff(target[0]).max(from[1].abs_diff(target[1])) >= OUT_OF_RANGE_DISTANCE {
        return Follow::Lost;
    }
    let Some(dir) = direction_towards(target, from) else {
        return Follow::Wait;
    };
    let [dx, dy] = sandbox_net::movement::DIRECTIONS[usize::from(dir)];
    let goal = [
        i32::from(target[0]) + slot * dx,
        i32::from(target[1]) + slot * dy,
    ];
    if goal == from.map(i32::from) {
        Follow::Wait
    } else {
        Follow::Move(goal)
    }
}

// Prefer the roster offset. If it is blocked or isolated, search only the
// reachable portion of the captain's view. Never cut through wall corners.
fn formation_goal(
    from: [u16; 2],
    captain: [u16; 2],
    goal: [i32; 2],
    open: impl Fn([i32; 2]) -> bool,
) -> Option<[i32; 2]> {
    use std::collections::{HashSet, VecDeque};
    let start = from.map(i32::from);
    let center = captain.map(i32::from);
    let distance = |a: [i32; 2], b: [i32; 2]| a[0].abs_diff(b[0]).max(a[1].abs_diff(b[1]));
    let valid = |p| {
        distance(p, center) < u32::from(sandbox_net::entities::OUT_OF_RANGE_DISTANCE) && open(p)
    };
    let mut queue = VecDeque::from([start]);
    let mut seen = HashSet::from([start]);
    let mut best = None;
    while let Some(p) = queue.pop_front() {
        if p == goal {
            return Some(goal);
        }
        let error = distance(p, goal);
        if p != center && error <= 3 && best.is_none_or(|q| error < distance(q, goal)) {
            best = Some(p);
        }
        for [dx, dy] in sandbox_net::movement::DIRECTIONS {
            let q = [p[0] + dx, p[1] + dy];
            if seen.contains(&q) || !valid(q) {
                continue;
            }
            if dx != 0 && dy != 0 && (!valid([p[0] + dx, p[1]]) || !valid([p[0], p[1] + dy])) {
                continue;
            }
            seen.insert(q);
            queue.push_back(q);
        }
    }
    best
}

impl App {
    pub(super) fn update_team_follow(&mut self) {
        let Some(id) = self.world_ui.social_ui.team_follow else {
            return;
        };
        if self.is_dead()
            || self.world_ui.vending()
            || self.held
            || self.pending_attack.is_some()
            || self.pending_pickup.is_some()
            || self.pending_booth.is_some()
            || self.auto_path.is_some()
        {
            self.world_ui.social_ui.team_follow = None;
            return;
        }
        if !self.focused || !self.world_ready || self.front.has_modal() || self.world_ui.modal() {
            return;
        }
        let Some(session) = &self.session else { return };
        let Some(m) = session.movement() else { return };
        let Some(s) = self.world_ui.status.as_ref() else {
            return;
        };
        let slot = s
            .team
            .members
            .iter()
            .position(|a| a.identity == s.character.identity)
            .unwrap_or(1)
            .max(1) as i32;
        let captain = self.npcs.actors.records.get(&id).map(|a| a.position);
        match follow(m.destination(), captain, slot) {
            Follow::Lost => {
                self.world_ui.social_ui.team_follow = None;
                session.stop();
                self.online_goal = None;
            }
            Follow::Wait => {
                // The worker's destination includes the committed step.
                // Discard any stale tail without unlatching Follow.
                if self.online_goal.take().is_some() {
                    session.stop();
                }
                self.world_ui.social_ui.last_follow = None;
            }
            Follow::Move(target) => {
                if self
                    .world_ui
                    .social_ui
                    .last_follow
                    .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(100))
                {
                    return;
                }
                self.world_ui.social_ui.last_follow = Some(Instant::now());
                if m.step.is_none() {
                    self.online_goal = None;
                }
                let goal = captain.and_then(|c| {
                    formation_goal(m.destination(), c, target, |p| self.map.walkable(p))
                });
                if let Some(goal) = goal.filter(|p| *p != m.destination().map(i32::from)) {
                    self.follow_online_to(goal);
                } else if self.online_goal.take().is_some() {
                    session.stop();
                }
            }
        }
    }
}

#[test]
fn follow_stops_before_the_first_entrance_even_when_the_goal_is_safe() {
    use sandbox_data::map::MapPortal;
    let portal = |x| MapPortal { x, y: 10, index: 0 };
    let mut cells = (5..=18).map(|x| [x, 9]).collect();
    stop_before_portals(&mut cells, &[portal(15), portal(10)]);
    assert_eq!(cells, [[5, 9], [6, 9], [7, 9], [8, 9]]);

    let mut next = vec![[9, 9], [10, 10]];
    stop_before_portals(&mut next, &[portal(10)]);
    assert!(next.is_empty());

    let mut safe = vec![[0, 10], [1, 10], [2, 10]];
    stop_before_portals(&mut safe, &[portal(-1), portal(65536), portal(4)]);
    assert_eq!(safe, [[0, 10], [1, 10], [2, 10]]);
}

#[test]
fn formation_waits_on_the_reachable_side_and_resumes_when_a_gap_opens() {
    let from = [10, 10];
    let captain = [14, 10];
    let goal = [13, 10];
    let wall = |p: [i32; 2]| p[0] != 12;
    let near = formation_goal(from, captain, goal, wall).unwrap();
    assert_eq!(near[0], 11);
    assert_eq!(
        formation_goal(from, captain, goal, |p| wall(p) || p[1] == 12),
        Some(goal)
    );
    assert_eq!(
        formation_goal(from, captain, goal, |p| p == [10, 10] || p == goal),
        Some([10, 10])
    );
}

#[test]
fn follow_waits_then_resumes_inside_the_native_view() {
    let from = [30, 30];
    assert_eq!(follow(from, Some([31, 30]), 1), Follow::Wait);
    assert_eq!(follow(from, Some([32, 30]), 1), Follow::Move([31, 30]));
    assert_eq!(follow(from, Some([32, 30]), 2), Follow::Wait);
    assert_eq!(follow(from, Some([48, 48]), 2), Follow::Move([46, 46]));
    assert_eq!(follow(from, Some([49, 30]), 1), Follow::Lost);
    assert_eq!(follow(from, Some([30, 11]), 1), Follow::Lost);
    assert_eq!(follow(from, None, 1), Follow::Lost);
}
