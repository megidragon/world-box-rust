//! What wind and water do to the land, and what lies under it.
//!
//! The sea gnaws at the headlands and fills the sheltered coves, a grain at a
//! time. It never cuts a land in two nor joins two of them, and it only gives
//! back what it took, so the coasts move while the map stays the same. Slopes
//! too steep for what grows on them crumble until they come to rest: woods
//! hold them, bare hills do not.
//!
//! Lodes of iron, gold, salt and gems crop out where the ground suits them.
//! Miners empty them load by load, and over the years new ones come to light.

use serde::{Deserialize, Serialize};

use crate::civ;
use crate::crafts;
use crate::ecology::NEIGHBORS8;
use crate::era::Era;
use crate::events::LogKind;
use crate::grid::Grid;
use crate::laws::Law;
use crate::powers::set_height;
use crate::rng::{Rng, hash2};
use crate::society::{self, Custom};
use crate::terrain::*;
use crate::trade;
use crate::unit::{Resource, Unit};
use crate::world::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mineral {
    Iron,
    Gold,
    Salt,
    Gems,
}

pub const MINERALS: [Mineral; 4] = [Mineral::Iron, Mineral::Gold, Mineral::Salt, Mineral::Gems];

impl Mineral {
    pub fn name(self) -> &'static str {
        match self {
            Mineral::Iron => "hierro",
            Mineral::Gold => "oro",
            Mineral::Salt => "sal",
            Mineral::Gems => "gemas",
        }
    }

    /// The fewest and the most loads a lode holds.
    fn loads(self) -> (i32, i32) {
        match self {
            Mineral::Iron => (20, 46),
            Mineral::Gold => (15, 36),
            Mineral::Salt => (25, 61),
            Mineral::Gems => (8, 21),
        }
    }

    /// How readily it crops out on a tile, against iron on a mountain.
    fn odds(self, t: Terrain, b: Biome) -> f32 {
        let dry = matches!(b, Biome::Arid | Biome::Savanna);
        match (self, t) {
            (Mineral::Iron, Terrain::Mountain) => 1.0,
            (Mineral::Iron, Terrain::Hills) => 0.5,
            (Mineral::Gold, Terrain::Mountain) => 0.3,
            (Mineral::Gold, Terrain::Hills) => if dry { 0.4 } else { 0.15 },
            (Mineral::Gems, Terrain::Mountain | Terrain::Hills) if b == Biome::Radiant => 0.5,
            (Mineral::Gems, Terrain::Mountain) => 0.12,
            (Mineral::Salt, Terrain::Sand) => 0.15,
            (Mineral::Salt, Terrain::Land) if b == Biome::Arid => 0.06,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Lode {
    /// The tile it lies on.
    pub at: u32,
    pub mineral: Mineral,
    /// Loads left in it.
    pub left: u16,
    /// Someone has dug in it already.
    pub worked: bool,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Earth {
    pub lodes: Vec<Lode>,
    /// Tiles the sea has taken, and those it has given back.
    pub lost: u32,
    pub won: u32,
    /// Loads dug out so far, by mineral.
    pub mined: [u32; MINERALS.len()],
    /// The first lodes are in place (older saves had none).
    pub surveyed: bool,
}

/// Tiles between one lode and the next, at least.
const SPACING: i32 = 7;
/// Chance that a tile looked at brings a lode to light, where iron is at
/// home. Each tile is looked at once or twice a year.
const OUTCROP: f32 = 0.001;
/// The same for the lodes a world starts with, where each tile gets one look.
const FIRST: f32 = 0.07;
/// How far from its hall a town digs.
pub const REACH: i32 = 28;

// ----------------------------------------------------------------- lodes

/// Rebuilds the map of lodes the grid carries.
pub fn index(w: &mut World) {
    w.grid.lode = vec![0; w.grid.len()];
    for l in &w.earth.lodes {
        if let Some(t) = w.grid.lode.get_mut(l.at as usize) {
            *t = l.mineral as u8 + 1;
        }
    }
}

/// The lodes a world starts with. They draw from their own dice, so that the
/// rest of the world comes out as it would without them.
pub fn survey(w: &mut World) {
    w.earth.surveyed = true;
    let mut rng = Rng::new(w.seed ^ 0x10DE_10DE);
    // in no particular order, or the spacing would favour the north
    for _ in 0..w.grid.len() {
        let i = rng.below(w.grid.len() as u32) as usize;
        outcrop(w, &mut rng, i, FIRST);
    }
}

/// Ground where a lode may lie.
fn open_ground(g: &Grid, i: usize) -> bool {
    let t = g.terrain_i(i);
    !t.is_water() && t != Terrain::Peak && g.building[i] == 0 && matches!(g.surface[i], Surface::Natural | Surface::Ash) && g.lode[i] == 0
}

fn outcrop(w: &mut World, rng: &mut Rng, i: usize, chance: f32) -> bool {
    let (t, b) = (w.grid.terrain_i(i), w.grid.biome[i]);
    let odds = MINERALS.map(|m| m.odds(t, b));
    let total: f32 = odds.iter().sum();
    if total <= 0.0 || !rng.chance(total * chance) || !open_ground(&w.grid, i) {
        return false;
    }
    let (x, y) = w.grid.xy(i);
    let crowded = |l: &Lode| {
        let (lx, ly) = w.grid.xy(l.at as usize);
        (lx - x).abs().max((ly - y).abs()) < SPACING
    };
    if w.earth.lodes.iter().any(crowded) {
        return false;
    }
    let mut pick = rng.f32() * total;
    let m = MINERALS.into_iter().zip(odds).find(|&(_, o)| {
        pick -= o;
        pick < 0.0
    });
    let m = m.map_or(Mineral::Iron, |p| p.0);
    let (lo, hi) = m.loads();
    let left = rng.range(lo, hi) as u16;
    place(w, i, m, left)
}

fn place(w: &mut World, i: usize, mineral: Mineral, left: u16) -> bool {
    if !open_ground(&w.grid, i) {
        return false;
    }
    w.earth.lodes.push(Lode { at: i as u32, mineral, left, worked: false });
    let g = &mut w.grid;
    g.lode[i] = mineral as u8 + 1;
    (g.surface[i], g.surface_timer[i]) = (Surface::Natural, 0);
    (g.flora[i], g.flora_stage[i]) = (Flora::None, 0);
    g.mark_dirty_i(i);
    true
}

/// Puts a lode on a tile, whatever the ground: the gods do, and so do the
/// stones that fall from the sky and the lava that cools.
pub fn bury(w: &mut World, i: usize, mineral: Mineral) -> bool {
    let (lo, hi) = mineral.loads();
    let left = w.rng.range(lo, hi) as u16;
    place(w, i, mineral, left)
}

pub fn lode_at(w: &World, i: usize) -> Option<&Lode> {
    if w.grid.lode[i] == 0 { None } else { w.earth.lodes.iter().find(|l| l.at as usize == i) }
}

/// Forgets the lode of a tile, if any.
pub fn lose(w: &mut World, i: usize) {
    if std::mem::take(&mut w.grid.lode[i]) != 0 {
        w.earth.lodes.retain(|l| l.at as usize != i);
        w.grid.mark_dirty_i(i);
    }
}

/// The lodes a town can dig: within reach, and not on a neighbour's land.
pub fn lodes_of(w: &World, cid: u32) -> impl Iterator<Item = &Lode> {
    let hall = w.city(cid).map(|c| (c.cx, c.cy));
    w.earth.lodes.iter().filter(move |l| {
        let (x, y) = w.grid.xy(l.at as usize);
        let owner = w.grid.owner[l.at as usize];
        hall.is_some_and(|(hx, hy)| (x - hx).pow(2) + (y - hy).pow(2) <= REACH * REACH) && (owner == 0 || owner == cid + 1)
    })
}

/// Whether a town has room for what a lode gives.
fn wanted(w: &World, c: &civ::City, m: Mineral) -> bool {
    match m {
        Mineral::Iron => c.ore < civ::ore_cap(c),
        Mineral::Gold | Mineral::Gems => c.gold < trade::gold_cap(c.pop),
        Mineral::Salt => c.food < crafts::food_cap_in(w, c),
    }
}

/// A town with something worth digging wants hands for it.
pub fn worth_digging(w: &World, cid: u32) -> bool {
    w.city(cid).is_some_and(|c| lodes_of(w, cid).any(|l| wanted(w, c, l.mineral)))
}

/// The closest lode a miner could go to now.
pub fn nearest_lode(w: &World, u: &Unit, cid: u32) -> Option<(i32, i32)> {
    let c = w.city(cid)?;
    let (ux, uy) = u.tile();
    let region = w.grid.region[w.grid.idx(c.cx, c.cy)];
    let free = |l: &&Lode| {
        let i = l.at as usize;
        w.grid.claim[i] <= w.tick as u32 && w.grid.fire[i] == 0 && w.grid.region[i] == region && wanted(w, c, l.mineral)
    };
    let there = lodes_of(w, cid).filter(free).map(|l| w.grid.xy(l.at as usize));
    there.min_by_key(|&(x, y)| (x - ux).pow(2) + (y - uy).pow(2))
}

/// A miner of a town takes a load out of the lode on a tile.
pub fn dig(w: &mut World, i: usize, cid: Option<u32>) -> Option<(Resource, u8)> {
    let k = w.earth.lodes.iter().position(|l| l.at as usize == i)?;
    let skilled = cid.is_some_and(|c| society::city_has(w, c, Custom::Mining)) as u8;
    let extra = w.rng.below(2) as u8 + skilled;
    let lode = &mut w.earth.lodes[k];
    let m = lode.mineral;
    let first = !std::mem::replace(&mut lode.worked, true);
    lode.left = lode.left.saturating_sub(1);
    let spent = lode.left == 0;
    w.earth.mined[m as usize] += 1;
    if spent {
        lose(w, i);
    }
    // gold and gems are news
    let town = cid.and_then(|c| w.city(c)).map(|c| c.name.clone());
    if let Some(town) = town.filter(|_| matches!(m, Mineral::Gold | Mineral::Gems)) {
        let (x, y) = w.grid.xy(i);
        if first {
            w.log(LogKind::Civ, format!("{town} empieza a explotar una veta de {}", m.name()), x, y);
        } else if spent {
            w.log(LogKind::Info, format!("Se agota la veta de {} de {town}", m.name()), x, y);
        }
    }
    Some(match m {
        Mineral::Iron => (Resource::Ore, 3 + extra),
        Mineral::Gold => (Resource::Gold, 2 + extra),
        Mineral::Salt => (Resource::Salt, 3 + extra),
        Mineral::Gems => (Resource::Gems, 1),
    })
}

// --------------------------------------------------------------- erosion

/// Every day a few tiles anywhere feel the weather, or bring a lode to light.
pub fn update_day(w: &mut World) {
    let n = (w.grid.len() / 256).max(8);
    let len = w.grid.len() as u32;
    if w.laws.get(Law::Erosion) {
        for _ in 0..n {
            let i = w.rng.below(len) as usize;
            wear(w, i);
        }
    }
    if w.laws.get(Law::Minerals) {
        let mut rng = Rng::new(w.rng.next_u64());
        for _ in 0..n {
            let i = rng.below(len) as usize;
            outcrop(w, &mut rng, i, OUTCROP);
        }
    }
}

/// What people have built holds the ground, and so it does next to a house
/// or a bridge, which would be left hanging.
fn shored_up(g: &Grid, x: i32, y: i32) -> bool {
    let i = g.idx(x, y);
    let held = |j: usize| g.building[j] != 0 || g.surface[j].is_bridge();
    g.surface[i] != Surface::Natural
        || g.lode[i] != 0
        || held(i)
        || NEIGHBORS8.iter().any(|(dx, dy)| g.in_bounds(x + dx, y + dy) && held(g.idx(x + dx, y + dy)))
}

/// Round a tile, clockwise from the north: is there water? (There is past
/// the edge of the map.)
fn shore(g: &Grid, x: i32, y: i32) -> [bool; 8] {
    [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)].map(|(dx, dy)| !g.in_bounds(x + dx, y + dy) || g.terrain(x + dx, y + dy).is_water())
}

/// Whether a tile can pass from land to water, or back, without cutting or
/// joining lands or seas: all the land beside it hangs together round it,
/// and so does all the water.
fn loose(ring: [bool; 8]) -> bool {
    let groups = |kind: bool| {
        let Some(start) = (0..8).find(|&k| ring[k] != kind) else { return 0 };
        // runs of the kind that touch the tile by a side, not just a corner
        let (mut runs, mut beside) = (0, false);
        for k in 1..=8 {
            let at = (start + k) % 8;
            if ring[at] == kind {
                beside |= at % 2 == 0;
            } else {
                runs += std::mem::take(&mut beside) as i32;
            }
        }
        runs
    };
    groups(true) == 1 && groups(false) == 1
}

fn wear(w: &mut World, i: usize) {
    let (x, y) = w.grid.xy(i);
    if shored_up(&w.grid, x, y) {
        return;
    }
    let ring = shore(&w.grid, x, y);
    let wet = ring.iter().filter(|&&s| s).count();
    if w.grid.is_water_i(i) {
        if wet <= 3 || wet <= 5 && current(w, x, y) < -TIDE {
            silt(w, i, ring);
        }
        return;
    }
    if wet >= 2 {
        let open = wet >= 5 || wet >= 3 && current(w, x, y) > TIDE;
        gnaw(w, i, ring, open);
    } else if w.grid.terrain_i(i) == Terrain::Sand {
        settle(w, i);
    }
    let rough = match w.era.era {
        Era::Storms => 2.0,
        Era::Frost => 1.5,
        Era::Drought => 0.6,
        _ => 1.0,
    };
    crumble(w, i, rough);
}

/// How the currents run by a stretch of coast, -1 to 1: where they run
/// strong they eat even a straight shore away, where they slacken they leave
/// sand. They shift over the decades.
fn current(w: &World, x: i32, y: i32) -> f32 {
    const STRETCH: i32 = 18;
    const YEARS: u64 = 30;
    let seed = w.seed as u32 ^ 0x5EA5;
    let at = |cx: i32, cy: i32, age: u32| hash2(cx, cy, seed.wrapping_add(age.wrapping_mul(0x9E37_79B9))) as f32 / u32::MAX as f32 * 2.0 - 1.0;
    let (cx, cy) = (x / STRETCH, y / STRETCH);
    let (fx, fy) = ((x % STRETCH) as f32 / STRETCH as f32, (y % STRETCH) as f32 / STRETCH as f32);
    let field = |age: u32| {
        let side = |yy: i32| at(cx, yy, age) * (1.0 - fx) + at(cx + 1, yy, age) * fx;
        side(cy) * (1.0 - fy) + side(cy + 1) * fy
    };
    let (age, t) = ((w.year() / YEARS) as u32, (w.year() % YEARS) as f32 / YEARS as f32);
    field(age) * (1.0 - t) + field(age + 1) * t
}

/// How strong a current must be to tell.
const TIDE: f32 = 0.2;

/// Waves wear the shore down to a beach, and an open one to the seabed.
fn gnaw(w: &mut World, i: usize, ring: [bool; 8], open: bool) {
    let storm = if w.era.era == Era::Storms { 2.0 } else { 1.0 };
    let roots = if w.grid.flora[i] == Flora::Tree { 0.5 } else { 1.0 };
    if !w.rng.chance(if open { 0.25 } else { 0.08 } * storm * roots) {
        return;
    }
    let h = w.grid.height[i];
    if h > H_SAND {
        set_height(w, i, h - 1);
        return;
    }
    // the last grain: not from an islet, and no more than the sea may owe
    let (x, y) = w.grid.xy(i);
    let owes = w.earth.lost.saturating_sub(w.earth.won);
    if open && loose(ring) && owes < 4 + w.grid.land / 150 && w.grid.count_around(x, y, 4, |j| !w.grid.is_water_i(j)) >= 24 {
        set_height(w, i, H_SAND - 4);
        w.earth.lost += 1;
    }
}

/// What the waves took comes to rest in the coves.
fn silt(w: &mut World, i: usize, ring: [bool; 8]) {
    if w.earth.lost <= w.earth.won || !loose(ring) || !w.rng.chance(0.3) {
        return;
    }
    let h = w.grid.height[i];
    if h + 1 < H_SAND {
        set_height(w, i, h + 1);
    } else if !w.boats.iter().flatten().any(|b| b.tile() == w.grid.xy(i)) {
        set_height(w, i, H_SAND + 1);
        w.earth.won += 1;
    }
}

/// Sand that the sea left behind turns into soil as the grass creeps in.
fn settle(w: &mut World, i: usize) {
    let (x, y) = w.grid.xy(i);
    let g = &w.grid;
    let inland = g.biome[i] != Biome::Arid && g.count_around(x, y, 2, |j| g.is_water_i(j)) == 0;
    if inland && g.count_around(x, y, 1, |j| g.flora[j] != Flora::None) >= 2 && w.rng.chance(0.3) {
        let h = w.grid.height[i];
        set_height(w, i, h + 1);
    }
}

/// How steep a drop the ground bears, by what holds it: roots, or its own
/// hardness where it is rock.
fn hold(t: Terrain, f: Flora) -> i32 {
    match (t, f) {
        (Terrain::Mountain | Terrain::Peak, _) => 18,
        (_, Flora::Tree) => 24,
        (_, Flora::Sapling | Flora::Bush) => 16,
        (_, Flora::Grass | Flora::Crop) => 12,
        (_, Flora::None) => 8,
    }
}

/// A slope steeper than it can bear sheds a little onto the ground below.
fn crumble(w: &mut World, i: usize, force: f32) {
    let (x, y) = w.grid.xy(i);
    let g = &w.grid;
    let below = NEIGHBORS8.iter().filter(|(dx, dy)| g.in_bounds(x + dx, y + dy)).map(|(dx, dy)| g.idx(x + dx, y + dy));
    let Some(low) = below.filter(|&j| !g.is_water_i(j)).min_by_key(|&j| g.height[j]) else { return };
    let h = g.height[i] as i32;
    let over = h - g.height[low] as i32 - hold(g.terrain_i(i), g.flora[i]);
    if over <= 0 || !w.rng.chance((over as f32 * 0.04 * force).min(0.8)) {
        return;
    }
    let grain = 1 + over / 12;
    set_height(w, i, (h - grain) as u8);
    if w.grid.surface[low] == Surface::Natural && w.grid.building[low] == 0 {
        let up = w.grid.height[low] as i32 + grain;
        set_height(w, low, up as u8);
    }
    // what falls off lays bare what was inside
    if w.laws.get(Law::Minerals) {
        let mut rng = Rng::new(w.rng.next_u64());
        outcrop(w, &mut rng, i, OUTCROP * 20.0);
    }
}

/// Heavy rain on a tile: it runs down the slopes and takes soil along.
pub fn wash(w: &mut World, i: usize) {
    let (x, y) = w.grid.xy(i);
    if !w.grid.is_water_i(i) && !shored_up(&w.grid, x, y) {
        crumble(w, i, 4.0);
    }
}

/// An age of wind and water on a tile, at the gods' bidding: it drifts
/// towards the height of the ground around it.
pub fn weather(w: &mut World, i: usize) {
    let (x, y) = w.grid.xy(i);
    let (mut sum, mut n) = (0, 0);
    w.grid.count_around(x, y, 1, |j| {
        sum += w.grid.height[j] as i32;
        n += 1;
        false
    });
    let h = w.grid.height[i] as i32;
    let by = (sum / n - h).clamp(-3, 3);
    if by != 0 {
        set_height(w, i, (h + by) as u8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::BuildingKind;
    use crate::powers::{self, Power};
    use crate::save::{self, SaveMeta};
    use crate::species;
    use crate::unit::{Job, Task, Work};
    use crate::world::{DAYS_PER_YEAR, TICKS_PER_DAY};
    use crate::worldgen::{GenParams, MapShape};

    /// Years of weather, with nobody there.
    fn pass(w: &mut World, years: u64) {
        for _ in 0..years * DAYS_PER_YEAR {
            w.tick += TICKS_PER_DAY;
            update_day(w);
        }
    }

    /// Separate lands and waters (joined side by side).
    fn pieces(g: &Grid) -> (usize, usize) {
        let mut seen = vec![false; g.len()];
        let mut n = [0, 0];
        for start in 0..g.len() {
            if seen[start] {
                continue;
            }
            let wet = g.is_water_i(start);
            n[wet as usize] += 1;
            let mut stack = vec![start];
            seen[start] = true;
            while let Some(i) = stack.pop() {
                let (x, y) = g.xy(i);
                for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if g.in_bounds(nx, ny) && !seen[g.idx(nx, ny)] && g.terrain(nx, ny).is_water() == wet {
                        seen[g.idx(nx, ny)] = true;
                        stack.push(g.idx(nx, ny));
                    }
                }
            }
        }
        (n[0], n[1])
    }

    /// A plain with a sea to the east.
    fn shoreline() -> World {
        let mut w = World::empty(60, 40, 5);
        for i in 0..w.grid.len() {
            let (x, _) = w.grid.xy(i);
            w.grid.height[i] = if x < 36 { H_LAND + 4 } else { H_SHALLOW + 10 };
        }
        w.grid.compute_regions();
        w
    }

    #[test]
    fn a_tile_is_loose_only_if_nothing_hangs_on_it() {
        let ring = |s: &str| -> [bool; 8] { std::array::from_fn(|k| s.as_bytes()[k] == b'~') };
        assert!(loose(ring("~~#####~")), "a straight shore");
        assert!(loose(ring("~~~~#~~~")), "the tip of a spit");
        assert!(!loose(ring("~~#~~~#~")), "an isthmus");
        assert!(!loose(ring("~#~#####")), "a corner that would join two waters");
        assert!(!loose(ring("~~~~~~~~")), "an islet");
        assert!(!loose(ring("########")), "a well inland");
    }

    #[test]
    fn coasts_move_but_lands_are_neither_cut_nor_joined() {
        for shape in [MapShape::Continents, MapShape::Archipelago, MapShape::Lakes] {
            let mut w = World::new(&GenParams { shape, ..GenParams::bare(128, 96, 8) });
            let shores = |w: &World| -> Vec<bool> { (0..w.grid.len()).map(|i| w.grid.is_water_i(i)).collect() };
            let (before, whole) = (shores(&w), pieces(&w.grid));
            let dry = before.iter().filter(|&&s| !s).count() as i32;
            pass(&mut w, 120);
            let after = shores(&w);
            assert_eq!(pieces(&w.grid), whole, "{shape:?}");
            let moved = before.iter().zip(&after).filter(|(a, b)| a != b).count();
            assert!(moved > 60, "{shape:?}: only {moved} tiles moved");
            let change = after.iter().filter(|&&s| !s).count() as i32 - dry;
            assert!(change.abs() <= 4 + dry / 100, "{shape:?}: {change} tiles of land more");
            assert_eq!(change, w.earth.won as i32 - w.earth.lost as i32);
        }
    }

    #[test]
    fn nothing_wears_away_without_the_law() {
        let mut w = World::new(&GenParams::bare(96, 64, 8));
        w.laws.set(Law::Erosion, false);
        let before = w.grid.height.clone();
        pass(&mut w, 20);
        assert_eq!(w.grid.height, before);
    }

    #[test]
    fn houses_and_bridges_hold_the_shore() {
        let mut w = shoreline();
        for y in 10..30 {
            let i = w.grid.idx(35, y);
            w.grid.building[i] = 1;
        }
        w.laws.set(Law::Minerals, false);
        pass(&mut w, 300);
        assert!((10..30).all(|y| !w.grid.is_water_i(w.grid.idx(35, y))), "the sea stops at the houses");
        assert!(w.earth.lost > 0, "and goes on elsewhere");
    }

    #[test]
    fn woods_hold_the_slopes_that_bare_ground_lets_go() {
        let wall = |f: Flora| {
            let mut w = World::empty(40, 30, 5);
            for i in 0..w.grid.len() {
                let (x, _) = w.grid.xy(i);
                w.grid.height[i] = if x < 20 { H_HILLS + 10 } else { H_HILLS - 12 };
                w.grid.flora[i] = f;
            }
            w.laws.set(Law::Minerals, false);
            pass(&mut w, 30);
            w.grid.height[w.grid.idx(19, 15)]
        };
        assert_eq!(wall(Flora::Tree), H_HILLS + 10);
        assert!(wall(Flora::None) < H_HILLS + 4, "bare, it crumbles");
        // rain takes the bare ones down at once
        let mut w = World::empty(40, 30, 5);
        for i in 0..w.grid.len() {
            w.grid.height[i] = if w.grid.xy(i).0 < 20 { H_HILLS + 25 } else { H_HILLS - 12 };
        }
        for _ in 0..20 {
            powers::apply(&mut w, Power::Rain, 20, 15, 5);
        }
        assert!(w.grid.height[w.grid.idx(19, 15)] < H_HILLS + 25);
    }

    #[test]
    fn worlds_start_with_lodes_where_they_belong() {
        let w = World::new(&GenParams::bare(192, 144, 4));
        assert!(w.earth.lodes.len() > 25, "{}", w.earth.lodes.len());
        for l in &w.earth.lodes {
            let i = l.at as usize;
            assert!(l.mineral.odds(w.grid.terrain_i(i), w.grid.biome[i]) > 0.0);
            assert_eq!(w.grid.lode[i], l.mineral as u8 + 1);
            assert!(!w.grid.buildable_i(i, true));
        }
        assert!(MINERALS.iter().take(3).all(|&m| w.earth.lodes.iter().any(|l| l.mineral == m)));
        // and they come back from a save
        let params = GenParams::bare(192, 144, 4);
        let (_, back) = save::decode(&save::encode(&w, &SaveMeta::describe(&w, &params, (0.0, 0.0, 0), 0)).unwrap()).unwrap();
        assert_eq!(back.grid.lode, w.grid.lode);
    }

    #[test]
    fn emptied_lodes_come_back_elsewhere_in_time() {
        let empty = |law: bool| {
            let mut w = World::new(&GenParams::bare(128, 96, 4));
            w.earth.lodes.clear();
            w.grid.lode.fill(0);
            w.laws.set(Law::Minerals, law);
            pass(&mut w, 25);
            w.earth.lodes.len()
        };
        assert!(empty(true) >= 8, "{}", empty(true));
        assert_eq!(empty(false), 0);
    }

    #[test]
    fn miners_dig_a_lode_until_it_is_spent() {
        let mut w = shoreline();
        w.laws.set(Law::Erosion, false);
        w.laws.set(Law::Minerals, false);
        let king = w.spawn_unit(species::HUMAN, 15, 20, 25.0).unwrap();
        let mut u = w.units.take(king.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut u, 15, 20, None).unwrap();
        (u.job, u.city) = (Job::Miner, Some(cid));
        w.units.put_back(king.idx as usize, u);
        let i = w.grid.idx(24, 20);
        assert!(bury(&mut w, i, Mineral::Gold));
        w.earth.lodes[0].left = 3;
        assert!(worth_digging(&w, cid));
        {
            let c = w.city_mut(cid).unwrap();
            (c.food, c.stone, c.gold) = (400, 100, 0);
        }
        for _ in 0..4000 {
            let u = w.units.get_mut(king).unwrap();
            (u.job, u.hunger, u.hp) = (Job::Miner, 0, u.max_hp);
            w.step();
        }
        assert_eq!((w.earth.lodes.len(), w.grid.lode[i]), (0, 0));
        assert_eq!(w.earth.mined[Mineral::Gold as usize], 3);
        assert!(w.city(cid).unwrap().gold >= 6, "{}", w.city(cid).unwrap().gold);
        assert!(w.chronicle.iter().any(|e| e.text.contains("veta de oro")));
        assert!(!worth_digging(&w, cid));
        assert!(!matches!(w.units.get(king).unwrap().task, Task::Work { work: Work::Mine, .. }));
    }

    #[test]
    fn gods_lay_lodes_and_the_sea_drowns_them() {
        let mut w = shoreline();
        powers::apply(&mut w, Power::Lode(Mineral::Gems), 10, 10, 3);
        powers::apply(&mut w, Power::Lode(Mineral::Salt), 10, 10, 3);
        powers::apply(&mut w, Power::Lode(Mineral::Iron), 50, 10, 3);
        assert_eq!(w.earth.lodes.len(), 1, "one to a tile, and none at sea");
        let i = w.grid.idx(10, 10);
        assert_eq!(lode_at(&w, i).unwrap().mineral, Mineral::Salt);
        set_height(&mut w, i, H_SHALLOW);
        assert!(w.earth.lodes.is_empty() && lode_at(&w, i).is_none());
        // one stone in a few falls whole
        for _ in 0..12 {
            powers::apply(&mut w, Power::Paint(Terrain::Hills), 20, 20, 10);
            powers::apply(&mut w, Power::Meteor, 20, 20, 3);
        }
        assert!(w.earth.lodes.iter().any(|l| l.mineral == Mineral::Iron));
        // no house is planned on one
        assert!(w.buildings.iter().flatten().all(|b| b.kind != BuildingKind::House));
    }

    #[test]
    fn an_age_of_weather_rounds_the_land_off() {
        let mut w = shoreline();
        let i = w.grid.idx(10, 10);
        w.grid.height[i] = 250;
        for _ in 0..80 {
            powers::apply(&mut w, Power::Weather, 10, 10, 4);
        }
        assert!(w.grid.height[i] < H_HILLS);
    }
}
