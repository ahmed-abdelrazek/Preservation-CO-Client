//! Tile pathfinding shared by the client and the session worker. It knows
//! nothing about rendering: callers describe which cells are open.
mod gates;
pub use gates::{Gates, crosses_tiles};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

/// Largest route the network worker will plan (native walk packets are per step).
pub const MAXIMUM_ROUTE: usize = 256;
const MAXIMUM_DIMENSION: u32 = 4096;
const SEARCH_BUDGET: usize = 100_000;

/// A bit-packed walkable grid for one map, sent to the worker once per map so
/// it can re-plan between completed steps without the UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    width: u32,
    height: u32,
    bits: Vec<u64>,
}
impl Grid {
    /// `None` for an empty or oversized map.
    pub fn new(width: u32, height: u32, open: impl Fn(u32, u32) -> bool) -> Option<Self> {
        if width == 0 || height == 0 || width > MAXIMUM_DIMENSION || height > MAXIMUM_DIMENSION {
            return None;
        }
        let cells = width as usize * height as usize;
        let mut bits = vec![0_u64; cells.div_ceil(64)];
        for y in 0..height {
            for x in 0..width {
                if open(x, y) {
                    let index = y as usize * width as usize + x as usize;
                    bits[index / 64] |= 1 << (index % 64);
                }
            }
        }
        Some(Self {
            width,
            height,
            bits,
        })
    }
    /// Cells outside the grid are closed.
    pub fn open(&self, p: [i32; 2]) -> bool {
        let (Ok(x), Ok(y)) = (u32::try_from(p[0]), u32::try_from(p[1])) else {
            return false;
        };
        if x >= self.width || y >= self.height {
            return false;
        }
        let index = y as usize * self.width as usize + x as usize;
        self.bits[index / 64] >> (index % 64) & 1 == 1
    }
}

/// A* over eight-connected cells. Diagonals may not cut a closed corner.
pub fn route(
    start: [i32; 2],
    goal: [i32; 2],
    open: impl Fn([i32; 2]) -> bool,
) -> Option<Vec<[i32; 2]>> {
    if !open(goal) {
        return None;
    }
    let heuristic = |p: [i32; 2]| (p[0] - goal[0]).abs().max((p[1] - goal[1]).abs()) * 10;
    let mut queue = BinaryHeap::from([Reverse((heuristic(start), 0, start))]);
    let mut costs = HashMap::from([(start, 0)]);
    let mut parents = HashMap::new();
    for _ in 0..SEARCH_BUDGET {
        let Reverse((_, cost, p)) = queue.pop()?;
        if cost != costs[&p] {
            continue;
        }
        if p == goal {
            let mut path = Vec::new();
            let mut p = p;
            while p != start {
                path.push(p);
                p = parents[&p];
            }
            path.reverse();
            return Some(path);
        }
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let q = [p[0] + dx, p[1] + dy];
                if !open(q)
                    || (dx != 0
                        && dy != 0
                        && (!open([p[0] + dx, p[1]]) || !open([p[0], p[1] + dy])))
                {
                    continue;
                }
                let next = cost + if dx != 0 && dy != 0 { 14 } else { 10 };
                if costs.get(&q).is_none_or(|old| next < *old) {
                    costs.insert(q, next);
                    parents.insert(q, p);
                    queue.push(Reverse((next + heuristic(q), next, q)));
                }
            }
        }
    }
    None
}

/// A route as native tile coordinates, or `None` when it is unreachable,
/// off the u16 grid or longer than `MAXIMUM_ROUTE`.
pub fn network_route(
    from: [u16; 2],
    target: [i32; 2],
    open: impl Fn([i32; 2]) -> bool,
) -> Option<Vec<[u16; 2]>> {
    let route = route(from.map(i32::from), target, open)?;
    if route.len() > MAXIMUM_ROUTE {
        return None;
    }
    route
        .into_iter()
        .map(|p| Some([p[0].try_into().ok()?, p[1].try_into().ok()?]))
        .collect()
}

#[cfg(test)]
#[path = "tests/pathing.rs"]
mod tests;
