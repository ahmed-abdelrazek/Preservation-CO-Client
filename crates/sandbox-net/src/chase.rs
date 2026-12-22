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
    pub durations: [crate::movement::StepTiming; 4],
    /// Authored attack clip; also the repeat interval.
    pub attack_clips: [Duration; 4],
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
            durations: [Duration::from_millis(600).into(); 4],
            attack_clips: [attack_clip; 4],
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
    /// An authored attack swing is still playing.
    pub attacking: bool,
    pub alive: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub position: [u16; 2],
    pub aim: [u16; 2],
    pub alive: bool,
}

pub use crate::enums::chase::Decision;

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
    decide_with_gates(chase, now, me, target, grid, Default::default())
}
pub(crate) fn decide_with_gates(
    chase: &Chase,
    now: Instant,
    me: &Me,
    target: Option<&Target>,
    grid: Option<&Grid>,
    gates: crate::pathing::Gates,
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
        if me.attacking {
            return Decision::Wait;
        }
        let facing = facing_towards(me.position, target.aim)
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
        if !grid.open(goal) || gates.blocks(goal) {
            continue;
        }
        if let Some(cells) = network_route(from, goal, |p| grid.open(p) && !gates.blocks(p)) {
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
#[path = "tests/chase.rs"]
mod tests;
