//! Roads. Towns reach out to their realm, their allies and the partners they
//! trade with: their builders open a track tile by tile, and once the realm
//! knows masonry they pave it. Everyone moves faster on a road, be it a
//! caravan or an invading army; one that nobody treads fades into the grass.
//!
//! Where water lies in the way they throw a bridge, straight from shore to
//! shore: short timber ones over the shallows at first, long ones over any
//! sea once the realm has architects. Bridges join the lands they touch for
//! friend and foe alike, and ships pass under them.

use serde::{Deserialize, Serialize};

use crate::events::LogKind;
use crate::grid::{Grid, ring_point};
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
const BRIDGE_LASTS: u8 = 14;
const ARCHES_LAST: u8 = 60;
/// Longest bridge of common builders, and of architects.
pub const SPAN: i32 = 6;
pub const LONG_SPAN: i32 = 14;
/// Longest bridge the gods throw.
const GOD_SPAN: i32 = 30;
/// Wood, or stone, for each tile of bridge; a tile of road takes one.
const BRIDGE_COST: i32 = 3;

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
        Surface::Road | Surface::Bridge => Some(1.35),
        Surface::Paved | Surface::StoneBridge => Some(1.6),
        _ => None,
    }
}

/// Whether a road, or a bridge, can be laid (or, `paving`, improved) on a tile.
pub fn fits(g: &Grid, i: usize, paving: bool) -> bool {
    let track = if g.is_water_i(i) { Surface::Bridge } else { Surface::Road };
    g.terrain_i(i) != Terrain::Peak && g.building[i] == 0 && g.surface[i] == if paving { track } else { Surface::Natural }
}

/// Puts a road on a tile, or a bridge if there is water; what grew there goes.
/// (A bridge changes what can be reached: the regions are then out of date.)
pub fn pave(g: &mut Grid, i: usize, s: Surface) {
    g.surface[i] = match s {
        Surface::Road if g.is_water_i(i) => Surface::Bridge,
        Surface::Paved if g.is_water_i(i) => Surface::StoneBridge,
        s => s,
    };
    g.surface_timer[i] = 0;
    g.flora[i] = Flora::None;
    g.flora_stage[i] = 0;
    g.mark_dirty_i(i);
}

/// A bridge falls into the water.
pub fn collapse(g: &mut Grid, i: usize) {
    pave(g, i, Surface::Natural);
    g.fire[i] = 0;
}

/// A bridge drawn aslant: nobody steps from corner to corner over the water,
/// so the tile beside each corner is filled in.
pub fn square_up(g: &mut Grid, x: i32, y: i32) {
    for (dx, dy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        let (nx, ny) = (x + dx, y + dy);
        let aslant = g.in_bounds(nx, ny) && g.surface[g.idx(nx, ny)].is_road() && !g.walkable(nx, y) && !g.walkable(x, ny);
        if aslant && fits(g, g.idx(nx, y), false) {
            let i = g.idx(nx, y);
            pave(g, i, Surface::Road);
        }
    }
}

