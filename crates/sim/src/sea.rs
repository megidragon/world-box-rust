//! Ports and boats. Coastal towns build a port; their fishing boats bring
//! food from the open sea, and a transport ship carries colonists to other
//! islands or warriors to enemy shores.

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use crate::civ::{self, Building, BuildingKind};
use crate::crafts;
use crate::events::{Event, LogKind};
use crate::grid::{Grid, nearest_walkable, ring_point};
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::wonders::{self, Wonder};
use crate::path::{Medium, PathResult};
use crate::society::{self, Custom};
use crate::species;
use crate::terrain::Terrain;
use crate::unit::{Job, Task, Unit, UnitId};
use crate::world::{DAYS_PER_YEAR, TICKS_PER_DAY, World};

/// Smallest body of water worth a port: ponds are not seas.
pub const MIN_SEA: u32 = 120;
/// Passengers a transport ship carries.
pub const CAPACITY: usize = 8;
pub const PORT_WOOD: i32 = 20;
pub const BOAT_WOOD: i32 = 10;
pub const SHIP_WOOD: i32 = 16;
/// How long a ship waits at the pier for its passengers.
const BOARDING_TICKS: u64 = 360;
/// Years between two overseas invasions of the same realm.
const FLEET_COOLDOWN_YEARS: u64 = 4;
/// Smallest landing party worth the trip.
const MIN_CREW: usize = 4;
const PATH_NODES: u32 = 40_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BoatKind {
    Fishing,
    Transport,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mission {
    Colony,
    Invasion { target: u32 },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Voyage {
    /// At its dock.
    Moored { until: u64 },
    /// Out to fish at (x, y); `until` is 0 while still on the way.
    Fishing { x: i32, y: i32, until: u64 },
    /// Waiting at the pier for passengers, then off to (x, y).
    Boarding { x: i32, y: i32, deadline: u64, mission: Mission },
    /// Carrying its passengers to (x, y).
    Sailing { x: i32, y: i32, mission: Mission },
    Returning,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Boat {
    pub id: u32,
    pub kind: BoatKind,
    /// Home port (a building).
    pub port: u32,
    pub city: u32,
    pub kingdom: u32,
    pub x: f32,
    pub y: f32,
    /// Position at the previous tick, for smooth rendering.
    pub px: f32,
    pub py: f32,
    /// Remaining route, reversed: the next tile is the last element.
    pub path: Vec<(i16, i16)>,
    pub voyage: Voyage,
    pub passengers: Vec<UnitId>,
    /// Units on their way to the pier.
    pub expected: Vec<UnitId>,
    pub catch: u8,
    pub facing_left: bool,
    pub moving: bool,
}

impl Boat {
    #[inline]
    pub fn tile(&self) -> (i32, i32) {
        (self.x.floor() as i32, self.y.floor() as i32)
    }

    /// Tiles per tick.
    pub fn speed(&self) -> f32 {
        match self.kind {
            BoatKind::Fishing => 0.09,
            BoatKind::Transport => 0.13,
        }
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            BoatKind::Fishing => "Barca de pesca",
            BoatKind::Transport => "Nave",
        }
    }

    pub fn activity(&self) -> &'static str {
        match &self.voyage {
            Voyage::Moored { .. } => "En el puerto",
            Voyage::Fishing { until: 0, .. } => "Saliendo a faenar",
            Voyage::Fishing { .. } => "Pescando",
            Voyage::Boarding { .. } => "Embarcando",
            Voyage::Sailing { mission: Mission::Colony, .. } => "Llevando colonos",
            Voyage::Sailing { .. } => "Llevando tropas",
            Voyage::Returning => "Volviendo a puerto",
        }
    }

    /// Fishing at its spot (rendered with a little bobbing net).
    pub fn fishing(&self) -> bool {
        matches!(self.voyage, Voyage::Fishing { until, .. } if until > 0) && self.path.is_empty()
    }
}

// ---------------------------------------------------------------- ports

/// Tiles orthogonally around a rectangle (corners excluded).
fn ring(x: i32, y: i32, w: i32, h: i32) -> impl Iterator<Item = (i32, i32)> {
    (x..x + w).flat_map(move |xx| [(xx, y - 1), (xx, y + h)]).chain((y..y + h).flat_map(move |yy| [(x - 1, yy), (x + w, yy)]))
}

/// Water tile where a port's boats moor: beside the pier, on open sea.
pub fn dock(g: &Grid, b: &Building) -> Option<(i32, i32)> {
    ring(b.x, b.y, b.w, b.h)
        .filter(|&(x, y)| g.in_bounds(x, y) && g.sea_size_at(g.idx(x, y)) >= MIN_SEA)
        .max_by_key(|&(x, y)| (g.sea_size_at(g.idx(x, y)), -x - y))
}

/// Land tile of the pier where passengers wait to board.
pub fn pier(b: &Building, dock: (i32, i32)) -> (i32, i32) {
    (dock.0.clamp(b.x, b.x + b.w - 1), dock.1.clamp(b.y, b.y + b.h - 1))
}

/// The city's port, finished or not.
pub fn port_of(w: &World, cid: u32) -> Option<&Building> {
    w.city(cid)?.buildings.iter().filter_map(|&b| w.building(b)).find(|b| b.kind == BuildingKind::Port)
}

/// A spot on the city's shore for a port: a 2x2 patch of its own land that
/// touches open sea and has dry land behind it.
pub fn port_site(w: &World, cid: u32) -> Option<(i32, i32)> {
    let c = w.city(cid)?;
    let (cx, cy, r, me) = (c.cx, c.cy, c.radius(), cid + 1);
    let g = &w.grid;
    let mut best: Option<((i32, i32), i32)> = None;
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let d = (x - cx).pow(2) + (y - cy).pow(2);
            if best.is_some_and(|b| b.1 <= d) {
                continue;
            }
            let fits = (y..y + 2).all(|yy| {
                (x..x + 2).all(|xx| g.in_bounds(xx, yy) && g.buildable_i(g.idx(xx, yy), false) && g.owner[g.idx(xx, yy)] == me)
            });
            if !fits {
                continue;
            }
            let (mut sea, mut land, mut blocked) = (false, false, false);
            for (xx, yy) in ring(x, y, 2, 2) {
                if !g.in_bounds(xx, yy) {
                    continue;
                }
                let i = g.idx(xx, yy);
                if g.building[i] != 0 {
                    blocked = true;
                    break;
                }
                if g.sea_size_at(i) >= MIN_SEA {
                    sea = true;
                } else if g.walkable_i(i) {
                    land = true;
                }
            }
            if sea && land && !blocked {
                best = Some(((x, y), d));
            }
        }
    }
    best.map(|b| b.0)
}

