//! Roads. Towns reach out to their realm, their allies and the partners they
//! trade with: their builders open a track tile by tile, and once the realm
//! knows masonry they pave it. Everyone moves faster on a road, be it a
//! caravan or an invading army; one that nobody treads fades into the grass.

use serde::{Deserialize, Serialize};

use crate::events::LogKind;
use crate::grid::Grid;
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::path::{Medium, PathResult};
use crate::politics;
use crate::terrain::{Flora, Surface, Terrain};
use crate::world::World;

/// Farthest town worth a road, between halls.
const REACH: i32 = 48;
/// Longest stretch of new road undertaken at once, in tiles.
const LONGEST: usize = 70;
/// Towns each town links itself to, the nearest first.
const LINKS: usize = 3;
const PATH_NODES: u32 = 12_000;
/// Wood and stone a town keeps for other needs.
const SPARE_WOOD: i32 = 30;
const SPARE_STONE: i32 = 40;
/// Visits of the slow heartbeat (one every 256 days or so) an untrodden road
/// lasts.
const TRACK_LASTS: u8 = 5;
const PAVING_LASTS: u8 = 20;

/// What a town's builders are opening or paving.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Works {
    /// The town at the other end.
    pub to: u32,
    pub paving: bool,
    /// Worth telling when done: a new link, not a few tiles mended.
    pub news: bool,
    /// Tiles left, the next one last.
    pub tiles: Vec<u32>,
}

/// How much faster one goes on a surface than on open land, if it is a road.
#[inline]
pub fn pace(s: Surface) -> Option<f32> {
    match s {
        Surface::Road => Some(1.35),
        Surface::Paved => Some(1.6),
        _ => None,
    }
}

/// Whether a road can be laid (or, `paving`, improved) on a tile.
pub fn fits(g: &Grid, i: usize, paving: bool) -> bool {
    let ground = matches!(g.terrain_i(i), Terrain::Land | Terrain::Sand | Terrain::Hills | Terrain::Mountain);
    ground && g.building[i] == 0 && g.surface[i] == if paving { Surface::Road } else { Surface::Natural }
}

/// Puts a road on a tile; what grew there goes.
pub fn pave(g: &mut Grid, i: usize, s: Surface) {
    g.surface[i] = s;
    g.surface_timer[i] = 0;
    g.flora[i] = Flora::None;
    g.flora_stage[i] = 0;
    g.mark_dirty_i(i);
}

/// Someone walks over a tile: a road in use does not fade.
#[inline]
pub fn tread(g: &mut Grid, x: i32, y: i32) {
    if g.in_bounds(x, y) {
        let i = g.idx(x, y);
        if g.surface_timer[i] > 0 && g.surface[i].is_road() {
            g.surface_timer[i] = 0;
        }
    }
}

/// Time passes over a road nobody has trodden since the last visit.
pub fn weather(g: &mut Grid, i: usize) {
    g.surface_timer[i] = g.surface_timer[i].saturating_add(1);
    let lasts = if g.surface[i] == Surface::Paved { PAVING_LASTS } else { TRACK_LASTS };
    if g.surface_timer[i] >= lasts {
        pave(g, i, Surface::Natural);
        if g.terrain_i(i) == Terrain::Land {
            g.flora[i] = Flora::Grass;
            g.flora_stage[i] = 1;
        }
    }
}

/// Would these towns share a road?
fn friendly(w: &World, a: u32, b: u32) -> bool {
    let (Some(ca), Some(cb)) = (w.city(a), w.city(b)) else { return false };
    let (ka, kb) = (ca.kingdom, cb.kingdom);
    if ka == kb {
        return true;
    }
    if w.at_war(ka, kb) {
        return false;
    }
    let lord = |x: u32, y: u32| w.kingdom(x).is_some_and(|k| k.overlord == Some(y));
    politics::allied(w, ka, kb)
        || lord(ka, kb)
        || lord(kb, ka)
        || crate::trade::open_routes(w).any(|r| !r.sea && ((r.a == a && r.b == b) || (r.a == b && r.b == a)))
}

/// The way between two towns, tile by tile from `a`. Both ends find the same
/// one, so their builders meet halfway.
fn way(w: &mut World, a: u32, b: u32) -> Option<Vec<u32>> {
    let (from, to) = (w.city(a.min(b))?, w.city(a.max(b))?);
    let (s, t) = ((from.cx, from.cy), (to.cx, to.cy));
    let mut path = Vec::new();
    let World { pathfinder, grid, .. } = w;
    let (res, _) = pathfinder.find_in(grid, Medium::Road, s, t, PATH_NODES, &mut path);
    if res != PathResult::Found {
        return None;
    }
    // paths come reversed, the first step last
    let mut tiles: Vec<u32> = path.into_iter().map(|(x, y)| grid.idx(x as i32, y as i32) as u32).collect();
    if a < b {
        tiles.reverse();
    }
    Some(tiles)
}

