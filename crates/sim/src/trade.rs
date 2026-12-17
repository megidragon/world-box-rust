//! Trade. Towns with a market raise gold from their people and open trade
//! routes with friendly neighbours: caravans by land and merchant ships by
//! sea carry what one town has to spare to another that lacks it, and are
//! paid in gold. Partners think better of each other; enemies at war and
//! monsters plunder the convoys.

use serde::{Deserialize, Serialize};

use crate::civ::{self, BuildingKind};
use crate::events::{Event, LogKind};
use crate::grid::nearest_walkable;
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::wonders::{self, Wonder};
use crate::path::{Medium, PathResult};
use crate::politics;
use crate::roads;
use crate::sea;
use crate::species::{self, Kind};
use crate::terrain::{Biome, Terrain};
use crate::unit::{Job, Resource};
use crate::world::{DAYS_PER_MONTH, DAYS_PER_YEAR, TICKS_PER_DAY, World};

pub const MARKET_WOOD: i32 = 30;
pub const MARKET_STONE: i32 = 12;
/// Goods a caravan or a merchant ship carries.
pub const CAPACITY: i32 = 24;
/// Farthest partner, between town centres, by land and by sea.
const LAND_REACH: f32 = 60.0;
const SEA_REACH: f32 = 140.0;
const PATH_NODES: u32 = 40_000;
const RESOURCES: [Resource; 4] = [Resource::Food, Resource::Wood, Resource::Stone, Resource::Ore];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Route {
    pub id: u32,
    /// The two towns; caravans set out from `a`.
    pub a: u32,
    pub b: u32,
    pub sea: bool,
    pub founded: u64,
    pub trips: u32,
    /// Goods carried along it so far.
    pub goods: u32,
    /// Its convoy, or when the next one may set out.
    pub convoy: Option<u32>,
    pub next_convoy: u64,
    pub closed: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Caravan {
    pub id: u32,
    pub route: u32,
    /// A merchant ship rather than a caravan.
    pub sea: bool,
    pub kingdom: u32,
    /// Town it comes from and town it heads to on this leg.
    pub from: u32,
    pub to: u32,
    pub x: f32,
    pub y: f32,
    pub px: f32,
    pub py: f32,
    /// Remaining way, reversed: the next tile is the last element.
    pub path: Vec<(i16, i16)>,
    pub cargo: Option<(Resource, u16)>,
    /// Resting at a market until this tick.
    pub wait: u64,
    pub facing_left: bool,
    pub moving: bool,
}

impl Caravan {
    pub fn tile(&self) -> (i32, i32) {
        (self.x.floor() as i32, self.y.floor() as i32)
    }

    /// Tiles per tick.
    pub fn speed(&self) -> f32 {
        if self.sea { 0.16 } else { 0.1 }
    }

    pub fn name(&self) -> &'static str {
        if self.sea { "Barco mercante" } else { "Caravana" }
    }
}

/// Coins a gem fetches.
pub const GEM: i32 = 6;

/// Coins into a treasury, as many as fit.
pub fn earn(c: &mut civ::City, n: i32) {
    c.gold = c.gold.max((c.gold + n).min(gold_cap(c.pop)));
}

pub fn price(r: Resource) -> i32 {
    match r {
        Resource::Food | Resource::Wood => 1,
        Resource::Stone | Resource::Salt => 2,
        Resource::Ore => 3,
        Resource::Gold => 1,
        Resource::Gems => GEM,
    }
}

pub fn resource_name(r: Resource) -> &'static str {
    match r {
        Resource::Food => "comida",
        Resource::Wood => "madera",
        Resource::Stone => "piedra",
        Resource::Ore => "mineral",
        Resource::Gold => "oro",
        Resource::Salt => "sal",
        Resource::Gems => "gemas",
    }
}

fn stock(c: &civ::City, r: Resource) -> i32 {
    match r {
        Resource::Food => c.food,
        Resource::Wood => c.wood,
        Resource::Stone => c.stone,
        Resource::Ore => c.ore,
        // sold or minted as soon as they arrive
        Resource::Gold | Resource::Salt | Resource::Gems => c.gold,
    }
}

fn stock_mut(c: &mut civ::City, r: Resource) -> &mut i32 {
    match r {
        Resource::Food => &mut c.food,
        Resource::Wood => &mut c.wood,
        Resource::Stone => &mut c.stone,
        Resource::Ore => &mut c.ore,
        Resource::Gold | Resource::Salt | Resource::Gems => &mut c.gold,
    }
}