pub fn boats_of(w: &World, port: u32) -> impl Iterator<Item = &Boat> {
    w.boats.iter().flatten().filter(move |b| b.port == port)
}

/// Puts a new boat in the water at the port's dock.
fn launch(w: &mut World, port: u32, kind: BoatKind) -> Option<u32> {
    let p = w.building(port)?;
    let (city, (dx, dy)) = (p.city, dock(&w.grid, p)?);
    let kingdom = w.city(city)?.kingdom;
    let id = w.boats.len() as u32;
    let (x, y) = (dx as f32 + 0.5, dy as f32 + 0.5);
    w.boats.push(Some(Boat {
        id,
        kind,
        port,
        city,
        kingdom,
        x,
        y,
        px: x,
        py: y,
        path: Vec::new(),
        voyage: Voyage::Moored { until: w.tick + 20 },
        passengers: Vec::new(),
        expected: Vec::new(),
        catch: 0,
        facing_left: false,
        moving: false,
    }));
    Some(id)
}

/// Builds the city's port and keeps its fishing fleet afloat.
pub fn city_think(w: &mut World, cid: u32) {
    if !w.laws.get(Law::Seafaring) {
        return;
    }
    let Some(c) = w.city(cid) else { return };
    let (tier, wood, sites) = (c.tier, c.wood, c.sites);
    let sailors = society::city_has(w, cid, Custom::Seafaring);
    let amphibious = species::wades(c.species);
    let Some((port, done)) = port_of(w, cid).map(|b| (b.id, b.done())) else {
        if (tier >= 1 || sailors || amphibious) && sites == 0 && wood >= PORT_WOOD + 10 {
            if let Some((x, y)) = port_site(w, cid) {
                w.city_mut(cid).unwrap().wood -= PORT_WOOD;
                civ::place_port(w, cid, x, y);
            }
        }
        return;
    };
    if !done {
        return;
    }
    let want = match tier {
        0 => 0,
        1 => 1,
        _ => 2,
    } + sailors as usize;
    let have = boats_of(w, port).filter(|b| b.kind == BoatKind::Fishing).count();
    if have < want && wood >= BOAT_WOOD + 10 && launch(w, port, BoatKind::Fishing).is_some() {
        w.city_mut(cid).unwrap().wood -= BOAT_WOOD;
    }
}

