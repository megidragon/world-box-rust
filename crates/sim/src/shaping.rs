//! Shaping the map by hand.
//!
//! Walls of stone and of stakes that nobody gets past, trenches that fill
//! with water once they reach the sea, erasers that take away one thing and
//! leave the rest, a brush that moves the borders of the towns, and patches
//! of land copied from one place and laid down in another.

use serde::{Deserialize, Serialize};

use crate::civ;
use crate::climate;
use crate::geology;
use crate::powers::set_height;
use crate::roads;
use crate::terrain::{Biome, Flora, H_SHALLOW, Surface, Terrain};
use crate::world::World;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Shaping {
    /// Dry trenches still waiting for the water.
    pub ditches: Vec<u32>,
    /// Stretches of wall and palisade ever raised.
    pub walls: u32,
    /// Trench tiles the water has filled.
    pub flooded: u32,
    /// Tiles moved from one border to another by hand.
    pub moved: u32,
}

/// What an eraser takes away; the rest stays as it was.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eraser {
    /// Grass, berry bushes and crops.
    Sickle,
    /// Trees, saplings and palisades.
    Axe,
    /// Lodes and stone walls.
    Pick,
    /// Fire, ash, lava, ice and trenches: it dries and cleans.
    Sponge,
    /// Only the biome, back to the one the weather wants there.
    Spade,
    /// Buildings, roads, bridges, walls, trenches and fields.
    Demolish,
}

impl Eraser {
    pub const ALL: [Eraser; 6] = [Eraser::Sickle, Eraser::Axe, Eraser::Pick, Eraser::Sponge, Eraser::Spade, Eraser::Demolish];
}

/// Land a wall or a trench can go on.
fn open_ground(w: &World, i: usize) -> bool {
    let g = &w.grid;
    matches!(g.terrain_i(i), Terrain::Sand | Terrain::Land | Terrain::Hills | Terrain::Mountain)
        && g.building[i] == 0
        && !matches!(g.surface[i], Surface::Lava | Surface::Bridge | Surface::StoneBridge)
}

fn disc(cx: i32, cy: i32, r: i32) -> impl Iterator<Item = (i32, i32)> {
    (cy - r..=cy + r).flat_map(move |y| (cx - r..=cx + r).map(move |x| (x, y))).filter(move |&(x, y)| ((x - cx).pow(2) + (y - cy).pow(2)) as f32 <= (r as f32 + 0.5).powi(2))
}

fn tiles(w: &World, cx: i32, cy: i32, r: i32) -> Vec<usize> {
    disc(cx, cy, r).filter(|&(x, y)| w.grid.in_bounds(x, y)).map(|(x, y)| w.grid.idx(x, y)).collect()
}

fn set_surface(w: &mut World, i: usize, s: Surface) {
    let g = &mut w.grid;
    if g.surface[i] == s {
        return;
    }
    if g.surface[i].blocks() || s.blocks() || g.surface[i] == Surface::Lava {
        w.regions_dirty = true;
    }
    g.surface[i] = s;
    g.surface_timer[i] = 0;
    if s.blocks() {
        g.flora[i] = Flora::None;
        g.flora_stage[i] = 0;
        g.fire[i] = 0;
    }
    g.mark_dirty_i(i);
}

/// Raises a wall of stone, or a palisade, over the land within reach.
pub fn wall(w: &mut World, cx: i32, cy: i32, r: i32, s: Surface) {
    debug_assert!(matches!(s, Surface::Wall | Surface::Palisade));
    for i in tiles(w, cx, cy, r) {
        if open_ground(w, i) && w.grid.surface[i] != s {
            set_surface(w, i, s);
            w.shaping.walls += 1;
        }
    }
}

/// Digs a trench over the land within reach. It stays dry until it touches
/// water; then the water runs in, a stretch a day.
pub fn dig(w: &mut World, cx: i32, cy: i32, r: i32) {
    for i in tiles(w, cx, cy, r) {
        if open_ground(w, i) && w.grid.terrain_i(i) != Terrain::Mountain && w.grid.surface[i] != Surface::Ditch {
            set_surface(w, i, Surface::Ditch);
            geology::lose(w, i);
            w.shaping.ditches.push(i as u32);
        }
    }
}