/// What a town keeps for itself, and what it would like to have.
fn keep(r: Resource, pop: i32) -> i32 {
    match r {
        Resource::Food => 8 + pop * 3,
        Resource::Wood => 30 + pop * 2,
        Resource::Stone => 20 + pop,
        Resource::Ore => 5 + pop / 2,
        _ => 0,
    }
}

fn want(r: Resource, pop: i32) -> i32 {
    match r {
        Resource::Food => 20 + pop * 5,
        Resource::Wood => 60 + pop * 3,
        Resource::Stone => 40 + pop * 3 / 2,
        Resource::Ore => 12 + pop,
        _ => 0,
    }
}

/// The most gold a treasury holds.
pub fn gold_cap(pop: u32) -> i32 {
    80 + pop as i32 * 4
}

pub fn market_of(w: &World, cid: u32) -> Option<&civ::Building> {
    let c = w.city(cid)?;
    c.buildings.iter().filter_map(|&b| w.building(b)).find(|b| b.kind == BuildingKind::Market && b.done())
}

pub fn has_market(w: &World, cid: u32) -> bool {
    market_of(w, cid).is_some()
}

/// Where a convoy loads and unloads in a town: the market's door, or the
/// port's dock for ships.
fn stop(w: &World, cid: u32, by_sea: bool) -> Option<(i32, i32)> {
    if by_sea {
        let p = sea::port_of(w, cid)?;
        sea::dock(&w.grid, p)
    } else {
        let (x, y) = market_of(w, cid)?.door();
        nearest_walkable(&w.grid, x, y, 2)
    }
}

/// Routes still open, as (route, its towns).
pub fn open_routes(w: &World) -> impl Iterator<Item = &Route> {
    w.routes.iter().flatten().filter(|r| r.closed.is_none())
}

pub fn routes_of(w: &World, cid: u32) -> impl Iterator<Item = &Route> {
    open_routes(w).filter(move |r| r.a == cid || r.b == cid)
}

/// Do two realms trade with each other?
pub fn partners(w: &World, ka: u32, kb: u32) -> bool {
    ka != kb
        && open_routes(w).any(|r| {
            let (x, y) = (w.city(r.a).map(|c| c.kingdom), w.city(r.b).map(|c| c.kingdom));
            (x == Some(ka) && y == Some(kb)) || (x == Some(kb) && y == Some(ka))
        })
}

/// Will these two realms deal with each other?
fn friendly(w: &World, ka: u32, kb: u32) -> bool {
    ka == kb || (!w.at_war(ka, kb) && (politics::allied(w, ka, kb) || politics::opinion(w, ka, kb) > -0.15))
}

/// Builds a market, and spends gold on what the town runs short of.
pub fn city_think(w: &mut World, cid: u32) {
    if !w.laws.get(Law::Trade) {
        return;
    }
    let Some(c) = w.city(cid) else { return };
    let has = c.buildings.iter().any(|&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::Market));
    if !has && c.tier >= 1 && c.pop >= 10 && c.sites == 0 && c.wood >= MARKET_WOOD + 15 && c.stone >= MARKET_STONE {
        civ::place_market(w, cid);
        return;
    }
    if !has_market(w, cid) {
        return;
    }
    // the market buys from far away, dearly: food first, then what the
    // builders lack
    let c = w.city_mut(cid).unwrap();
    let pop = c.pop as i32;
    for (r, short, most) in [(Resource::Food, pop * 2 - c.food, 12), (Resource::Wood, 40 + pop - c.wood, 15), (Resource::Stone, 15 + pop / 2 - c.stone, 10)] {
        let cost = price(r) * 2;
        if short > 0 && c.gold >= cost * 2 {
            let n = short.min(c.gold / cost).min(most);
            c.gold -= n * cost;
            *stock_mut(c, r) += n;
        }
    }
    // a full treasury pays the masons
    let cap = gold_cap(c.pop);
    if c.gold > cap * 4 / 5 && c.stone < 150 {
        let n = (c.gold / 4).min(10);
        c.gold -= n * 4;
        c.stone += n;
    }
}