/// An idle transport ship of the port, or a new one if the city can afford it.
fn ship(w: &mut World, port: u32) -> Option<u32> {
    let mut busy = false;
    for b in boats_of(w, port).filter(|b| b.kind == BoatKind::Transport) {
        if matches!(b.voyage, Voyage::Moored { .. }) {
            return Some(b.id);
        }
        busy = true;
    }
    if busy {
        return None;
    }
    let city = w.building(port)?.city;
    if w.city(city)?.wood < SHIP_WOOD {
        return None;
    }
    let id = launch(w, port, BoatKind::Transport)?;
    w.city_mut(city)?.wood -= SHIP_WOOD;
    Some(id)
}

/// A water tile of `sea` touching dry land of `region`, close to (x, y).
fn landing(g: &Grid, x: i32, y: i32, sea: u32, region: u32, r: i32) -> Option<(i32, i32)> {
    for ring in 1..=r {
        for k in 0..8 * ring {
            let (dx, dy) = ring_point(ring, k);
            let (wx, wy) = (x + dx, y + dy);
            if !g.in_bounds(wx, wy) || g.sea[g.idx(wx, wy)] != sea {
                continue;
            }
            let shore = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(ax, ay)| g.in_bounds(wx + ax, wy + ay) && g.region[g.idx(wx + ax, wy + ay)] == region);
            if shore {
                return Some((wx, wy));
            }
        }
    }
    None
}

/// The city's finished port: its id, dock and body of water.
fn ready_port(w: &World, cid: u32) -> Option<(u32, (i32, i32), u32)> {
    let p = port_of(w, cid).filter(|b| b.done())?;
    let d = dock(&w.grid, p)?;
    Some((p.id, d, w.grid.sea[w.grid.idx(d.0, d.1)]))
}

/// A crowded island town sends colonists across the sea. Returns false
/// when it has no port, no ship or no land in sight.
pub fn plan_colony(w: &mut World, cid: u32) -> bool {
    if !w.laws.get(Law::Seafaring) {
        return false;
    }
    let Some(c) = w.city(cid) else { return false };
    let (cx, cy, species) = (c.cx, c.cy, c.species);
    let Some((port, _, sea)) = ready_port(w, cid) else { return false };
    let home = w.grid.region[w.grid.idx(cx, cy)];
    let mut found = None;
    for _ in 0..80 {
        let ang = w.rng.f32() * TAU;
        let dist = w.rng.range_f32(18.0, 70.0);
        let (x, y) = (cx + (ang.cos() * dist) as i32, cy + (ang.sin() * dist) as i32);
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let region = w.grid.region[w.grid.idx(x, y)];
        if region == 0 || region == home || !civ::site_ok(w, x, y, species) {
            continue;
        }
        if let Some(l) = landing(&w.grid, x, y, sea, region, 14) {
            found = Some(((x, y), l));
            break;
        }
    }
    let Some((site, (lx, ly))) = found else { return false };
    let Some(boat) = ship(w, port) else { return false };
    let settlers = civ::recruit_settlers(w, cid, site, 4);
    if settlers.is_empty() {
        return false;
    }
    for &id in &settlers {
        if let Some(u) = w.units.get_mut(id) {
            u.task = Task::Embark { boat };
        }
    }
    let deadline = w.tick + BOARDING_TICKS;
    let b = w.boats[boat as usize].as_mut().unwrap();
    b.expected = settlers;
    b.voyage = Voyage::Boarding { x: lx, y: ly, deadline, mission: Mission::Colony };
    if let Some(c) = w.city_mut(cid) {
        c.food -= 8;
    }
    true
}