/// Every day: water runs into the trenches that touch it.
pub fn update_day(w: &mut World) {
    if w.shaping.ditches.is_empty() {
        return;
    }
    let g = &w.grid;
    w.shaping.ditches.retain(|&i| g.surface[i as usize] == Surface::Ditch);
    let wet: Vec<usize> = w
        .shaping
        .ditches
        .iter()
        .map(|&i| i as usize)
        .filter(|&i| {
            let (x, y) = g.xy(i);
            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| g.in_bounds(x + dx, y + dy) && g.is_water_i(g.idx(x + dx, y + dy)))
        })
        .collect();
    for i in wet {
        flood(w, i);
    }
}

fn flood(w: &mut World, i: usize) {
    w.grid.surface[i] = Surface::Natural;
    let h = H_SHALLOW + 12;
    set_height(w, i, h.min(w.grid.height[i]));
    if !w.grid.is_water_i(i) {
        set_height(w, i, h);
    }
    w.regions_dirty = true;
    w.shaping.flooded += 1;
    w.shaping.ditches.retain(|&d| d as usize != i);
}

/// A wall knocked down by a quake or a blast.
pub fn knock(w: &mut World, i: usize) {
    if matches!(w.grid.surface[i], Surface::Wall | Surface::Palisade) {
        set_surface(w, i, Surface::Natural);
    }
}

/// Takes away only what the eraser is for.
pub fn erase(w: &mut World, e: Eraser, cx: i32, cy: i32, r: i32) {
    for i in tiles(w, cx, cy, r) {
        erase_tile(w, e, i);
    }
}

fn erase_tile(w: &mut World, e: Eraser, i: usize) {
    let s = w.grid.surface[i];
    match e {
        Eraser::Sickle => {
            let g = &mut w.grid;
            if matches!(g.flora[i], Flora::Grass | Flora::Bush | Flora::Crop) {
                g.flora[i] = Flora::None;
                g.flora_stage[i] = 0;
                g.mark_dirty_i(i);
            }
        }
        Eraser::Axe => {
            let g = &mut w.grid;
            if matches!(g.flora[i], Flora::Tree | Flora::Sapling) {
                g.flora[i] = Flora::None;
                g.flora_stage[i] = 0;
                g.mark_dirty_i(i);
            }
            if s == Surface::Palisade {
                set_surface(w, i, Surface::Natural);
            }
        }
        Eraser::Pick => {
            geology::lose(w, i);
            if s == Surface::Wall {
                set_surface(w, i, Surface::Natural);
            }
        }
        Eraser::Sponge => {
            w.grid.fire[i] = 0;
            if matches!(s, Surface::Ash | Surface::Lava | Surface::Ditch) {
                set_surface(w, i, Surface::Natural);
            }
            crate::frost::melt(w, i);
        }
        Eraser::Spade => {
            if !w.grid.is_water_i(i) {
                let b = climate::best(w, i);
                if w.grid.biome[i] != b {
                    w.grid.biome[i] = b;
                    let (x, y) = w.grid.xy(i);
                    w.grid.mark_dirty(x, y);
                }
            }
        }
        Eraser::Demolish => {
            let b = w.grid.building[i];
            if b != 0 {
                civ::destroy_building(w, b - 1);
            }
            match s {
                Surface::Road | Surface::Paved | Surface::Bridge | Surface::StoneBridge => {
                    roads::collapse(&mut w.grid, i);
                    w.grid.mark_dirty_i(i);
                    w.regions_dirty = true;
                }
                Surface::Wall | Surface::Palisade | Surface::Ditch => set_surface(w, i, Surface::Natural),
                Surface::Farmland => {
                    if w.grid.flora[i] == Flora::Crop {
                        w.grid.flora[i] = Flora::None;
                        w.grid.flora_stage[i] = 0;
                    }
                    set_surface(w, i, Surface::Natural);
                }
                _ => {}
            }
        }
    }
}

/// Paints the border of the town under (cx, cy) over the land within
/// reach, even if it was a neighbour's; their houses stay theirs. False if
/// there is no town there.
pub fn claim(w: &mut World, cx: i32, cy: i32, r: i32) -> bool {
    let Some(cid) = w.city_at(cx, cy) else { return false };
    claim_for(w, cid, cx, cy, r);
    true
}

