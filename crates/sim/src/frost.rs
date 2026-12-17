//! Water that freezes over.
//!
//! When the year grows cold enough for the place, the shallows freeze from
//! the shore inwards, a ring a day, and lakes do so sooner than the sea. On
//! the ice anyone can walk: herds cross to the islands, armies march over
//! the straits, and boats stay where they are until the thaw. In spring the
//! ice thins and gives way, and whoever is still out on it has to swim.

use serde::{Deserialize, Serialize};

use crate::body::{self, State};
use crate::climate;
use crate::laws::Law;
use crate::season;
use crate::terrain::{Surface, Terrain};
use crate::world::World;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Frost {
    /// Thickness of the ice on each tile, 0 = open water. Empty if never laid out.
    pub ice: Vec<u8>,
    /// Tiles frozen now.
    pub frozen: u32,
    /// Most tiles ever frozen at once.
    pub most: u32,
}

/// Thickest that natural ice gets.
const THICK: u8 = 30;
/// Ice the gods lay down at once.
pub const GODLY: u8 = 60;
/// Thickness lost every day it does not freeze.
const MELT: u8 = 2;

/// Puts the saved ice back on the map after loading.
pub fn lay(w: &mut World) {
    let n = w.grid.len();
    if w.frost.ice.len() != n {
        w.frost.ice = vec![0; n];
    }
    w.grid.ice = w.frost.ice.clone();
}

fn set(w: &mut World, i: usize, t: u8) {
    if w.frost.ice.len() != w.grid.len() {
        lay(w);
    }
    let old = w.frost.ice[i];
    if old == t {
        return;
    }
    w.frost.ice[i] = t;
    w.grid.ice[i] = t;
    if (old == 0) != (t == 0) {
        w.regions_dirty = true;
        w.grid.mark_dirty_i(i);
        if t == 0 {
            w.frost.frozen = w.frost.frozen.saturating_sub(1);
        } else {
            w.frost.frozen += 1;
            w.frost.most = w.frost.most.max(w.frost.frozen);
        }
    }
}

/// Melts the ice on a tile at once.
pub fn melt(w: &mut World, i: usize) {
    if w.grid.iced(i) {
        set(w, i, 0);
    }
}

/// How cold the year must be for the water on a tile to freeze, or None if
/// it never does (the open sea).
pub fn freezing_point(w: &World, i: usize) -> Option<f32> {
    let t = w.grid.terrain_i(i);
    let lake = w.grid.sea_size_at(i) < crate::sea::MIN_SEA;
    if t == Terrain::Deep && !lake {
        return None;
    }
    let (dw, _) = climate::era_shift(w.era.era);
    let warm = w.climate.warmth.get(i).map_or(0.5, |&h| h as f32 / 255.0) + dw;
    // A lake in the cold lands freezes for a third of the year, one in the
    // north of the temperate ones for a few weeks, and further south never.
    // The sea, salt and stirred, freezes only along the coasts of the cold
    // lands (and further south in an age of frost).
    Some(0.62 + warm * 0.75 + if lake { 0.0 } else { 0.12 } + if t == Terrain::Deep { 0.12 } else { 0.0 })
}

/// Every day: the water freezes or thaws.
pub fn update_day(w: &mut World) {
    let on = w.laws.get(Law::Frost);
    let chill = season::chill(w);
    if w.frost.frozen == 0 && (!on || chill < 0.5) {
        return;
    }
    climate::fill(w);
    if w.frost.ice.len() != w.grid.len() {
        lay(w);
    }
    let boats: Vec<usize> = w.boats.iter().flatten().map(|b| b.tile()).filter(|&(x, y)| w.grid.in_bounds(x, y)).map(|(x, y)| w.grid.idx(x, y)).collect();
    let mut changes: Vec<(usize, u8)> = Vec::new();
    let g = &w.grid;
    for i in 0..g.len() {
        let cur = w.frost.ice[i];
        if !g.is_water_i(i) || g.surface[i].is_bridge() {
            if cur > 0 {
                changes.push((i, 0));
            }
            continue;
        }
        let cold = on && g.surface[i] == Surface::Natural && freezing_point(w, i).is_some_and(|p| chill > p);
        if cold {
            if cur > 0 {
                if cur < THICK {
                    changes.push((i, cur + 1));
                }
            } else if !boats.contains(&i) {
                // it creeps out from the shore, or from the ice already there
                let (x, y) = g.xy(i);
                let shore = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    g.in_bounds(nx, ny) && {
                        let j = g.idx(nx, ny);
                        !g.is_water_i(j) || w.frost.ice[j] > 0
                    }
                });
                if shore {
                    changes.push((i, 1));
                }
            }
        } else if cur > 0 {
            changes.push((i, cur.saturating_sub(MELT)));
        }
    }
    for (i, t) in changes {
        set(w, i, t);
    }
}

/// The gods freeze the water within reach, and chill whoever is there.
pub fn freeze(w: &mut World, cx: i32, cy: i32, r: i32) {
    for (x, y) in disc(cx, cy, r) {
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if w.grid.is_water_i(i) && !w.grid.surface[i].is_bridge() {
            set(w, i, GODLY);
        }
    }
    let reach = r as f32 + 0.5;
    let near: Vec<_> = w.units.iter().filter(|u| u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) <= reach * reach).map(|u| u.id).collect();
    for id in near {
        body::give(w, id, State::Chilled, crate::world::TICKS_PER_DAY * 3);
    }
}

