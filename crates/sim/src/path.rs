//! Grid pathfinding: budgeted A* plus a cheap straight-line shortcut.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::grid::Grid;
use crate::terrain::Terrain;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathResult {
    Found,
    /// Budget ran out; the path leads to the explored node closest to the goal.
    Partial,
    Unreachable,
}

/// What a path may cross: dry land for walkers, open water for boats. `Road`
/// is dry land as a road builder sees it: what is already laid is kept to,
/// and houses and fields are gone round. `Bridge` is the same for builders
/// who can also cross the water, straight from shore to shore.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Medium {
    Land,
    Water,
    /// Dry land and the shallows, for those at home in both.
    Shore,
    Road,
    Bridge {
        /// Longest bridge they can build, in tiles.
        span: i32,
        /// Whether it can stand in deep water.
        deep: bool,
    },
}

/// What a tile of bridge costs to plan, against 16 for a tile of road: worth
/// it to save a detour about three times as long.
const BRIDGE_COST: u32 = 48;

/// A bridge over the water from a shore at (x, y), straight in a direction:
/// where it lands and how many tiles of water it crosses.
fn crossing(grid: &Grid, (x, y): (i32, i32), (dx, dy): (i32, i32), span: i32, deep: bool) -> Option<(usize, u32)> {
    for k in 1..=span + 1 {
        let (nx, ny) = (x + dx * k, y + dy * k);
        if !grid.in_bounds(nx, ny) {
            return None;
        }
        let i = grid.idx(nx, ny);
        if grid.walkable_i(i) {
            return (k > 1).then_some((i, k as u32 - 1));
        }
        match grid.terrain_i(i) {
            Terrain::Shallow => {}
            Terrain::Deep if deep => {}
            _ => return None,
        }
        if grid.building[i] != 0 {
            return None;
        }
    }
    None
}

impl Medium {
    #[inline]
    fn passable(self, grid: &Grid, i: usize) -> bool {
        match self {
            Medium::Land | Medium::Road | Medium::Bridge { .. } => grid.walkable_i(i),
            Medium::Water => grid.is_water_i(i),
            Medium::Shore => grid.walkable_i(i) || grid.terrain_i(i) == Terrain::Shallow,
        }
    }

    #[inline]
    pub fn passable_xy(self, grid: &Grid, x: i32, y: i32) -> bool {
        grid.in_bounds(x, y) && self.passable(grid, grid.idx(x, y))
    }
}

#[derive(Default)]
pub struct Pathfinder {
    g: Vec<u32>,
    parent: Vec<u32>,
    open_stamp: Vec<u32>,
    closed_stamp: Vec<u32>,
    stamp: u32,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
}

const DIRS: [(i32, i32, u32); 8] = [
    (1, 0, 10),
    (-1, 0, 10),
    (0, 1, 10),
    (0, -1, 10),
    (1, 1, 14),
    (1, -1, 14),
    (-1, 1, 14),
    (-1, -1, 14),
];

#[inline]
fn octile(ax: i32, ay: i32, bx: i32, by: i32) -> u32 {
    let dx = (ax - bx).abs();
    let dy = (ay - by).abs();
    (10 * (dx + dy) - 6 * dx.min(dy)) as u32
}

impl Pathfinder {
    pub fn new(n: usize) -> Self {
        Pathfinder {
            g: vec![0; n],
            parent: vec![0; n],
            open_stamp: vec![0; n],
            closed_stamp: vec![0; n],
            stamp: 0,
            heap: BinaryHeap::new(),
        }
    }

    /// Finds a path from `start` to `goal`. On success `out` holds the path
    /// reversed (next step last, start excluded). Returns the result and the
    /// number of expanded nodes, which callers charge against a tick budget.
    pub fn find(
        &mut self,
        grid: &Grid,
        start: (i32, i32),
        goal: (i32, i32),
        max_nodes: u32,
        out: &mut Vec<(i16, i16)>,
    ) -> (PathResult, u32) {
        self.find_in(grid, Medium::Land, start, goal, max_nodes, out)
    }

    /// Like `find`, over land or over water.
    pub fn find_in(
        &mut self,
        grid: &Grid,
        medium: Medium,
        start: (i32, i32),
        goal: (i32, i32),
        max_nodes: u32,
        out: &mut Vec<(i16, i16)>,
    ) -> (PathResult, u32) {
        out.clear();
        if start == goal {
            return (PathResult::Found, 0);
        }
        if !medium.passable_xy(grid, goal.0, goal.1) || !grid.in_bounds(start.0, start.1) {
            return (PathResult::Unreachable, 1);
        }
        let si = grid.idx(start.0, start.1);
        let gi = grid.idx(goal.0, goal.1);
        let (rs, rg) = match medium {
            Medium::Land | Medium::Road => (grid.region[si], grid.region[gi]),
            Medium::Water => (grid.sea.get(si).copied().unwrap_or(0), grid.sea.get(gi).copied().unwrap_or(0)),
            // other shores may be within reach
            Medium::Bridge { .. } | Medium::Shore => (0, 0),
        };
        if rs != 0 && rs != rg {
            return (PathResult::Unreachable, 1);
        }

        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.open_stamp.fill(0);
            self.closed_stamp.fill(0);
            self.stamp = 1;
        }
        let stamp = self.stamp;
        self.heap.clear();
        self.g[si] = 0;
        self.parent[si] = si as u32;
        self.open_stamp[si] = stamp;
        let h0 = octile(start.0, start.1, goal.0, goal.1);
        self.heap.push(Reverse((h0, si as u32)));
        let mut best = si;
        let mut best_h = h0;
        let mut expanded = 0u32;