/// Paints the border of a given town over the land within reach: a stroke
/// that began on its land keeps working for it wherever it goes.
pub fn claim_for(w: &mut World, cid: u32, cx: i32, cy: i32, r: i32) {
    if w.city(cid).is_none() {
        return;
    }
    let me = cid + 1;
    for i in tiles(w, cx, cy, r) {
        let g = &w.grid;
        if g.owner[i] == me || g.terrain_i(i) == Terrain::Deep {
            continue;
        }
        let b = g.building[i];
        if b != 0 && w.building(b - 1).is_some_and(|b| b.city != cid) {
            continue;
        }
        w.grid.owner[i] = me;
        w.grid.mark_dirty_i(i);
        w.shaping.moved += 1;
    }
}

/// Cuts the land within reach away from whatever town held it, save the
/// ground under its buildings.
pub fn cede(w: &mut World, cx: i32, cy: i32, r: i32) {
    for i in tiles(w, cx, cy, r) {
        let g = &mut w.grid;
        if g.owner[i] != 0 && g.building[i] == 0 {
            g.owner[i] = 0;
            g.mark_dirty_i(i);
            w.shaping.moved += 1;
        }
    }
}

/// A square of land taken from the map, to lay down somewhere else.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub side: i32,
    pub height: Vec<u8>,
    pub biome: Vec<Biome>,
    pub moisture: Vec<u8>,
    pub flora: Vec<Flora>,
    pub stage: Vec<u8>,
    /// Walls, palisades and trenches go with it; anything else does not.
    pub works: Vec<Surface>,
}

/// Widest patch that can be copied, in tiles from the middle.
pub const MAX_PATCH: i32 = 12;

/// Copies the square of land around (cx, cy). Tiles beyond the map come as
/// deep sea.
pub fn copy(w: &World, cx: i32, cy: i32, r: i32) -> Patch {
    let r = r.clamp(1, MAX_PATCH);
    let side = 2 * r + 1;
    let n = (side * side) as usize;
    let mut p = Patch {
        side,
        height: vec![0; n],
        biome: vec![Biome::Temperate; n],
        moisture: vec![128; n],
        flora: vec![Flora::None; n],
        stage: vec![0; n],
        works: vec![Surface::Natural; n],
    };
    let g = &w.grid;
    for k in 0..n {
        let (x, y) = (cx - r + k as i32 % side, cy - r + k as i32 / side);
        if !g.in_bounds(x, y) {
            continue;
        }
        let i = g.idx(x, y);
        p.height[k] = g.height[i];
        p.biome[k] = g.biome[i];
        p.moisture[k] = g.moisture[i];
        p.flora[k] = g.flora[i];
        p.stage[k] = g.flora_stage[i];
        if g.surface[i].blocks() {
            p.works[k] = g.surface[i];
        }
    }
    p
}