/// Every day: monthly takings and route reviews, and once a year new routes.
pub fn update_day(w: &mut World) {
    if w.day() % DAYS_PER_MONTH == 19 {
        taxes(w);
    }
    if w.day_of_year() == 200 {
        for c in w.cities.iter_mut().flatten() {
            c.traded_last = c.traded;
            c.traded = 0;
        }
        if w.laws.get(Law::Trade) {
            open_new_routes(w);
        }
    }
    if w.day() % DAYS_PER_MONTH == 23 {
        review_routes(w);
    }
}

/// Every step: the convoys on the road and at sea.
pub fn update(w: &mut World) {
    for id in 0..w.caravans.len() {
        let Some(mut c) = w.caravans[id].take() else { continue };
        if tick_caravan(w, &mut c) {
            w.caravans[id] = Some(c);
        }
    }
}

/// A market's monthly takings.
fn taxes(w: &mut World) {
    let markets: Vec<u32> = w.living_cities().filter(|c| has_market(w, c.id)).map(|c| c.id).collect();
    for cid in markets {
        let coin = lore::city_knows(w, cid, Lore::Coinage);
        let bazaar = w.city(cid).is_some_and(|c| wonders::owns(w, c.kingdom, Wonder::Bazaar));
        let c = w.city_mut(cid).unwrap();
        let take = (c.pop as i32 / 12).max(1);
        let take = if coin { take * 3 / 2 + 1 } else { take };
        let take = if bazaar { take * 3 / 2 } else { take };
        c.gold = (c.gold + take).min(gold_cap(c.pop));
    }
}

/// Closes routes whose towns fell, lost their market or went to war, and
/// sends out convoys where they are due.
fn review_routes(w: &mut World) {
    let now = w.day();
    let mut close = Vec::new();
    let mut send = Vec::new();
    for r in open_routes(w) {
        let ok = match (w.city(r.a), w.city(r.b)) {
            (Some(a), Some(b)) => friendly(w, a.kingdom, b.kingdom) && stop(w, a.id, r.sea).is_some() && stop(w, b.id, r.sea).is_some(),
            _ => false,
        };
        if !ok {
            close.push(r.id);
        } else if r.convoy.is_none() && now >= r.next_convoy && w.laws.get(Law::Trade) {
            send.push(r.id);
        }
    }
    for id in close {
        let r = w.routes[id as usize].as_mut().unwrap();
        r.closed = Some(now);
        if let Some(c) = r.convoy.take() {
            w.caravans[c as usize] = None;
        }
    }
    for id in send {
        dispatch(w, id);
    }
}

/// Each market town looks for partners it does not trade with yet.
fn open_new_routes(w: &mut World) {
    let towns: Vec<(u32, u32, i32, i32, u8)> =
        w.living_cities().filter(|c| has_market(w, c.id)).map(|c| (c.id, c.kingdom, c.cx, c.cy, c.tier)).collect();
    for &(cid, kingdom, x, y, tier) in &towns {
        let bazaar = wonders::owns(w, kingdom, Wonder::Bazaar) as usize;
        if routes_of(w, cid).count() >= most_routes(tier) + bazaar {
            continue;
        }
        let mut best: Option<(f32, u32, bool)> = None;
        for &(other, ok, ox, oy, otier) in &towns {
            if other == cid || routes_of(w, other).count() >= most_routes(otier) || routes_of(w, cid).any(|r| r.a == other || r.b == other) {
                continue;
            }
            if !friendly(w, kingdom, ok) {
                continue;
            }
            let d = (((ox - x).pow(2) + (oy - y).pow(2)) as f32).sqrt();
            // maps take traders further
            let maps = if lore::knows(w, kingdom, Lore::Cartography) { 1.3 } else { 1.0 };
            let beacon = if wonders::owns(w, kingdom, Wonder::Lighthouse) { 1.5 } else { 1.0 };
            let by_land = d <= LAND_REACH * maps && same_land(w, cid, other);
            let by_sea = !by_land && d <= SEA_REACH * maps * beacon && same_sea(w, cid, other);
            if !(by_land || by_sea) {
                continue;
            }
            // goods differ more between realms; the sea carries far
            let score = d * if by_sea { 0.5 } else { 1.0 } * if ok != kingdom { 0.8 } else { 1.0 };
            if best.is_none_or(|(s, _, _)| score < s) {
                best = Some((score, other, by_sea));
            }
        }
        if let Some((_, other, by_sea)) = best {
            open_route(w, cid, other, by_sea);
        }
    }
}