/// A realm at war with enemies it cannot reach on foot ships its warriors
/// over the sea.
pub fn plan_invasion(w: &mut World, kid: u32) {
    if !w.laws.get(Law::Seafaring) {
        return;
    }
    let Some(k) = w.kingdom(kid) else { return };
    if k.target.is_some() || w.day() < k.last_fleet + FLEET_COOLDOWN_YEARS * DAYS_PER_YEAR {
        return;
    }
    let enemies: Vec<u32> = w.wars.iter().filter_map(|x| if x.a == kid { Some(x.b) } else if x.b == kid { Some(x.a) } else { None }).collect();
    if enemies.is_empty() {
        return;
    }
    // (port, dock, sea, home region) of every port of the realm
    let ports: Vec<(u32, (i32, i32), u32, u32)> = w
        .cities
        .iter()
        .flatten()
        .filter(|c| c.kingdom == kid)
        .filter_map(|c| ready_port(w, c.id).map(|(p, d, s)| (p, d, s, w.grid.region[w.grid.idx(c.cx, c.cy)])))
        .collect();
    let mut best: Option<(u32, usize, (i32, i32), i32)> = None;
    for c in w.cities.iter().flatten().filter(|c| enemies.contains(&c.kingdom)) {
        let region = w.grid.region[w.grid.idx(c.cx, c.cy)];
        for (pi, &(_, d, sea, home)) in ports.iter().enumerate() {
            let dist = (c.cx - d.0).pow(2) + (c.cy - d.1).pow(2);
            if home == region || best.is_some_and(|b| b.3 <= dist) {
                continue;
            }
            if let Some(l) = landing(&w.grid, c.cx, c.cy, sea, region, 16) {
                best = Some((c.id, pi, l, dist));
            }
        }
    }
    let Some((target, pi, (lx, ly), _)) = best else { return };
    let (port, _, _, home) = ports[pi];
    let Some(boat) = ship(w, port) else { return };
    let mut crew = Vec::new();
    {
        let World { units, grid, .. } = &mut *w;
        for u in units.iter_mut() {
            if crew.len() >= CAPACITY {
                break;
            }
            if u.kingdom != Some(kid) || u.job != Job::Warrior || !u.is_adult() || u.is_king() || u.aboard() || matches!(u.task, Task::Embark { .. }) {
                continue;
            }
            let (x, y) = u.tile();
            if !grid.in_bounds(x, y) || grid.region[grid.idx(x, y)] != home {
                continue;
            }
            u.task = Task::Embark { boat };
            u.path.clear();
            crew.push(u.id);
        }
    }
    if crew.len() < MIN_CREW {
        for id in crew {
            if let Some(u) = w.units.get_mut(id) {
                u.task = Task::Idle;
            }
        }
        return;
    }
    let deadline = w.tick + BOARDING_TICKS;
    let b = w.boats[boat as usize].as_mut().unwrap();
    b.expected = crew;
    b.voyage = Voyage::Boarding { x: lx, y: ly, deadline, mission: Mission::Invasion { target } };
    let now = w.day();
    if let Some(k) = w.kingdom_mut(kid) {
        k.last_fleet = now;
    }
}

// ---------------------------------------------------------------- passengers

/// Where a unit bound for `boat` should go: the dock and the pier beside it.
pub fn boarding_point(w: &World, boat: u32) -> Option<((i32, i32), (i32, i32))> {
    let b = w.boats.get(boat as usize)?.as_ref()?;
    if !matches!(b.voyage, Voyage::Boarding { .. }) {
        return None;
    }
    let p = w.building(b.port)?;
    let d = dock(&w.grid, p)?;
    Some((d, pier(p, d)))
}

/// Takes a unit aboard. False when the ship has left or is full.
pub fn board(w: &mut World, boat: u32, u: &mut Unit) -> bool {
    let Some(b) = w.boats.get_mut(boat as usize).and_then(|b| b.as_mut()) else { return false };
    if !matches!(b.voyage, Voyage::Boarding { .. }) || b.passengers.len() >= CAPACITY {
        return false;
    }
    b.expected.retain(|&id| id != u.id);
    b.passengers.push(u.id);
    u.task = Task::Aboard { boat };
    u.path.clear();
    (u.x, u.y) = (b.x, b.y);
    true
}

// ---------------------------------------------------------------- sailing

/// Moves every boat one tick.
pub fn update(w: &mut World) {
    for id in 0..w.boats.len() {
        let Some(mut b) = w.boats[id].take() else { continue };
        if tick_boat(w, &mut b) {
            w.boats[id] = Some(b);
        } else {
            let stranded = {
                let (x, y) = b.tile();
                !(w.grid.in_bounds(x, y) && w.grid.is_water_i(w.grid.idx(x, y)))
            };
            release(w, &mut b, false, stranded);
        }
    }
}

