//! Tile pathfinding shared by the client and the session worker. It knows
//! nothing about rendering: callers describe which cells are open.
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
mod tests {
    use super::*;

    #[test]
    fn grid_bounds_and_cells_are_exact() {
        let grid = Grid::new(70, 3, |x, y| (x + y) % 2 == 0).unwrap();
        assert!(grid.open([0, 0]) && !grid.open([1, 0]) && grid.open([1, 1]));
        // Crosses a 64-bit word boundary.
        assert!(grid.open([68, 0]) && !grid.open([69, 0]));
        assert!(!grid.open([-1, 0]) && !grid.open([0, -1]));
        assert!(!grid.open([70, 0]) && !grid.open([0, 3]));
        assert!(Grid::new(0, 5, |_, _| true).is_none());
        assert!(Grid::new(4097, 1, |_, _| true).is_none());
    }

    #[test]
    fn routes_go_around_walls_and_refuse_closed_goals() {
        let wall = |p: [i32; 2]| !(p[0] == 2 && (0..3).contains(&p[1]));
        let open = |p: [i32; 2]| (0..6).contains(&p[0]) && (0..6).contains(&p[1]) && wall(p);
        let path = route([0, 0], [4, 0], open).unwrap();
        assert_eq!(path.last(), Some(&[4, 0]));
        assert!(path.iter().all(|p| open(*p)));
        assert!(route([0, 0], [2, 1], open).is_none());
    }

    #[test]
    fn network_routes_are_bounded_and_unsigned() {
        assert_eq!(
            network_route([0, 0], [2, 0], |p| p[1] == 0 && p[0] >= 0),
            Some(vec![[1, 0], [2, 0]])
        );
        assert!(network_route([0, 0], [-1, 0], |_| true).is_none());
        assert!(network_route([0, 0], [300, 0], |p| p[1] == 0 && p[0] >= 0).is_none());
    }
}