/// Routes a town keeps at once: more as it grows.
fn most_routes(tier: u8) -> usize {
    2 + tier as usize / 2
}

fn same_land(w: &World, a: u32, b: u32) -> bool {
    match (stop(w, a, false), stop(w, b, false)) {
        (Some(p), Some(q)) => {
            let g = &w.grid;
            g.region[g.idx(p.0, p.1)] == g.region[g.idx(q.0, q.1)]
        }
        _ => false,
    }
}

fn same_sea(w: &World, a: u32, b: u32) -> bool {
    match (stop(w, a, true), stop(w, b, true)) {
        (Some(p), Some(q)) => {
            let g = &w.grid;
            let (i, j) = (g.idx(p.0, p.1), g.idx(q.0, q.1));
            g.sea[i] == g.sea[j] && g.sea_size_at(i) >= sea::MIN_SEA
        }
        _ => false,
    }
}

pub fn open_route(w: &mut World, a: u32, b: u32, by_sea: bool) -> u32 {
    let id = w.routes.len() as u32;
    w.routes.push(Some(Route {
        id,
        a,
        b,
        sea: by_sea,
        founded: w.day(),
        trips: 0,
        goods: 0,
        convoy: None,
        next_convoy: w.day(),
        closed: None,
    }));
    let (Some(ca), Some(cb)) = (w.city(a), w.city(b)) else { return id };
    if ca.kingdom != cb.kingdom {
        let (na, nb) = (ca.name.clone(), cb.name.clone());
        let (ka, kb) = (w.kingdom(ca.kingdom).map(|k| k.name.clone()), w.kingdom(cb.kingdom).map(|k| k.name.clone()));
        let (x, y) = (ca.cx, ca.cy);
        if let (Some(ka), Some(kb)) = (ka, kb) {
            let how = if by_sea { "por mar" } else { "por tierra" };
            w.log(LogKind::Peace, format!("Comercio entre {ka} y {kb}: {na} y {nb} abren una ruta {how}"), x, y);
        }
    }
    dispatch(w, id);
    id
}

/// Sends a route's convoy out from its first town.
fn dispatch(w: &mut World, route: u32) {
    let Some(r) = w.routes.get(route as usize).and_then(|r| r.as_ref()) else { return };
    let (a, b, by_sea) = (r.a, r.b, r.sea);
    let Some(kingdom) = w.city(a).map(|c| c.kingdom) else { return };
    let Some((sx, sy)) = stop(w, a, by_sea) else { return };
    let id = w.caravans.len() as u32;
    let (x, y) = (sx as f32 + 0.5, sy as f32 + 0.5);
    let mut c = Caravan {
        id,
        route,
        sea: by_sea,
        kingdom,
        from: a,
        to: b,
        x,
        y,
        px: x,
        py: y,
        path: Vec::new(),
        cargo: None,
        wait: w.tick + 10,
        facing_left: false,
        moving: false,
    };
    load(w, &mut c);
    w.caravans.push(Some(c));
    let r = w.routes[route as usize].as_mut().unwrap();
    r.convoy = Some(id);
}

/// Picks what the home town can spare and the other town needs.
fn load(w: &mut World, c: &mut Caravan) {
    let (Some(from), Some(to)) = (w.city(c.from), w.city(c.to)) else { return };
    let (fp, tp) = (from.pop as i32, to.pop as i32);
    // wheels under the packs
    let room = if !c.sea && lore::knows(w, c.kingdom, Lore::Wheel) { CAPACITY * 3 / 2 } else { CAPACITY };
    let mut best: Option<(i32, Resource, i32)> = None;
    for r in RESOURCES {
        let spare = stock(from, r) - keep(r, fp);
        let need = want(r, tp) - stock(to, r);
        let n = spare.min(need).min(room);
        if n < 4 {
            continue;
        }
        // hunger first, then whatever is worth most
        let score = n * price(r) * if r == Resource::Food && stock(to, r) < tp * 2 { 3 } else { 1 };
        if best.is_none_or(|(s, _, _)| score > s) {
            best = Some((score, r, n));
        }
    }
    c.cargo = None;
    if let Some((_, r, n)) = best {
        *stock_mut(w.city_mut(c.from).unwrap(), r) -= n;
        c.cargo = Some((r, n as u16));
    }
}