/// One tick of a boat; false when it is gone (stranded, or its port lost).
fn tick_boat(w: &mut World, b: &mut Boat) -> bool {
    b.px = b.x;
    b.py = b.y;
    b.moving = false;
    let (tx, ty) = b.tile();
    if !w.grid.in_bounds(tx, ty) || !w.grid.is_water_i(w.grid.idx(tx, ty)) {
        return false;
    }
    if let Some(k) = w.city(b.city).map(|c| c.kingdom) {
        b.kingdom = k;
    }
    let home = w.building(b.port).filter(|p| p.kind == BuildingKind::Port).and_then(|p| dock(&w.grid, p));
    match b.voyage.clone() {
        Voyage::Moored { until } => {
            if home.is_none() {
                return false;
            }
            if b.kind == BoatKind::Fishing && w.tick >= until && w.laws.get(Law::Seafaring) && !set_out_fishing(w, b, home.unwrap()) {
                b.voyage = Voyage::Moored { until: w.tick + 30 * TICKS_PER_DAY };
            }
        }
        Voyage::Fishing { x, y, until } => {
            if !b.path.is_empty() {
                sail(w, b);
            } else if until == 0 {
                // a long day's fishing: weeks out at sea
                b.voyage = Voyage::Fishing { x, y, until: w.tick + w.rng.range(90, 170) as u64 * TICKS_PER_DAY };
            } else if w.tick >= until {
                let deep = w.grid.in_bounds(x, y) && w.grid.terrain(x, y) == Terrain::Deep;
                // the shoals around make the haul, and the nets thin them out
                let shoals = net(w, b.x, b.y, 3.0, 0.35);
                let seamen = if lore::knows(w, b.kingdom, Lore::Sailing) { 2 } else { 0 } + if wonders::owns(w, b.kingdom, Wonder::Lighthouse) { 3 } else { 0 };
                b.catch = (w.rng.range(4, 8) + if deep { 2 } else { 0 } + (shoals as i32 * 2).min(10) + seamen) as u8;
                if !head_home(w, b, home) {
                    return false;
                }
            }
        }
        Voyage::Boarding { x, y, deadline, mission } => {
            if home.is_none() {
                return false;
            }
            let me = b.id;
            b.expected.retain(|&id| w.units.get(id).is_some_and(|u| u.task == Task::Embark { boat: me }));
            if b.expected.is_empty() || b.passengers.len() >= CAPACITY || w.tick >= deadline {
                depart(w, b, (x, y), mission);
            }
        }
        Voyage::Sailing { x, y, mission } => {
            if !b.path.is_empty() {
                sail(w, b);
            } else if disembark(w, b, Some(mission)) {
                if !head_home(w, b, home) {
                    return false;
                }
            } else if b.tile() != (x, y) && plot(w, b, (x, y)) {
                // blown off course: try again
            } else if !head_home(w, b, home) {
                return false;
            }
        }
        Voyage::Returning => {
            if !b.path.is_empty() {
                sail(w, b);
            } else {
                if home.is_none() {
                    return false;
                }
                // anyone still aboard (a landing that failed) goes back ashore
                disembark(w, b, None);
                if b.catch > 0 {
                    if let Some(c) = w.city_mut(b.city) {
                        c.food += b.catch as i32;
                    }
                    b.catch = 0;
                }
                b.voyage = Voyage::Moored { until: w.tick + w.rng.range(60, 160) as u64 * TICKS_PER_DAY };
            }
        }
    }
    for &id in &b.passengers {
        if let Some(u) = w.units.get_mut(id) {
            (u.x, u.y, u.px, u.py) = (b.x, b.y, b.px, b.py);
        }
    }
    true
}

/// Casts off with whoever made it aboard, or gives up if nobody did.
fn depart(w: &mut World, b: &mut Boat, to: (i32, i32), mission: Mission) {
    for id in std::mem::take(&mut b.expected) {
        if let Some(u) = w.units.get_mut(id) {
            if u.task == (Task::Embark { boat: b.id }) {
                u.task = Task::Idle;
            }
        }
    }
    if b.passengers.is_empty() {
        b.voyage = Voyage::Moored { until: w.tick };
        return;
    }
    if !plot(w, b, to) {
        disembark(w, b, None);
        b.voyage = Voyage::Moored { until: w.tick };
        return;
    }
    b.voyage = Voyage::Sailing { x: to.0, y: to.1, mission };
    let city = w.city(b.city).map(|c| c.name.clone()).unwrap_or_default();
    let (x, y) = b.tile();
    match mission {
        Mission::Colony => w.log(LogKind::Civ, format!("Colonos de {city} zarpan en busca de nuevas tierras"), x, y),
        Mission::Invasion { target } => {
            let realm = w.kingdom(b.kingdom).map(|k| k.name.clone()).unwrap_or_default();
            if let Some(t) = w.city(target).map(|c| c.name.clone()) {
                w.log(LogKind::War, format!("{realm} envía una flota contra {t}"), x, y);
            }
        }
    }
}