        while let Some(Reverse((_, i))) = self.heap.pop() {
            let i = i as usize;
            if self.closed_stamp[i] == stamp {
                continue;
            }
            self.closed_stamp[i] = stamp;
            if i == gi {
                self.reconstruct(grid, si, gi, out);
                return (PathResult::Found, expanded);
            }
            expanded += 1;
            if expanded > max_nodes {
                break;
            }
            let (x, y) = grid.xy(i);
            let hi = octile(x, y, goal.0, goal.1);
            if hi < best_h {
                best_h = hi;
                best = i;
            }
            for &(dx, dy, base) in &DIRS {
                let (nx, ny) = (x + dx, y + dy);
                if !grid.in_bounds(nx, ny) {
                    continue;
                }
                let ni = grid.idx(nx, ny);
                if self.closed_stamp[ni] == stamp || !medium.passable(grid, ni) {
                    continue;
                }
                if dx != 0 && dy != 0 && (!medium.passable_xy(grid, x + dx, y) || !medium.passable_xy(grid, x, y + dy)) {
                    continue;
                }
                let cost = match medium {
                    Medium::Land => grid.move_cost_i(ni),
                    Medium::Road | Medium::Bridge { .. } => grid.road_cost_i(ni),
                    // boats go round the houses on stilts if they can
                    Medium::Water => if grid.building[ni] != 0 { 60 } else { 10 },
                    Medium::Shore => if grid.is_water_i(ni) { 9 } else { grid.move_cost_i(ni) },
                };
                let ng = self.g[i] + base * cost / 10;
                if self.open_stamp[ni] != stamp || ng < self.g[ni] {
                    self.g[ni] = ng;
                    self.parent[ni] = i as u32;
                    self.open_stamp[ni] = stamp;
                    self.heap.push(Reverse((ng + octile(nx, ny, goal.0, goal.1), ni as u32)));
                }
            }
            if let Medium::Bridge { span, deep } = medium {
                for &(dx, dy, _) in &DIRS[..4] {
                    let Some((ni, water)) = crossing(grid, (x, y), (dx, dy), span, deep) else { continue };
                    let ng = self.g[i] + water * BRIDGE_COST + grid.road_cost_i(ni);
                    if self.closed_stamp[ni] != stamp && (self.open_stamp[ni] != stamp || ng < self.g[ni]) {
                        self.g[ni] = ng;
                        self.parent[ni] = i as u32;
                        self.open_stamp[ni] = stamp;
                        let (nx, ny) = grid.xy(ni);
                        self.heap.push(Reverse((ng + octile(nx, ny, goal.0, goal.1), ni as u32)));
                    }
                }
            }
        }
        if best != si {
            self.reconstruct(grid, si, best, out);
            (PathResult::Partial, expanded)
        } else {
            (PathResult::Unreachable, expanded)
        }
    }

    fn reconstruct(&self, grid: &Grid, si: usize, end: usize, out: &mut Vec<(i16, i16)>) {
        let mut cur = end;
        while cur != si {
            let (mut x, mut y) = grid.xy(cur);
            cur = self.parent[cur] as usize;
            let from = grid.xy(cur);
            // a bridge is a single long step: every tile of it counts
            while (x, y) != from {
                out.push((x as i16, y as i16));
                x += (from.0 - x).signum();
                y += (from.1 - y).signum();
            }
        }
    }
}

/// Straight walkable line from `a` to `b` (Bresenham, no corner cutting).
/// On success `out` holds the reversed path, like `Pathfinder::find`.
pub fn line_path(grid: &Grid, a: (i32, i32), b: (i32, i32), out: &mut Vec<(i16, i16)>) -> bool {
    line_path_in(grid, Medium::Land, a, b, out)
}

