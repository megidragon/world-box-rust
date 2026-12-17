//! Ruins and expeditions. A town that falls, to the enemy, to fire or to
//! neglect, is not wiped off the map: its rubble stays, and under it the
//! gold of its treasury and the books nobody managed to carry off. Over the
//! years the stones crumble, the books rot and the place is forgotten.
//!
//! Before that, the towns around may send a handful of their people to dig
//! there. They walk to the ruins, search them for a few weeks and come home
//! with what they found: gold for the treasury and, now and then, a book
//! that was thought lost for good. Where many died, the dead do not always
//! rest, and some expeditions never come back. A town that grows over old
//! ruins digs them up itself.

use serde::{Deserialize, Serialize};

use crate::books::{self, Volume};
use crate::civ::{BuildingKind, City, TIER_POP};
use crate::events::{Event, LogKind};
use crate::grid::nearest_walkable;
use crate::heart::{self, Cause};
use crate::laws::Law;
use crate::relics;
use crate::species::{self, SpeciesId};
use crate::traits::Trait;
use crate::unit::{FLAG_AWAKE, FLAG_SETTLER, Job, Task, Unit, UnitId};
use crate::world::{DAYS_PER_MONTH, DAYS_PER_YEAR, World};

/// Buildings whose rubble is kept, at most.
const STONES: usize = 16;
/// Ruins kept at once: past that the most worn away go first.
const MAX_RUINS: usize = 90;
/// How far a town will send people, in tiles.
const REACH: i32 = 64;
/// Monthly odds that a town with ruins within reach sends an expedition.
const CURIOSITY: f32 = 0.03;
/// Days to get there before giving up, digging, and coming back before the
/// finds are handed over wherever they are.
const OUTWARD: u64 = 130;
const DIGGING: u64 = 18;
const HOMEWARD: u64 = 130;
/// Gold found in a day of digging, by each of them, at most.
const SPADE: i32 = 6;
/// Daily odds of turning up each buried book.
const LEAF: f32 = 0.09;
/// Yearly odds that a town clears the ruins on its land before building
/// over them.
const CLEARING: f32 = 0.12;
/// Yearly odds that a heap of rubble crumbles away, and that a buried book
/// rots, once the ruins are this many years old.
const CRUMBLE: f32 = 0.06;
const ROT: f32 = 0.02;
const WEATHERED: u64 = 15;
/// Daily odds, per restless dead, that they rise while people dig.
const UNREST: f32 = 0.006;
const DREAD_MAX: u8 = 12;

/// Rubble of a building that stood: where, how big, and whether it was a
/// great one (a hall, a temple, a wonder...).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Stone {
    pub x: i16,
    pub y: i16,
    pub w: u8,
    pub h: u8,
    pub big: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ruin {
    pub id: u32,
    /// The town that was, its people and its realm (name and colour).
    pub name: String,
    pub species: SpeciesId,
    pub realm: String,
    pub color: u8,
    pub tier: u8,
    /// Where its hall stood.
    pub x: i32,
    pub y: i32,
    /// Days it was founded and fell.
    pub founded: u64,
    pub fell: u64,
    /// What lies buried.
    pub gold: i32,
    pub books: Vec<Volume>,
    pub stones: Vec<Stone>,
    /// Dead who will not rest: they may rise against those who dig.
    pub dread: u8,
    /// Expeditions that have dug here.
    pub searched: u16,
}

impl Ruin {
    pub fn title(&self) -> String {
        format!("Ruinas de {}", self.name)
    }

    /// Nothing left worth the trip.
    pub fn bare(&self) -> bool {
        self.gold <= 0 && self.books.is_empty()
    }

