//! The tile map, stored as a struct of arrays for cache-friendly sweeps.

use serde::{Deserialize, Serialize};

use crate::rng::Rng;
use crate::terrain::{Flora, Surface, Terrain};

/// Side of a render chunk, in tiles. The renderer redraws whole chunks.
pub const CHUNK: i32 = 32;

#[derive(Serialize, Deserialize)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    pub height: Vec<u8>,
    pub biome: Vec<crate::terrain::Biome>,
    pub moisture: Vec<u8>,
    pub surface: Vec<Surface>,
    pub surface_timer: Vec<u8>,
    pub flora: Vec<Flora>,
    pub flora_stage: Vec<u8>,
    /// Remaining burn time; 0 = not burning.
    pub fire: Vec<u8>,
    /// City index + 1; 0 = unclaimed.
    pub owner: Vec<u32>,
    /// Building index + 1; 0 = empty.
    pub building: Vec<u32>,
    /// Tick until which a worker has reserved this tile.
    pub claim: Vec<u32>,
    /// 4-connected walkable component id; 0 = not walkable.
    pub region: Vec<u32>,
    /// Walkable tiles, counted with the regions (0 until they are).
    #[serde(skip)]
    pub land: u32,
    /// 4-connected body of water id; 0 on dry land. Rebuilt with the regions.
    #[serde(skip)]
    pub sea: Vec<u32>,
    /// Tiles in each body of water, indexed by its id.
    #[serde(skip)]
    pub sea_size: Vec<u32>,
    /// Mineral of the lode on each tile, plus one; 0 = none. Kept in step with
    /// `World::earth`.
    #[serde(skip)]
    pub lode: Vec<u8>,
    /// Thickness of the ice over the water, 0 = open water. Kept in step with
    /// `World::frost`, and empty until the frost is laid out.
    #[serde(skip)]
    pub ice: Vec<u8>,
    pub chunks_x: i32,
    pub chunks_y: i32,
    /// Render chunks to redraw; rebuilt after loading a save.
    #[serde(skip)]
    pub dirty: Vec<bool>,
}

impl Grid {
    pub fn new(w: i32, h: i32) -> Self {
        let n = (w * h) as usize;
        let chunks_x = (w + CHUNK - 1) / CHUNK;
        let chunks_y = (h + CHUNK - 1) / CHUNK;
        Grid {
            w,
            h,
            height: vec![0; n],
            biome: vec![crate::terrain::Biome::Temperate; n],
            moisture: vec![128; n],
            surface: vec![Surface::Natural; n],
            surface_timer: vec![0; n],
            flora: vec![Flora::None; n],
            flora_stage: vec![0; n],
            fire: vec![0; n],
            owner: vec![0; n],
            building: vec![0; n],
            claim: vec![0; n],
            region: vec![0; n],
            land: 0,
            sea: vec![0; n],
            sea_size: vec![0],
            lode: vec![0; n],
            ice: Vec::new(),
            chunks_x,
            chunks_y,
            dirty: vec![true; (chunks_x * chunks_y) as usize],
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.height.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.height.is_empty()
    }

    #[inline]
    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }

    #[inline]
    pub fn xy(&self, i: usize) -> (i32, i32) {
        ((i as i32) % self.w, (i as i32) / self.w)
    }

    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    #[inline]
    pub fn terrain_i(&self, i: usize) -> Terrain {
        Terrain::from_height(self.height[i])
    }

    #[inline]
    pub fn terrain(&self, x: i32, y: i32) -> Terrain {
        self.terrain_i(self.idx(x, y))
    }

    #[inline]
    pub fn walkable_i(&self, i: usize) -> bool {
        let t = self.terrain_i(i);
        let s = self.surface[i];
        (!t.is_water() || s.is_bridge() || self.iced(i)) && t != Terrain::Peak && s != Surface::Lava && !s.blocks()
    }

    /// Water frozen hard enough to walk on.
    #[inline]
    pub fn iced(&self, i: usize) -> bool {
        self.ice.get(i).is_some_and(|&t| t > 0)
    }

    /// Water a boat can sail: not frozen over.
    #[inline]
    pub fn sailable_i(&self, i: usize) -> bool {
        self.is_water_i(i) && !self.iced(i)
    }

    /// Water that soaks whoever stands on it (not under a bridge or the ice).
    #[inline]
    pub fn wet_i(&self, i: usize) -> bool {
        self.is_water_i(i) && !self.surface[i].is_bridge() && !self.iced(i)
    }