/// Delivers, gets paid, and turns round for home.
fn arrive(w: &mut World, c: &mut Caravan) {
    let (seller, buyer) = (c.from, c.to);
    let mut moved = 0;
    if let Some((r, n)) = c.cargo.take() {
        let value = n as i32 * price(r);
        let paid = {
            let b = w.city_mut(buyer).unwrap();
            *stock_mut(b, r) += n as i32;
            let paid = value.min(b.gold.max(0));
            b.gold -= paid;
            b.traded += n as u32;
            paid
        };
        let coin = if lore::city_knows(w, seller, Lore::Coinage) { 2 } else { 0 };
        if let Some(s) = w.city_mut(seller) {
            s.gold = (s.gold + paid + 2 + coin).min(gold_cap(s.pop));
            s.traded += n as u32;
        }
        moved = n as u32;
    }
    // dealing itself makes both richer, and more so when they can haggle
    // without an interpreter
    let ease = if crate::tongue::between(w, seller, buyer) >= crate::tongue::CLEAR { 1 } else { 0 };
    for (town, gain) in [(buyer, 1 + ease), (seller, ease)] {
        if let Some(c) = w.city_mut(town) {
            c.gold = (c.gold + gain).min(gold_cap(c.pop));
        }
    }
    if let Some(r) = w.routes.get_mut(c.route as usize).and_then(|r| r.as_mut()) {
        r.trips += 1;
        r.goods += moved;
    }
    w.push_event(Event::Trade { x: c.x, y: c.y });
    (c.from, c.to) = (buyer, seller);
    // trading, resting and loading take weeks
    c.wait = w.tick + w.rng.range(40, 120) as u64 * TICKS_PER_DAY;
    load(w, c);
}

/// One tick of a convoy; false when it is gone.
fn tick_caravan(w: &mut World, c: &mut Caravan) -> bool {
    c.px = c.x;
    c.py = c.y;
    c.moving = false;
    let route_open = w.routes.get(c.route as usize).and_then(|r| r.as_ref()).is_some_and(|r| r.closed.is_none() && r.convoy == Some(c.id));
    if !route_open {
        return false;
    }
    if let Some(k) = w.city(c.from).map(|t| t.kingdom) {
        c.kingdom = k;
    }
    if w.tick % 5 == 0 && raided(w, c) {
        return false;
    }
    if w.tick < c.wait {
        return true;
    }
    if c.path.is_empty() {
        let Some(goal) = stop(w, c.to, c.sea) else { return lost(w, c) };
        if c.tile() == goal || ((c.x - goal.0 as f32 - 0.5).abs() < 1.0 && (c.y - goal.1 as f32 - 0.5).abs() < 1.0) {
            arrive(w, c);
            return true;
        }
        let medium = if c.sea { Medium::Water } else { Medium::Land };
        let from = c.tile();
        let World { pathfinder, grid, .. } = w;
        let (res, _) = pathfinder.find_in(grid, medium, from, goal, PATH_NODES, &mut c.path);
        if res != PathResult::Found {
            return lost(w, c);
        }
    }
    travel(w, c);
    if !c.sea {
        let (x, y) = c.tile();
        roads::tread(&mut w.grid, x, y);
    }
    true
}

fn travel(w: &World, c: &mut Caravan) {
    let Some(&(nx, ny)) = c.path.last() else { return };
    let (nx, ny) = (nx as i32, ny as i32);
    let ok = w.grid.in_bounds(nx, ny) && {
        let i = w.grid.idx(nx, ny);
        if c.sea { w.grid.is_water_i(i) } else { w.grid.walkable_i(i) }
    };
    if !ok {
        // the land changed under the way: it will be planned again
        c.path.clear();
        return;
    }
    let (tx, ty) = (nx as f32 + 0.5, ny as f32 + 0.5);
    let (dx, dy) = (tx - c.x, ty - c.y);
    let d = (dx * dx + dy * dy).sqrt();
    // carts crawl up hills and mountains, bog down in sand and mud, and roll
    // along on a good road
    let ground = if c.sea {
        1.0
    } else {
        let (x, y) = c.tile();
        let here = w.grid.idx(x.clamp(0, w.grid.w - 1), y.clamp(0, w.grid.h - 1));
        roads::pace(w.grid.surface[here]).unwrap_or(match w.grid.terrain_i(here) {
            Terrain::Hills => 0.6,
            Terrain::Mountain => 0.3,
            Terrain::Sand => 0.8,
            Terrain::Land if w.grid.biome[here] == Biome::Marsh => 0.6,
            _ => 1.0,
        })
    };
    let wheels = if !c.sea && lore::knows(w, c.kingdom, Lore::Wheel) { 1.25 } else { 1.0 };
    let speed = c.speed() * ground * wheels;
    if d <= speed {
        (c.x, c.y) = (tx, ty);
        c.path.pop();
    } else {
        c.x += dx / d * speed;
        c.y += dy / d * speed;
    }
    if dx.abs() > 0.01 {
        c.facing_left = dx < 0.0;
    }
    c.moving = true;
}