/// A town's review: what road to open, or to pave, next.
pub fn city_think(w: &mut World, cid: u32) {
    if w.roadworks.len() < w.cities.len() {
        w.roadworks.resize_with(w.cities.len(), Works::default);
    }
    let Some(c) = w.city(cid) else { return };
    let (cx, cy, kingdom, wood, stone) = (c.cx, c.cy, c.kingdom, c.wood, c.stone);
    let grown = c.tier >= 1 && c.adults >= 5;
    let old = std::mem::take(&mut w.roadworks[cid as usize]);
    if !w.laws.get(Law::Roads) || !grown {
        return;
    }
    // go on with the works in hand, unless the other town is gone or hostile
    if !old.tiles.is_empty() && friendly(w, cid, old.to) {
        let left: Vec<u32> = old.tiles.iter().copied().filter(|&i| fits(&w.grid, i as usize, old.paving)).collect();
        if !left.is_empty() {
            w.roadworks[cid as usize] = Works { tiles: left, ..old };
            return;
        }
    }
    let mut near: Vec<(i32, u32)> = w
        .living_cities()
        .filter(|o| o.id != cid)
        .map(|o| ((o.cx - cx).pow(2) + (o.cy - cy).pow(2), o.id))
        .filter(|&(d, o)| d <= REACH * REACH && friendly(w, cid, o))
        .collect();
    near.sort_unstable();
    let mason = lore::knows(w, kingdom, Lore::Masonry) && stone > SPARE_STONE;
    let mut dull: Option<Works> = None;
    for (_, other) in near.into_iter().take(LINKS) {
        let Some(tiles) = way(w, cid, other) else { continue };
        let left = |paving: bool| -> Vec<u32> { tiles.iter().rev().copied().filter(|&i| fits(&w.grid, i as usize, paving)).collect() };
        let new = left(false);
        if !new.is_empty() && new.len() <= LONGEST && wood > SPARE_WOOD {
            // a missing link comes before any paving
            w.roadworks[cid as usize] = Works { to: other, paving: false, news: new.len() * 2 >= tiles.len(), tiles: new };
            return;
        }
        if mason && new.is_empty() && dull.is_none() {
            let tracks = left(true);
            if !tracks.is_empty() {
                dull = Some(Works { to: other, paving: true, news: tracks.len() * 2 >= tiles.len(), tiles: tracks });
            }
        }
    }
    if let Some(works) = dull {
        w.roadworks[cid as usize] = works;
    }
}

/// Whether a town has roads to work on.
pub fn busy(w: &World, cid: u32) -> bool {
    w.roadworks.get(cid as usize).is_some_and(|r| !r.tiles.is_empty())
}

/// The next free tile for one of the town's builders, if it can pay for it.
pub fn next_tile(w: &World, cid: u32) -> Option<(i32, i32)> {
    let works = w.roadworks.get(cid as usize)?;
    let c = w.city(cid)?;
    if if works.paving { c.stone <= SPARE_STONE / 2 } else { c.wood <= SPARE_WOOD / 2 } {
        return None;
    }
    let now = w.tick as u32;
    let free = |&&i: &&u32| fits(&w.grid, i as usize, works.paving) && w.grid.claim[i as usize] <= now;
    works.tiles.iter().rev().find(free).map(|&i| w.grid.xy(i as usize))
}

/// Can the work on this tile still go on?
pub fn wanted(w: &World, cid: Option<u32>, i: usize) -> bool {
    cid.and_then(|c| w.roadworks.get(c as usize)).is_some_and(|r| !r.tiles.is_empty() && fits(&w.grid, i, r.paving))
}