/// Puts the passengers ashore next to the boat. False if there is no shore.
fn disembark(w: &mut World, b: &mut Boat, mission: Option<Mission>) -> bool {
    if b.passengers.is_empty() {
        return true;
    }
    let (tx, ty) = b.tile();
    let Some((lx, ly)) = nearest_walkable(&w.grid, tx, ty, 2) else { return false };
    let landed = b.passengers.len();
    for (k, id) in std::mem::take(&mut b.passengers).into_iter().enumerate() {
        let Some(u) = w.units.get_mut(id) else { continue };
        let (ox, oy) = ((k % 3) as f32 * 0.2 + 0.3, (k / 3) as f32 * 0.2 + 0.3);
        (u.x, u.y) = (lx as f32 + ox, ly as f32 + oy);
        (u.px, u.py) = (u.x, u.y);
        u.path.clear();
        u.task = match mission {
            Some(Mission::Invasion { target }) => Task::March { city: target },
            _ => Task::Idle,
        };
    }
    if let Some(Mission::Invasion { target }) = mission {
        let realm = w.kingdom(b.kingdom).map(|k| k.name.clone()).unwrap_or_default();
        let place = match w.city(target) {
            Some(c) => format!("cerca de {}", c.name),
            None => "en la costa enemiga".to_string(),
        };
        w.log(LogKind::War, format!("{realm} desembarca {landed} soldados {place}"), lx, ly);
        if let Some(k) = w.kingdom_mut(b.kingdom) {
            k.target.get_or_insert(target);
        }
    }
    true
}

/// Leaves the boat's passengers ashore (or drowns them, `drown`) and lets
/// those still walking to the pier go. `wrecked`: debris on the water.
fn release(w: &mut World, b: &mut Boat, drown: bool, wrecked: bool) {
    let (tx, ty) = b.tile();
    let shore = if drown { None } else { nearest_walkable(&w.grid, tx, ty, 8) };
    let mut lost = 0;
    for id in std::mem::take(&mut b.passengers) {
        let Some(u) = w.units.get_mut(id) else { continue };
        match shore {
            Some((lx, ly)) => {
                (u.x, u.y) = (lx as f32 + 0.5, ly as f32 + 0.5);
                (u.px, u.py) = (u.x, u.y);
                u.path.clear();
                u.task = Task::Idle;
            }
            None => {
                u.hp = 0;
                u.dead = true;
                lost += 1;
            }
        }
    }
    for id in std::mem::take(&mut b.expected) {
        if let Some(u) = w.units.get_mut(id) {
            if u.task == (Task::Embark { boat: b.id }) {
                u.task = Task::Idle;
            }
        }
    }
    if drown || wrecked {
        w.push_event(Event::BuildingLost { x: b.x, y: b.y });
    }
    if lost > 0 {
        let city = w.city(b.city).map(|c| c.name.clone()).unwrap_or_default();
        w.log(LogKind::Disaster, format!("Naufraga una nave de {city} con {lost} a bordo"), tx, ty);
    }
}

/// Lightning, meteors and the like sink the boats they hit (and wreck the
/// convoys of the trade routes).
pub fn sink_near(w: &mut World, x: f32, y: f32, r: f32) {
    crate::trade::wreck_near(w, x, y, r);
    for id in 0..w.boats.len() {
        let hit = w.boats[id].as_ref().is_some_and(|b| (b.x - x).powi(2) + (b.y - y).powi(2) <= r * r);
        if hit {
            let mut b = w.boats[id].take().unwrap();
            release(w, &mut b, true, true);
        }
    }
}