/// Lays a copied patch down with its middle on (cx, cy). Towns are spared:
/// tiles under a building keep what they had.
pub fn paste(w: &mut World, p: &Patch, cx: i32, cy: i32) {
    let r = p.side / 2;
    for k in 0..p.height.len() {
        let (x, y) = (cx - r + k as i32 % p.side, cy - r + k as i32 / p.side);
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if w.grid.building[i] != 0 {
            continue;
        }
        if w.grid.surface[i].blocks() && p.works[k] == Surface::Natural {
            set_surface(w, i, Surface::Natural);
        }
        set_height(w, i, p.height[k]);
        let g = &mut w.grid;
        g.biome[i] = p.biome[k];
        g.moisture[i] = p.moisture[k];
        if matches!(g.terrain_i(i), Terrain::Land | Terrain::Hills) && g.surface[i] == Surface::Natural && g.lode[i] == 0 {
            g.flora[i] = p.flora[k];
            g.flora_stage[i] = p.stage[k];
        } else if g.surface[i] == Surface::Natural {
            g.flora[i] = Flora::None;
            g.flora_stage[i] = 0;
        }
        g.mark_dirty(x, y);
        if p.works[k].blocks() && open_ground(w, i) {
            set_surface(w, i, p.works[k]);
            if p.works[k] == Surface::Ditch {
                w.shaping.ditches.push(i as u32);
            }
        }
    }
    w.regions_dirty = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_SHALLOW;

    /// Flat land, with the sea along the left edge.
    fn coast() -> World {
        let mut w = World::empty(40, 30, 4);
        for i in 0..w.grid.len() {
            let (x, _) = w.grid.xy(i);
            w.grid.height[i] = if x < 4 { H_SHALLOW + 5 } else { 130 };
        }
        w.grid.compute_regions();
        w
    }

    #[test]
    fn a_wall_splits_the_land_in_two() {
        let mut w = coast();
        for y in 0..30 {
            wall(&mut w, 20, y, 0, Surface::Wall);
        }
        w.grid.compute_regions();
        let (a, b) = (w.grid.region[w.grid.idx(10, 10)], w.grid.region[w.grid.idx(30, 10)]);
        assert!(a != 0 && b != 0 && a != b, "the two sides are cut off");
        assert!(!w.grid.walkable(20, 10));
        erase(&mut w, Eraser::Pick, 20, 10, 0);
        w.grid.compute_regions();
        assert_eq!(w.grid.region[w.grid.idx(10, 10)], w.grid.region[w.grid.idx(30, 10)], "a gap opens it again");
    }

    #[test]
    fn a_trench_fills_from_the_sea_a_stretch_a_day() {
        let mut w = coast();
        for x in 4..12 {
            dig(&mut w, x, 15, 0);
        }
        let far = w.grid.idx(11, 15);
        assert_eq!(w.grid.surface[far], Surface::Ditch);
        update_day(&mut w);
        assert!(w.grid.is_water_i(w.grid.idx(4, 15)), "the end at the shore fills");
        assert!(!w.grid.is_water_i(far), "but not the far end yet");
        for _ in 0..10 {
            update_day(&mut w);
        }
        assert!(w.grid.is_water_i(far), "a week on, the water has run all along");
        assert!(w.shaping.ditches.is_empty());
        assert_eq!(w.shaping.flooded, 8);
    }

    #[test]
    fn a_trench_far_from_water_stays_dry() {
        let mut w = coast();
        dig(&mut w, 25, 15, 1);
        for _ in 0..10 {
            update_day(&mut w);
        }
        assert_eq!(w.grid.surface[w.grid.idx(25, 15)], Surface::Ditch);
        assert!(!w.grid.walkable(25, 15));
    }

    #[test]
    fn each_eraser_takes_only_its_own() {
        let mut w = coast();
        let i = w.grid.idx(20, 20);
        geology::bury(&mut w, i, geology::Mineral::Iron);
        w.grid.flora[i] = Flora::Tree;
        erase(&mut w, Eraser::Sickle, 20, 20, 0);
        assert_eq!(w.grid.flora[i], Flora::Tree, "the sickle leaves trees");
        erase(&mut w, Eraser::Axe, 20, 20, 0);
        assert_eq!(w.grid.flora[i], Flora::None);
        assert!(w.grid.lode[i] != 0, "the axe leaves the lode");
        erase(&mut w, Eraser::Pick, 20, 20, 0);
        assert_eq!(w.grid.lode[i], 0);
        w.grid.surface[i] = Surface::Ash;
        erase(&mut w, Eraser::Demolish, 20, 20, 0);
        assert_eq!(w.grid.surface[i], Surface::Ash, "demolishing leaves the ash");
        erase(&mut w, Eraser::Sponge, 20, 20, 0);
        assert_eq!(w.grid.surface[i], Surface::Natural);
    }

    #[test]
    fn a_copied_patch_is_laid_down_elsewhere() {
        let mut w = coast();
        let i = w.grid.idx(10, 10);
        w.grid.height[i] = 210;
        w.grid.biome[i] = Biome::Cold;
        wall(&mut w, 11, 10, 0, Surface::Palisade);
        let p = copy(&w, 10, 10, 2);
        paste(&mut w, &p, 30, 20);
        let j = w.grid.idx(30, 20);
        assert_eq!(w.grid.height[j], 210);
        assert_eq!(w.grid.biome[j], Biome::Cold);
        assert_eq!(w.grid.surface[w.grid.idx(31, 20)], Surface::Palisade);
        assert_eq!(copy(&w, 30, 20, 2), p, "and copying it back gives the same");
    }
}