/// A builder finishes a tile of road.
pub fn lay(w: &mut World, cid: u32, i: usize) {
    if !wanted(w, Some(cid), i) {
        return;
    }
    let works = &mut w.roadworks[cid as usize];
    let (paving, to, news) = (works.paving, works.to, works.news);
    works.tiles.retain(|&t| t as usize != i);
    pave(&mut w.grid, i, if paving { Surface::Paved } else { Surface::Road });
    if let Some(c) = w.city_mut(cid) {
        if paving { c.stone -= 1 } else { c.wood -= 1 }
    }
    let grid = &w.grid;
    w.roadworks[cid as usize].tiles.retain(|&t| fits(grid, t as usize, paving));
    if news && w.roadworks[cid as usize].tiles.is_empty() {
        // the other end need not finish the same road
        if let Some(o) = w.roadworks.get_mut(to as usize).filter(|o| o.to == cid) {
            o.tiles.clear();
        }
        if let (Some(a), Some(b)) = (w.city(cid).map(|c| c.name.clone()), w.city(to).map(|c| c.name.clone())) {
            let (x, y) = w.grid.xy(i);
            let text = if paving { format!("Una calzada de piedra une {a} con {b}") } else { format!("Un camino une {a} con {b}") };
            w.log(LogKind::Civ, text, x, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::species::HUMAN;
    use crate::terrain::{Biome, H_LAND};
    use crate::unit::Job;

    /// A plain with two towns of one realm, 26 tiles apart.
    fn two_towns() -> (World, u32, u32) {
        let mut w = World::empty(72, 40, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let mut ids = [0; 2];
        for (n, x) in [20, 46].into_iter().enumerate() {
            let id = w.spawn_unit(HUMAN, x, 20, 30.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(&mut w, &mut founder, x, 20, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            let k = w.city(ids[0]).map_or(0, |c| c.kingdom);
            let c = w.city_mut(cid).unwrap();
            (c.tier, c.adults, c.pop, c.wood, c.stone, c.food) = (1, 8, 8, 200, 200, 60);
            if n == 1 {
                c.kingdom = k;
            }
            ids[n] = cid;
        }
        (w, ids[0], ids[1])
    }

    #[test]
    fn towns_of_a_realm_join_hands() {
        let (mut w, a, b) = two_towns();
        city_think(&mut w, a);
        assert!(busy(&w, a));
        assert_eq!(w.roadworks[a as usize].to, b);
        let mut laid = 0;
        while let Some((x, y)) = next_tile(&w, a) {
            let i = w.grid.idx(x, y);
            lay(&mut w, a, i);
            laid += 1;
            assert!(laid < 60);
        }
        assert!((18..30).contains(&laid), "{laid} tiles");
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Un camino une")));
        assert_eq!(w.city(a).unwrap().wood, 200 - laid, "timber for the track");
        // joined: nothing left to open, and no paving without masons
        city_think(&mut w, a);
        city_think(&mut w, b);
        assert!(!busy(&w, a) && !busy(&w, b));
        let k = w.city(a).unwrap().kingdom;
        w.kingdom_mut(k).unwrap().known |= Lore::Masonry.bit();
        city_think(&mut w, a);
        assert!(w.roadworks[a as usize].paving);
        while let Some((x, y)) = next_tile(&w, a) {
            let i = w.grid.idx(x, y);
            lay(&mut w, a, i);
        }
        assert!(!w.grid.surface.contains(&Surface::Road) && w.grid.surface.contains(&Surface::Paved));
    }

    #[test]
    fn builders_go_out_and_open_the_road() {
        let (mut w, a, _) = two_towns();
        for k in 0..3 {
            let id = w.spawn_unit(HUMAN, 21 + k, 22, 25.0).unwrap();
            let kingdom = w.city(a).map(|c| c.kingdom);
            let u = w.units.get_mut(id).unwrap();
            (u.city, u.kingdom, u.job) = (Some(a), kingdom, Job::Builder);
        }
        civ::census(&mut w);
        w.city_mut(a).unwrap().adults = 8;
        city_think(&mut w, a);
        let before = w.grid.surface.iter().filter(|s| s.is_road()).count();
        for _ in 0..3000 {
            w.spatial.rebuild(&w.units);
            w.tick += 1;
            w.path_budget = crate::world::PATH_BUDGET;
            for idx in 0..w.units.slot_count() {
                let Some(mut u) = w.units.take(idx) else { continue };
                crate::ai::update_unit(&mut w, &mut u);
                w.units.put_back(idx, u);
            }
        }
        let after = w.grid.surface.iter().filter(|s| s.is_road()).count();
        assert!(after >= before + 10, "{after} tiles of road");
    }

    #[test]
    fn untrodden_roads_fade_and_trodden_ones_last() {
        let mut w = World::empty(48, 32, 5);
        w.grid.height.fill(H_LAND + 20);
        let (lost, used) = (w.grid.idx(10, 10), w.grid.idx(20, 10));
        pave(&mut w.grid, lost, Surface::Road);
        pave(&mut w.grid, used, Surface::Road);
        for _ in 0..TRACK_LASTS + 2 {
            weather_if_road(&mut w, lost);
            weather_if_road(&mut w, used);
            tread(&mut w.grid, 20, 10);
        }
        assert_eq!(w.grid.surface[lost], Surface::Natural);
        assert_eq!(w.grid.surface[used], Surface::Road);
    }

    fn weather_if_road(w: &mut World, i: usize) {
        if w.grid.surface[i].is_road() {
            weather(&mut w.grid, i);
        }
    }

    #[test]
    fn paths_follow_roads_round_a_marsh() {
        let mut w = World::empty(64, 40, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.biome.fill(Biome::Marsh);
        w.grid.compute_regions();
        w.regions_dirty = false;
        // a road that bows out six tiles from the straight line
        for x in 10..=50 {
            let i = w.grid.idx(x, 14);
            pave(&mut w.grid, i, Surface::Paved);
        }
        let mut path = Vec::new();
        let World { pathfinder, grid, .. } = &mut w;
        pathfinder.find(grid, (10, 20), (50, 20), 12_000, &mut path);
        let on_road = path.iter().filter(|&&(x, y)| grid.surface[grid.idx(x as i32, y as i32)].is_road()).count();
        assert!(on_road > 20, "{on_road} of {} steps by road", path.len());
    }
}