/// No way through any more: the route is given up for a while.
fn lost(w: &mut World, c: &Caravan) -> bool {
    let today = w.day();
    if let Some(r) = w.routes.get_mut(c.route as usize).and_then(|r| r.as_mut()) {
        r.convoy = None;
        r.next_convoy = today + DAYS_PER_YEAR;
    }
    false
}

/// Enemy soldiers at war with its realm, or monsters, fall on the convoy.
fn raided(w: &mut World, c: &Caravan) -> bool {
    let mut raider: Option<(Option<u32>, Option<u32>, bool)> = None;
    w.spatial.for_each_near(c.x, c.y, 1.8, |idx| {
        if raider.is_some() {
            return;
        }
        let Some(u) = w.units.get_idx(idx) else { return };
        if u.dead || u.aboard() {
            return;
        }
        let monster = species::def(u.species).kind == Kind::Monster;
        let enemy = u.job == Job::Warrior && u.kingdom.is_some_and(|k| w.at_war(k, c.kingdom));
        if monster || enemy {
            raider = Some((u.kingdom, u.city, monster));
        }
    });
    let Some((kingdom, city, monster)) = raider else { return false };
    let home = w.city(c.from).map(|t| t.name.clone()).unwrap_or_default();
    let what = if c.sea { "un barco mercante" } else { "una caravana" };
    let (x, y) = c.tile();
    if monster {
        let text = if c.sea { format!("Una sierpe marina hunde {what} de {home}") } else { format!("Un gólem destroza {what} de {home}") };
        w.log(LogKind::Disaster, text, x, y);
    } else {
        // the plunder goes home with the raiders
        if let (Some((r, n)), Some(t)) = (c.cargo, city.and_then(|t| w.city_mut(t))) {
            *stock_mut(t, r) += n as i32;
        }
        let realm = kingdom.and_then(|k| w.kingdom(k)).map(|k| k.name.clone()).unwrap_or_default();
        w.log(LogKind::War, format!("{realm} saquea {what} de {home}"), x, y);
    }
    w.push_event(Event::BuildingLost { x: c.x, y: c.y });
    lost(w, c);
    let today = w.day();
    if let Some(r) = w.routes.get_mut(c.route as usize).and_then(|r| r.as_mut()) {
        r.next_convoy = today + DAYS_PER_YEAR / 2;
    }
    true
}