/// Like `line_path`, over whatever a medium lets through.
pub fn line_path_in(grid: &Grid, medium: Medium, a: (i32, i32), b: (i32, i32), out: &mut Vec<(i16, i16)>) -> bool {
    out.clear();
    let (mut x, mut y) = a;
    let dx = (b.0 - a.0).abs();
    let dy = -(b.1 - a.1).abs();
    let sx = if a.0 < b.0 { 1 } else { -1 };
    let sy = if a.1 < b.1 { 1 } else { -1 };
    let mut err = dx + dy;
    while (x, y) != b {
        let (px, py) = (x, y);
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
        let open = |x: i32, y: i32| medium.passable_xy(grid, x, y);
        if !open(x, y) || (x != px && y != py && (!open(x, py) || !open(px, y))) {
            out.clear();
            return false;
        }
        out.push((x as i16, y as i16));
    }
    out.reverse();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_LAND;

    fn open_grid(w: i32, h: i32) -> Grid {
        let mut g = Grid::new(w, h);
        g.height.fill(H_LAND + 10);
        g
    }

    #[test]
    fn finds_path_around_wall() {
        let mut g = open_grid(20, 20);
        for y in 0..15 {
            let i = g.idx(10, y);
            g.height[i] = 10; // water wall with a gap at the bottom
        }
        g.compute_regions();
        let mut pf = Pathfinder::new(g.len());
        let mut out = Vec::new();
        let (res, _) = pf.find(&g, (2, 2), (18, 2), 10_000, &mut out);
        assert_eq!(res, PathResult::Found);
        assert_eq!(out.first().copied(), Some((18, 2)));
        assert!(out.iter().all(|&(x, y)| g.walkable(x as i32, y as i32)));
        assert!(out.iter().any(|&(_, y)| y >= 15), "must go around the wall");
    }

    #[test]
    fn boats_sail_around_islands_but_not_into_lakes() {
        // a sea with an island in the middle, and a lake cut off by land
        let mut g = Grid::new(30, 20);
        g.height.fill(10);
        for y in 5..15 {
            for x in 10..16 {
                let i = g.idx(x, y);
                g.height[i] = H_LAND + 10;
            }
        }
        for y in 0..20 {
            for x in 22..30 {
                let i = g.idx(x, y);
                g.height[i] = if (24..28).contains(&x) && (8..12).contains(&y) { 10 } else { H_LAND + 10 };
            }
        }
        g.compute_regions();
        let mut pf = Pathfinder::new(g.len());
        let mut out = Vec::new();
        let (res, _) = pf.find_in(&g, Medium::Water, (2, 10), (19, 10), 10_000, &mut out);
        assert_eq!(res, PathResult::Found);
        assert!(out.iter().all(|&(x, y)| g.terrain(x as i32, y as i32).is_water()));
        let (res, _) = pf.find_in(&g, Medium::Water, (2, 10), (25, 10), 10_000, &mut out);
        assert_eq!(res, PathResult::Unreachable, "the lake is another body of water");
        assert!(g.sea_size_at(g.idx(25, 10)) == 16 && g.sea_size_at(g.idx(2, 10)) > 300);
        assert_eq!(g.sea[g.idx(12, 8)], 0, "land is no sea");
    }

    #[test]
    fn bridges_cross_straight_where_the_water_is_narrow() {
        // two shores, eight tiles apart but for a narrows of four
        let mut g = open_grid(40, 30);
        for y in 0..30 {
            for x in 16..24 {
                let i = g.idx(x, y);
                if !(y == 20 && (x < 18 || x > 21)) {
                    g.height[i] = crate::terrain::H_SHALLOW + 5;
                }
            }
        }
        g.compute_regions();
        let mut pf = Pathfinder::new(g.len());
        let mut out = Vec::new();
        let (a, b) = ((8, 12), (32, 12));
        assert_eq!(pf.find_in(&g, Medium::Road, a, b, 10_000, &mut out).0, PathResult::Unreachable);
        assert_ne!(pf.find_in(&g, Medium::Bridge { span: 3, deep: false }, a, b, 10_000, &mut out).0, PathResult::Found);
        assert_eq!(pf.find_in(&g, Medium::Bridge { span: 6, deep: false }, a, b, 10_000, &mut out).0, PathResult::Found);
        let wet: Vec<_> = out.iter().filter(|&&(x, y)| g.is_water_i(g.idx(x as i32, y as i32))).collect();
        assert_eq!(wet.len(), 4, "{wet:?}");
        assert!(wet.iter().all(|p| p.1 == 20));
        let mut at = a;
        for &(x, y) in out.iter().rev() {
            let (x, y) = (x as i32, y as i32);
            assert!((x - at.0).abs() <= 1 && (y - at.1).abs() <= 1, "a gap at {at:?}");
            at = (x, y);
        }
        assert_eq!(at, b);
        // the deep is for master builders
        for y in 0..30 {
            let i = g.idx(19, y);
            g.height[i] = 10;
        }
        assert_ne!(pf.find_in(&g, Medium::Bridge { span: 6, deep: false }, a, b, 10_000, &mut out).0, PathResult::Found);
        assert_eq!(pf.find_in(&g, Medium::Bridge { span: 6, deep: true }, a, b, 10_000, &mut out).0, PathResult::Found);
    }

    #[test]
    fn rejects_other_islands() {
        let mut g = open_grid(20, 10);
        for y in 0..10 {
            let i = g.idx(10, y);
            g.height[i] = 10;
        }
        g.compute_regions();
        let mut pf = Pathfinder::new(g.len());
        let mut out = Vec::new();
        let (res, _) = pf.find(&g, (2, 2), (18, 2), 10_000, &mut out);
        assert_eq!(res, PathResult::Unreachable);
        assert!(!line_path(&g, (2, 2), (18, 2), &mut out));
        assert!(line_path(&g, (2, 2), (8, 7), &mut out));
        assert_eq!(out.first().copied(), Some((8, 7)));
    }
}
