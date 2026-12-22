//! Dynamic collision for the two 1038 gates. These are the nonzero cells
//! of wall-l1, wall-l2, wall-r1 and wall-r2. Open gates rotate off the road.
use crate::packet::NpcInfo;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Gates {
    left: u16,
    right: u16,
}
impl Gates {
    pub fn visible<'a>(map: u32, npcs: impl Iterator<Item = &'a NpcInfo>) -> Self {
        let mut gates = Self::default();
        if map == 1038 {
            for n in npcs.filter(|n| n.kind == 26 && n.siege_health().is_some()) {
                match (n.x, n.y, n.lookface) {
                    (163, 210, 241 | 251) => gates.left = n.lookface,
                    (223, 177, 277 | 287) => gates.right = n.lookface,
                    _ => {}
                }
            }
        }
        gates
    }
    pub fn blocks(self, [x, y]: [i32; 2]) -> bool {
        match self.left {
            241 if y == 210 && (163..=167).contains(&x) => return true,
            251 if x == 163 && (206..=209).contains(&y) => return true,
            _ => {}
        }
        match self.right {
            277 => x == 223 && (176..=180).contains(&y),
            287 => y == 177 && (220..=223).contains(&x),
            _ => false,
        }
    }
    // Check the uncommitted segment again in case a gate changed after planning.
    pub fn crosses(self, from: [u16; 2], to: [u16; 2]) -> bool {
        self != Self::default()
            && super::crosses_tiles(from.map(i32::from), to.map(i32::from), |p| self.blocks(p))
    }
}
/// Visit the tiles after departure through the landing, including both
/// side tiles at an exact corner, as for diagonal walking.
pub fn crosses_tiles(
    [mut x, mut y]: [i32; 2],
    [tx, ty]: [i32; 2],
    blocks: impl Fn([i32; 2]) -> bool,
) -> bool {
    let dx = i64::from(tx) - i64::from(x);
    let dy = i64::from(ty) - i64::from(y);
    let (sx, sy) = (dx.signum() as i32, dy.signum() as i32);
    let (dx, dy) = (dx.abs(), dy.abs());
    let mut error = dy - dx;
    while (x, y) != (tx, ty) {
        if error == 0 && (blocks([x + sx, y]) || blocks([x, y + sy])) {
            return true;
        }
        let advance_y = error >= 0;
        if error <= 0 {
            x += sx;
            error += 2 * dy;
        }
        if advance_y {
            y += sy;
            error -= 2 * dx;
        }
        if blocks([x, y]) {
            return true;
        }
    }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagonal_and_shallow_crossings_cannot_skip_a_gate_end() {
        let g = Gates {
            left: 241,
            right: 277,
        };
        for (a, b) in [
            ([167, 211], [168, 210]),
            ([162, 210], [163, 209]),
            ([223, 181], [224, 180]),
            ([221, 177], [225, 175]),
            ([161, 210], [164, 209]),
        ] {
            assert!(g.crosses(a, b));
            assert!(g.crosses(b, a));
        }
        assert!(!g.crosses([165, 211], [166, 211]));
        assert!(!g.crosses([168, 211], [168, 209]));
        assert!(!g.crosses([164, 209], [166, 209]));
    }
    #[test]
    fn opening_moves_the_obstacle_and_despawn_removes_it() {
        let mut b = [0; 28];
        b[..8].copy_from_slice(&[28, 0, 85, 4, 101, 0, 0, 0]);
        b[8] = 100;
        b[12] = 100;
        b[16] = 163;
        b[18] = 210;
        b[20] = 241;
        b[22] = 26;
        b[24] = 21;
        let mut n = NpcInfo::decode(&b).unwrap();
        let gates = |map, n: &NpcInfo| Gates::visible(map, std::iter::once(n));
        assert!(!gates(1002, &n).blocks([165, 210]));
        let closed = gates(1038, &n);
        assert!(closed.crosses([165, 207], [165, 212]));
        assert!(!closed.blocks([163, 209]));
        n.lookface = 251;
        let open = gates(1038, &n);
        assert!(!open.crosses([165, 207], [165, 212]));
        assert!(open.blocks([163, 209]));
        assert!(!open.blocks([163, 210]));
        assert!(!Gates::visible(1038, std::iter::empty()).blocks([163, 209]));
        use crate::movement::{Movement, Plan};
        use std::time::{Duration, Instant};
        let mut world = crate::entities::Entities::default();
        let mut m = Movement::default();
        m.activate(
            1,
            crate::packet::WorldLocation {
                map: 1038,
                x: 165,
                y: 208,
                facing: 0,
            },
        );
        m.plan(Plan::Route {
            epoch: 0,
            from: [165, 208],
            cells: vec![[165, 209], [165, 210], [165, 211]],
            running: true,
            durations: [Duration::from_millis(200).into(); 4],
        })
        .unwrap();
        let now = Instant::now();
        assert!(m.advance(now, 1).unwrap().is_some());
        n.lookface = 241;
        world.upsert(n).unwrap();
        m.check_gate(&world);
        assert!(m.snapshot.unwrap().step.is_some());
        assert!(
            m.advance(now + Duration::from_millis(250), 2)
                .unwrap()
                .is_none()
        );
        assert_eq!(m.snapshot.unwrap().destination(), [165, 209]);
    }
}