/// Lightning and meteors sink merchant ships and wreck caravans too.
pub fn wreck_near(w: &mut World, x: f32, y: f32, r: f32) {
    for id in 0..w.caravans.len() {
        let hit = w.caravans[id].as_ref().is_some_and(|c| (c.x - x).powi(2) + (c.y - y).powi(2) <= r * r);
        if hit {
            let c = w.caravans[id].take().unwrap();
            w.push_event(Event::BuildingLost { x: c.x, y: c.y });
            lost(w, &c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::HUMAN;
    use crate::terrain::H_LAND;

    fn town(w: &mut World, x: i32, y: i32, kingdom: Option<u32>) -> u32 {
        let id = w.spawn_unit(HUMAN, x, y, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(w, &mut founder, x, y, kingdom).unwrap();
        w.units.put_back(id.idx as usize, founder);
        // a finished market just east of the hall
        let m = civ::place_building(w, cid, BuildingKind::Market, x + 3, y - 1, 2, 2, 1);
        let b = w.buildings[m as usize].as_mut().unwrap();
        b.progress = b.needed;
        w.city_mut(cid).unwrap().pop = 20;
        cid
    }

    /// A plain with two market towns, `dist` tiles apart; the second one of
    /// its own realm unless `same`.
    fn two_towns(dist: i32, same: bool) -> (World, u32, u32) {
        let mut w = World::empty(48 + dist, 48, 3);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let a = town(&mut w, 12, 24, None);
        let k = w.city(a).unwrap().kingdom;
        let b = town(&mut w, 12 + dist, 24, same.then_some(k));
        (w, a, b)
    }

    fn run(w: &mut World, ticks: u64) {
        for _ in 0..ticks {
            w.tick += 1;
            w.spatial.rebuild(&w.units);
            update(w);
            if w.new_day() {
                update_day(w);
            }
        }
    }

    #[test]
    fn caravans_carry_surplus_to_need_and_get_paid() {
        let (mut w, a, b) = two_towns(24, true);
        (w.city_mut(a).unwrap().food, w.city_mut(a).unwrap().gold) = (300, 0);
        (w.city_mut(b).unwrap().food, w.city_mut(b).unwrap().gold) = (5, 60);
        let r = open_route(&mut w, a, b, false);
        assert!(w.routes[r as usize].as_ref().unwrap().convoy.is_some());
        run(&mut w, 900 * TICKS_PER_DAY);
        let route = w.routes[r as usize].as_ref().unwrap();
        assert!(route.trips >= 2, "{} trips", route.trips);
        assert!(route.goods >= CAPACITY as u32, "{} goods", route.goods);
        let (ca, cb) = (w.city(a).unwrap(), w.city(b).unwrap());
        assert!(cb.food > 5, "food arrived");
        assert!(ca.gold > 0, "the seller was paid");
        assert!(w.events.iter().any(|e| matches!(e, Event::Trade { .. })));
    }

    #[test]
    fn friendly_market_towns_open_routes_and_wars_close_them() {
        let (mut w, a, b) = two_towns(26, false);
        w.tick = 200;
        open_new_routes(&mut w);
        assert_eq!(routes_of(&w, a).count(), 1);
        assert!(routes_of(&w, b).any(|r| r.a == a || r.b == a));
        let (ka, kb) = (w.city(a).unwrap().kingdom, w.city(b).unwrap().kingdom);
        assert!(partners(&w, ka, kb));
        assert!(w.chronicle.iter().any(|e| e.text.contains("abren una ruta por tierra")));
        civ::declare_war(&mut w, ka, kb);
        w.tick = 23;
        review_routes(&mut w);
        assert_eq!(routes_of(&w, a).count(), 0);
        assert!(w.caravans.iter().all(|c| c.is_none()), "its caravan went home");
    }

    #[test]
    fn soldiers_at_war_plunder_caravans() {
        let (mut w, a, b) = two_towns(24, true);
        w.city_mut(a).unwrap().food = 300;
        w.city_mut(b).unwrap().food = 0;
        let r = open_route(&mut w, a, b, false);
        let enemy = town(&mut w, 40, 8, None);
        let (ke, ka) = (w.city(enemy).unwrap().kingdom, w.city(a).unwrap().kingdom);
        let (cx, cy) = w.caravans.iter().flatten().next().map(|c| (c.x, c.y)).unwrap();
        let id = w.spawn_unit(HUMAN, cx as i32 + 1, cy as i32, 25.0).unwrap();
        {
            let u = w.units.get_mut(id).unwrap();
            (u.job, u.kingdom, u.city) = (Job::Warrior, Some(ke), Some(enemy));
        }
        civ::declare_war(&mut w, ka, ke);
        let before = w.city(enemy).unwrap().food;
        w.tick = 4;
        run(&mut w, 1);
        assert!(w.caravans.iter().all(|c| c.is_none()), "plundered");
        let route = w.routes[r as usize].as_ref().unwrap();
        assert!(route.convoy.is_none() && route.next_convoy > w.day());
        assert!(w.city(enemy).unwrap().food > before, "the loot went home");
        assert!(w.chronicle.iter().any(|e| e.text.contains("saquea una caravana")));
    }

    #[test]
    fn markets_raise_taxes() {
        let (mut w, a, _) = two_towns(24, true);
        w.city_mut(a).unwrap().gold = 0;
        // the step that opens the 19th day of the month
        w.tick = 19 * TICKS_PER_DAY - 1;
        run(&mut w, 1);
        assert!(w.city(a).unwrap().gold > 0);
    }
}