fn sail(w: &World, b: &mut Boat) {
    let Some(&(nx, ny)) = b.path.last() else { return };
    let (nx, ny) = (nx as i32, ny as i32);
    if !w.grid.in_bounds(nx, ny) || !w.grid.sailable_i(w.grid.idx(nx, ny)) {
        // the sea changed under the route (or froze over): it will be planned again
        b.path.clear();
        return;
    }
    let (tx, ty) = (nx as f32 + 0.5, ny as f32 + 0.5);
    let (dx, dy) = (tx - b.x, ty - b.y);
    let d = (dx * dx + dy * dy).sqrt();
    let lit = wonders::owns(w, b.kingdom, Wonder::Lighthouse);
    let speed = b.speed() * if lore::knows(w, b.kingdom, Lore::Sailing) { 1.2 } else { 1.0 } * if lit { 1.25 } else { 1.0 };
    if d <= speed {
        (b.x, b.y) = (tx, ty);
        b.path.pop();
    } else {
        b.x += dx / d * speed;
        b.y += dy / d * speed;
    }
    if dx.abs() > 0.01 {
        b.facing_left = dx < 0.0;
    }
    b.moving = true;
}

/// Charts a route over water; false if there is none.
fn plot(w: &mut World, b: &mut Boat, to: (i32, i32)) -> bool {
    let from = b.tile();
    let World { pathfinder, grid, .. } = w;
    let (res, _) = pathfinder.find_in(grid, Medium::Water, from, to, PATH_NODES, &mut b.path);
    res == PathResult::Found
}

fn head_home(w: &mut World, b: &mut Boat, home: Option<(i32, i32)>) -> bool {
    match home {
        Some(d) if plot(w, b, d) => {
            b.voyage = Voyage::Returning;
            true
        }
        _ => false,
    }
}

/// Fish shoals within `r` of (x, y); with chance `take` a net (or a line)
/// takes one of them for good.
pub fn net(w: &mut World, x: f32, y: f32, r: f32, take: f32) -> u32 {
    let mut found: Vec<u32> = Vec::new();
    w.spatial.for_each_near(x, y, r, |idx| {
        if w.units.get_idx(idx).is_some_and(|u| u.species == species::FISH && !u.dead && u.dist2(x, y) <= r * r) {
            found.push(idx);
        }
    });
    if let Some(&idx) = found.first() {
        if w.rng.chance(take) {
            if let Some(u) = w.units.get_idx_mut(idx) {
                u.dead = true;
                u.hp = 0;
            }
        }
    }
    found.len() as u32
}