/// The gods melt the ice within reach.
pub fn thaw(w: &mut World, cx: i32, cy: i32, r: i32) {
    for (x, y) in disc(cx, cy, r) {
        if w.grid.in_bounds(x, y) {
            let i = w.grid.idx(x, y);
            if w.grid.iced(i) {
                set(w, i, 0);
            }
        }
    }
    let reach = r as f32 + 0.5;
    let near: Vec<_> = w.units.iter().filter(|u| u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) <= reach * reach).map(|u| u.id).collect();
    for id in near {
        body::clear(w, id, State::Chilled);
    }
}

fn disc(cx: i32, cy: i32, r: i32) -> impl Iterator<Item = (i32, i32)> {
    (cy - r..=cy + r).flat_map(move |y| (cx - r..=cx + r).map(move |x| (x, y))).filter(move |&(x, y)| ((x - cx).pow(2) + (y - cy).pow(2)) as f32 <= (r as f32 + 0.5).powi(2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_SHALLOW;
    use crate::world::{TICKS_PER_DAY, TICKS_PER_YEAR};

    /// A cold land with a long lake across it.
    fn lake_world() -> World {
        let mut w = World::empty(40, 30, 3);
        for i in 0..w.grid.len() {
            let (x, y) = w.grid.xy(i);
            w.grid.height[i] = if (12..18).contains(&y) && (10..28).contains(&x) { H_SHALLOW + 10 } else { 130 };
        }
        w.grid.compute_regions();
        w.climate.warmth = vec![40; w.grid.len()];
        w.laws.set(Law::Frost, true);
        w
    }

    fn at_winter(w: &mut World) {
        // the coldest point of the year
        w.tick = (TICKS_PER_YEAR as f32 * 0.82) as u64 / TICKS_PER_DAY * TICKS_PER_DAY;
    }

    #[test]
    fn a_lake_freezes_from_the_shore_and_thaws_in_spring() {
        let mut w = lake_world();
        at_winter(&mut w);
        let mid = w.grid.idx(20, 14);
        update_day(&mut w);
        let edge = w.grid.idx(20, 12);
        assert!(w.grid.iced(edge), "the shore freezes first");
        assert!(!w.grid.iced(mid), "but not the middle on the first day");
        for _ in 0..6 {
            update_day(&mut w);
        }
        assert!(w.grid.iced(mid), "a few days on, it is frozen across");
        w.grid.compute_regions();
        assert_eq!(w.grid.region[w.grid.idx(20, 5)], w.grid.region[w.grid.idx(20, 25)], "and both banks are one land");
        // summer
        w.tick = TICKS_PER_YEAR / 2;
        for _ in 0..30 {
            update_day(&mut w);
        }
        assert_eq!(w.frost.frozen, 0, "summer melts it all");
        assert!(!w.grid.walkable_i(mid));
    }

    #[test]
    fn warm_lands_keep_their_water_open() {
        let mut w = lake_world();
        w.climate.warmth = vec![240; w.grid.len()];
        at_winter(&mut w);
        for _ in 0..20 {
            update_day(&mut w);
        }
        assert_eq!(w.frost.frozen, 0);
    }

    #[test]
    fn temperate_seas_stay_open_while_their_lakes_freeze_a_while() {
        // the same water, made a sea by joining it to a wide shallow bay
        let mut w = World::empty(80, 60, 3);
        for i in 0..w.grid.len() {
            let (x, _) = w.grid.xy(i);
            w.grid.height[i] = if x < 40 { H_SHALLOW + 10 } else { 130 };
        }
        w.grid.compute_regions();
        assert!(w.grid.sea_size_at(0) >= crate::sea::MIN_SEA);
        // the north of the temperate lands
        w.climate.warmth = vec![100; w.grid.len()];
        w.laws.set(Law::Frost, true);
        at_winter(&mut w);
        for _ in 0..20 {
            update_day(&mut w);
        }
        assert_eq!(w.frost.frozen, 0, "the sea stays open");
        let mut lake = lake_world();
        lake.climate.warmth = vec![100; lake.grid.len()];
        at_winter(&mut lake);
        update_day(&mut lake);
        assert!(lake.frost.frozen > 0, "but a lake freezes");
        // the south of the temperate lands
        let mut south = lake_world();
        south.climate.warmth = vec![140; south.grid.len()];
        at_winter(&mut south);
        update_day(&mut south);
        assert_eq!(south.frost.frozen, 0, "and further south, not even the lakes");
    }

    #[test]
    fn nothing_freezes_with_the_law_off_and_old_ice_melts() {
        let mut w = lake_world();
        at_winter(&mut w);
        freeze(&mut w, 20, 14, 3);
        assert!(w.frost.frozen > 0);
        w.laws.set(Law::Frost, false);
        for _ in 0..40 {
            update_day(&mut w);
        }
        assert_eq!(w.frost.frozen, 0);
    }

    #[test]
    fn boats_cannot_sail_the_ice_and_walkers_can() {
        let mut w = lake_world();
        freeze(&mut w, 20, 14, 2);
        let i = w.grid.idx(20, 14);
        assert!(w.grid.walkable_i(i) && !w.grid.sailable_i(i) && !w.grid.wet_i(i));
        thaw(&mut w, 20, 14, 2);
        assert!(!w.grid.walkable_i(i) && w.grid.sailable_i(i));
    }
}