/// The tiles of water the gods would bridge at a spot: the shortest way from
/// shore to shore, east to west or north to south, looking around if that
/// very tile is dry. Empty if no two shores are near enough.
pub fn span_at(g: &Grid, x: i32, y: i32) -> Vec<usize> {
    let open = |x: i32, y: i32| g.in_bounds(x, y) && g.is_water_i(g.idx(x, y)) && !g.walkable(x, y);
    let across = |x: i32, y: i32, dx: i32, dy: i32| -> Option<Vec<usize>> {
        let reach = |s: i32| (1..=GOD_SPAN).find(|&k| !open(x + dx * k * s, y + dy * k * s)).filter(|&k| g.walkable(x + dx * k * s, y + dy * k * s));
        let (back, ahead) = (reach(-1)?, reach(1)?);
        let tiles: Vec<usize> = (1 - back..ahead).map(|k| g.idx(x + dx * k, y + dy * k)).collect();
        (tiles.len() as i32 <= GOD_SPAN && tiles.iter().all(|&i| g.building[i] == 0)).then_some(tiles)
    };
    let near = std::iter::once((0, 0)).chain((1..=2).flat_map(|r| (0..8 * r).map(move |k| ring_point(r, k))));
    for (ox, oy) in near {
        let (x, y) = (x + ox, y + oy);
        if !open(x, y) {
            continue;
        }
        let ways = [across(x, y, 1, 0), across(x, y, 0, 1)];
        if let Some(best) = ways.into_iter().flatten().min_by_key(Vec::len) {
            return best;
        }
    }
    Vec::new()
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

/// Time passes over a road nobody has trodden since the last visit. Returns
/// whether it is gone.
pub fn weather(g: &mut Grid, i: usize) -> bool {
    g.surface_timer[i] = g.surface_timer[i].saturating_add(1);
    let lasts = match g.surface[i] {
        Surface::Paved => PAVING_LASTS,
        Surface::Bridge => BRIDGE_LASTS,
        Surface::StoneBridge => ARCHES_LAST,
        _ => TRACK_LASTS,
    };
    if g.surface_timer[i] < lasts {
        return false;
    }
    pave(g, i, Surface::Natural);
    if g.terrain_i(i) == Terrain::Land {
        g.flora[i] = Flora::Grass;
        g.flora_stage[i] = 1;
    }
    true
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
        || crate::trade::open_routes(w).any(|r| (r.a == a && r.b == b) || (r.a == b && r.b == a))
}

/// The way between two towns, tile by tile from `a`, with the bridges their
/// realms know how to build. Both ends find the same one, so their builders
/// meet halfway.
fn way(w: &mut World, a: u32, b: u32) -> Option<Vec<u32>> {
    let (from, to) = (w.city(a.min(b))?, w.city(a.max(b))?);
    let (s, t) = ((from.cx, from.cy), (to.cx, to.cy));
    let architects = lore::knows(w, from.kingdom, Lore::Architecture) || lore::knows(w, to.kingdom, Lore::Architecture);
    let medium = match (w.laws.get(Law::Bridges), architects) {
        (false, _) => Medium::Road,
        (true, false) => Medium::Bridge { span: SPAN, deep: false },
        (true, true) => Medium::Bridge { span: LONG_SPAN, deep: true },
    };
    let mut path = Vec::new();
    let World { pathfinder, grid, .. } = w;
    let (res, _) = pathfinder.find_in(grid, medium, s, t, PATH_NODES, &mut path);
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
        // (a bridge is planned anew each time: the shores may have changed)
        if !left.is_empty() && !left.iter().any(|&i| w.grid.is_water_i(i as usize)) {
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
            let news = new.len() * 2 >= tiles.len() || old.news && old.to == other && !old.paving && !old.tiles.is_empty();
            w.roadworks[cid as usize] = Works { to: other, paving: false, news, tiles: new };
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

/// The next free tile for one of the town's builders, if it can pay for it,
/// and where to stand to lay it: on the spot, or on the last tile of the
/// bridge, which grows out from the near shore.
pub fn next_tile(w: &World, cid: u32) -> Option<((i32, i32), (i32, i32))> {
    let works = w.roadworks.get(cid as usize)?;
    let c = w.city(cid)?;
    if if works.paving { c.stone <= SPARE_STONE / 2 } else { c.wood <= SPARE_WOOD / 2 } {
        return None;
    }
    let g = &w.grid;
    let (now, home) = (w.tick as u32, g.region[g.idx(c.cx, c.cy)]);
    let near = |x: i32, y: i32| g.walkable(x, y) && g.region[g.idx(x, y)] == home;
    works.tiles.iter().rev().map(|&i| i as usize).filter(|&i| fits(g, i, works.paving) && g.claim[i] <= now).find_map(|i| {
        let (x, y) = g.xy(i);
        let beside = [(x, y), (x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
        let spots = if g.walkable_i(i) { &beside[..1] } else { &beside[1..] };
        spots.iter().find(|s| near(s.0, s.1)).map(|&s| ((x, y), s))
    })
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
    let wet = w.grid.is_water_i(i);
    if let Some(c) = w.city_mut(cid) {
        let cost = if wet { BRIDGE_COST } else { 1 };
        if paving { c.stone -= cost } else { c.wood -= cost }
    }
    if wet && !paving {
        w.regions_dirty = true;
        joined(w, cid, to, i);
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

/// Tells of a new bridge once its last tile brings two lands together.
fn joined(w: &mut World, cid: u32, to: u32, i: usize) {
    let g = &w.grid;
    let (x, y) = g.xy(i);
    let Some(home) = w.city(cid).map(|c| g.region[g.idx(c.cx, c.cy)]) else { return };
    let shore = |dx: i32, dy: i32| if g.in_bounds(x + dx, y + dy) { g.region[g.idx(x + dx, y + dy)] } else { 0 };
    let over = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| !matches!(shore(dx, dy), 0) && shore(dx, dy) != home);
    if !over {
        return;
    }
    if let (Some(a), Some(b)) = (w.city(cid).map(|c| c.name.clone()), w.city(to).map(|c| c.name.clone())) {
        let text = format!("Un puente une {a} con {b} por encima del agua");
        // (mending it is no news)
        if !w.chronicle.iter().rev().take(80).any(|e| e.text == text) {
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
        while let Some(((x, y), _)) = next_tile(&w, a) {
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
        while let Some(((x, y), _)) = next_tile(&w, a) {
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

    /// Opens a strait between the two towns, `wide` tiles across.
    fn strait(w: &mut World, wide: i32, height: u8) {
        for y in 0..w.grid.h {
            for x in 32..32 + wide {
                let i = w.grid.idx(x, y);
                w.grid.height[i] = height;
            }
        }
        w.grid.compute_regions();
        w.regions_dirty = false;
    }

    /// Lays all the town's works at once.
    fn finish(w: &mut World, cid: u32) -> i32 {
        let mut laid = 0;
        while let Some(((x, y), spot)) = next_tile(w, cid) {
            assert!(w.grid.walkable(spot.0, spot.1));
            let i = w.grid.idx(x, y);
            lay(w, cid, i);
            if w.regions_dirty {
                w.grid.compute_regions();
                w.regions_dirty = false;
            }
            laid += 1;
            assert!(laid < 80);
        }
        laid
    }

    #[test]
    fn a_bridge_joins_two_shores() {
        use crate::terrain::H_SHALLOW;
        let (mut w, a, b) = two_towns();
        strait(&mut w, 5, H_SHALLOW + 5);
        let region = |w: &World, c: u32| w.city(c).map(|c| w.grid.region[w.grid.idx(c.cx, c.cy)]).unwrap();
        assert_ne!(region(&w, a), region(&w, b));
        w.laws.set(Law::Bridges, false);
        city_think(&mut w, a);
        assert!(!busy(&w, a), "the law keeps the shores apart");
        w.laws.set(Law::Bridges, true);
        city_think(&mut w, a);
        assert!(busy(&w, a));
        let laid = finish(&mut w, a);
        let bridge: Vec<usize> = (0..w.grid.len()).filter(|&i| w.grid.surface[i].is_bridge()).collect();
        assert_eq!(bridge.len(), 5, "straight across");
        assert_eq!(region(&w, a), region(&w, b), "one can walk over now");
        assert_eq!(w.city(a).unwrap().wood, 200 - laid - 5 * (BRIDGE_COST - 1));
        assert_eq!(w.chronicle.iter().filter(|e| e.text.starts_with("Un puente une")).count(), 1);
        // ships still pass, and the masons turn the timber into stone
        assert!(bridge.iter().all(|&i| w.grid.is_water_i(i) && w.grid.sea[i] != 0));
        let k = w.city(a).unwrap().kingdom;
        w.kingdom_mut(k).unwrap().known |= Lore::Masonry.bit();
        city_think(&mut w, a);
        finish(&mut w, a);
        assert!(bridge.iter().all(|&i| w.grid.surface[i] == Surface::StoneBridge));
    }

    #[test]
    fn wide_straits_wait_for_architects() {
        let (mut w, a, _) = two_towns();
        strait(&mut w, 9, 20);
        city_think(&mut w, a);
        assert!(!busy(&w, a));
        let k = w.city(a).unwrap().kingdom;
        w.kingdom_mut(k).unwrap().known |= Lore::Architecture.bit();
        city_think(&mut w, a);
        assert!(busy(&w, a));
        finish(&mut w, a);
        assert_eq!(w.grid.surface.iter().filter(|s| s.is_bridge()).count(), 9);
    }

    #[test]
    fn builders_throw_the_bridge_and_people_cross_it() {
        use crate::terrain::H_SHALLOW;
        let (mut w, a, b) = two_towns();
        strait(&mut w, 5, H_SHALLOW + 5);
        let kingdom = w.city(a).map(|c| c.kingdom);
        for k in 0..3 {
            let id = w.spawn_unit(HUMAN, 21 + k, 22, 25.0).unwrap();
            let u = w.units.get_mut(id).unwrap();
            (u.city, u.kingdom, u.job) = (Some(a), kingdom, Job::Builder);
        }
        civ::census(&mut w);
        w.city_mut(a).unwrap().adults = 8;
        city_think(&mut w, a);
        for _ in 0..8000 {
            w.spatial.rebuild(&w.units);
            w.tick += 1;
            w.path_budget = crate::world::PATH_BUDGET;
            if w.regions_dirty {
                w.grid.compute_regions();
                w.regions_dirty = false;
            }
            for idx in 0..w.units.slot_count() {
                let Some(mut u) = w.units.take(idx) else { continue };
                crate::ai::update_unit(&mut w, &mut u);
                assert!(w.grid.walkable(u.tile().0, u.tile().1), "nobody gets wet");
                w.units.put_back(idx, u);
            }
        }
        assert_eq!(w.grid.surface.iter().filter(|s| s.is_bridge()).count(), 5);
        let at = |w: &World, c: u32| w.city(c).map(|c| (c.cx, c.cy)).unwrap();
        let (from, to) = (at(&w, a), at(&w, b));
        let mut path = Vec::new();
        let World { pathfinder, grid, .. } = &mut w;
        assert_eq!(pathfinder.find(grid, from, to, 12_000, &mut path).0, PathResult::Found);
    }

    #[test]
    fn bridges_burn_fall_and_turn_into_land() {
        use crate::powers::{self, Power};
        use crate::terrain::H_SHALLOW;
        let (mut w, _, _) = two_towns();
        strait(&mut w, 5, H_SHALLOW + 5);
        let bridge = |w: &World| (0..w.grid.len()).filter(|&i| w.grid.surface[i].is_bridge()).count();
        // the gods throw one from shore to shore, wherever they point
        powers::apply(&mut w, Power::Bridge, 33, 8, 1);
        assert_eq!(bridge(&w), 5);
        assert!((32..37).all(|x| w.grid.surface[w.grid.idx(x, 8)] == Surface::StoneBridge));
        assert!(w.regions_dirty && span_at(&w.grid, 10, 8).is_empty());
        // stone does not burn; timber does
        let i = w.grid.idx(34, 8);
        assert_eq!(crate::ecology::burn_time(&w.grid, i), 0);
        for x in 32..37 {
            powers::apply(&mut w, Power::Road, x, 30, 1);
        }
        assert_eq!(bridge(&w), 10);
        let j = w.grid.idx(34, 30);
        assert!(crate::ecology::ignite(&mut w.grid, &mut w.fires, j));
        w.regions_dirty = false;
        for _ in 0..80 {
            w.tick += 1;
            crate::ecology::update(&mut w);
        }
        assert_eq!(w.grid.surface[j], Surface::Natural, "burnt through");
        assert!(w.regions_dirty);
        // one drawn aslant can still be walked
        for k in 0..5 {
            powers::apply(&mut w, Power::Road, 32 + k, 20 + k, 1);
        }
        w.grid.compute_regions();
        assert_eq!(w.grid.region[w.grid.idx(31, 20)], w.grid.region[w.grid.idx(37, 24)]);
        // a blast brings down the stone one, and land raised under it is a road
        powers::set_height(&mut w, i, H_LAND + 20);
        assert_eq!(w.grid.surface[i], Surface::Paved);
        powers::blast(&mut w, 36, 8, 2, 20);
        assert_eq!(w.grid.surface[w.grid.idx(36, 8)], Surface::Natural);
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
            let _ = weather(&mut w.grid, i);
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
