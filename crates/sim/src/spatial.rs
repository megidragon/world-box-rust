//! Uniform bucket grid for "who is near this point" queries, rebuilt every tick.

use crate::unit::UnitStore;

pub const CELL: i32 = 8;

#[derive(Default)]
pub struct SpatialGrid {
    cw: i32,
    ch: i32,
    starts: Vec<u32>,
    fill: Vec<u32>,
    items: Vec<u32>,
}

impl SpatialGrid {
    pub fn new(w: i32, h: i32) -> Self {
        let cw = (w + CELL - 1) / CELL;
        let ch = (h + CELL - 1) / CELL;
        let n = (cw * ch) as usize;
        SpatialGrid { cw, ch, starts: vec![0; n + 1], fill: vec![0; n + 1], items: Vec::new() }
    }

    #[inline]
    fn cell_of(&self, x: f32, y: f32) -> usize {
        let cx = ((x as i32).max(0) / CELL).min(self.cw - 1);
        let cy = ((y as i32).max(0) / CELL).min(self.ch - 1);
        (cy * self.cw + cx) as usize
    }

    pub fn rebuild(&mut self, units: &UnitStore) {
        let n = (self.cw * self.ch) as usize;
        self.starts.fill(0);
        for u in units.iter() {
            let c = self.cell_of(u.x, u.y);
            self.starts[c + 1] += 1;
        }
        for i in 0..n {
            self.starts[i + 1] += self.starts[i];
        }
        self.items.clear();
        self.items.resize(self.starts[n] as usize, 0);
        self.fill.copy_from_slice(&self.starts);
        for u in units.iter() {
            let c = self.cell_of(u.x, u.y);
            self.items[self.fill[c] as usize] = u.id.idx;
            self.fill[c] += 1;
        }
    }

    /// Calls `f` with the slot index of every unit in the cells overlapping
    /// the circle; callers check the exact distance themselves.
    pub fn for_each_near(&self, x: f32, y: f32, r: f32, mut f: impl FnMut(u32)) {
        let cx0 = (((x - r) as i32).max(0) / CELL).min(self.cw - 1);
        let cx1 = (((x + r) as i32).max(0) / CELL).min(self.cw - 1);
        let cy0 = (((y - r) as i32).max(0) / CELL).min(self.ch - 1);
        let cy1 = (((y + r) as i32).max(0) / CELL).min(self.ch - 1);
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                let c = (cy * self.cw + cx) as usize;
                for k in self.starts[c]..self.starts[c + 1] {
                    f(self.items[k as usize]);
                }
            }
        }
    }
}