    #[inline]
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        self.in_bounds(x, y) && self.walkable_i(self.idx(x, y))
    }

    /// Movement cost of entering a tile (10 = open ground).
    #[inline]
    pub fn move_cost_i(&self, i: usize) -> u32 {
        // cheaper than the straight line reckons, so that roads are followed
        match self.surface[i] {
            Surface::Road | Surface::Bridge => return 7,
            Surface::Paved | Surface::StoneBridge => return 6,
            _ => {}
        }
        let base = match self.terrain_i(i) {
            _ if self.iced(i) => 13,
            Terrain::Sand => 11,
            Terrain::Hills => 16,
            Terrain::Mountain => 40,
            Terrain::Land if self.biome[i] == crate::terrain::Biome::Marsh => 14,
            _ => 10,
        };
        let veg = if self.flora[i] == Flora::Tree { 3 } else { 0 };
        let bld = if self.building[i] != 0 { 12 } else { 0 };
        base + veg + bld
    }

    /// Cost of taking a road over a tile, against 7 for one already there.
    pub fn road_cost_i(&self, i: usize) -> u32 {
        if self.surface[i].is_road() {
            return 7;
        }
        let ground = match self.terrain_i(i) {
            Terrain::Hills => 22,
            Terrain::Mountain => 45,
            Terrain::Land if self.biome[i] == crate::terrain::Biome::Marsh => 20,
            _ => 16,
        };
        let way = if self.building[i] != 0 || self.lode[i] != 0 {
            30
        } else if self.surface[i] == Surface::Farmland {
            14
        } else if self.flora[i] == Flora::Tree {
            2
        } else {
            0
        };
        ground + way
    }

    /// Ground where houses can stand.
    #[inline]
    pub fn buildable_i(&self, i: usize, allow_hills: bool) -> bool {
        let t = self.terrain_i(i);
        let ground_ok = matches!(t, Terrain::Land | Terrain::Sand) || (allow_hills && t == Terrain::Hills);
        ground_ok && self.surface[i] == Surface::Natural && self.building[i] == 0 && self.fire[i] == 0 && self.lode[i] == 0
    }

    /// Marks the render chunks around a tile as needing a redraw. Tiles are
    /// drawn with knowledge of their neighbours, so the 3x3 area is touched.
    pub fn mark_dirty(&mut self, x: i32, y: i32) {
        let x0 = (x - 1).max(0) / CHUNK;
        let x1 = (x + 1).min(self.w - 1) / CHUNK;
        let y0 = (y - 1).max(0) / CHUNK;
        let y1 = (y + 1).min(self.h - 1) / CHUNK;
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                self.dirty[(cy * self.chunks_x + cx) as usize] = true;
            }
        }
    }

    #[inline]
    pub fn mark_dirty_i(&mut self, i: usize) {
        let (x, y) = self.xy(i);
        self.mark_dirty(x, y);
    }

    pub fn mark_all_dirty(&mut self) {
        self.dirty.fill(true);
    }

    /// Recomputes 4-connected walkable regions, used to reject impossible
    /// paths (e.g. to another island) without running A*.
    pub fn compute_regions(&mut self) {
        self.region.fill(0);
        self.land = (0..self.len()).filter(|&i| self.walkable_i(i)).count() as u32;
        let mut next = 1u32;
        let mut stack: Vec<u32> = Vec::new();
        self.compute_seas(&mut stack);
        for start in 0..self.len() {
            if self.region[start] != 0 || !self.walkable_i(start) {
                continue;
            }
            self.region[start] = next;
            stack.push(start as u32);
            while let Some(i) = stack.pop() {
                let (x, y) = self.xy(i as usize);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if !self.in_bounds(nx, ny) {
                        continue;
                    }
                    let n = self.idx(nx, ny);
                    if self.region[n] == 0 && self.walkable_i(n) {
                        self.region[n] = next;
                        stack.push(n as u32);
                    }
                }
            }
            next += 1;
        }
    }

    /// Labels the bodies of water and measures them (oceans vs ponds).
    fn compute_seas(&mut self, stack: &mut Vec<u32>) {
        self.sea.clear();
        self.sea.resize(self.len(), 0);
        self.sea_size.clear();
        self.sea_size.push(0);
        let mut next = 1u32;
        for start in 0..self.len() {
            if self.sea[start] != 0 || !self.terrain_i(start).is_water() {
                continue;
            }
            let mut size = 1;
            self.sea[start] = next;
            stack.push(start as u32);
            while let Some(i) = stack.pop() {
                let (x, y) = self.xy(i as usize);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if !self.in_bounds(nx, ny) {
                        continue;
                    }
                    let n = self.idx(nx, ny);
                    if self.sea[n] == 0 && self.terrain_i(n).is_water() {
                        self.sea[n] = next;
                        size += 1;
                        stack.push(n as u32);
                    }
                }
            }
            self.sea_size.push(size);
            next += 1;
        }
    }

    /// Size of the body of water a tile belongs to (0 on land).
    #[inline]
    pub fn sea_size_at(&self, i: usize) -> u32 {
        self.sea.get(i).and_then(|&s| self.sea_size.get(s as usize)).copied().unwrap_or(0)
    }

    #[inline]
    pub fn is_water_i(&self, i: usize) -> bool {
        self.terrain_i(i).is_water()
    }

    /// Counts tiles in the square of radius `r` around (x, y) matching `pred`.
    pub fn count_around(&self, x: i32, y: i32, r: i32, mut pred: impl FnMut(usize) -> bool) -> u32 {
        let mut n = 0;
        for yy in (y - r).max(0)..=(y + r).min(self.h - 1) {
            for xx in (x - r).max(0)..=(x + r).min(self.w - 1) {
                if pred(self.idx(xx, yy)) {
                    n += 1;
                }
            }
        }
        n
    }
}

