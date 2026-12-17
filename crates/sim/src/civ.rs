//! Settlements, realms, diplomacy and war.

use serde::{Deserialize, Serialize};

use crate::books;
use crate::defense;
use crate::era;
use crate::events::{Event, LogKind};
use crate::geology;
use crate::grid::{Grid, ring_point};
use crate::heart;
use crate::laws::Law;
use crate::magic;
use crate::names;
use crate::rng::hash2;
use crate::politics;
use crate::relics;
use crate::religion::{self, Tenet};
use crate::roads;
use crate::ruins;
use crate::sea;
use crate::trade;
use crate::crafts;
use crate::wonders::{self, Wonder};
use crate::lore::{self, Lore};
use crate::season;
use crate::society::{self, Custom};
use crate::species::{self, STONEBORN, SpeciesId};
use crate::terrain::*;
use crate::tongue;
use crate::war;
use crate::traits::Trait;
use crate::unit::*;
use crate::world::{DAYS_PER_YEAR, World};
use crate::genetics::Heritage;

pub const KINGDOM_COLORS: usize = 16;
/// Days between a city's reviews, and a realm's.
const CITY_THINK: u64 = 60;
const KINGDOM_THINK: u64 = 120;
const SIEGE_TO_CAPTURE: u32 = 600;
pub(crate) const TIER_POP: [u32; 4] = [0, 8, 22, 45];
pub const TIER_NAMES: [&str; 4] = ["Campamento", "Aldea", "Pueblo", "Ciudad"];
const TIER_ARTICLE: [&str; 4] = ["un campamento", "una aldea", "un pueblo", "una ciudad"];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BuildingKind {
    Hall,
    House,
    /// Pier on the shore where the city's boats moor.
    Port,
    /// Watchtower: shoots at enemies in range.
    Tower,
    /// House of worship: spreads the town's faith and guards it.
    Temple,
    /// Stalls where the town's trade is done.
    Market,
    /// Keeps the harvest from spoiling.
    Granary,
    /// Tools for the workers and a forge for iron.
    Workshop,
    /// One of the world's great works (which one: see `wonders`).
    Wonder,
    /// Shelves for the town's books and scholars to copy them.
    Library,
    /// Where the gifted learn their arts.
    School,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Building {
    pub id: u32,
    pub kind: BuildingKind,
    pub city: u32,
    pub species: SpeciesId,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub progress: u16,
    pub needed: u16,
    pub hp: i32,
    pub max_hp: i32,
}

impl Building {
    #[inline]
    pub fn done(&self) -> bool {
        self.progress >= self.needed
    }

    pub fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    pub fn door(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct City {
    pub id: u32,
    pub name: String,
    pub kingdom: u32,
    pub species: SpeciesId,
    /// Centre tile of the town hall.
    pub cx: i32,
    pub cy: i32,
    pub hall: u32,
    pub buildings: Vec<u32>,
    pub food: i32,
    pub wood: i32,
    pub stone: i32,
    pub ore: i32,
    /// The treasury, filled by the market and by trade.
    pub gold: i32,
    /// Finished granaries, and whether there is a finished workshop.
    pub granaries: u8,
    pub workshop: bool,
    /// Goods bought and sold this year, and last year.
    pub traded: u32,
    pub traded_last: u32,
    /// Trees felled this year (the forest may take offence).
    pub felled: u16,
    /// 0 none, 1 palisade, 2 stone walls (see `defense::WALLS`).
    pub walls: u8,
    /// Its way of life (index into `World::cultures`).
    pub culture: u32,
    pub religion: Option<u32>,
    pub pop: u32,
    pub adults: u32,
    pub housing: u32,
    pub tiles: u32,
    pub farms: u32,
    pub sites: u32,
    pub jobs: [u32; JOB_COUNT],
    pub tier: u8,
    pub founded: u64,
    pub next_think: u64,
    pub siege: u32,
    pub siege_by: Option<u32>,
    pub last_siege: u64,
    /// No room left for new houses: claim more land.
    pub cramped: bool,
    /// Consecutive reviews with nobody living here.
    pub empty_reviews: u8,
}

impl City {
    pub fn tier_name(&self) -> &'static str {
        TIER_NAMES[self.tier as usize]
    }

    /// How far the city may claim land.
    pub fn radius(&self) -> i32 {
        [6, 8, 11, 14][self.tier as usize]
    }

    /// Capture progress in 0..=1.
    pub fn siege_progress(&self) -> f32 {
        self.siege as f32 / SIEGE_TO_CAPTURE as f32
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kingdom {
    pub id: u32,
    pub name: String,
    pub species: SpeciesId,
    pub color: u8,
    pub capital: Option<u32>,
    pub king: Option<UnitId>,
    pub founded: u64,
    pub next_think: u64,
    pub pop: u32,
    pub army: u32,
    pub cities: u32,
    /// Enemy city the armies are marching on.
    pub target: Option<u32>,
    /// When the last fleet set sail to invade overseas.
    pub last_fleet: u64,
    /// Ruling house, and since when it rules.
    pub dynasty: Option<u32>,
    pub dynasty_since: u64,
    /// Realm it pays tribute to, and since when.
    pub overlord: Option<u32>,
    pub vassal_since: u64,
    /// Discoveries it has made (bits of `lore::Lore`), lore gathered
    /// towards the next one, and which one that is.
    pub known: u32,
    pub lore: f32,
    pub studying: Option<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct War {
    pub a: u32,
    pub b: u32,
    pub since: u64,
    /// Cities taken during this war by `a` and by `b`.
    pub gains: [u32; 2],
    /// People of `a` and of `b` fallen in it.
    #[serde(default)]
    pub losses: [u32; 2],
}

/// Notes a death in battle: someone of `realm` struck down by its enemies.
pub fn war_loss(w: &mut World, realm: u32, foe: Option<u32>) {
    for war in w.wars.iter_mut() {
        let side = if war.a == realm { 0 } else if war.b == realm { 1 } else { continue };
        let other = if side == 0 { war.b } else { war.a };
        if foe.is_none_or(|f| f == other) {
            war.losses[side] += 1;
        }
    }
}

/// The realm whose land a tile is, if any.
pub fn realm_at(w: &World, i: usize) -> Option<u32> {
    w.grid.owner[i].checked_sub(1).and_then(|c| w.city(c)).map(|c| c.kingdom)
}

/// What a town's storehouses hold of wood, stone and ore; the rest spoils.
pub fn wood_cap(c: &City) -> i32 {
    150 + c.pop as i32 * 4
}

pub fn stone_cap(c: &City) -> i32 {
    150 + c.pop as i32 * 4
}

pub fn ore_cap(c: &City) -> i32 {
    60 + c.pop as i32 * 2
}

/// The day's business: a fresh count of every town, then the reviews due.
pub fn update(w: &mut World) {
    census(w);
    let now = w.day();
    for cid in 0..w.cities.len() {
        if matches!(&w.cities[cid], Some(c) if c.next_think <= now) {
            city_think(w, cid as u32);
        }
    }
    for kid in 0..w.kingdoms.len() {
        if matches!(&w.kingdoms[kid], Some(k) if k.next_think <= now) {
            kingdom_think(w, kid as u32);
        }
    }
}

/// Recounts populations, jobs and armies.
pub fn census(w: &mut World) {
    let World { units, cities, kingdoms, census, hearts, .. } = w;
    let mut spirits = vec![0i32; cities.len()];
    census.species = [0; species::COUNT];
    census.city_members.resize_with(cities.len(), Vec::new);
    for m in census.city_members.iter_mut() {
        m.clear();
    }
    for c in cities.iter_mut().flatten() {
        c.pop = 0;
        c.adults = 0;
        c.jobs = [0; JOB_COUNT];
    }
    for k in kingdoms.iter_mut().flatten() {
        k.pop = 0;
        k.army = 0;
        k.cities = 0;
    }
    for u in units.iter() {
        census.species[u.species as usize] += 1;
        let Some(cid) = u.city else { continue };
        let Some(Some(c)) = cities.get_mut(cid as usize) else { continue };
        c.pop += 1;
        spirits[cid as usize] += hearts.mood(u.id) as i32;
        if u.is_adult() {
            c.adults += 1;
            c.jobs[u.job as usize] += 1;
        }
        census.city_members[cid as usize].push(u.id.idx);
    }
    census.city_mood = spirits.iter().zip(&census.city_members).map(|(s, m)| (s / m.len().max(1) as i32) as i8).collect();
    for c in cities.iter().flatten() {
        if let Some(Some(k)) = kingdoms.get_mut(c.kingdom as usize) {
            k.pop += c.pop;
            k.army += c.jobs[Job::Warrior as usize];
            k.cities += 1;
        }
    }
}

// ---------------------------------------------------------------- cities

fn city_think(w: &mut World, cid: u32) {
    let now = w.day();
    let hall = {
        let c = w.cities[cid as usize].as_mut().unwrap();
        c.next_think = now + CITY_THINK;
        c.hall
    };
    if w.building(hall).is_none() {
        destroy_city(w, cid);
        return;
    }
    // A town nobody lives in falls into ruin.
    let deserted = {
        let c = w.city_mut(cid).unwrap();
        c.empty_reviews = if c.pop == 0 { c.empty_reviews.saturating_add(1) } else { 0 };
        c.empty_reviews >= 4
    };
    if deserted {
        destroy_city(w, cid);
        return;
    }
    if let Some(c) = w.city_mut(cid) {
        // Storehouses are finite: surplus spoils.
        c.wood = c.wood.min(wood_cap(c));
        c.stone = c.stone.min(stone_cap(c));
        c.ore = c.ore.min(ore_cap(c));
    }
    if let Some(cap) = w.city(cid).map(|c| crafts::food_cap_in(w, c)) {
        let c = w.city_mut(cid).unwrap();
        c.food = c.food.min(cap);
    }
    refresh_buildings(w, cid);
    survey_land(w, cid);
    update_tier(w, cid);
    grow_territory(w, cid);
    assign_jobs(w, cid);
    plan_construction(w, cid);
    sea::city_think(w, cid);
    defense::city_think(w, cid);
    religion::city_think(w, cid);
    trade::city_think(w, cid);
    roads::city_think(w, cid);
    crafts::city_think(w, cid);
    books::city_think(w, cid);
    magic::city_think(w, cid);
    wonders::city_think(w, cid);
    plan_farms(w, cid);
    births(w, cid);
    heart::city_think(w, cid);
    expansion(w, cid);
    if let Some(c) = w.city_mut(cid) {
        if now.saturating_sub(c.last_siege) > 120 {
            c.siege = c.siege.saturating_sub(60);
            if c.siege == 0 {
                c.siege_by = None;
            }
        }
    }
}

fn refresh_buildings(w: &mut World, cid: u32) {
    let roomy = w.city(cid).is_some_and(|c| lore::knows(w, c.kingdom, Lore::Architecture));
    let aqueduct = w.city(cid).is_some_and(|c| wonders::owns(w, c.kingdom, Wonder::Aqueduct));
    let World { cities, buildings, .. } = w;
    let Some(c) = cities[cid as usize].as_mut() else { return };
    c.buildings.retain(|&b| matches!(buildings.get(b as usize), Some(Some(_))));
    let (mut housing, mut sites) = (0, 0);
    let (mut granaries, mut workshop) = (0u8, false);
    for &b in &c.buildings {
        let Some(b) = buildings[b as usize].as_mut() else { continue };
        if b.done() {
            housing += match b.kind {
                BuildingKind::Hall => 6 + 2 * c.tier as u32,
                BuildingKind::House => if roomy { 5 } else { 4 },
                BuildingKind::Port | BuildingKind::Tower | BuildingKind::Temple | BuildingKind::Market | BuildingKind::Wonder | BuildingKind::Library | BuildingKind::School => 0,
                BuildingKind::Granary => {
                    granaries += 1;
                    0
                }
                BuildingKind::Workshop => {
                    workshop = true;
                    0
                }
            };
            if b.hp < b.max_hp {
                b.hp = (b.hp + 4).min(b.max_hp);
            }
        } else {
            sites += 1;
        }
    }
    c.housing = housing + if aqueduct { 6 } else { 0 };
    c.sites = sites;
    c.granaries = granaries;
    c.workshop = workshop;
}

#[cfg(test)]
pub fn refresh_buildings_for_tests(w: &mut World, cid: u32) {
    refresh_buildings(w, cid);
}

fn survey_land(w: &mut World, cid: u32) {
    let Some((cx, cy, orchards)) = w.city(cid).map(|c| (c.cx, c.cy, species::def(c.species).orchards)) else { return };
    let me = cid + 1;
    let g = &w.grid;
    let (mut tiles, mut farms) = (0, 0);
    for y in (cy - 16).max(0)..=(cy + 16).min(g.h - 1) {
        for x in (cx - 16).max(0)..=(cx + 16).min(g.w - 1) {
            let i = g.idx(x, y);
            if g.owner[i] == me {
                tiles += 1;
                if g.surface[i] == Surface::Farmland || (orchards && g.flora[i] == Flora::Bush) {
                    farms += 1;
                }
            }
        }
    }
    let c = w.city_mut(cid).unwrap();
    c.tiles = tiles;
    c.farms = farms;
}

fn update_tier(w: &mut World, cid: u32) {
    let c = w.cities[cid as usize].as_mut().unwrap();
    let tier = TIER_POP.iter().rposition(|&p| c.pop >= p).unwrap_or(0) as u8;
    if tier > c.tier {
        c.tier = tier;
        let text = format!("{} crece: ahora es {}", c.name, TIER_ARTICLE[tier as usize]);
        let (x, y) = (c.cx, c.cy);
        w.log(LogKind::Info, text, x, y);
    } else if c.tier > 0 && c.pop * 10 < TIER_POP[c.tier as usize] * 6 {
        c.tier -= 1;
    }
}

fn grow_territory(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let r = c.radius();
    let cap = ((2 * r + 1) * (2 * r + 1)) as u32 * 3 / 4;
    let target = (40 + c.pop * 5 + c.tier as u32 * 20 + if c.cramped { 30 } else { 0 }).min(cap);
    if c.tiles >= target {
        return;
    }
    let (cx, cy, me) = (c.cx, c.cy, cid + 1);
    let seaward = species::wades(c.species);
    let g = &w.grid;
    let mut cands: Vec<(i32, usize)> = Vec::new();
    for y in (cy - r).max(0)..=(cy + r).min(g.h - 1) {
        for x in (cx - r).max(0)..=(cx + r).min(g.w - 1) {
            let i = g.idx(x, y);
            if g.owner[i] != 0 || g.terrain_i(i) == Terrain::Deep {
                continue;
            }
            let d2 = (x - cx).pow(2) + (y - cy).pow(2);
            if d2 > r * r {
                continue;
            }
            let adjacent = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| g.in_bounds(x + dx, y + dy) && g.owner[g.idx(x + dx, y + dy)] == me);
            if adjacent {
                let near = if seaward && g.terrain_i(i) == Terrain::Shallow { d2 / 3 } else { d2 };
                cands.push((near * 8 + (hash2(x, y, me) % 8) as i32, i));
            }
        }
    }
    cands.sort_unstable();
    let n = ((target - c.tiles) as usize).min(4).min(cands.len());
    for &(_, i) in cands.iter().take(n) {
        w.grid.owner[i] = me;
        w.grid.mark_dirty_i(i);
    }
    w.city_mut(cid).unwrap().tiles += n as u32;
}

fn assign_jobs(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let def = species::def(c.species);
    let adults = c.adults as f32;
    let at_war = w.wars_of(c.kingdom) > 0;
    let food_pc = c.food as f32 / c.pop.max(1) as f32;
    let pressure = if food_pc < 1.0 {
        1.5
    } else if food_pc < 3.0 {
        1.15
    } else if food_pc < 6.0 {
        0.85
    } else {
        0.5
    };
    let share = |s: f32| (adults * s).round() as u32;
    let mut want = [0u32; JOB_COUNT];
    let warlike = society::city_has(w, cid, Custom::Warlike);
    let mining = society::city_has(w, cid, Custom::Mining);
    let martial = if warlike { 0.05 } else { 0.0 };
    want[Job::Warrior as usize] = if c.adults >= 4 { share(if at_war { 0.35 } else { 0.12 } + martial).max(1) } else { 0 };
    let roadmen = if roads::busy(w, cid) { if c.adults >= 14 { 2 } else { 1 } } else { 0 };
    want[Job::Builder as usize] = (c.sites * 2).min(3).min(c.adults / 3 + 1).max(roadmen);
    if def.farms {
        want[Job::Farmer as usize] = share(0.28 * pressure).max(1);
        want[Job::Gatherer as usize] = share(0.08 * pressure);
    } else {
        want[Job::Gatherer as usize] = share(0.42 * pressure).max(1);
    }
    want[Job::Woodcutter as usize] = if c.wood < 40 {
        share(0.2).max(1)
    } else if c.wood < 100 {
        share(0.08)
    } else {
        0
    };
    want[Job::Miner as usize] = if def.house_stone > 0 {
        if c.stone < 60 {
            share(0.18).max(1)
        } else if c.stone < 150 {
            share(0.08)
        } else {
            0
        }
    } else if c.stone < 20 || (c.tier >= 2 && c.stone < 60) {
        share(0.06).max(if c.tier >= 2 { 1 } else { 0 })
    } else {
        0
    } + if mining && c.tier >= 1 { 1 } else { 0 }
        + if c.tier >= 1 && c.adults >= 8 && geology::worth_digging(w, cid) { 1 } else { 0 };
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();

    let mut have = [0u32; JOB_COUNT];
    for &idx in &members {
        if let Some(u) = w.units.get_idx(idx) {
            if u.city == Some(cid) && u.is_adult() {
                have[u.job as usize] += 1;
            }
        }
    }
    let warrior = Job::Warrior as usize;
    for &idx in &members {
        let Some(u) = w.units.get_idx_mut(idx) else { continue };
        if u.city != Some(cid) || !u.is_adult() {
            continue;
        }
        // temperament: the peaceful and the cowardly avoid arms, the warlike seek them
        let shy = u.has(Trait::Peaceful) || u.has(Trait::Coward);
        let eager = u.has(Trait::Warlike);
        let j = u.job as usize;
        if u.job != Job::None && have[j] <= want[j] && !(shy && j == warrior) {
            continue;
        }
        let mut best = None;
        let mut best_gap = 0i32;
        for (k, (&wk, &hk)) in want.iter().zip(have.iter()).enumerate().skip(1) {
            let gap = wk as i32 - hk as i32;
            if gap > best_gap && !(shy && k == warrior) {
                best_gap = gap;
                best = Some(k);
            }
        }
        if eager && j != warrior && want[warrior] > have[warrior] {
            best = Some(warrior);
        }
        if best.is_none() && u.job == Job::None {
            best = (1..JOB_COUNT).filter(|&k| !(shy && k == warrior)).max_by_key(|&k| want[k]);
        }
        if let Some(k) = best {
            have[j] -= 1;
            have[k] += 1;
            u.job = Job::ALL[k];
        }
    }
}

fn plan_construction(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let max_sites = 1 + c.pop / 20;
    let (wood, stone) = house_cost(w, cid);
    if c.sites >= max_sites || c.pop + 3 < c.housing || c.wood < wood || c.stone < stone {
        return;
    }
    // the people of the tides like to live over the water
    let afloat = if species::wades(c.species) && w.rng.chance(0.6) { find_stilt_site(w, cid) } else { None };
    let Some((x, y)) = afloat.or_else(|| find_site(w, cid, 2, 2, true)) else {
        w.city_mut(cid).unwrap().cramped = true;
        return;
    };
    let c = w.city_mut(cid).unwrap();
    c.cramped = false;
    c.wood -= wood;
    c.stone -= stone;
    c.sites += 1;
    place_building(w, cid, BuildingKind::House, x, y, 2, 2, 70);
}

/// Wood and stone a house costs the city (builders' cultures pay less).
fn house_cost(w: &World, cid: u32) -> (i32, i32) {
    let Some(c) = w.city(cid) else { return (0, 0) };
    let def = species::def(c.species);
    if society::city_has(w, cid, Custom::Builders) {
        ((def.house_wood * 7 + 9) / 10, (def.house_stone * 7 + 9) / 10)
    } else {
        (def.house_wood, def.house_stone)
    }
}

/// Lays out a temple somewhere in town; false if there is no room.
pub fn place_temple(w: &mut World, cid: u32) -> bool {
    let Some((x, y)) = find_site(w, cid, 2, 2, true) else { return false };
    let Some(c) = w.city_mut(cid) else { return false };
    c.wood -= religion::TEMPLE_WOOD;
    c.stone -= religion::TEMPLE_STONE;
    c.sites += 1;
    place_building(w, cid, BuildingKind::Temple, x, y, 2, 2, 110);
    true
}

/// Lays out a market somewhere in town; false if there is no room.
pub fn place_market(w: &mut World, cid: u32) -> bool {
    let Some((x, y)) = find_site(w, cid, 2, 2, false) else { return false };
    let Some(c) = w.city_mut(cid) else { return false };
    c.wood -= trade::MARKET_WOOD;
    c.stone -= trade::MARKET_STONE;
    c.sites += 1;
    place_building(w, cid, BuildingKind::Market, x, y, 2, 2, 90);
    true
}

/// Lays out a granary, a workshop or the like somewhere in town, paying
/// for it; false if there is no room.
pub fn place_civic(w: &mut World, cid: u32, kind: BuildingKind, wood: i32, stone: i32, work: u16) -> bool {
    let Some((x, y)) = find_site(w, cid, 2, 2, true) else { return false };
    let Some(c) = w.city_mut(cid) else { return false };
    c.wood -= wood;
    c.stone -= stone;
    c.sites += 1;
    place_building(w, cid, kind, x, y, 2, 2, work);
    true
}

/// Lays out a great work (3x3) somewhere in town, paying for it.
pub fn place_great_work(w: &mut World, cid: u32, kind: BuildingKind, wood: i32, stone: i32, work: u16) -> Option<u32> {
    let (x, y) = find_site(w, cid, 3, 3, true)?;
    let c = w.city_mut(cid)?;
    c.wood -= wood;
    c.stone -= stone;
    c.sites += 1;
    Some(place_building(w, cid, kind, x, y, 3, 3, work))
}

/// Lays out a watchtower at (x, y).
pub fn place_tower(w: &mut World, cid: u32, x: i32, y: i32) -> u32 {
    if let Some(c) = w.city_mut(cid) {
        c.sites += 1;
    }
    place_building(w, cid, BuildingKind::Tower, x, y, 1, 1, 60)
}

/// Lays out the city's port at (x, y); builders take it from there.
pub fn place_port(w: &mut World, cid: u32, x: i32, y: i32) -> u32 {
    if let Some(c) = w.city_mut(cid) {
        c.sites += 1;
    }
    place_building(w, cid, BuildingKind::Port, x, y, 2, 2, 90)
}

fn find_site(w: &mut World, cid: u32, bw: i32, bh: i32, hills: bool) -> Option<(i32, i32)> {
    let (cx, cy, r) = {
        let c = w.city(cid)?;
        (c.cx, c.cy, c.radius())
    };
    let me = cid + 1;
    let mut found: Vec<(i32, i32)> = Vec::new();
    for ring in 2..=r {
        for k in 0..8 * ring {
            let (dx, dy) = ring_point(ring, k);
            let (x, y) = (cx + dx, cy + dy);
            if footprint_ok(&w.grid, x, y, bw, bh, hills, Some(me)) {
                found.push((x, y));
            }
        }
        if found.len() >= 4 {
            break;
        }
    }
    if found.is_empty() {
        return None;
    }
    let k = w.rng.below(found.len() as u32) as usize;
    Some(found[k])
}

/// A spot for a house on stilts: shallow water of the town's own, near the
/// shore and clear of its port.
fn find_stilt_site(w: &mut World, cid: u32) -> Option<(i32, i32)> {
    let (cx, cy, r) = w.city(cid).map(|c| (c.cx, c.cy, c.radius()))?;
    let port = sea::port_of(w, cid).map(|b| (b.x, b.y));
    let g = &w.grid;
    let free = |x: i32, y: i32| {
        (y - 1..=y + 2).all(|yy| {
            (x - 1..=x + 2).all(|xx| {
                g.in_bounds(xx, yy) && {
                    let i = g.idx(xx, yy);
                    let inside = (x..x + 2).contains(&xx) && (y..y + 2).contains(&yy);
                    g.building[i] == 0 && (!inside || g.terrain_i(i) == Terrain::Shallow && g.surface[i] == Surface::Natural && g.owner[i] == cid + 1)
                }
            })
        })
    };
    let mut found: Vec<(i32, i32)> = Vec::new();
    for ring in 2..=r {
        for k in 0..8 * ring {
            let (dx, dy) = ring_point(ring, k);
            let (x, y) = (cx + dx, cy + dy);
            let clear = port.is_none_or(|(px, py)| (px - x).abs().max((py - y).abs()) > 4);
            if clear && free(x, y) && g.count_around(x, y, 3, |i| g.walkable_i(i)) >= 3 {
                found.push((x, y));
            }
        }
        if found.len() >= 4 {
            break;
        }
    }
    if found.is_empty() { None } else { Some(*w.rng.pick(&found)) }
}

/// Can a `bw`x`bh` building stand with its top-left at (x, y)? Buildings
/// keep a one-tile gap between them so that streets stay open.
pub fn footprint_ok(g: &Grid, x: i32, y: i32, bw: i32, bh: i32, hills: bool, owner: Option<u32>) -> bool {
    for yy in y - 1..=y + bh {
        for xx in x - 1..=x + bw {
            if !g.in_bounds(xx, yy) {
                return false;
            }
            let i = g.idx(xx, yy);
            let inside = xx >= x && xx < x + bw && yy >= y && yy < y + bh;
            if inside {
                if !g.buildable_i(i, hills) || g.owner[i] != owner.unwrap_or(0) {
                    return false;
                }
            } else if g.building[i] != 0 {
                return false;
            }
        }
    }
    g.walkable(x + bw / 2, y + bh)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn place_building(w: &mut World, cid: u32, kind: BuildingKind, x: i32, y: i32, bw: i32, bh: i32, needed: u16) -> u32 {
    let id = w.buildings.len() as u32;
    let species = w.city(cid).map(|c| c.species).unwrap_or(0);
    for yy in y..y + bh {
        for xx in x..x + bw {
            let i = w.grid.idx(xx, yy);
            w.grid.building[i] = id + 1;
            w.grid.flora[i] = Flora::None;
            w.grid.flora_stage[i] = 0;
            w.grid.mark_dirty(xx, yy);
        }
    }
    let max_hp = match kind {
        BuildingKind::Hall => 200,
        BuildingKind::House => 60,
        BuildingKind::Port => 120,
        BuildingKind::Tower | BuildingKind::Temple => 150,
        BuildingKind::Market | BuildingKind::Granary => 100,
        BuildingKind::Workshop => 130,
        BuildingKind::Wonder => 600,
        BuildingKind::Library | BuildingKind::School => 150,
    };
    w.buildings.push(Some(Building { id, kind, city: cid, species, x, y, w: bw, h: bh, progress: 0, needed, hp: max_hp, max_hp }));
    if let Some(c) = w.city_mut(cid) {
        c.buildings.push(id);
    }
    id
}

fn plan_farms(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let def = species::def(c.species);
    if def.orchards {
        plan_orchards(w, cid);
        return;
    }
    if !def.farms {
        return;
    }
    let want = c.pop / 2 + 2;
    if c.farms >= want {
        return;
    }
    let (cx, cy, r, me) = (c.cx, c.cy, c.radius(), cid + 1);
    let terraces = c.species == STONEBORN;
    let seaweed = species::wades(c.species);
    let missing = (want - c.farms) as usize;
    let g = &w.grid;
    let mut cands: Vec<(i32, usize)> = Vec::new();
    for y in (cy - r).max(0)..=(cy + r).min(g.h - 1) {
        for x in (cx - r).max(0)..=(cx + r).min(g.w - 1) {
            let i = g.idx(x, y);
            if g.owner[i] != me
                || g.surface[i] != Surface::Natural
                || g.building[i] != 0
                || g.lode[i] != 0
                || g.fire[i] != 0
                || !(g.terrain_i(i) == Terrain::Land || (terraces && g.terrain_i(i) == Terrain::Hills) || (seaweed && g.terrain_i(i) == Terrain::Shallow))
                || g.flora[i] == Flora::Tree
            {
                continue;
            }
            let d2 = (x - cx).pow(2) + (y - cy).pow(2);
            if d2 < 20 || (y > 0 && g.building[g.idx(x, y - 1)] != 0) {
                continue;
            }
            let adj = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|&&(dx, dy)| g.in_bounds(x + dx, y + dy) && g.surface[g.idx(x + dx, y + dy)] == Surface::Farmland)
                .count() as i32;
            // beds of seaweed before any field ashore
            let wet = if g.is_water_i(i) { 1000 } else { 0 };
            cands.push((d2 - 12 * adj - wet, i));
        }
    }
    cands.sort_unstable();
    for &(_, i) in cands.iter().take(missing.min(2)) {
        let g = &mut w.grid;
        g.surface[i] = Surface::Farmland;
        g.surface_timer[i] = 0;
        g.flora[i] = Flora::None;
        g.flora_stage[i] = 0;
        g.mark_dirty_i(i);
    }
}

/// Forest folk tend berry bushes instead of ploughing fields.
fn plan_orchards(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let want = c.pop * 2 / 3 + 3;
    if c.farms >= want {
        return;
    }
    let (cx, cy, r, me) = (c.cx, c.cy, c.radius(), cid + 1);
    let g = &w.grid;
    let mut cands: Vec<(i32, usize)> = Vec::new();
    for y in (cy - r).max(0)..=(cy + r).min(g.h - 1) {
        for x in (cx - r).max(0)..=(cx + r).min(g.w - 1) {
            let i = g.idx(x, y);
            let d2 = (x - cx).pow(2) + (y - cy).pow(2);
            if g.owner[i] == me
                && g.surface[i] == Surface::Natural
                && g.building[i] == 0
                && g.lode[i] == 0
                && matches!(g.flora[i], Flora::None | Flora::Grass)
                && matches!(g.terrain_i(i), Terrain::Land | Terrain::Hills)
                && d2 >= 9
                && !(y > 0 && g.building[g.idx(x, y - 1)] != 0)
            {
                cands.push((d2 + (hash2(x, y, me) % 6) as i32, i));
            }
        }
    }
    cands.sort_unstable();
    for &(_, i) in cands.iter().take(((want - c.farms) as usize).min(2)) {
        let g = &mut w.grid;
        g.flora[i] = Flora::Bush;
        g.flora_stage[i] = 1;
        g.mark_dirty_i(i);
    }
}

fn births(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    // at most three children for every two adults who feed them
    let ok = c.pop < c.housing && c.food >= 3 + c.pop as i32 / 4 && c.adults >= 2 && c.adults * 5 >= c.pop * 2 && !c.buildings.is_empty();
    let (species, kingdom, cx, cy) = (c.species, c.kingdom, c.cx, c.cy);
    let homes = c.buildings.clone();
    if !ok || !w.laws.get(Law::Births) {
        return;
    }
    let Some(((ia, a), (ib, b))) = pick_parents(w, cid, species) else { return };
    // couples who found each other have more children
    let idx_id = |i: u32| w.units.get_idx(i).map(|u| u.id);
    let couple = idx_id(ia).zip(idx_id(ib)).is_some_and(|(a, b)| w.hearts.mate(a) == Some(b));
    let fertility = ((a.fertility() + b.fertility()) / 2.0).clamp(0.3, 1.6) * if couple { 1.2 } else { 1.0 };
    let prolific = if society::city_has(w, cid, Custom::Prolific) { 1.2 } else { 1.0 }
        * if religion::city_holds(w, cid, Tenet::Fertility) { 1.15 } else { 1.0 };
    let pilgrims = if wonders::owns(w, kingdom, Wonder::Sanctuary) { 1.15 } else { 1.0 };
    let mut thaw = season::births(season::of(w));
    if species::winters_well(species) {
        thaw = thaw.max(1.0);
    }
    let litters = crate::nature::fertility(w, a.lineage, true);
    let odds = species::def(species).breed * era::def(w.era.era).births * thaw * fertility * prolific * pilgrims * litters;
    if !w.rng.chance(odds) {
        return;
    }
    let home = homes[w.rng.below(homes.len() as u32) as usize];
    let (x, y) = w.building(home).filter(|b| b.done()).map(|b| b.door()).unwrap_or((cx, cy + 2));
    if let Some(id) = w.spawn_child(species, x, y, &a, Some(&b)) {
        let mut most = 0;
        for p in [ia, ib] {
            if let Some(p) = w.units.get_idx_mut(p) {
                p.children = p.children.saturating_add(1);
                most = most.max(p.children);
            }
        }
        crate::blight::birth(w, id, most);
        let parents = [ia, ib].map(|p| w.units.get_idx(p).map(|p| p.id));
        if let [Some(pa), Some(pb)] = parents {
            heart::born(w, id, [pa, pb]);
        }
        let name = tongue::child_name(w, cid, &w.units.get(id).unwrap().name);
        let u = w.units.get_mut(id).unwrap();
        u.name = name;
        u.city = Some(cid);
        u.kingdom = Some(kingdom);
        let (ux, uy) = (u.x, u.y);
        let c = w.city_mut(cid).unwrap();
        c.food -= 2;
        c.pop += 1;
        w.push_event(Event::Born { x: ux, y: uy });
    }
}

/// Two adults of the city to become parents; fertile ones are likelier.
fn pick_parents(w: &mut World, cid: u32, species: SpeciesId) -> Option<((u32, Heritage), (u32, Heritage))> {
    let members = w.census.city_members.get(cid as usize)?;
    let adults: Vec<((u32, Heritage), f32)> = members
        .iter()
        .filter_map(|&idx| w.units.get_idx(idx))
        .filter(|u| u.city == Some(cid) && u.species == species && u.is_adult())
        .map(|u| ((u.id.idx, u.heritage()), u.mods.fertility))
        .collect();
    if adults.len() < 2 {
        return None;
    }
    let mut pick = |skip: Option<usize>| -> usize {
        let total: f32 = adults.iter().enumerate().filter(|(i, _)| Some(*i) != skip).map(|(_, a)| a.1).sum();
        let mut r = w.rng.f32() * total;
        for (i, a) in adults.iter().enumerate() {
            if Some(i) == skip {
                continue;
            }
            r -= a.1;
            if r <= 0.0 {
                return i;
            }
        }
        if skip == Some(adults.len() - 1) { adults.len() - 2 } else { adults.len() - 1 }
    };
    let a = pick(None);
    // couples have their children together; the rest, with anyone but kin
    let id = |i: usize| w.units.get_idx(adults[i].0.0).map(|u| u.id).unwrap_or_default();
    let mate = w.hearts.mate(id(a)).and_then(|m| (0..adults.len()).find(|&i| i != a && id(i) == m));
    let b = match mate {
        Some(b) => b,
        None => {
            let mut b = pick(Some(a));
            for _ in 0..3 {
                if w.hearts.kin(id(a), id(b)) {
                    b = pick(Some(a));
                }
            }
            b
        }
    };
    Some((adults[a].0, adults[b].0))
}

/// Traits of a realm's ruler (none while the throne is empty).
pub fn ruler_traits(w: &World, kid: u32) -> u64 {
    w.kingdom(kid).and_then(|k| k.king).and_then(|id| w.units.get(id)).map_or(0, |u| u.traits)
}

fn expansion(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let kcities = w.kingdom(c.kingdom).map(|k| k.cities).unwrap_or(1);
    let eligible = c.pop >= 16 + 8 * kcities && c.food >= 12 && c.adults >= 10;
    let (cx, cy, species, name) = (c.cx, c.cy, c.species, c.name.clone());
    let ambition = if ruler_traits(w, c.kingdom) & Trait::Ambitious.bit() != 0 { 1.8 } else { 1.0 }
        * if society::city_has(w, cid, Custom::Expansive) { 1.6 } else { 1.0 };
    if !eligible || !w.laws.get(Law::Colonies) || !w.rng.chance(0.06 * ambition) {
        return;
    }
    let region = w.grid.region[w.grid.idx(cx, cy)];
    let mut site = None;
    for _ in 0..50 {
        let ang = w.rng.f32() * std::f32::consts::TAU;
        let dist = w.rng.range_f32(14.0, 36.0);
        let x = cx + (ang.cos() * dist) as i32;
        let y = cy + (ang.sin() * dist) as i32;
        if !w.grid.in_bounds(x, y) || w.grid.region[w.grid.idx(x, y)] != region {
            continue;
        }
        if site_ok(w, x, y, species) {
            // the first that will do, unless one they like better turns up
            let liked = suits(&w.grid, x, y, species);
            if liked || site.is_none() {
                site = Some((x, y));
            }
            if liked {
                break;
            }
        }
    }
    let Some((sx, sy)) = site else {
        // no room left on the island: try across the sea
        sea::plan_colony(w, cid);
        return;
    };
    if !recruit_settlers(w, cid, (sx, sy), 4).is_empty() {
        w.city_mut(cid).unwrap().food -= 8;
        w.log(LogKind::Info, format!("Colonos de {name} parten hacia nuevas tierras"), sx, sy);
    }
}

/// Up to `max` adults of the city (no rulers, no warriors) leave it to found
/// a colony at `site`.
pub fn recruit_settlers(w: &mut World, cid: u32, site: (i32, i32), max: usize) -> Vec<UnitId> {
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    let mut chosen = Vec::new();
    for idx in members {
        if chosen.len() >= max {
            break;
        }
        let Some(u) = w.units.get_idx_mut(idx) else { continue };
        let busy = matches!(
            u.task,
            Task::Attack { .. } | Task::Flee { .. } | Task::Settle { .. } | Task::March { .. } | Task::Siege { .. } | Task::Embark { .. } | Task::Aboard { .. }
        );
        if u.city != Some(cid) || !u.is_adult() || u.is_king() || u.job == Job::Warrior || busy {
            continue;
        }
        u.city = None;
        u.job = Job::None;
        u.flags |= FLAG_SETTLER;
        u.settle = Some(site);
        u.task = Task::Idle;
        u.carry = None;
        u.path.clear();
        chosen.push(u.id);
    }
    chosen
}

/// Is this the kind of country a people likes to settle in? Most do not
/// mind; the folk of the snows and of the tides do.
pub fn suits(g: &Grid, x: i32, y: i32, species: SpeciesId) -> bool {
    if species::wades(species) {
        g.count_around(x, y, 5, |i| g.terrain_i(i) == Terrain::Shallow) >= 12
    } else if species::herds(species) {
        g.in_bounds(x, y) && g.biome[g.idx(x, y)] == Biome::Cold
    } else {
        true
    }
}

/// Is (x, y) a good spot for a new town hall?
pub fn site_ok(w: &World, x: i32, y: i32, species: SpeciesId) -> bool {
    let g = &w.grid;
    let _ = species;
    if !footprint_ok(g, x - 1, y - 1, 3, 3, true, None) {
        return false;
    }
    for yy in y - 5..=y + 5 {
        for xx in x - 5..=x + 5 {
            if g.in_bounds(xx, yy) && g.owner[g.idx(xx, yy)] != 0 {
                return false;
            }
        }
    }
    if g.count_around(x, y, 5, |i| g.walkable_i(i)) < 70 {
        return false;
    }
    !w.cities.iter().flatten().any(|c| (c.cx - x).pow(2) + (c.cy - y).pow(2) < 144)
}

pub fn find_site_near(w: &World, x: i32, y: i32, r: i32, species: SpeciesId) -> Option<(i32, i32)> {
    for ring in 1..=r {
        for k in 0..8 * ring {
            let (dx, dy) = ring_point(ring, k);
            if site_ok(w, x + dx, y + dy, species) {
                return Some((x + dx, y + dy));
            }
        }
    }
    None
}

/// Founds a settlement at (x, y). Without a realm the founder starts a new one and is crowned.
pub fn found_city(w: &mut World, founder: &mut Unit, x: i32, y: i32, kingdom: Option<u32>) -> Option<u32> {
    if !site_ok(w, x, y, founder.species) {
        return None;
    }
    let cid = w.cities.len() as u32;
    let species = founder.species;
    let existing = kingdom.filter(|&k| w.kingdom(k).is_some());
    let tongue = tongue::of_settlers(w, species, existing, x, y);
    let (name, meaning) = city_name(w, species, tongue, x, y);
    let kid = match existing {
        Some(k) => k,
        None => {
            let kid = create_kingdom(w, species, &name);
            founder.flags |= FLAG_KING;
            w.kingdom_mut(kid).unwrap().king = Some(founder.id);
            society::crowned(w, kid, founder.clan, &founder.name);
            kid
        }
    };
    let now = w.day();
    w.cities.push(Some(City {
        id: cid,
        name: name.clone(),
        kingdom: kid,
        species,
        cx: x,
        cy: y,
        hall: 0,
        buildings: Vec::new(),
        food: 12,
        wood: 12,
        stone: if species == STONEBORN { 10 } else { 0 },
        ore: 0,
        gold: 0,
        granaries: 0,
        workshop: false,
        traded: 0,
        traded_last: 0,
        felled: 0,
        walls: 0,
        culture: 0,
        religion: None,
        pop: 1,
        adults: 1,
        housing: 4,
        tiles: 0,
        farms: 0,
        sites: 0,
        jobs: [0; JOB_COUNT],
        tier: 0,
        founded: now,
        next_think: now + 5 + (cid as u64 * 7) % CITY_THINK,
        siege: 0,
        siege_by: None,
        last_siege: 0,
        cramped: false,
        empty_reviews: 0,
    }));
    w.census.city_members.push(Vec::new());
    tongue::settle(w, cid, tongue, meaning);
    let culture = society::culture_for_new_city(w, cid, existing.is_some());
    // colonists carry their realm's faith with them
    let faith = existing.and_then(|k| religion::of_realm(w, k));
    let c = w.city_mut(cid).unwrap();
    c.culture = culture;
    c.religion = faith;
    let hall = place_building(w, cid, BuildingKind::Hall, x - 1, y - 1, 3, 3, 0);
    let me = cid + 1;
    let mut tiles = 0;
    for yy in y - 3..=y + 3 {
        for xx in x - 3..=x + 3 {
            if !w.grid.in_bounds(xx, yy) || (xx - x).pow(2) + (yy - y).pow(2) > 10 {
                continue;
            }
            let i = w.grid.idx(xx, yy);
            if w.grid.owner[i] == 0 && w.grid.terrain_i(i) != Terrain::Deep {
                w.grid.owner[i] = me;
                w.grid.mark_dirty(xx, yy);
                tiles += 1;
            }
        }
    }
    let c = w.city_mut(cid).unwrap();
    c.hall = hall;
    c.tiles = tiles;
    founder.city = Some(cid);
    founder.kingdom = Some(kid);
    founder.job = Job::None;
    founder.flags &= !FLAG_SETTLER;
    founder.settle = None;
    let k = w.kingdom_mut(kid).unwrap();
    if k.capital.is_none() {
        k.capital = Some(cid);
    }
    let realm = k.name.clone();
    crafts::arrive(w, cid);
    let text = if existing.is_some() {
        format!("{realm} funda {name}")
    } else {
        format!("{} funda {name} y nace {realm}", founder.name)
    };
    w.log(LogKind::Civ, text, x, y);
    Some(cid)
}

/// A name for a town at (x, y) that no other has, and what it means if it is
/// made of words of its language.
fn city_name(w: &mut World, species: SpeciesId, tongue: u32, x: i32, y: i32) -> (String, Option<(u8, u8)>) {
    let mut name = String::new();
    for _ in 0..12 {
        let made = if w.rng.chance(0.5) { tongue::name_place(w, tongue, x, y) } else { None };
        let meaning;
        (name, meaning) = match made {
            Some((name, meaning)) => (name, Some(meaning)),
            None => (tongue::plain_name(w, species, tongue), None),
        };
        if !w.cities.iter().flatten().any(|c| c.name == name) {
            return (name, meaning);
        }
    }
    (format!("Nueva {name}"), None)
}

/// Creates a realm without a ruler; callers crown someone.
fn create_kingdom(w: &mut World, species: SpeciesId, city: &str) -> u32 {
    let kid = w.kingdoms.len() as u32;
    let name = names::kingdom_name(&mut w.rng, species, city);
    let mut used = [0u32; KINGDOM_COLORS];
    for k in w.kingdoms.iter().flatten() {
        used[k.color as usize] += 1;
    }
    let min = *used.iter().min().unwrap();
    let options: Vec<u8> = (0..KINGDOM_COLORS as u8).filter(|&c| used[c as usize] == min).collect();
    let color = *w.rng.pick(&options);
    let now = w.day();
    w.kingdoms.push(Some(Kingdom {
        id: kid,
        name,
        species,
        color,
        capital: None,
        king: None,
        founded: now,
        next_think: now + 30 + (kid as u64 * 13) % KINGDOM_THINK,
        pop: 1,
        army: 0,
        cities: 1,
        target: None,
        last_fleet: 0,
        dynasty: None,
        dynasty_since: now,
        overlord: None,
        vassal_since: 0,
        known: 0,
        lore: 0.0,
        studying: None,
    }));
    kid
}

pub fn join_city(w: &World, u: &mut Unit, cid: u32) {
    if let Some(c) = w.city(cid) {
        u.city = Some(cid);
        u.kingdom = Some(c.kingdom);
        u.job = Job::None;
        u.flags &= !FLAG_SETTLER;
        u.settle = None;
    }
}

fn remove_building(w: &mut World, bid: u32) {
    let Some(b) = w.buildings.get_mut(bid as usize).and_then(|b| b.take()) else { return };
    for yy in b.y..b.y + b.h {
        for xx in b.x..b.x + b.w {
            let i = w.grid.idx(xx, yy);
            if w.grid.building[i] == bid + 1 {
                w.grid.building[i] = 0;
                w.grid.mark_dirty(xx, yy);
            }
        }
    }
    let (cx, cy) = b.center();
    w.push_event(Event::BuildingLost { x: cx as f32 + 0.5, y: cy as f32 + 0.5 });
}

/// Destroys a building outright; losing the town hall means losing the city.
pub fn destroy_building(w: &mut World, bid: u32) {
    let Some((kind, city)) = w.building(bid).map(|b| (b.kind, b.city)) else { return };
    if kind == BuildingKind::Hall {
        destroy_city(w, city);
    } else {
        remove_building(w, bid);
        heart::town_remembers(w, city, heart::Cause::Ruin);
        books::burnt(w, city, kind);
    }
}

/// Fire and battle damage. Town halls are left as smouldering ruins (1 hp)
/// and get repaired; houses collapse.
pub fn damage_building(w: &mut World, bid: u32, dmg: i32) {
    let Some(b) = w.buildings.get_mut(bid as usize).and_then(|b| b.as_mut()) else { return };
    b.hp -= dmg;
    if b.hp > 0 {
        return;
    }
    if b.kind == BuildingKind::Hall {
        b.hp = 1;
    } else {
        let (city, kind) = (b.city, b.kind);
        remove_building(w, bid);
        heart::town_remembers(w, city, heart::Cause::Ruin);
        books::burnt(w, city, kind);
    }
}

pub fn destroy_city(w: &mut World, cid: u32) {
    let Some(c) = w.cities.get_mut(cid as usize).and_then(|c| c.take()) else { return };
    let stones = ruins::footprints(w, &c);
    for &b in &c.buildings {
        remove_building(w, b);
    }
    let me = cid + 1;
    for y in (c.cy - 16).max(0)..=(c.cy + 16).min(w.grid.h - 1) {
        for x in (c.cx - 16).max(0)..=(c.cx + 16).min(w.grid.w - 1) {
            let i = w.grid.idx(x, y);
            if w.grid.owner[i] == me {
                w.grid.owner[i] = 0;
                w.grid.mark_dirty(x, y);
            }
        }
    }
    for u in w.units.iter_mut() {
        if u.city == Some(cid) {
            u.city = None;
            u.job = Job::None;
        }
    }
    if let Some(k) = w.kingdom_mut(c.kingdom) {
        if k.capital == Some(cid) {
            k.capital = None;
        }
    }
    w.log(LogKind::Disaster, format!("{} ha quedado en ruinas", c.name), c.cx, c.cy);
    ruins::fall(w, &c, stones);
}

// ---------------------------------------------------------------- realms

fn kingdom_think(w: &mut World, kid: u32) {
    let now = w.day();
    let cities: Vec<u32> = w.cities.iter().flatten().filter(|c| c.kingdom == kid).map(|c| c.id).collect();
    {
        let k = w.kingdoms[kid as usize].as_mut().unwrap();
        k.next_think = now + KINGDOM_THINK;
        k.cities = cities.len() as u32;
    }
    if cities.is_empty() {
        dissolve_kingdom(w, kid);
        return;
    }
    let capital_ok = w.kingdom(kid).unwrap().capital.is_some_and(|c| cities.contains(&c));
    if !capital_ok {
        let best = cities.iter().copied().max_by_key(|&c| w.city(c).map(|c| c.pop).unwrap_or(0));
        w.kingdom_mut(kid).unwrap().capital = best;
    }
    let king = w.kingdom(kid).unwrap().king;
    let king_ok = king.and_then(|id| w.units.get(id)).is_some_and(|u| u.kingdom == Some(kid));
    if !king_ok {
        if let Some(old) = king.and_then(|id| w.units.get_mut(id)) {
            old.flags &= !FLAG_KING;
        }
        crown(w, kid);
    }
    if rebellions(w, kid, &cities) {
        return;
    }
    diplomacy(w, kid);
    choose_target(w, kid);
    sea::plan_invasion(w, kid);
    politics::kingdom_think(w, kid);
}

/// Large realms risk losing provinces, especially conquered foreign ones.
/// Keeps any single realm from swallowing the whole world.
fn rebellions(w: &mut World, kid: u32, cities: &[u32]) -> bool {
    if cities.len() < 4 || !w.laws.get(Law::Rebellions) {
        return false;
    }
    let charm = if ruler_traits(w, kid) & Trait::Charismatic.bit() != 0 { 0.35 } else { 1.0 };
    let laws = if lore::knows(w, kid, Lore::Law) { 0.6 } else { 1.0 } * if wonders::owns(w, kid, Wonder::Sanctuary) { 0.7 } else { 1.0 };
    let unrest = era::def(w.era.era).rebellion * charm * laws;
    let Some(k) = w.kingdom(kid) else { return false };
    let (capital, ksp) = (k.capital, k.species);
    let realm_culture = society::realm_culture(w, kid);
    for &cid in cities {
        let Some(c) = w.city(cid) else { continue };
        if Some(cid) == capital || c.pop < 8 {
            continue;
        }
        let foreign = c.species != ksp;
        let alien = realm_culture.is_some_and(|rc| rc != c.culture);
        let loyal = society::city_has(w, cid, Custom::Loyal);
        let p = 0.004
            * (cities.len() as f32 - 3.0)
            * if foreign { 3.0 } else { 1.0 }
            * if alien { 2.0 } else { 1.0 }
            * if loyal { 0.4 } else { 1.0 }
            * religion::unrest_factor(w, cid, kid)
            * capital.map_or(1.0, |cap| 1.25 - 0.25 * tongue::between(w, cid, cap))
            * books::unrest(w, cid, kid)
            * heart::unrest(w, cid)
            * relics::unrest(w, kid)
            * unrest;
        if w.rng.chance(p) {
            rebel(w, cid, kid);
            return true;
        }
    }
    false
}

/// A town breaks away from its realm as a realm of its own, at war with the
/// old one. False if it could not.
pub fn secede(w: &mut World, cid: u32, old_k: u32) -> bool {
    if w.city(cid).is_none_or(|c| c.kingdom != old_k) || w.kingdom(old_k).is_some_and(|k| k.capital == Some(cid)) {
        return false;
    }
    rebel(w, cid, old_k);
    true
}

fn rebel(w: &mut World, cid: u32, old_k: u32) {
    let Some((species, name, cx, cy)) = w.city(cid).map(|c| (c.species, c.name.clone(), c.cx, c.cy)) else { return };
    let new_k = create_kingdom(w, species, &name);
    // rebels keep what their old realm knew
    let known = w.kingdom(old_k).map_or(0, |k| k.known);
    w.kingdom_mut(new_k).unwrap().known = known;
    w.city_mut(cid).unwrap().kingdom = new_k;
    w.kingdom_mut(new_k).unwrap().capital = Some(cid);
    for u in w.units.iter_mut() {
        if u.city == Some(cid) {
            u.kingdom = Some(new_k);
            u.flags &= !FLAG_KING;
        }
    }
    crown(w, new_k);
    mark_territory_dirty(w, cid);
    let old_name = w.kingdom(old_k).map(|k| k.name.clone()).unwrap_or_default();
    let new_name = w.kingdom(new_k).map(|k| k.name.clone()).unwrap_or_default();
    w.log(LogKind::War, format!("{name} se rebela contra {old_name} y proclama {new_name}"), cx, cy);
    declare_war(w, old_k, new_k);
}

fn mark_territory_dirty(w: &mut World, cid: u32) {
    let Some((cx, cy)) = w.city(cid).map(|c| (c.cx, c.cy)) else { return };
    let me = cid + 1;
    for y in (cy - 16).max(0)..=(cy + 16).min(w.grid.h - 1) {
        for x in (cx - 16).max(0)..=(cx + 16).min(w.grid.w - 1) {
            if w.grid.owner[w.grid.idx(x, y)] == me {
                w.grid.mark_dirty(x, y);
            }
        }
    }
}

fn crown(w: &mut World, kid: u32) {
    let capital = w.kingdom(kid).and_then(|k| k.capital);
    let dynasty = w.kingdom(kid).and_then(|k| k.dynasty);
    let mut best: Option<(u32, (bool, bool, u16, u32))> = None;
    for u in w.units.iter() {
        if u.kingdom != Some(kid) || !u.is_adult() || u.flags & FLAG_SETTLER != 0 || u.aboard() {
            continue;
        }
        // The ruling house first; then heirs from the capital, then proven
        // fighters with years ahead of them.
        let score = (Some(u.clan) == dynasty, u.city == capital, u.kills.min(5), u.lifespan.saturating_sub(u.age));
        if best.as_ref().is_none_or(|b| score > b.1) {
            best = Some((u.id.idx, score));
        }
    }
    let Some((idx, _)) = best else {
        w.kingdom_mut(kid).unwrap().king = None;
        return;
    };
    let u = w.units.get_idx_mut(idx).unwrap();
    u.flags |= FLAG_KING;
    let (id, name, clan, (x, y)) = (u.id, u.name.clone(), u.clan, u.tile());
    let epithet = epithet(u.traits).map_or(String::new(), |e| format!(" el {e}"));
    let k = w.kingdom_mut(kid).unwrap();
    k.king = Some(id);
    let text = format!("{name}{epithet} es coronado en {}", k.name);
    w.log(LogKind::Info, text, x, y);
    society::crowned(w, kid, clan, &name);
    relics::crowned(w, kid, &name);
    heart::remember(w, id, heart::Cause::Crowned);
}

/// "el Belicoso", "el Gigante"...: the most telling trait of a ruler.
pub fn epithet(traits: u64) -> Option<&'static str> {
    const ORDER: [Trait; 18] = [
        Trait::Prophet,
        Trait::Mage,
        Trait::Blessed,
        Trait::Cursed,
        Trait::Warlike,
        Trait::Peaceful,
        Trait::Ambitious,
        Trait::Charismatic,
        Trait::Veteran,
        Trait::Brave,
        Trait::Coward,
        Trait::Vengeful,
        Trait::Giant,
        Trait::Albino,
        Trait::Diligent,
        Trait::Lazy,
        Trait::Cheerful,
        Trait::Gloomy,
    ];
    ORDER.iter().find(|t| traits & t.bit() != 0).map(|t| t.info().name)
}

fn dissolve_kingdom(w: &mut World, kid: u32) {
    let Some(k) = w.kingdoms.get_mut(kid as usize).and_then(|k| k.take()) else { return };
    w.wars.retain(|x| x.a != kid && x.b != kid);
    w.alliances.retain(|x| x.a != kid && x.b != kid);
    for u in w.units.iter_mut() {
        if u.kingdom == Some(kid) {
            u.kingdom = None;
            u.flags &= !FLAG_KING;
        }
    }
    w.log(LogKind::War, format!("{} ha caído", k.name), 0, 0);
}

fn capital_pos(w: &World, kid: u32) -> Option<(i32, i32)> {
    let c = w.kingdom(kid)?.capital?;
    w.city(c).map(|c| (c.cx, c.cy))
}

pub fn closest_cities(w: &World, a: u32, b: u32) -> f32 {
    let mut best = f32::MAX;
    for ca in w.cities.iter().flatten().filter(|c| c.kingdom == a) {
        for cb in w.cities.iter().flatten().filter(|c| c.kingdom == b) {
            let d = (((ca.cx - cb.cx).pow(2) + (ca.cy - cb.cy).pow(2)) as f32).sqrt();
            best = best.min(d);
        }
    }
    best
}

fn diplomacy(w: &mut World, kid: u32) {
    let now = w.day();
    let Some(k) = w.kingdom(kid) else { return };
    let (my_species, my_army, my_pop) = (k.species, k.army, k.pop);
    let aggression = species::def(my_species).aggression;
    let ruler = ruler_traits(w, kid);
    let (mut temper, mut patience) = if ruler & Trait::Warlike.bit() != 0 {
        (2.2, 6)
    } else if ruler & Trait::Peaceful.bit() != 0 {
        (0.25, 2)
    } else {
        (1.0, 4)
    };
    let my_culture = society::realm_culture(w, kid);
    let ways = my_culture.and_then(|c| w.cultures.get(c as usize)).map_or(0, |c| c.customs);
    if ways & Custom::Warlike.bit() != 0 {
        temper *= 1.4;
    }
    if ways & Custom::Peaceful.bit() != 0 {
        temper *= 0.6;
        patience = (patience - 1).max(1);
    }
    let vassal = w.kingdom(kid).is_some_and(|k| k.overlord.is_some());
    let others: Vec<(u32, SpeciesId, u32)> =
        w.kingdoms.iter().flatten().filter(|o| o.id != kid).map(|o| (o.id, o.species, o.army)).collect();
    for (oid, osp, oarmy) in others {
        let d = closest_cities(w, kid, oid);
        if w.at_war(kid, oid) {
            let war = w.wars.iter().find(|x| (x.a == kid && x.b == oid) || (x.a == oid && x.b == kid)).cloned();
            let since = war.as_ref().map_or(now, |x| x.since);
            let years = (now - since) / DAYS_PER_YEAR;
            // a bloody war wears a realm out long before its ruler's patience
            let fallen = war.as_ref().map_or(0, |x| if x.a == kid { x.losses[0] } else { x.losses[1] });
            let bled = fallen as f32 >= (my_pop as f32 * 0.2).max(6.0);
            let tired = (years >= patience || bled) && w.rng.chance(0.08 + years as f32 * 0.01 + if bled { 0.3 } else { 0.0 } + if war::tide(w, kid, oid, since) <= -2 { 0.07 } else { 0.0 });
            let stalemate = my_army == 0 && oarmy == 0 && years >= 1;
            if tired || stalemate || d > 90.0 {
                // a clear victor may take the loser as its vassal
                let (mine, theirs) = war.map_or((0, 0), |x| if x.a == kid { (x.gains[0], x.gains[1]) } else { (x.gains[1], x.gains[0]) });
                let weak = w.kingdom(oid).is_some_and(|o| o.overlord.is_none() && o.pop * 2 < my_pop);
                if mine >= 1 && mine > theirs && weak && !vassal && w.laws.get(Law::Alliances) {
                    politics::vassalize(w, kid, oid);
                } else {
                    make_peace(w, kid, oid);
                }
            }
            continue;
        }
        let bound = politics::allied(w, kid, oid)
            || w.kingdom(oid).is_some_and(|o| o.overlord == Some(kid))
            || w.kingdom(kid).is_some_and(|k| k.overlord == Some(oid));
        if vassal || bound {
            continue;
        }
        if d > 55.0 || w.wars_of(kid) >= 2 {
            continue;
        }
        let recent_truce = w
            .truces
            .iter()
            .any(|&(a, b, t)| ((a == kid && b == oid) || (a == oid && b == kid)) && now - t < 3 * DAYS_PER_YEAR);
        if recent_truce {
            continue;
        }
        let mut p = 0.002 + aggression * 0.02;
        if osp == my_species {
            p *= 0.35;
        }
        if my_army as f32 > oarmy as f32 * 1.2 {
            p *= 1.6;
        } else if (my_army as f32) < oarmy as f32 * 0.7 {
            p *= 0.4;
        }
        if d < 30.0 {
            p *= 1.8;
        }
        if my_pop < 10 {
            p *= 0.2;
        }
        if my_culture.is_some() && society::realm_culture(w, oid) == my_culture {
            p *= 0.7;
        }
        p *= religion::war_factor(w, kid, oid);
        p *= (1.0 - politics::opinion(w, kid, oid)).clamp(0.2, 2.0);
        p *= temper;
        if w.laws.get(Law::Wars) && w.rng.chance(p * era::def(w.era.era).war) {
            declare_war(w, kid, oid);
        }
    }
}

/// Starts a war between two realms (also used by the player's powers).
pub fn declare_war(w: &mut World, a: u32, b: u32) {
    if w.at_war(a, b) || w.kingdom(a).is_none() || w.kingdom(b).is_none() {
        return;
    }
    w.wars.push(War { a, b, since: w.day(), gains: [0, 0], losses: [0, 0] });
    let (na, nb) = (w.kingdom(a).unwrap().name.clone(), w.kingdom(b).unwrap().name.clone());
    let (x, y) = capital_pos(w, b).unwrap_or((0, 0));
    w.log(LogKind::War, format!("¡Guerra! {na} ataca a {nb}"), x, y);
    politics::call_to_arms(w, a, b);
}

pub fn make_peace(w: &mut World, a: u32, b: u32) {
    let before = w.wars.len();
    w.wars.retain(|x| !((x.a == a && x.b == b) || (x.a == b && x.b == a)));
    if w.wars.len() == before {
        return;
    }
    let today = w.day();
    w.truces.retain(|&(_, _, t)| today - t < 10 * DAYS_PER_YEAR);
    w.truces.push((a, b, today));
    let na = w.kingdom(a).map(|k| k.name.clone()).unwrap_or_default();
    let nb = w.kingdom(b).map(|k| k.name.clone()).unwrap_or_default();
    let (x, y) = capital_pos(w, a).unwrap_or((0, 0));
    w.log(LogKind::Peace, format!("Paz firmada entre {na} y {nb}"), x, y);
}

pub(crate) fn choose_target(w: &mut World, kid: u32) {
    let enemies: Vec<u32> =
        w.wars.iter().filter_map(|x| if x.a == kid { Some(x.b) } else if x.b == kid { Some(x.a) } else { None }).collect();
    let mut best = None;
    if let (false, Some((mx, my))) = (enemies.is_empty(), capital_pos(w, kid)) {
        let home_region = w.grid.region[w.grid.idx(mx, my)];
        // fronts: the realm's own land, and any shore where its troops landed
        let mut fronts = vec![home_region];
        for u in w.units.iter() {
            if u.kingdom == Some(kid) && u.job == Job::Warrior && !u.aboard() {
                let (x, y) = u.tile();
                let r = if w.grid.in_bounds(x, y) { w.grid.region[w.grid.idx(x, y)] } else { 0 };
                if r != 0 && !fronts.contains(&r) {
                    fronts.push(r);
                }
            }
        }
        let mut best_d = i32::MAX;
        for c in w.cities.iter().flatten() {
            let region = w.grid.region[w.grid.idx(c.cx, c.cy)];
            if !enemies.contains(&c.kingdom) || !fronts.contains(&region) {
                continue;
            }
            let overseas = if region == home_region { 0 } else { 1 << 24 };
            let d = (c.cx - mx).pow(2) + (c.cy - my).pow(2) + overseas;
            if d < best_d {
                best_d = d;
                best = Some(c.id);
            }
        }
    }
    w.kingdom_mut(kid).unwrap().target = best;
}

/// Called by besiegers standing at an enemy town hall. Undefended halls
/// fall after enough pressure.
pub fn siege_pressure(w: &mut World, cid: u32, attacker: u32) {
    let Some(c) = w.city(cid) else { return };
    let (cx, cy, defender) = (c.cx as f32 + 0.5, c.cy as f32 + 0.5, c.kingdom);
    // a few soldiers are kept at bay by anyone at home, an army is not
    let army = war::besieges(w, attacker, cid);
    let mut defended = false;
    w.spatial.for_each_near(cx, cy, 7.0, |idx| {
        if let Some(u) = w.units.get_idx(idx) {
            let fights = !army || u.job == Job::Warrior || u.is_king() || matches!(u.task, Task::Attack { .. });
            if u.kingdom == Some(defender) && u.is_adult() && fights && u.dist2(cx, cy) < 49.0 {
                defended = true;
            }
        }
    });
    if defended {
        return;
    }
    let now = w.day();
    let step = defense::siege_step(w, cid, attacker);
    let c = w.city_mut(cid).unwrap();
    if c.siege_by != Some(attacker) {
        c.siege = 0;
        c.siege_by = Some(attacker);
    }
    c.siege += step;
    c.last_siege = now;
    if c.siege >= SIEGE_TO_CAPTURE {
        capture_city(w, cid, attacker);
    }
}

fn capture_city(w: &mut World, cid: u32, new_k: u32) {
    if let Some(k) = w.city(cid).map(|c| c.kingdom) {
        for war in w.wars.iter_mut() {
            if war.a == new_k && war.b == k {
                war.gains[0] += 1;
            } else if war.b == new_k && war.a == k {
                war.gains[1] += 1;
            }
        }
    }
    let (old_k, name, cx, cy) = {
        let c = w.city_mut(cid).unwrap();
        let old = c.kingdom;
        c.kingdom = new_k;
        c.siege = 0;
        c.siege_by = None;
        (old, c.name.clone(), c.cx, c.cy)
    };
    for u in w.units.iter_mut() {
        if u.city == Some(cid) {
            u.kingdom = Some(new_k);
            u.flags &= !FLAG_KING;
        }
    }
    // victors far from home (landed from the sea) settle in as its garrison
    let here = w.grid.region[w.grid.idx(cx, cy)];
    let strangers: Vec<u32> = w
        .units
        .iter()
        .filter(|u| u.kingdom == Some(new_k) && u.city != Some(cid) && u.dist2(cx as f32, cy as f32) < 400.0)
        .filter(|u| u.city.and_then(|h| w.city(h)).is_none_or(|h| w.grid.region[w.grid.idx(h.cx, h.cy)] != here))
        .map(|u| u.id.idx)
        .collect();
    for idx in strangers {
        if let Some(u) = w.units.get_idx_mut(idx) {
            u.city = Some(cid);
        }
    }
    if let Some(k) = w.kingdom_mut(old_k) {
        if k.capital == Some(cid) {
            k.capital = None;
        }
    }
    mark_territory_dirty(w, cid);
    let winner = w.kingdom(new_k).map(|k| k.name.clone()).unwrap_or_default();
    w.log(LogKind::War, format!("{winner} conquista {name}"), cx, cy);
    war::taken(w, old_k, new_k, cx, cy);
    lore::learn_by_conquest(w, old_k, new_k);
    books::looted(w, cid, new_k);
    relics::seized(w, cid, new_k);
    heart::conquered(w, cid, new_k);
    if !w.cities.iter().flatten().any(|c| c.kingdom == old_k) {
        dissolve_kingdom(w, old_k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::terrain::H_LAND;

    /// Two realms of humans on a plain, a day's march apart, at war.
    fn foes() -> (World, u32, u32) {
        let mut w = World::empty(120, 48, 9);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let mut ks = [0; 2];
        for (n, x) in [24, 80].into_iter().enumerate() {
            let id = w.spawn_unit(species::HUMAN, x, 24, 30.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = found_city(&mut w, &mut founder, x, 24, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            ks[n] = w.city(cid).unwrap().kingdom;
            for _ in 0..6 {
                let id = w.spawn_unit(species::HUMAN, x + 1, 25, 25.0).unwrap();
                let u = w.units.get_mut(id).unwrap();
                (u.city, u.kingdom, u.job) = (Some(cid), Some(ks[n]), Job::Warrior);
            }
        }
        census(&mut w);
        declare_war(&mut w, ks[0], ks[1]);
        (w, ks[0], ks[1])
    }

    #[test]
    fn the_fallen_are_counted_and_a_bloody_war_ends_early() {
        let (mut w, a, b) = foes();
        // one of a's soldiers falls to b
        let victim = w.units.iter().find(|u| u.kingdom == Some(a) && u.job == Job::Warrior).unwrap().id;
        let killer = w.units.iter().find(|u| u.kingdom == Some(b)).unwrap().id;
        let now = w.tick;
        let v = w.units.get_mut(victim).unwrap();
        (v.hp, v.dead, v.attacker, v.last_hit) = (0, true, Some(killer), now);
        w.remove_dead();
        assert_eq!(w.wars[0].losses, if w.wars[0].a == a { [1, 0] } else { [0, 1] });
        // a young war goes on while blood is little...
        for _ in 0..30 {
            diplomacy(&mut w, a);
        }
        assert!(w.at_war(a, b), "too soon for peace");
        // ...but heavy losses bring the realm to the table long before its
        // ruler runs out of patience
        let side = if w.wars[0].a == a { 0 } else { 1 };
        w.wars[0].losses[side] = 20;
        for _ in 0..30 {
            diplomacy(&mut w, a);
        }
        assert!(!w.at_war(a, b), "the bled realm sues for peace");
    }
}