/// Picks a fishing ground a few tiles out: where the shoals are, and
/// preferably deep water.
fn set_out_fishing(w: &mut World, b: &mut Boat, home: (i32, i32)) -> bool {
    // no need to fish while the town's stores are full
    if w.city(b.city).is_some_and(|c| c.food >= crafts::food_cap_in(w, c)) {
        return false;
    }
    let sea = w.grid.sea[w.grid.idx(home.0, home.1)];
    let mut grounds: Vec<(f32, i32, i32)> = Vec::new();
    for _ in 0..24 {
        let ang = w.rng.f32() * TAU;
        let dist = w.rng.range_f32(4.0, 13.0);
        let (x, y) = (home.0 + (ang.cos() * dist) as i32, home.1 + (ang.sin() * dist) as i32);
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if w.grid.sea[i] != sea {
            continue;
        }
        let deep = w.grid.terrain_i(i) == Terrain::Deep;
        let mut shoals = 0;
        w.spatial.for_each_near(x as f32 + 0.5, y as f32 + 0.5, 3.0, |idx| {
            if w.units.get_idx(idx).is_some_and(|u| u.species == species::FISH) {
                shoals += 1;
            }
        });
        grounds.push((shoals as f32 * 1.5 + if deep { 1.0 } else { 0.0 } + w.rng.f32(), x, y));
    }
    grounds.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, x, y) in grounds.into_iter().take(4) {
        if plot(w, b, (x, y)) {
            b.voyage = Voyage::Fishing { x, y, until: 0 };
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::terrain::H_LAND;

    #[test]
    fn nets_find_shoals_and_can_empty_them() {
        let mut w = World::empty(32, 32, 6);
        w.grid.compute_regions();
        for k in 0..3 {
            w.spawn_unit(species::FISH, 15 + k, 16, 2.0).unwrap();
        }
        w.spatial.rebuild(&w.units);
        assert_eq!(net(&mut w, 2.5, 2.5, 3.0, 1.0), 0, "no fish out here");
        assert_eq!(net(&mut w, 16.5, 16.5, 3.0, 0.0), 3);
        assert_eq!(net(&mut w, 16.5, 16.5, 3.0, 1.0), 3);
        assert_eq!(w.units.iter().count(), 2, "the net took a shoal");
    }

    /// Two islands 20 tiles apart in a deep sea, and a town on the western one.
    fn archipelago() -> (World, u32) {
        let mut w = World::empty(96, 48, 1);
        for y in 0..48 {
            for x in 0..96 {
                let west = (6..34).contains(&x) && (8..40).contains(&y);
                let east = (54..90).contains(&x) && (8..40).contains(&y);
                let i = w.grid.idx(x, y);
                w.grid.height[i] = if west || east { H_LAND + 20 } else { 40 };
            }
        }
        w.grid.compute_regions();
        w.regions_dirty = false;
        let id = w.spawn_unit(species::HUMAN, 26, 24, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 26, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        for _ in 0..12 {
            let id = w.spawn_unit(species::HUMAN, 24, 24, 25.0).unwrap();
            let u = w.units.get_mut(id).unwrap();
            u.city = Some(cid);
            u.kingdom = Some(0);
        }
        civ::census(&mut w);
        let c = w.city_mut(cid).unwrap();
        (c.tier, c.wood, c.food) = (2, 200, 200);
        // the town reaches the shore three tiles east of its hall
        for y in 18..30 {
            for x in 22..34 {
                let i = w.grid.idx(x, y);
                w.grid.owner[i] = cid + 1;
            }
        }
        (w, cid)
    }

    fn finish_port(w: &mut World, cid: u32) -> u32 {
        city_think(w, cid);
        let port = port_of(w, cid).expect("a coastal town plans a port").id;
        let b = w.buildings[port as usize].as_mut().unwrap();
        b.progress = b.needed;
        port
    }

    #[test]
    fn coastal_towns_build_ports_and_fish() {
        let (mut w, cid) = archipelago();
        let port = finish_port(&mut w, cid);
        let p = w.building(port).unwrap();
        assert_eq!(p.x + p.w, 34, "the port stands on the shore");
        assert!(dock(&w.grid, p).is_some());
        city_think(&mut w, cid);
        assert_eq!(boats_of(&w, port).count(), 1);
        // boats stay in port while the stores are full
        w.city_mut(cid).unwrap().food = 0;
        let food = w.city(cid).unwrap().food;
        let mut fished = false;
        for _ in 0..1500 * TICKS_PER_DAY {
            update(&mut w);
            w.tick += 1;
            fished |= w.boats.iter().flatten().any(|b| b.fishing());
        }
        assert!(fished, "the boat went out to fish");
        assert!(w.city(cid).unwrap().food > food, "and brought fish home");
    }

    #[test]
    fn colonists_cross_the_sea() {
        let (mut w, cid) = archipelago();
        finish_port(&mut w, cid);
        assert!(plan_colony(&mut w, cid), "the other island is in sight");
        let boat = w.boats.iter().flatten().find(|b| b.kind == BoatKind::Transport).map(|b| b.id).unwrap();
        assert_eq!(w.boats[boat as usize].as_ref().unwrap().expected.len(), 4);
        let mut sailed = false;
        for _ in 0..3000 {
            w.step();
            sailed |= w.boats.iter().flatten().any(|b| matches!(b.voyage, Voyage::Sailing { .. }));
            if w.cities.iter().flatten().any(|c| c.cx >= 54) {
                break;
            }
        }
        assert!(sailed, "the settlers boarded and set sail");
        assert!(w.cities.iter().flatten().any(|c| c.cx >= 54), "a colony was founded on the eastern island");
        assert!(w.chronicle.iter().any(|e| e.text.contains("zarpan")));
    }

    #[test]
    fn stranded_and_struck_boats_are_lost() {
        let (mut w, cid) = archipelago();
        let port = finish_port(&mut w, cid);
        city_think(&mut w, cid);
        let (bx, by) = boats_of(&w, port).next().unwrap().tile();
        // raising land under the boat leaves it stranded
        let i = w.grid.idx(bx, by);
        w.grid.height[i] = H_LAND + 20;
        w.grid.compute_regions();
        update(&mut w);
        assert_eq!(boats_of(&w, port).count(), 0);
        // a new boat, sunk by lightning
        city_think(&mut w, cid);
        let b = boats_of(&w, port).next().unwrap();
        let (x, y) = (b.x, b.y);
        sink_near(&mut w, x, y, 1.0);
        assert_eq!(boats_of(&w, port).count(), 0);
    }
}