/// The k-th tile (0 <= k < 8r) on the square ring of radius r, clockwise from the top-left.
#[inline]
pub fn ring_point(r: i32, k: i32) -> (i32, i32) {
    let side = 2 * r;
    match k / side {
        0 => (-r + k, -r),
        1 => (r, -r + (k - side)),
        2 => (r - (k - 2 * side), r),
        _ => (-r, r - (k - 3 * side)),
    }
}

/// Searches outward in square rings (nearest first, random start per ring)
/// for a tile matching `pred`.
pub fn search_ring(
    g: &Grid,
    rng: &mut Rng,
    cx: i32,
    cy: i32,
    max_r: i32,
    mut pred: impl FnMut(&Grid, usize, i32, i32) -> bool,
) -> Option<(i32, i32)> {
    if g.in_bounds(cx, cy) && pred(g, g.idx(cx, cy), cx, cy) {
        return Some((cx, cy));
    }
    for r in 1..=max_r {
        let n = 8 * r;
        let off = rng.below(n as u32) as i32;
        for k in 0..n {
            let (dx, dy) = ring_point(r, (k + off) % n);
            let (x, y) = (cx + dx, cy + dy);
            if !g.in_bounds(x, y) {
                continue;
            }
            if pred(g, g.idx(x, y), x, y) {
                return Some((x, y));
            }
        }
    }
    None
}

/// Nearest walkable tile within `max_r` of (x, y).
/// Closest water tile to (x, y) within `max_r`, for swimmers.
pub fn nearest_water(g: &Grid, x: i32, y: i32, max_r: i32) -> Option<(i32, i32)> {
    let wet = |x: i32, y: i32| g.in_bounds(x, y) && g.is_water_i(g.idx(x, y));
    if wet(x, y) {
        return Some((x, y));
    }
    for r in 1..=max_r {
        for k in 0..8 * r {
            let (dx, dy) = ring_point(r, k);
            if wet(x + dx, y + dy) {
                return Some((x + dx, y + dy));
            }
        }
    }
    None
}

pub fn nearest_walkable(g: &Grid, x: i32, y: i32, max_r: i32) -> Option<(i32, i32)> {
    if g.walkable(x, y) {
        return Some((x, y));
    }
    for r in 1..=max_r {
        for k in 0..8 * r {
            let (dx, dy) = ring_point(r, k);
            if g.walkable(x + dx, y + dy) {
                return Some((x + dx, y + dy));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_covers_every_tile_once() {
        for r in 1..6 {
            let mut seen = std::collections::HashSet::new();
            for k in 0..8 * r {
                let p = ring_point(r, k);
                assert_eq!(p.0.abs().max(p.1.abs()), r);
                assert!(seen.insert(p));
            }
            assert_eq!(seen.len(), (8 * r) as usize);
        }
    }
}