    pub fn fell_year(&self) -> u64 {
        self.fell / DAYS_PER_YEAR
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Leg {
    Out,
    Dig,
    Back,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Expedition {
    /// Home town and the ruins it goes to.
    pub city: u32,
    pub ruin: u32,
    /// Who leads it, first of `members`.
    pub members: Vec<UnitId>,
    pub leader: String,
    pub set_out: u8,
    pub leg: Leg,
    /// Day the leg began.
    pub since: u64,
    /// What it carries home.
    pub gold: i32,
    pub books: Vec<Volume>,
    /// Where they dig.
    pub spot: (i32, i32),
}

#[derive(Default, Serialize, Deserialize)]
pub struct Ruins {
    /// By id; ids are never reused.
    pub list: Vec<Option<Ruin>>,
    pub parties: Vec<Expedition>,
    /// Expeditions sent, back home and lost; gold and books brought back
    /// (lost books among them).
    pub sent: u32,
    pub back: u32,
    pub lost: u32,
    pub gold: u32,
    pub books: u32,
    pub rescued: u32,
}

impl Ruins {
    pub fn get(&self, id: u32) -> Option<&Ruin> {
        self.list.get(id as usize).and_then(|r| r.as_ref())
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut Ruin> {
        self.list.get_mut(id as usize).and_then(|r| r.as_mut())
    }

    pub fn iter(&self) -> impl Iterator<Item = &Ruin> {
        self.list.iter().flatten()
    }

    /// The expedition someone is on.
    pub fn party_of(&self, who: UnitId) -> Option<&Expedition> {
        self.parties.iter().find(|p| p.members.contains(&who))
    }

    /// The expedition at some ruins, if any.
    pub fn digging(&self, ruin: u32) -> Option<&Expedition> {
        self.parties.iter().find(|p| p.ruin == ruin)
    }
}

/// Whether something new has been built on the rubble.
pub fn built_over(w: &World, s: &Stone) -> bool {
    let (g, sx, sy) = (&w.grid, s.x as i32, s.y as i32);
    (sy..sy + s.h as i32).any(|y| (sx..sx + s.w as i32).any(|x| g.in_bounds(x, y) && g.building[g.idx(x, y)] != 0))
}

/// Ruins at (or about) a spot: on their rubble, or within `r` of where the
/// hall stood.
pub fn ruin_at(w: &World, x: f32, y: f32, r: f32) -> Option<u32> {
    let on = |s: &Stone| x >= s.x as f32 && x < (s.x as i32 + s.w as i32) as f32 && y >= s.y as f32 && y < (s.y as i32 + s.h as i32) as f32;
    let hit = |o: &Ruin| {
        let near = (o.x as f32 + 0.5 - x).powi(2) + (o.y as f32 + 0.5 - y).powi(2) <= r * r;
        near || o.stones.iter().any(|s| on(s) && !built_over(w, s))
    };
    w.ruins.iter().filter(|o| hit(o)).min_by_key(|o| (o.x - x as i32).pow(2) + (o.y - y as i32).pow(2)).map(|o| o.id)
}

// ---------------------------------------------------------------- what others ask

/// What someone on an expedition is to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Errand {
    /// Walk to this spot (there, or home).
    Go(i32, i32),
    /// Search the ruins about this spot.
    Dig(i32, i32),
}

pub fn errand(w: &World, u: &Unit) -> Option<Errand> {
    if w.ruins.parties.is_empty() {
        return None;
    }
    let p = w.ruins.party_of(u.id)?;
    Some(match p.leg {
        Leg::Out => Errand::Go(p.spot.0, p.spot.1),
        Leg::Dig => Errand::Dig(p.spot.0, p.spot.1),
        Leg::Back => {
            let c = w.city(p.city)?;
            Errand::Go(c.cx, c.cy + 2)
        }
    })
}

/// "Busca oro en las ruinas de Valdor", for whoever looks at them.
pub fn doing(w: &World, u: &Unit) -> Option<String> {
    let p = w.ruins.party_of(u.id)?;
    let ruin = w.ruins.get(p.ruin)?;
    Some(match p.leg {
        Leg::Out => format!("Va a explorar las ruinas de {}", ruin.name),
        Leg::Dig => format!("Excava en las ruinas de {}", ruin.name),
        Leg::Back => format!("Vuelve de las ruinas de {}", ruin.name),
    })
}

// ---------------------------------------------------------------- the fall

/// The footprint of each building of a town about to fall, the great ones
/// first.
pub fn footprints(w: &World, c: &City) -> Vec<Stone> {
    let mut v: Vec<Stone> = c
        .buildings
        .iter()
        .filter_map(|&b| w.building(b))
        .filter(|b| b.done() && !matches!(b.kind, BuildingKind::Port | BuildingKind::Tower))
        .map(|b| Stone {
            x: b.x as i16,
            y: b.y as i16,
            w: b.w as u8,
            h: b.h as u8,
            big: matches!(b.kind, BuildingKind::Hall | BuildingKind::Temple | BuildingKind::Wonder | BuildingKind::Library | BuildingKind::School),
        })
        .collect();
    v.sort_by_key(|s| (!s.big, (s.x as i32 - c.cx).abs() + (s.y as i32 - c.cy).abs()));
    v.truncate(STONES);
    v
}

/// A town is gone. What it leaves behind becomes ruins, if there is anything
/// to speak of; otherwise its books are saved or lost as they would be.
pub fn fall(w: &mut World, c: &City, stones: Vec<Stone>) {
    let buried = books::ruined(w, c.id, c.cx, c.cy);
    // towns mostly fall when hardly anyone is left: what they were is told
    // by the houses they had
    let tier = TIER_POP.iter().rposition(|&p| c.housing >= p).unwrap_or(0).max(c.tier as usize) as u8;
    let gold = c.gold.max(0) * 4 / 5 + [0, 6, 16, 34][tier as usize] + w.rng.below(6) as i32;
    let on_land = w.grid.in_bounds(c.cx, c.cy) && !w.grid.is_water_i(w.grid.idx(c.cx, c.cy));
    let treasures = w.relics.kept_in(c.id).count();
    if !w.laws.get(Law::Ruins) || !on_land || (tier == 0 && buried.is_empty() && treasures == 0) || stones.is_empty() {
        books::lose(w, buried, c.cx, c.cy);
        relics::buried(w, c.id, None, (c.cx, c.cy), &c.name);
        return;
    }
    // the dead of these last years
    let now_year = w.year() as u32;
    let near = |&&(x, y, year): &&(i16, i16, u32)| (x as i32 - c.cx).pow(2) + (y as i32 - c.cy).pow(2) <= 100 && year + 20 >= now_year;
    let dead = w.graves.iter().filter(near).count();
    let (realm, color) = w.kingdom(c.kingdom).map_or((String::new(), 0), |k| (k.name.clone(), k.color));
    let id = w.ruins.list.len() as u32;
    books::bury(w, &buried, &c.name, c.cx, c.cy);
    let ruin = Ruin {
        id,
        name: c.name.clone(),
        species: c.species,
        realm,
        color,
        tier,
        x: c.cx,
        y: c.cy,
        founded: c.founded,
        fell: w.day(),
        gold,
        books: buried,
        stones,
        dread: (dead / 2).min(DREAD_MAX as usize) as u8,
        searched: 0,
    };
    w.ruins.list.push(Some(ruin));
    relics::buried(w, c.id, Some(id), (c.cx, c.cy), &c.name);
    let crowded = w.ruins.iter().count() > MAX_RUINS;
    if crowded {
        let worn = w.ruins.iter().filter(|r| w.ruins.digging(r.id).is_none()).min_by_key(|r| (r.stones.len(), r.fell)).map(|r| r.id);
        if let Some(r) = worn {
            forget(w, r);
        }
    }
}

/// Ruins that are no more: what was buried there is gone for good (the
/// books it held already counted as lost).
fn forget(w: &mut World, id: u32) {
    let Some(r) = w.ruins.list.get_mut(id as usize).and_then(|r| r.take()) else { return };
    w.ruins.parties.retain(|p| p.ruin != id);
    relics::ruin_gone(w, id, &r.name);
}

// ---------------------------------------------------------------- calendar

pub fn update_day(w: &mut World) {
    let today = w.day();
    let mut k = 0;
    while k < w.ruins.parties.len() {
        if travel(w, k) {
            k += 1;
        }
    }
    if !w.ruins.list.is_empty() && today.is_multiple_of(DAYS_PER_YEAR) {
        yearly(w);
    }
    if !w.laws.get(Law::Ruins) || w.ruins.list.is_empty() {
        return;
    }
    // once a month, each town on a day of its own
    let turn = today % DAYS_PER_MONTH;
    let towns: Vec<u32> = w.living_cities().map(|c| c.id).filter(|&c| (c as u64 * 11 + 5) % DAYS_PER_MONTH == turn).collect();
    for cid in towns {
        if let Some(ruin) = wanted(w, cid).filter(|_| w.rng.chance(CURIOSITY * zeal(w, cid))) {
            send(w, cid, ruin);
        }
    }
}

/// How keen a town is on digging up the past.
fn zeal(w: &World, cid: u32) -> f32 {
    let Some(c) = w.city(cid) else { return 0.0 };
    let mut z = 1.0;
    if books::library_of(w, cid).is_some() {
        z *= 1.5;
    }
    if c.gold < 40 {
        z *= 1.3;
    }
    if w.wars_of(c.kingdom) > 0 {
        z *= 0.35;
    }
    let ruler = crate::civ::ruler_traits(w, c.kingdom);
    if ruler & Trait::Ambitious.bit() != 0 {
        z *= 1.3;
    }
    z
}

/// The ruins a town would send people to: within reach on foot, not being
/// dug by anyone, and with something left (or never searched).
fn wanted(w: &World, cid: u32) -> Option<u32> {
    let c = w.city(cid)?;
    if c.tier < 1 || c.adults < 10 || c.siege > 0 || w.ruins.parties.iter().any(|p| p.city == cid) {
        return None;
    }
    if w.ruins.parties.iter().filter(|p| w.city(p.city).is_some_and(|o| o.kingdom == c.kingdom)).count() >= 2 {
        return None;
    }
    let home = w.grid.region[w.grid.idx(c.cx, c.cy)];
    let mut best = None;
    let mut best_score = 0.0;
    for r in w.ruins.iter() {
        let d2 = (r.x - c.cx).pow(2) + (r.y - c.cy).pow(2);
        if d2 > REACH * REACH || w.ruins.digging(r.id).is_some() {
            continue;
        }
        // nobody digs on another town's land
        let owner = w.grid.owner[w.grid.idx(r.x, r.y)];
        if owner != 0 && owner != cid + 1 {
            continue;
        }
        let Some((sx, sy)) = nearest_walkable(&w.grid, r.x, r.y + 1, 3) else { continue };
        if w.grid.region[w.grid.idx(sx, sy)] != home {
            continue;
        }
        let worth = r.gold.max(0) as f32
            + 25.0 * r.books.len() as f32
            + 40.0 * w.relics.buried_in(r.id).count() as f32
            + if r.searched == 0 { 20.0 } else { 0.0 };
        if worth < 8.0 {
            continue;
        }
        let score = worth / (1.0 + (d2 as f32).sqrt() / 20.0);
        if score > best_score {
            best_score = score;
            best = Some(r.id);
        }
    }
    best
}

/// Picks a few people of a town and sends them off.
pub fn send(w: &mut World, cid: u32, ruin: u32) -> bool {
    let Some((kid, adults)) = w.city(cid).map(|c| (c.kingdom, c.adults)) else { return false };
    let Some((rx, ry)) = w.ruins.get(ruin).map(|r| (r.x, r.y)) else { return false };
    let Some(spot) = nearest_walkable(&w.grid, rx, ry + 1, 3) else { return false };
    let at_war = w.wars_of(kid) > 0;
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    let mut fit: Vec<(i32, UnitId)> = members
        .iter()
        .filter_map(|&i| w.units.get_idx(i))
        .filter(|u| u.city == Some(cid) && u.is_adult() && !u.is_king() && u.flags & FLAG_SETTLER == 0 && u.illness == 0)
        .filter(|u| u.hp * 10 >= u.max_hp * 7 && !matches!(u.task, Task::Aboard { .. } | Task::Embark { .. } | Task::Settle { .. }))
        .filter(|u| !(at_war && u.job == Job::Warrior) && w.ruins.party_of(u.id).is_none())
        .map(|u| (boldness(u) + if matches!(u.job, Job::Gatherer | Job::None | Job::Miner) { 1 } else { 0 }, u.id))
        .collect();
    let want = (3 + adults as usize / 25).min(5);
    if fit.len() < want + 4 {
        return false;
    }
    // the boldest go, and a little chance decides among the rest
    for f in fit.iter_mut() {
        f.0 = f.0 * 4 + w.rng.below(4) as i32;
    }
    fit.sort_by_key(|f| -f.0);
    let mut party: Vec<UnitId> = fit.into_iter().take(want).map(|f| f.1).collect();
    party.sort_by_key(|&id| -w.units.get(id).map_or(0, boldness));
    for &id in &party {
        if let Some(u) = w.units.get_mut(id) {
            u.task = Task::Idle;
            u.path.clear();
        }
    }
    let leader = w.units.get(party[0]).map_or(String::new(), |u| u.name.clone());
    w.ruins.parties.push(Expedition {
        city: cid,
        ruin,
        set_out: party.len() as u8,
        members: party,
        leader,
        leg: Leg::Out,
        since: w.day(),
        gold: 0,
        books: Vec::new(),
        spot,
    });
    w.ruins.sent += 1;
    true
}

/// Who would make a good head for an expedition.
fn boldness(u: &Unit) -> i32 {
    let mut b = 0;
    for (t, v) in [(Trait::Brave, 2), (Trait::Ambitious, 2), (Trait::Diligent, 1), (Trait::Charismatic, 1), (Trait::Survivor, 1), (Trait::Coward, -3), (Trait::Lazy, -2)] {
        if u.has(t) {
            b += v;
        }
    }
    b
}

/// One day of an expedition. False if it is over (and gone from the list).
fn travel(w: &mut World, k: usize) -> bool {
    let today = w.day();
    let (cid, ruin) = (w.ruins.parties[k].city, w.ruins.parties[k].ruin);
    // the fallen and those who went home some other way are no longer in it
    let units = &w.units;
    w.ruins.parties[k].members.retain(|&id| units.get(id).is_some_and(|u| u.city == Some(cid)));
    let p = &w.ruins.parties[k];
    if w.city(cid).is_none() {
        // nothing to go back to: they scatter, and what they carried with them
        w.ruins.parties.remove(k);
        return false;
    }
    if p.members.is_empty() {
        lost(w, k);
        return false;
    }
    if let Some(name) = w.units.get(p.members[0]).map(|u| u.name.clone()).filter(|n| *n != p.leader) {
        w.ruins.parties[k].leader = name;
    }
    let p = &w.ruins.parties[k];
    let near = |w: &World, x: i32, y: i32, r: f32| p.members.iter().filter_map(|&id| w.units.get(id)).any(|u| u.dist2(x as f32 + 0.5, y as f32 + 0.5) <= r * r);
    match p.leg {
        Leg::Out => {
            if w.ruins.get(ruin).is_none() || today > p.since + OUTWARD {
                turn_back(w, k);
            } else if near(w, p.spot.0, p.spot.1, 4.0) {
                let p = &mut w.ruins.parties[k];
                (p.leg, p.since) = (Leg::Dig, today);
                if let Some(r) = w.ruins.get_mut(ruin) {
                    r.searched += 1;
                }
            }
        }
        Leg::Dig => dig(w, k),
        Leg::Back => {
            let home = w.city(cid).map(|c| (c.cx, c.cy)).unwrap();
            if near(w, home.0, home.1, 7.0) || today > p.since + HOMEWARD {
                home_again(w, k);
                return false;
            }
        }
    }
    true
}

fn turn_back(w: &mut World, k: usize) {
    let today = w.day();
    let p = &mut w.ruins.parties[k];
    (p.leg, p.since) = (Leg::Back, today);
}

/// A day of digging: gold, a book now and then, and the dead perhaps.
fn dig(w: &mut World, k: usize) {
    let today = w.day();
    let ruin = w.ruins.parties[k].ruin;
    let Some(r) = w.ruins.get(ruin) else {
        turn_back(w, k);
        return;
    };
    let (dread, spot) = (r.dread, w.ruins.parties[k].spot);
    let near: Vec<(UnitId, f32, f32)> = w.ruins.parties[k]
        .members
        .iter()
        .filter_map(|&id| w.units.get(id))
        .filter(|u| u.dist2(spot.0 as f32 + 0.5, spot.1 as f32 + 0.5) <= 36.0)
        .map(|u| (u.id, u.x, u.y))
        .collect();
    let diggers: Vec<(f32, f32)> = near.iter().map(|&(_, x, y)| (x, y)).collect();
    for &(who, _, _) in &near {
        relics::unearth(w, ruin, who);
    }
    for &(x, y) in &diggers {
        w.push_event(Event::Dig { x, y });
    }
    let mut found = 0;
    for _ in 0..diggers.len() {
        let bit = w.rng.range(1, SPADE + 1);
        let r = w.ruins.get_mut(ruin).unwrap();
        let take = bit.min(r.gold.max(0));
        r.gold -= take;
        found += take;
    }
    let mut leaves = Vec::new();
    if !diggers.is_empty() {
        let r = w.ruins.get_mut(ruin).unwrap();
        let mut i = 0;
        while i < r.books.len() {
            if w.rng.chance(LEAF) {
                leaves.push(r.books.swap_remove(i));
            } else {
                i += 1;
            }
        }
    }
    if found > 0 || !leaves.is_empty() {
        let &(x, y) = w.rng.pick(&diggers);
        w.push_event(Event::Magic { x, y, color: if leaves.is_empty() { 0xffd040 } else { 0xe8e0c8 } });
    }
    let p = &mut w.ruins.parties[k];
    p.gold += found;
    p.books.extend(leaves);
    // the restless dead
    if !diggers.is_empty() && dread > 0 && w.laws.get(Law::Monsters) && w.rng.chance(UNREST * dread as f32) {
        rise(w, ruin, spot);
    }
    let bare = w.ruins.get(ruin).is_none_or(|r| r.bare()) && w.relics.buried_in(ruin).next().is_none();
    let p = &w.ruins.parties[k];
    if bare || today >= p.since + DIGGING {
        turn_back(w, k);
    }
}

/// The dead of the ruins rise against those who disturb them.
fn rise(w: &mut World, ruin: u32, (x, y): (i32, i32)) {
    let Some(r) = w.ruins.get_mut(ruin) else { return };
    let n = 2 + r.dread as i32 / 5;
    r.dread = 0;
    let name = r.name.clone();
    let mut risen = 0;
    for _ in 0..n * 4 {
        if risen >= n {
            break;
        }
        let (dx, dy) = (w.rng.range(-4, 5), w.rng.range(-4, 5));
        if !w.grid.walkable(x + dx, y + dy) {
            continue;
        }
        if let Some(id) = w.spawn_unit(species::SKELETON, x + dx, y + dy, 0.0) {
            if let Some(u) = w.units.get_mut(id) {
                u.flags |= FLAG_AWAKE;
            }
            risen += 1;
        }
    }
    if risen > 0 {
        w.log(LogKind::Disaster, format!("Los muertos de {name} se alzan contra quienes excavan sus ruinas"), x, y);
    }
}

/// They are back: the town gets what they found.
fn home_again(w: &mut World, k: usize) {
    let p = w.ruins.parties.remove(k);
    let Some((town, x, y)) = w.city(p.city).map(|c| (c.name.clone(), c.cx, c.cy)) else { return };
    if let Some(c) = w.city_mut(p.city) {
        c.gold += p.gold;
    }
    let (books_in, rescued) = deliver(w, p.city, &p.books);
    let ruin = w.ruins.get(p.ruin).map_or_else(|| "unas ruinas".to_string(), |r| format!("las ruinas de {}", r.name));
    let s = &mut w.ruins;
    s.back += 1;
    s.gold += p.gold.max(0) as u32;
    s.books += books_in as u32;
    s.rescued += rescued.len() as u32;
    let lucky = p.gold >= 20 || books_in > 0;
    for &id in &p.members {
        heart::remember(w, id, if lucky { Cause::Unearthed } else { Cause::Delved });
    }
    if !lucky {
        return;
    }
    let mut what = Vec::new();
    if p.gold > 0 {
        what.push(format!("{} de oro", p.gold));
    }
    if let Some((title, year)) = rescued.first() {
        what.push(format!("«{title}», perdido desde el año {year}"));
        if books_in > 1 {
            what.push(format!("{} libros más", books_in - 1));
        }
    } else if books_in > 0 {
        what.push(if books_in == 1 { "un libro".to_string() } else { format!("{books_in} libros") });
    }
    let what = match what.len() {
        1 => what[0].clone(),
        _ => format!("{} y {}", what[..what.len() - 1].join(", "), what[what.len() - 1]),
    };
    let fallen = p.set_out as usize - p.members.len();
    let toll = match fallen {
        0 => String::new(),
        1 => ", aunque una persona no volvió".to_string(),
        n => format!(", aunque {n} no volvieron"),
    };
    w.log(LogKind::Letters, format!("La expedición de {} vuelve a {town} de {ruin} con {what}{toll}", p.leader), x, y);
}

/// Shelves the books brought home, in the town or elsewhere in the realm.
/// Returns how many found a place, and those that had been lost. Those
/// nobody has room for are left to rot.
fn deliver(w: &mut World, cid: u32, found: &[Volume]) -> (usize, Vec<(String, u64)>) {
    let kid = w.city(cid).map(|c| c.kingdom);
    let mut towns: Vec<u32> = vec![cid];
    towns.extend(w.living_cities().filter(|c| Some(c.kingdom) == kid && c.id != cid).map(|c| c.id));
    let (mut n, mut rescued) = (0, Vec::new());
    for &v in found {
        if let Some(was_lost) = towns.iter().find_map(|&t| books::unearth(w, t, v)) {
            n += 1;
            if let Some(day) = was_lost {
                rescued.push((w.books.list[v.book as usize].title.clone(), day / DAYS_PER_YEAR));
            }
        }
    }
    (n, rescued)
}

/// Nobody came back. What they found stays where they fell.
fn lost(w: &mut World, k: usize) {
    let p = w.ruins.parties.remove(k);
    w.ruins.lost += 1;
    let (x, y) = p.spot;
    let back_there = p.leg != Leg::Out;
    if let Some(r) = w.ruins.get_mut(p.ruin).filter(|_| back_there) {
        r.gold += p.gold;
        r.books.extend(p.books.iter().copied());
    }
    let town = w.city(p.city).map_or(String::new(), |c| c.name.clone());
    let ruin = w.ruins.get(p.ruin).map_or_else(|| "unas ruinas".to_string(), |r| format!("las ruinas de {}", r.name));
    w.log(LogKind::Disaster, format!("La expedición de {} no vuelve de {ruin}: {town} llora a los suyos", p.leader), x, y);
}

/// Once a year the ruins wear away, and towns dig up those on their land.
fn yearly(w: &mut World) {
    let today = w.day();
    let ids: Vec<u32> = w.ruins.iter().map(|r| r.id).collect();
    for id in ids {
        let Some(r) = w.ruins.get(id) else { continue };
        let (x, y, fell) = (r.x, r.y, r.fell);
        let owner = w.grid.owner[w.grid.idx(x, y)];
        let town = owner.checked_sub(1).filter(|&c| w.city(c).is_some());
        if let Some(cid) = town.filter(|_| w.ruins.digging(id).is_none()) {
            let built = r.stones.iter().any(|s| built_over(w, s));
            if built || w.rng.chance(CLEARING) {
                reclaim(w, id, cid);
                continue;
            }
        }
        if today < fell + WEATHERED * DAYS_PER_YEAR {
            continue;
        }
        let crumbles = w.rng.chance(CRUMBLE);
        let r = w.ruins.list[id as usize].as_mut().unwrap();
        if crumbles {
            r.stones.pop();
        }
        let rng = &mut w.rng;
        r.books.retain(|_| !rng.chance(ROT));
        let gone = r.stones.is_empty() && w.ruins.digging(id).is_none();
        if gone {
            forget(w, id);
        }
    }
}

/// A town has spread over old ruins and clears them, keeping what it finds.
fn reclaim(w: &mut World, id: u32, cid: u32) {
    let Some(r) = w.ruins.list.get_mut(id as usize).and_then(|r| r.take()) else { return };
    relics::reclaimed(w, id, cid, &r.name);
    let Some((town, x, y)) = w.city(cid).map(|c| (c.name.clone(), c.cx, c.cy)) else { return };
    if let Some(c) = w.city_mut(cid) {
        c.gold += r.gold.max(0);
    }
    let (n, rescued) = deliver(w, cid, &r.books);
    w.ruins.rescued += rescued.len() as u32;
    if r.gold >= 20 || n > 0 {
        let mut text = format!("En {town} desentierran las ruinas de {}", r.name);
        if let Some((title, year)) = rescued.first() {
            text.push_str(&format!(", y con ellas «{title}», perdido desde el año {year}"));
        } else if r.gold >= 20 {
            text.push_str(&format!(", y con ellas {} de oro", r.gold));
        }
        w.log(LogKind::Letters, text, x, y);
    }
}

// ---------------------------------------------------------------- gods

/// The nearest town that can get to the ruins nearest (cx, cy) sends an
/// expedition at once. False if there are no ruins there or nobody to go.
pub fn summon(w: &mut World, cx: i32, cy: i32, r: i32) -> bool {
    let Some(ruin) = ruin_at(w, cx as f32 + 0.5, cy as f32 + 0.5, r.max(3) as f32) else { return false };
    if w.ruins.digging(ruin).is_some() {
        return false;
    }
    let (rx, ry) = w.ruins.get(ruin).map(|r| (r.x, r.y)).unwrap();
    let Some(spot) = nearest_walkable(&w.grid, rx, ry + 1, 3) else { return false };
    let region = w.grid.region[w.grid.idx(spot.0, spot.1)];
    let mut towns: Vec<(i32, u32)> = w
        .living_cities()
        .filter(|c| w.grid.region[w.grid.idx(c.cx, c.cy)] == region && !w.ruins.parties.iter().any(|p| p.city == c.id))
        .map(|c| ((c.cx - rx).pow(2) + (c.cy - ry).pow(2), c.id))
        .collect();
    towns.sort();
    towns.into_iter().take(4).any(|(_, cid)| send(w, cid, ruin))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::species::HUMAN;
    use crate::terrain::H_LAND;
    use crate::world::{TICKS_PER_DAY, World};

    /// Two towns of thirty-five on a plain: one to fall and one to dig it up.
    fn pair() -> (World, u32, u32) {
        let mut w = World::empty(120, 60, 3);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w.laws.set(Law::Disasters, false);
        w.laws.set(Law::Monsters, false);
        let mut ids = Vec::new();
        for &(x, y) in &[(25, 30), (75, 30)] {
            let id = w.spawn_unit(HUMAN, x, y, 25.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(&mut w, &mut founder, x, y, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            let kid = w.city(cid).unwrap().kingdom;
            for k in 0..34 {
                let p = w.spawn_unit(HUMAN, x - 3 + k % 7, y + 3 + k / 7, 25.0).unwrap();
                let u = w.units.get_mut(p).unwrap();
                (u.city, u.kingdom) = (Some(cid), Some(kid));
            }
            let c = w.city_mut(cid).unwrap();
            (c.tier, c.gold, c.food) = (2, 60, 5000);
            ids.push(cid);
        }
        civ::census(&mut w);
        (w, ids[0], ids[1])
    }

    /// Days go by until the expedition is over, or the time runs out.
    fn until_home(w: &mut World, days: u32) -> bool {
        let mut dug = false;
        for _ in 0..days {
            w.step_days(1);
            dug |= w.ruins.parties.first().is_some_and(|p| p.leg == Leg::Dig);
            if w.ruins.parties.is_empty() {
                break;
            }
        }
        dug
    }

    #[test]
    fn a_fallen_town_leaves_ruins_and_its_gold() {
        let (mut w, old, other) = pair();
        civ::destroy_city(&mut w, old);
        let r = w.ruins.get(0).expect("ruins");
        assert_eq!((r.x, r.y, r.tier), (25, 30, 2));
        assert!(r.gold >= 60 * 4 / 5, "{}", r.gold);
        assert!(r.stones.first().is_some_and(|s| s.big), "the hall leaves rubble");
        w.laws.set(Law::Ruins, false);
        civ::destroy_city(&mut w, other);
        assert_eq!(w.ruins.iter().count(), 1, "with the law off towns leave nothing");
    }

    #[test]
    fn an_expedition_brings_back_the_gold() {
        let (mut w, old, home) = pair();
        civ::destroy_city(&mut w, old);
        let buried = w.ruins.get(0).unwrap().gold;
        let before = w.city(home).unwrap().gold;
        assert_eq!(wanted(&w, home), Some(0));
        assert!(send(&mut w, home, 0), "they set off");
        assert!((3..=5).contains(&w.ruins.parties[0].members.len()));
        assert!(until_home(&mut w, 300), "they got there and dug");
        assert!(w.ruins.parties.is_empty(), "and came back");
        assert_eq!((w.ruins.sent, w.ruins.back), (1, 1));
        let gained = w.city(home).unwrap().gold - before;
        let left = w.ruins.get(0).unwrap().gold;
        assert_eq!(gained + left, buried, "every coin is somewhere");
        assert!(gained > 0);
        assert_eq!(w.ruins.get(0).unwrap().searched, 1);
    }

    #[test]
    fn lost_books_come_back_from_the_ruins() {
        let (mut w, old, home) = pair();
        let book = books::tests_book(&mut w, old);
        // nobody next door has room to save it
        w.laws.set(Law::Books, true);
        civ::destroy_city(&mut w, old);
        let in_ruins = w.ruins.get(0).is_some_and(|r| r.books.iter().any(|v| v.book == book));
        if !in_ruins {
            assert!(books::shelf(&w, home).iter().any(|v| v.book == book), "saved next door");
            return;
        }
        assert!(w.books.list[book as usize].lost.is_some(), "buried counts as lost");
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Queda bajo las ruinas de")));
        assert!(send(&mut w, home, 0));
        until_home(&mut w, 300);
        let found = books::shelf(&w, home).iter().any(|v| v.book == book);
        let still = w.ruins.get(0).is_some_and(|r| r.books.iter().any(|v| v.book == book));
        assert!(found != still, "found or still there");
        if found {
            assert!(w.books.list[book as usize].lost.is_none());
            assert_eq!(w.ruins.rescued, 1);
            assert!(w.chronicle.iter().any(|e| e.text.contains("perdido desde el año")));
        }
    }

    #[test]
    fn some_never_come_back() {
        let (mut w, old, home) = pair();
        civ::destroy_city(&mut w, old);
        assert!(send(&mut w, home, 0));
        for id in w.ruins.parties[0].members.clone() {
            w.units.get_mut(id).unwrap().hp = 0;
            w.units.get_mut(id).unwrap().dead = true;
        }
        w.remove_dead();
        w.step_days(1);
        assert!(w.ruins.parties.is_empty());
        assert_eq!(w.ruins.lost, 1);
        assert!(w.chronicle.iter().any(|e| e.text.contains("no vuelve de las ruinas")));
    }

    #[test]
    fn the_dead_rise_against_those_who_dig() {
        let (mut w, old, home) = pair();
        civ::destroy_city(&mut w, old);
        w.laws.set(Law::Monsters, true);
        let r = w.ruins.list[0].as_mut().unwrap();
        (r.dread, r.gold) = (DREAD_MAX, 10_000);
        // they may be lucky once or twice, but not for ever
        let mut risen = false;
        for _ in 0..6 {
            if risen || !send(&mut w, home, 0) {
                break;
            }
            for _ in 0..300 {
                w.step_days(1);
                risen |= w.units.iter().any(|u| u.species == species::SKELETON);
                if w.ruins.parties.is_empty() {
                    break;
                }
            }
        }
        assert!(risen, "the dead rose");
        assert!(w.chronicle.iter().any(|e| e.text.contains("se alzan contra quienes excavan")));
        assert_eq!(w.ruins.get(0).unwrap().dread, 0, "and rest now");
    }

    #[test]
    fn towns_dig_up_the_ruins_on_their_land() {
        let (mut w, old, home) = pair();
        civ::destroy_city(&mut w, old);
        let gold = w.ruins.get(0).unwrap().gold;
        let before = w.city(home).unwrap().gold;
        let i = w.grid.idx(25, 30);
        w.grid.owner[i] = home + 1;
        assert_eq!(wanted(&w, home), Some(0), "their own to dig");
        // as soon as they build on it
        let st = w.ruins.get(0).unwrap().stones[0];
        let j = w.grid.idx(st.x as i32, st.y as i32);
        w.grid.building[j] = 1;
        yearly(&mut w);
        assert!(w.ruins.get(0).is_none());
        assert_eq!(w.city(home).unwrap().gold, before + gold);
    }

    #[test]
    fn nobody_digs_on_the_land_of_others() {
        let (mut w, old, home) = pair();
        civ::destroy_city(&mut w, old);
        let i = w.grid.idx(25, 30);
        w.grid.owner[i] = home + 2;
        assert_eq!(wanted(&w, home), None);
    }

    #[test]
    fn ruins_crumble_away() {
        let (mut w, old, _) = pair();
        civ::destroy_city(&mut w, old);
        for _ in 0..800 {
            w.tick += DAYS_PER_YEAR * TICKS_PER_DAY;
            yearly(&mut w);
        }
        assert!(w.ruins.get(0).is_none(), "nothing lasts");
    }

    #[test]
    fn the_gods_can_send_them() {
        let (mut w, old, home) = pair();
        civ::destroy_city(&mut w, old);
        assert!(!summon(&mut w, 60, 10, 3), "no ruins there");
        assert!(summon(&mut w, 26, 31, 3));
        assert_eq!(w.ruins.parties[0].city, home);
        assert!(!summon(&mut w, 26, 31, 3), "one at a time");
    }
}
