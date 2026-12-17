//! Creature behaviour: perception, decisions and task execution.
//!
//! Each tick a creature updates its vitals, occasionally scans for threats,
//! picks a new task when idle and then advances its current task.

use crate::bestiary;
use crate::blight;
use crate::body::{self, State};
use crate::civ;
use crate::nature::{self, Nature};
use crate::possess::Order as Command;
use crate::smithy;
use crate::crafts;
use crate::lore::{self, Lore};
use crate::wonders::{self, Wonder};
use crate::defense;
use crate::ecology;
use crate::era;
use crate::events::Event;
use crate::genetics::Heritage;
use crate::geology;
use crate::grid::{Grid, nearest_walkable, nearest_water, search_ring};
use crate::heart::{self, Cause};
use crate::laws::Law;
use crate::magic;
use crate::war::{self, Order};
use crate::relics;
use crate::ruins::{self, Errand};
use crate::path::{Medium, PathResult, line_path_in};
use crate::religion::{self, Tenet};
use crate::roads;
use crate::sea;
use crate::season;
use crate::society::{self, Custom};
use crate::species::{self, Kind, SpeciesDef, SpeciesId};
use crate::trade;
use crate::traits::Trait;
use crate::terrain::{Biome, Flora, Surface, Terrain};
use crate::unit::*;
use crate::world::{TICKS_PER_DAY, World};

/// Hunger beyond `eat_every * STARVING` starts to hurt.
const STARVING: u16 = 4;
const MELEE: f32 = 1.2;
/// How much more fish, wolves and bears breed when hardly any are left.
const ROOM: f32 = 2.0;
/// Fish this close swim together.
const SHOAL: f32 = 4.0;
const CLAIM_TICKS: u32 = 500;
/// Food a beast of the herd gives when milked, and how long until it can be
/// milked again, in ticks.
const MILK: u8 = 4;
const MILKED: u16 = 30 * TICKS_PER_DAY as u16;
/// Victories that turn a fighter into a veteran.
const VETERAN_KILLS: u16 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Ok,
    Busy,
    Unreachable,
}

/// Odds for something a creature weighs each time it makes up its mind,
/// given as odds per day: it makes up its mind many times a day.
fn per_day(p: f32) -> f32 {
    p / TICKS_PER_DAY as f32
}

pub fn update_unit(w: &mut World, u: &mut Unit) {
    let def = species::def(u.species);
    u.px = u.x;
    u.py = u.y;
    u.moving = false;
    u.acting = false;

    u.age += 1;
    if u.age >= u.lifespan && (w.laws.get(Law::Aging) || species::undead(u.species)) {
        u.dead = true;
        return;
    }
    // hunger counts days: each creature gets hungrier once a day, at its own
    // step of the day so the whole world does not starve at once
    let my_hour = (w.tick + u.id.idx as u64) % TICKS_PER_DAY == 0;
    if my_hour {
        body::daily(w, u);
        blight::daily(w, u);
        if u.dead {
            return;
        }
    }
    if my_hour {
        if w.laws.get(Law::Hunger) {
            // harsh eras and winters make creatures hungrier, kind eras less so
            let chill = if species::winters_well(u.species) { 1.0 } else { season::hunger(season::of(w)) };
            let extra = era::def(w.era.era).hunger * chill - 1.0;
            let inc = if extra > 0.0 && w.rng.chance(extra) {
                2
            } else if extra < 0.0 && w.rng.chance(-extra) {
                0
            } else {
                1
            };
            u.hunger = u.hunger.saturating_add(inc);
        } else {
            u.hunger = 0;
        }
    }
    if def.kind == Kind::Monster || hibernating(w, u) || species::self_feeding(u.species) {
        u.hunger = 0;
    }
    let starving_today = my_hour && w.day() % 12 == 0;
    if my_hour && u.hp > 0 && u.hp < u.max_hp {
        // the glowing woods mend whoever rests in them
        let (x, y) = u.tile();
        if w.grid.in_bounds(x, y) && w.grid.biome[w.grid.idx(x, y)] == Biome::Radiant {
            u.hp = (u.hp + 2).min(u.max_hp);
        }
    }
    // the wounds of people and hunters close in time, as long as they eat
    // and are not ill
    if my_hour && w.day() % 10 == 0 && matches!(def.kind, Kind::Sapient | Kind::Predator) && u.hp > 0 && u.hp < u.max_hp && u.illness == 0 && u.hunger <= u.eat_every() {
        u.hp += 1;
    }
    if u.cooldown > 0 {
        u.cooldown -= 1;
    }
    if let Task::Aboard { boat } = u.task {
        // at sea the ship carries and shelters its passengers
        if w.boats.get(boat as usize).is_some_and(|b| b.is_some()) {
            return;
        }
        u.task = Task::Idle;
    }
    hazards(w, u);
    feed(w, u, def);
    if u.hunger > u.eat_every().saturating_mul(STARVING) && starving_today {
        u.hp -= 1;
    }
    if u.hp <= 0 {
        u.dead = true;
        return;
    }
    let awake = body::live(w, u);
    if u.hp <= 0 {
        u.dead = true;
        return;
    }
    if !awake {
        // asleep or stunned: the world goes on without it
        return;
    }
    if w.possession.who == Some(u.id) {
        possessed(w, u, def);
        execute(w, u, def);
        return;
    }

    if u.think > 0 {
        u.think -= 1;
    }
    if u.think == 0 {
        u.think = 10 + w.rng.below(10) as u16;
        if matches!(u.task, Task::Attack { .. }) && beaten(w, u) {
            break_off(w, u);
        } else if !matches!(u.task, Task::Attack { .. } | Task::Flee { .. }) {
            react(w, u, def);
        }
    }
    if u.task == Task::Idle {
        decide(w, u, def);
    }
    execute(w, u, def);
    if u.moving && !species::flies(u.species) {
        let (x, y) = u.tile();
        roads::tread(&mut w.grid, x, y);
    }
    beastly(w, u);
}

/// What the great beasts do as they go: worms open chasms, thunderers hurl
/// bolts, cinders set the grass alight.
fn beastly(w: &mut World, u: &Unit) {
    match u.species {
        species::WORM => bestiary::burrow(w, u),
        species::THUNDERER if (w.tick + u.id.idx as u64).is_multiple_of(55) && u.flags & FLAG_AWAKE != 0 => bestiary::hurl(w, u),
        species::CINDER if u.moving && w.rng.chance(0.02) => {
            let (x, y) = u.tile();
            if w.grid.in_bounds(x, y) {
                let i = w.grid.idx(x, y);
                ecology::ignite(&mut w.grid, &mut w.fires, i);
            }
        }
        _ => {}
    }
}

/// A god holds the creature: it does what it is told and nothing else.
fn possessed(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    let order = w.possession.order.unwrap_or(Command::Stay);
    match order {
        Command::Stay => {
            if !matches!(u.task, Task::Wait { .. } | Task::Attack { .. }) || matches!(u.task, Task::Attack { .. }) && !u.path.is_empty() {
                u.path.clear();
                u.task = Task::Wait { until: w.tick + 5 };
            }
        }
        Command::Walk(dx, dy) => {
            let (x, y) = u.tile();
            let (tx, ty) = (x + dx as i32, y + dy as i32);
            let open = if species::flies(u.species) {
                w.grid.in_bounds(tx, ty)
            } else if species::swims(u.species) {
                w.grid.in_bounds(tx, ty) && w.grid.is_water_i(w.grid.idx(tx, ty))
            } else {
                ground(u.species).passable_xy(&w.grid, tx, ty)
            };
            if open {
                u.path.clear();
                u.path.push((tx as i16, ty as i16));
                u.task = Task::Move { x: tx, y: ty, tries: 1 };
            } else {
                u.task = Task::Wait { until: w.tick + 2 };
            }
        }
        Command::Go(x, y) => {
            let there = u.tile() == (x, y);
            let heading = matches!(u.task, Task::Move { x: mx, y: my, .. } if (mx, my) == (x, y)) && !u.path.is_empty();
            if there || !heading && !go_to(w, u, x, y) {
                w.possession.order = Some(Command::Stay);
            }
        }
        Command::Attack(t) => {
            if w.units.get(t).is_none() {
                w.possession.order = Some(Command::Stay);
                u.task = Task::Idle;
            } else if u.task != (Task::Attack { target: t }) {
                attack(u, t);
            }
        }
    }
    let _ = def;
}

// ------------------------------------------------------------ vitals

fn hazards(w: &mut World, u: &mut Unit) {
    let (tx, ty) = u.tile();
    if !w.grid.in_bounds(tx, ty) {
        u.hp = 0;
        return;
    }
    if species::flies(u.species) {
        return;
    }
    if species::swims(u.species) {
        // beached: crawl back to the water or dry out
        if !w.grid.is_water_i(w.grid.idx(tx, ty)) {
            if w.tick % 4 == 0 {
                u.hp -= 2;
            }
            if u.path.is_empty() {
                if let Some((x, y)) = nearest_water(&w.grid, tx, ty, 4) {
                    u.path.push((x as i16, y as i16));
                    u.task = Task::Move { x, y, tries: 4 };
                }
            }
        }
        return;
    }
    let i = w.grid.idx(tx, ty);
    let fireproof = u.has(Trait::Fireproof);
    if w.grid.surface[i] == Surface::Lava {
        u.hp -= if fireproof { 12 } else { 25 };
    }
    // fireproof creatures walk through the flames unharmed
    if w.grid.fire[i] > 0 && !fireproof {
        u.hp -= 1;
        body::scorch(w, u);
        if !matches!(u.task, Task::Flee { .. }) {
            flee_from(w, u, tx as f32 + 0.5, ty as f32 + 0.5, 30);
        }
    }
    let t = w.grid.terrain_i(i);
    let wet = w.grid.wet_i(i);
    if wet && (w.tick + u.id.idx as u64).is_multiple_of(10) {
        body::wet(w, u);
    }
    // water puts a cinder out
    if u.species == species::CINDER && (wet || body::has(w, u.id, State::Soaked)) && w.tick.is_multiple_of(4) {
        u.hp -= 3;
    }
    if t == Terrain::Shallow && species::wades(u.species) {
        return;
    }
    if wet && nature::has(w, u.lineage, Nature::Amphibious) {
        // it swims: no harm, but it still heads for dry land
        if u.path.is_empty()
            && let Some((x, y)) = nearest_walkable(&w.grid, tx, ty, 3)
        {
            u.path.push((x as i16, y as i16));
            u.task = Task::Move { x, y, tries: 4 };
        }
        return;
    }
    if w.grid.surface[i].blocks() {
        // walled in where it stood: it climbs out to the nearest open ground
        if u.path.is_empty()
            && let Some((x, y)) = nearest_walkable(&w.grid, tx, ty, 4)
        {
            u.path.push((x as i16, y as i16));
            u.task = Task::Move { x, y, tries: 4 };
        }
        return;
    }
    if wet || t == Terrain::Peak {
        // Stranded by a terrain change (or the thaw): head for dry land or drown.
        if u.path.is_empty() {
            if let Some((x, y)) = nearest_walkable(&w.grid, tx, ty, 3) {
                u.path.push((x as i16, y as i16));
                u.task = Task::Move { x, y, tries: 4 };
            }
        }
        if t == Terrain::Deep || t == Terrain::Peak {
            if w.tick % 4 == 0 {
                u.hp -= 2;
            }
        } else if w.tick % 10 == 0 {
            u.hp -= 1;
        }
    }
}

fn feed(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    if def.kind != Kind::Sapient || u.hunger < u.eat_every() {
        return;
    }
    if let Some(c) = u.city.and_then(|c| w.city_mut(c)) {
        if c.food > 0 {
            c.food -= 1;
            u.hunger = 0;
        }
    }
}

// ------------------------------------------------------------ perception

fn react(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    // Citizens drop what they are doing to fight fires on their own land.
    if def.kind == Kind::Sapient && u.is_adult() && !matches!(u.task, Task::Work { work: Work::Extinguish, .. }) {
        if let Some(cid) = u.city {
            if find_fire(w, u, cid, 7) {
                return;
            }
        }
    }
    // a hungry bird of prey scans the ground as it flies
    if species::flies(u.species) && u.hunger > u.eat_every() && matches!(u.task, Task::Move { .. }) {
        if let Some(id) = spot_prey(w, u, def) {
            attack(u, id);
            return;
        }
    }
    let Some((tid, tx, ty, d2)) = perceive(w, u) else { return };
    let kind = w.units.get(tid).map(|o| species::def(o.species).kind);
    let hunting = w.units.get(tid).is_some_and(|o| matches!(o.task, Task::Attack { .. }));
    let monster = kind == Some(Kind::Monster);
    let fight = match def.kind {
        Kind::Sapient => {
            let brave = u.has(Trait::Brave);
            // the brave fight to the end; cowards only while unhurt, and only if it is their job
            let healthy = if brave {
                true
            } else if u.has(Trait::Coward) {
                u.hp * 3 > u.max_hp * 2 && (u.job == Job::Warrior || u.is_king())
            } else {
                u.hp * 3 > u.max_hp
            };
            // a wild beast is best left alone: soldiers and the brave go
            // after one on the hunt, and everyone else steps out of its way
            let beast = kind == Some(Kind::Predator);
            let duty = if beast { u.job == Job::Warrior && hunting } else { u.job == Job::Warrior || u.is_king() || d2 < 6.0 };
            let beaten = kind == Some(Kind::Sapient) && d2 > 3.0 && war::routed(w, u);
            u.is_adult() && healthy && !beaten && (brave && (!beast || hunting) || duty || u.attacker == Some(tid) || w.hearts.sworn(u.id, tid))
        }
        // beasts know better than to take on a monster, or to go on once
        // hurt; and the wary slip away from people unless they are cornered
        Kind::Predator => !monster && !beaten(w, u) && (!wary(u) || kind != Some(Kind::Sapient) || d2 < 4.0),
        Kind::Monster => true,
        Kind::Grazer => false,
    };
    // the moon's beasts and the enraged do not run; the frightened do not
    // fight; the skittish would rather not
    let fight = if body::feral(w, u.id) || body::has(w, u.id, State::Enraged) && u.is_adult() && def.kind != Kind::Grazer {
        true
    } else if body::has(w, u.id, State::Frightened) || nature::has(w, u.lineage, Nature::Skittish) && u.hp * 3 < u.max_hp * 2 {
        false
    } else {
        fight
    };
    if fight {
        attack(u, tid);
    } else {
        if monster || w.units.get(tid).is_some_and(|o| body::feral(w, o.id) || bestiary::lord_of(w, o.id).is_some()) {
            body::give(w, u.id, State::Frightened, 80);
        }
        flee_from(w, u, tx, ty, 40);
    }
}

/// A big hunter badly hurt a moment ago: no meal is worth its life.
fn beaten(w: &World, u: &Unit) -> bool {
    species::fierce(u.species) && u.hp * 2 < u.max_hp && w.tick.saturating_sub(u.last_hit) < 60
}

/// Lets the prey go and runs from whoever hit it or, if it was an arrow, from
/// the town around.
fn break_off(w: &mut World, u: &mut Unit) {
    let (x, y) = u.tile();
    let from = u.attacker.and_then(|a| w.units.get(a)).map(|a| (a.x, a.y)).filter(|a| u.dist2(a.0, a.1) < 100.0);
    let town = || {
        let owner = if w.grid.in_bounds(x, y) { w.grid.owner[w.grid.idx(x, y)] } else { 0 };
        w.city(owner.checked_sub(1)?).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
    };
    if let Some((ox, oy)) = from.or_else(town) {
        flee_from(w, u, ox, oy, 60);
    }
}

fn perceive(w: &World, u: &Unit) -> Option<(UnitId, f32, f32, f32)> {
    let r = u.sight();
    let mut best: Option<(UnitId, f32, f32, f32)> = None;
    w.spatial.for_each_near(u.x, u.y, r, |idx| {
        let Some(o) = w.units.get_idx(idx) else { return };
        if o.id == u.id || o.aboard() {
            return;
        }
        let d2 = u.dist2(o.x, o.y);
        if d2 > r * r || best.is_some_and(|b| b.3 <= d2) {
            return;
        }
        if threat(w, u, o, d2) {
            best = Some((o.id, o.x, o.y, d2));
        }
    });
    best
}

/// Is `o` someone `u` should fight or run from?
pub fn threat(w: &World, u: &Unit, o: &Unit, d2: f32) -> bool {
    if u.attacker == Some(o.id) && w.tick.saturating_sub(u.last_hit) < 120 {
        return true;
    }
    // a lobizón is everyone's enemy, and everything that lives its prey
    if body::feral(w, u.id) {
        return species::def(o.species).kind != Kind::Monster && !body::feral(w, o.id) && d2 < 49.0;
    }
    if body::feral(w, o.id) && d2 < 49.0 && !species::swims(u.species) {
        return true;
    }
    if w.hearts.sworn(u.id, o.id) && u.is_adult() && w.laws.get(Law::Feuds) {
        return true;
    }
    match (species::def(u.species).kind, species::def(o.species).kind) {
        (Kind::Sapient, Kind::Sapient) => match (u.kingdom, o.kingdom) {
            (Some(a), Some(b)) => w.at_war(a, b),
            _ => false,
        },
        // foxes and eagles are no danger to people, nor sharks to those ashore
        (Kind::Sapient, Kind::Predator) => d2 < 25.0 && species::fierce(o.species),
        (Kind::Grazer, Kind::Predator) => true,
        (Kind::Predator, Kind::Sapient) => d2 < 36.0 && wary(u) && o.is_adult(),
        // the forest's guardian minds only the woodcutters
        (Kind::Monster, Kind::Sapient) if u.species == species::GUARDIAN => u.flags & FLAG_AWAKE != 0 && o.job == Job::Woodcutter && d2 < 49.0,
        // hornets sting whoever comes too close to their hive, not passers-by
        (Kind::Monster, Kind::Sapient) if u.species == species::HORNET => {
            d2 < 16.0 && u.settle.is_some_and(|(hx, hy)| o.dist2(hx as f32 + 0.5, hy as f32 + 0.5) < 100.0)
        }
        // a waking golem hunts people; a dozing one only swats the nosy
        (Kind::Monster, Kind::Sapient) => !species::swims(u.species) && d2 < if u.flags & FLAG_AWAKE != 0 { 49.0 } else { 4.0 },
        (Kind::Sapient | Kind::Grazer | Kind::Predator, Kind::Monster) => !species::swims(o.species) && d2 < 36.0,
        _ => false,
    }
}

fn attack(u: &mut Unit, target: UnitId) {
    u.task = Task::Attack { target };
    u.path.clear();
}

pub(crate) fn flee_from(w: &mut World, u: &mut Unit, ox: f32, oy: f32, dur: u64) {
    let (dx, dy) = (u.x - ox, u.y - oy);
    let len = (dx * dx + dy * dy).sqrt().max(0.01);
    let tx = ((u.x + dx / len * 7.0) as i32).clamp(0, w.grid.w - 1);
    let ty = ((u.y + dy / len * 7.0) as i32).clamp(0, w.grid.h - 1);
    u.task = Task::Flee { until: w.tick + dur };
    if species::swims(u.species) {
        match nearest_water(&w.grid, tx, ty, 3) {
            Some(to) if water_line(&w.grid, (u.x, u.y), to) => {
                u.path.clear();
                u.path.push((to.0 as i16, to.1 as i16));
            }
            _ => u.path.clear(),
        }
        return;
    }
    if species::flies(u.species) {
        if navigate(w, u, tx, ty, 0) != Nav::Ok {
            u.path.clear();
        }
        return;
    }
    match nearest_walkable(&w.grid, tx, ty, 3) {
        Some((gx, gy)) => {
            if navigate(w, u, gx, gy, 400) != Nav::Ok {
                u.path.clear();
            }
        }
        None => u.path.clear(),
    }
}

// ------------------------------------------------------------ decisions

fn decide(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    if body::feral(w, u.id) {
        decide_feral(w, u);
        return;
    }
    if body::sleepy(w, u) {
        lie_down(w, u, def);
        return;
    }
    match def.kind {
        Kind::Sapient => decide_sapient(w, u),
        Kind::Grazer | Kind::Predator if species::swims(u.species) => decide_swimmer(w, u, def),
        Kind::Grazer => decide_grazer(w, u, def),
        Kind::Predator => decide_predator(w, u, def),
        Kind::Monster if species::swims(u.species) => decide_serpent(w, u),
        Kind::Monster if species::undead(u.species) => decide_undead(w, u),
        Kind::Monster if u.species == species::GUARDIAN => decide_guardian(w, u),
        Kind::Monster if u.species == species::EMBERBIRD => decide_ember(w, u),
        Kind::Monster if u.species == species::OGRE => decide_ogre(w, u),
        Kind::Monster if u.species == species::WORM => decide_worm(w, u),
        Kind::Monster if u.species == species::HIVE => u.task = Task::Wait { until: w.tick + 200 },
        Kind::Monster if u.species == species::HORNET => decide_hornet(w, u),
        Kind::Monster if u.species == species::THUNDERER => decide_thunderer(w, u),
        Kind::Monster if u.species == species::CINDER => decide_undead(w, u),
        Kind::Monster => decide_golem(w, u),
    }
}

/// Worn out: people make for their town's hall to sleep, unless they are
/// soldiers on campaign; beasts lie down where they are.
fn lie_down(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    if def.kind == Kind::Sapient
        && u.job != Job::Warrior
        && !u.is_king()
        && let Some((hx, hy)) = u.city.and_then(|c| w.city(c)).map(|c| (c.cx, c.cy))
        && u.dist2(hx as f32 + 0.5, hy as f32 + 2.5) > 36.0
    {
        let (x, y) = (hx + w.rng.range(-3, 4), hy + 2 + w.rng.range(0, 3));
        if go_to(w, u, x, y) {
            return;
        }
    }
    body::sleep(w, u);
}

/// A lobizón under the full moon falls on whatever lives near it, its own
/// people first, and roams the wild if there is nobody.
fn decide_feral(w: &mut World, u: &mut Unit) {
    let r = u.sight() * 1.3;
    let mut best: Option<(UnitId, f32)> = None;
    w.spatial.for_each_near(u.x, u.y, r, |idx| {
        let Some(o) = w.units.get_idx(idx) else { return };
        if o.id == u.id || o.aboard() || species::def(o.species).kind == Kind::Monster || body::feral(w, o.id) {
            return;
        }
        let d2 = u.dist2(o.x, o.y);
        if d2 <= r * r && best.is_none_or(|b| d2 < b.1) {
            best = Some((o.id, d2));
        }
    });
    match best {
        Some((id, _)) => attack(u, id),
        None => wander(w, u, 10),
    }
}

/// A worm goes under the ground for the nearest town, swallows what it can
/// and goes on to the next.
fn decide_worm(w: &mut World, u: &mut Unit) {
    u.flags |= FLAG_AWAKE;
    if let Some(city) = nearest_town(w, u, 90) {
        u.task = Task::Rampage { city, until: w.tick + 700 };
        return;
    }
    wander(w, u, 14);
}

/// Hornets keep near their hive and sting whoever comes close.
fn decide_hornet(w: &mut World, u: &mut Unit) {
    let Some((hx, hy)) = u.settle else {
        wander(w, u, 6);
        return;
    };
    let home = w.units.iter().any(|o| o.species == species::HIVE && o.tile() == (hx, hy));
    if !home {
        // the hive is gone: they scatter and die off
        u.settle = None;
        u.flags &= !FLAG_AWAKE;
        wander(w, u, 10);
        return;
    }
    if u.dist2(hx as f32 + 0.5, hy as f32 + 0.5) > 100.0 {
        go_to(w, u, hx, hy);
        return;
    }
    wander_near(w, u, hx, hy, 6);
}

/// A thunderer drifts under its clouds, over land and sea, towards whatever
/// town it smells.
fn decide_thunderer(w: &mut World, u: &mut Unit) {
    u.flags |= FLAG_AWAKE;
    if w.rng.chance(0.5) {
        let near = w.living_cities().map(|c| (c.cx, c.cy, (c.cx - u.tile().0).pow(2) + (c.cy - u.tile().1).pow(2))).filter(|c| c.2 < 50 * 50).min_by_key(|c| c.2);
        if let Some((cx, cy, _)) = near {
            let (x, y) = (cx + w.rng.range(-6, 7), cy + w.rng.range(-6, 7));
            if w.grid.in_bounds(x, y) && navigate(w, u, x, y, 0) == Nav::Ok {
                u.task = Task::Move { x, y, tries: 1 };
                return;
            }
        }
    }
    wander(w, u, 12);
}

/// A golem dozes among the rocks; now and then it wakes and goes to smash
/// the nearest town, then lumbers back to its lair.
fn decide_golem(w: &mut World, u: &mut Unit) {
    if u.flags & FLAG_AWAKE != 0 {
        if let Some(city) = nearest_town(w, u, 70) {
            u.task = Task::Rampage { city, until: w.tick + 900 };
            return;
        }
        u.flags &= !FLAG_AWAKE;
    } else if w.rng.chance(per_day(0.0004)) {
        u.flags |= FLAG_AWAKE;
        return;
    }
    if let Some((lx, ly)) = u.settle {
        if u.dist2(lx as f32 + 0.5, ly as f32 + 0.5) > 64.0 && navigate(w, u, lx, ly, 5000) == Nav::Ok && !u.path.is_empty() {
            u.task = Task::Move { x: lx, y: ly, tries: 0 };
            return;
        }
    }
    if w.rng.chance(0.75) {
        u.task = Task::Wait { until: w.tick + 120 + w.rng.below(240) as u64 };
    } else {
        wander(w, u, 4);
    }
}

/// The risen dead shamble towards the nearest town to fall on the living.
fn decide_undead(w: &mut World, u: &mut Unit) {
    u.flags |= FLAG_AWAKE;
    if let Some(city) = nearest_town(w, u, 60) {
        let (cx, cy) = w.city(city).map(|c| (c.cx, c.cy)).unwrap();
        if u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) > 36.0 {
            if let Some((x, y)) = nearest_walkable(&w.grid, cx, cy + 3, 3) {
                if go_to(w, u, x, y) {
                    return;
                }
            }
        }
        wander_near(w, u, cx, cy, 5);
        return;
    }
    wander(w, u, 6);
}

/// Life under the waves: fish and whales roam their sea and breed, whales
/// now and then surface to blow; sharks hunt when hungry.
fn decide_swimmer(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    if def.kind == Kind::Predator && u.hunger > u.eat_every() {
        if let Some(id) = spot_prey(w, u, def) {
            attack(u, id);
            return;
        }
        roam_sea(w, u, 14, false);
        return;
    }
    // the emptier the sea, the more of their fry live to grow
    let fry = if u.species == species::FISH { elbow_room(w, def, u.species) } else { 1.0 };
    let fertile = def.breed * u.mods.fertility * season::breeding(season::of(w)) * fry * nature::fertility(w, u.lineage, false);
    if u.is_adult() && u.hunger < u.eat_every() && w.rng.chance(per_day(fertile)) && breed(w, u, def) {
        return;
    }
    if u.species == species::WHALE && w.rng.chance(0.08) {
        w.push_event(Event::Spout { x: u.x, y: u.y });
    }
    let (r, deep) = match u.species {
        species::WHALE => (14, true),
        species::FISH => (5, false),
        _ => (9, false),
    };
    if w.rng.chance(0.35) {
        u.task = Task::Wait { until: w.tick + 20 + w.rng.below(50) as u64 };
    } else {
        roam_sea(w, u, r, deep);
    }
}

/// Is the straight line from a to the middle of tile b open water all the
/// way? It looks at every tile the line touches: a fish that cuts the corner
/// of a beach dries out on it.
fn water_line(g: &Grid, a: (f32, f32), b: (i32, i32)) -> bool {
    let (dx, dy) = (b.0 as f32 + 0.5 - a.0, b.1 as f32 + 0.5 - a.1);
    let (mut x, mut y) = (a.0.floor() as i32, a.1.floor() as i32);
    // how far along the line, from 0 to 1, the next column and row begin
    let next = |p: f32, d: f32| if d == 0.0 { f32::INFINITY } else { ((if d > 0.0 { p.floor() + 1.0 } else { p.floor() }) - p) / d };
    let (mut tx, mut ty) = (next(a.0, dx), next(a.1, dy));
    for _ in 0..=(b.0 - x).abs() + (b.1 - y).abs() {
        if !g.in_bounds(x, y) || !g.is_water_i(g.idx(x, y)) {
            return false;
        }
        if tx < ty {
            x += dx.signum() as i32;
            tx += 1.0 / dx.abs();
        } else {
            y += dy.signum() as i32;
            ty += 1.0 / dy.abs();
        }
    }
    true
}

/// Swims to a spot of open water nearby, in a straight line (no route
/// planning: the sea is wide and there are many fish).
fn roam_sea(w: &mut World, u: &mut Unit, r: i32, deep_only: bool) {
    let (x, y) = u.tile();
    let g = &w.grid;
    let here = if g.in_bounds(x, y) { g.sea[g.idx(x, y)] } else { 0 };
    for _ in 0..6 {
        let (tx, ty) = (x + w.rng.range(-r, r + 1), y + w.rng.range(-r, r + 1));
        let g = &w.grid;
        if !g.in_bounds(tx, ty) {
            continue;
        }
        let i = g.idx(tx, ty);
        if here == 0 || g.sea[i] != here || (deep_only && g.terrain_i(i) != Terrain::Deep) {
            continue;
        }
        if water_line(g, (u.x, u.y), (tx, ty)) {
            u.path.clear();
            u.path.push((tx as i16, ty as i16));
            u.task = Task::Move { x: tx, y: ty, tries: 3 };
            return;
        }
    }
    u.task = Task::Wait { until: w.tick + 30 + w.rng.below(60) as u64 };
}

/// Crabs scuttle about their beach.
fn scuttle(w: &mut World, u: &mut Unit) {
    let (x, y) = u.tile();
    for _ in 0..4 {
        let (tx, ty) = (x + w.rng.range(-4, 5), y + w.rng.range(-4, 5));
        if w.grid.walkable(tx, ty) && w.grid.terrain(tx, ty) == Terrain::Sand && go_to(w, u, tx, ty) {
            return;
        }
    }
    u.task = Task::Wait { until: w.tick + 30 + w.rng.below(60) as u64 };
}

/// Bears sleep through the winter in their dens.
fn hibernating(w: &World, u: &Unit) -> bool {
    u.species == species::BEAR && season::of(w) == Some(season::Season::Winter)
}

/// The closest living town reachable on foot, within `r` tiles.
fn nearest_town(w: &World, u: &Unit, r: i32) -> Option<u32> {
    let (x, y) = u.tile();
    let here = w.grid.region[w.grid.idx(x.clamp(0, w.grid.w - 1), y.clamp(0, w.grid.h - 1))];
    w.living_cities()
        .filter(|c| w.grid.region[w.grid.idx(c.cx, c.cy)] == here)
        .map(|c| (c.id, (c.cx - x).pow(2) + (c.cy - y).pow(2)))
        .filter(|&(_, d)| d <= r * r)
        .min_by_key(|&(_, d)| d)
        .map(|(id, _)| id)
}

/// Back to its lair, and rest there.
fn go_home(w: &mut World, u: &mut Unit, r: i32) {
    if let Some((lx, ly)) = u.settle {
        if u.dist2(lx as f32 + 0.5, ly as f32 + 0.5) > (r * r) as f32 && go_to(w, u, lx, ly) {
            return;
        }
        if w.rng.chance(0.6) {
            u.task = Task::Wait { until: w.tick + 90 + w.rng.below(180) as u64 };
        } else {
            wander_near(w, u, lx, ly, r);
        }
        return;
    }
    wander(w, u, r);
}

/// A forest guardian sleeps rooted in its wood. Awake, it goes after the
/// woodcutters of the town that wronged the forest (see
/// `disasters::forest_wrath`).
fn decide_guardian(w: &mut World, u: &mut Unit) {
    if let Some((city, until)) = u.quarry {
        if w.tick < until && w.city(city).is_some() {
            u.task = Task::Rampage { city, until };
            return;
        }
        u.quarry = None;
        u.flags &= !FLAG_AWAKE;
    }
    go_home(w, u, 3);
}

/// An ember bird flies about and sets the green below it alight.
fn decide_ember(w: &mut World, u: &mut Unit) {
    let (x, y) = u.tile();
    if w.grid.in_bounds(x, y) {
        let i = w.grid.idx(x, y);
        let g = &w.grid;
        // only the wilds catch: towns' land is too trodden
        let tinder = g.owner[i] == 0 && !g.terrain_i(i).is_water() && g.fire[i] == 0 && (g.flora[i] == Flora::Tree || g.flora[i] == Flora::Grass && g.flora_stage[i] >= 2);
        if tinder && w.rng.chance(0.5) {
            ecology::ignite(&mut w.grid, &mut w.fires, i);
        }
    }
    wander(w, u, 14);
}

/// An ogre eats any sheep or goat that strays near, and now and then goes
/// down to raid the stores of a small town.
fn decide_ogre(w: &mut World, u: &mut Unit) {
    if let Some((city, until)) = u.quarry {
        if w.tick < until && w.city(city).is_some() {
            u.task = Task::Rampage { city, until };
            return;
        }
        u.quarry = None;
    }
    let r = u.sight();
    let mut prey: Option<(UnitId, f32)> = None;
    w.spatial.for_each_near(u.x, u.y, r, |idx| {
        let Some(o) = w.units.get_idx(idx) else { return };
        if matches!(o.species, species::SHEEP | species::GOAT | species::DEER | species::CAMEL) {
            let d2 = u.dist2(o.x, o.y);
            if prey.is_none_or(|p| d2 < p.1) {
                prey = Some((o.id, d2));
            }
        }
    });
    if let Some((id, _)) = prey {
        attack(u, id);
        return;
    }
    if w.rng.chance(per_day(0.06)) {
        // only a town with stores to spare is worth the trip
        let small = nearest_town(w, u, 35).filter(|&c| w.city(c).is_some_and(|c| c.pop < 40 && c.food > c.pop as i32 * 3 + 20));
        if let Some(city) = small {
            let until = w.tick + 360;
            u.quarry = Some((city, until));
            u.task = Task::Rampage { city, until };
            return;
        }
    }
    go_home(w, u, 8);
}

/// The guardian on the march: after woodcutters, sowing saplings as it goes.
fn guardian_wrath(w: &mut World, u: &mut Unit, def: &SpeciesDef, city: u32, until: u64) {
    let Some((cx, cy)) = w.city(city).map(|c| (c.cx, c.cy)).filter(|_| w.tick < until) else {
        u.quarry = None;
        u.flags &= !FLAG_AWAKE;
        u.task = Task::Idle;
        return;
    };
    // the forest follows in its footsteps
    if (w.tick + u.id.idx as u64) % 20 == 0 {
        let (ux, uy) = u.tile();
        for _ in 0..3 {
            let (x, y) = (ux + w.rng.range(-3, 4), uy + w.rng.range(-3, 4));
            if !w.grid.in_bounds(x, y) {
                continue;
            }
            let i = w.grid.idx(x, y);
            let g = &mut w.grid;
            if g.terrain_i(i) == Terrain::Land && g.building[i] == 0 && g.surface[i] == Surface::Natural && matches!(g.flora[i], Flora::None | Flora::Grass) {
                g.flora[i] = Flora::Sapling;
                g.flora_stage[i] = 0;
                g.mark_dirty(x, y);
            }
        }
    }
    // the nearest woodcutter of that town
    let r = u.sight() * 1.5;
    let mut target: Option<(UnitId, f32, f32, f32)> = None;
    w.spatial.for_each_near(u.x, u.y, r, |idx| {
        let Some(o) = w.units.get_idx(idx) else { return };
        if o.city == Some(city) && o.job == Job::Woodcutter && !o.aboard() {
            let d2 = u.dist2(o.x, o.y);
            if target.is_none_or(|t| d2 < t.3) {
                target = Some((o.id, o.x, o.y, d2));
            }
        }
    });
    match target {
        Some((id, ox, _, d2)) if d2 <= MELEE * MELEE => {
            u.facing_left = ox < u.x;
            u.acting = true;
            if u.cooldown == 0 {
                strike(w, u, def, id);
            }
        }
        Some((_, ox, oy, _)) => {
            if u.path.is_empty() || (w.tick + u.id.idx as u64) % 12 == 0 {
                navigate(w, u, ox.floor() as i32, oy.floor() as i32, 700);
            }
            step(w, u, def);
        }
        None => {
            // roam the town's woods looking for them
            if u.path.is_empty() {
                let (x, y) = (cx + w.rng.range(-12, 13), cy + w.rng.range(-12, 13));
                if w.grid.walkable(x, y) {
                    navigate(w, u, x, y, 1500);
                }
            }
            step(w, u, def);
        }
    }
}

/// An ogre goes down to a town, grabs what it can from the stores and
/// lumbers home.
fn ogre_raid(w: &mut World, u: &mut Unit, def: &SpeciesDef, city: u32, until: u64) {
    let Some((cx, cy, name)) = w.city(city).map(|c| (c.cx, c.cy, c.name.clone())).filter(|_| w.tick < until) else {
        u.quarry = None;
        u.task = Task::Idle;
        return;
    };
    if u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) > 9.0 {
        if u.path.is_empty() {
            let door = nearest_walkable(&w.grid, cx, cy + 2, 3).unwrap_or((cx, cy + 2));
            if navigate(w, u, door.0, door.1, 5000) != Nav::Ok || u.path.is_empty() {
                u.quarry = None;
                u.task = Task::Idle;
                return;
            }
        }
        step(w, u, def);
        return;
    }
    // it grabs what it can carry from the surplus, not the town's last bread
    let taken = w.city_mut(city).map_or(0, |c| {
        let n = (c.food - c.pop as i32 * 3).clamp(0, 25);
        c.food -= n;
        n
    });
    if taken > 0 {
        w.log(crate::events::LogKind::War, format!("Un ogro asalta las despensas de {name} y se lleva {taken} de comida"), cx, cy);
    }
    u.quarry = None;
    u.task = Task::Idle;
}

/// A golem in town: it smashes buildings until it is driven off or tires.
fn rampage(w: &mut World, u: &mut Unit, def: &SpeciesDef, city: u32, until: u64) {
    match u.species {
        species::GUARDIAN => return guardian_wrath(w, u, def, city, until),
        species::OGRE => return ogre_raid(w, u, def, city, until),
        _ => {}
    }
    let target = w.city(city).map(|c| (c.cx, c.cy));
    let Some((cx, cy)) = target.filter(|_| w.tick < until) else {
        // done (or nothing left): back to the mountains
        u.flags &= !FLAG_AWAKE;
        u.task = Task::Idle;
        return;
    };
    if u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) > 20.0 {
        if u.path.is_empty() {
            match navigate(w, u, cx, cy, 6000) {
                Nav::Ok if !u.path.is_empty() => {}
                Nav::Busy => return,
                _ => {
                    u.flags &= !FLAG_AWAKE;
                    u.task = Task::Idle;
                    return;
                }
            }
        }
        step(w, u, def);
        return;
    }
    if !u.path.is_empty() {
        step(w, u, def);
        return;
    }
    u.acting = true;
    if u.cooldown > 0 {
        return;
    }
    u.cooldown = def.attack_cooldown;
    let (ux, uy) = u.tile();
    let mut hit = None;
    'look: for r in 0..=2 {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (ux + dx, uy + dy);
                if w.grid.in_bounds(x, y) && w.grid.building[w.grid.idx(x, y)] != 0 {
                    hit = Some((w.grid.building[w.grid.idx(x, y)] - 1, x, y));
                    break 'look;
                }
            }
        }
    }
    match hit {
        Some((b, x, y)) => {
            u.facing_left = x < ux;
            civ::damage_building(w, b, 35);
            w.push_event(Event::Hit { x: x as f32 + 0.5, y: y as f32 + 0.5, battle: true });
        }
        None => {
            let (x, y) = (cx + w.rng.range(-4, 5), cy + w.rng.range(-4, 5));
            if w.grid.walkable(x, y) {
                navigate(w, u, x, y, 300);
            }
        }
    }
}

/// A sea serpent roams its sea and goes for any boat it sights.
fn decide_serpent(w: &mut World, u: &mut Unit) {
    let r = u.sight();
    let prey = w
        .boats
        .iter()
        .flatten()
        .map(|b| (b.id, b.x, b.y, u.dist2(b.x, b.y)))
        .filter(|b| b.3 <= r * r)
        .min_by(|a, b| a.3.total_cmp(&b.3));
    if let Some((id, bx, by, d2)) = prey {
        if d2 <= 2.2 {
            let (kind, city) = w.boats[id as usize].as_ref().map(|b| (b.name(), b.city)).unwrap();
            let town = w.city(city).map(|c| c.name.clone()).unwrap_or_default();
            sea::sink_near(w, bx, by, 0.9);
            let article = if kind == "Nave" { "una nave" } else { "una barca de pesca" };
            w.log(crate::events::LogKind::Disaster, format!("Una sierpe marina hunde {article} de {town}"), bx as i32, by as i32);
            u.acting = true;
            u.task = Task::Wait { until: w.tick + 240 };
            return;
        }
        let (tx, ty) = (bx.floor() as i32, by.floor() as i32);
        if navigate(w, u, tx, ty, 3000) == Nav::Ok && !u.path.is_empty() {
            u.task = Task::Move { x: tx, y: ty, tries: 2 };
            return;
        }
    }
    // roam: somewhere else in its sea
    let (x, y) = u.tile();
    let sea = w.grid.sea.get(w.grid.idx(x.clamp(0, w.grid.w - 1), y.clamp(0, w.grid.h - 1))).copied().unwrap_or(0);
    for _ in 0..10 {
        let (tx, ty) = (x + w.rng.range(-12, 13), y + w.rng.range(-12, 13));
        if w.grid.in_bounds(tx, ty) && w.grid.sea[w.grid.idx(tx, ty)] == sea && sea != 0 {
            if navigate(w, u, tx, ty, 2000) == Nav::Ok && !u.path.is_empty() {
                u.task = Task::Move { x: tx, y: ty, tries: 0 };
                return;
            }
            break;
        }
    }
    u.task = Task::Wait { until: w.tick + 60 + w.rng.below(120) as u64 };
}

fn decide_sapient(w: &mut World, u: &mut Unit) {
    if u.flags & FLAG_SETTLER != 0 {
        if let Some((x, y)) = u.settle {
            u.task = Task::Settle { x, y };
            return;
        }
        u.flags &= !FLAG_SETTLER;
    }
    // (id, hall, food, whether the stores of food, wood and stone are full)
    let home = u.city.and_then(|c| w.city(c)).map(|c| {
        let full = (c.food >= crafts::food_cap_in(w, c), c.wood >= civ::wood_cap(c), c.stone >= civ::stone_cap(c) && c.ore >= civ::ore_cap(c));
        (c.id, c.cx, c.cy, c.food, full)
    });
    let Some((cid, hx, hy, food, (food_full, wood_full, stone_full))) = home else {
        u.city = None;
        nomad(w, u);
        return;
    };
    if u.carry.is_some() {
        u.task = Task::Deliver;
        return;
    }
    if let Some(e) = ruins::errand(w, u) {
        expedition(w, u, e);
        return;
    }
    let soldier = u.job == Job::Warrior || u.is_king() && war::leads(w, u);
    // newcomers and strays make for their town
    if u.dist2(hx as f32 + 0.5, hy as f32 + 0.5) > 26.0 * 26.0 && !soldier && go_to(w, u, hx, hy + 2) {
        return;
    }
    if !soldier && heart::feasting(w, cid) {
        if u.is_adult() && w.rng.chance(0.04) {
            body::give(w, u.id, State::Tipsy, 4 * TICKS_PER_DAY);
        }
        // the whole town gathers round the hall
        if u.dist2(hx as f32 + 0.5, hy as f32 + 2.5) < 20.0 && w.rng.chance(0.6) {
            u.task = Task::Wait { until: w.tick + 10 + w.rng.below(25) as u64 };
        } else {
            wander_near(w, u, hx, hy + 2, 3);
        }
        return;
    }
    if !u.is_adult() {
        wander_near(w, u, hx, hy + 2, 5);
        return;
    }
    if let Some((x, y)) = heart::hunt(w, u) {
        if go_to(w, u, x, y) {
            return;
        }
    }
    if u.illness > 0 && w.rng.chance(0.6) {
        // too ill to work: rest at home
        wander_near(w, u, hx, hy + 2, 3);
        u.task = Task::Wait { until: w.tick + 40 };
        return;
    }
    // Starving with empty stores: look after yourself first.
    if u.hunger > u.eat_every() * 2 && food == 0 && (find_forage(w, u, None) || find_hunt(w, u, 10)) {
        return;
    }
    let busy = match u.job {
        _ if soldier => {
            warrior(w, u, hx, hy);
            true
        }
        // with full stores there is nothing to fetch: idle hands stay home
        Job::Farmer => !food_full && (find_farm(w, u, cid) || find_forage(w, u, Some((hx, hy)))),
        Job::Gatherer => !food_full && (find_herd(w, u, hx, hy) || find_forage(w, u, Some((hx, hy))) || find_fish(w, u, hx, hy) || find_hunt(w, u, 12)),
        Job::Woodcutter => !wood_full && find_tree(w, u, cid, hx, hy),
        Job::Miner => dig(w, u, cid, hx, hy, stone_full),
        Job::Builder => find_build(w, u, cid) || find_road(w, u, cid) || (!wood_full && find_tree(w, u, cid, hx, hy)),
        Job::Warrior | Job::None => false,
    };
    if !busy {
        wander_near(w, u, hx, hy + 2, 6);
    }
}

/// Off to some ruins, digging there, or on the way back.
fn expedition(w: &mut World, u: &mut Unit, e: Errand) {
    let (Errand::Go(x, y) | Errand::Dig(x, y)) = e;
    let far = if matches!(e, Errand::Dig(..)) { 25.0 } else { 6.0 };
    if u.dist2(x as f32 + 0.5, y as f32 + 0.5) > far && go_to(w, u, x, y) {
        return;
    }
    if matches!(e, Errand::Dig(..)) && w.rng.chance(0.5) {
        wander_near(w, u, x, y, 3);
    } else {
        u.task = Task::Wait { until: w.tick + 15 + w.rng.below(30) as u64 };
    }
}

fn nomad(w: &mut World, u: &mut Unit) {
    if u.hunger > u.eat_every() && (find_forage(w, u, None) || find_hunt(w, u, 10)) {
        return;
    }
    if !u.is_adult() {
        wander(w, u, 4);
        return;
    }
    if let Some((cid, cx, cy)) = city_to_join(w, u) {
        if u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) < 16.0 {
            civ::join_city(w, u, cid);
            u.task = Task::Wait { until: w.tick + 5 };
            return;
        }
        if go_to(w, u, cx, cy) {
            return;
        }
    }
    let (tx, ty) = u.tile();
    // they look for the lands they like best, but not for ever
    if w.laws.get(Law::Founding) && civ::site_ok(w, tx, ty, u.species) && (civ::suits(&w.grid, tx, ty, u.species) || w.rng.chance(0.04)) {
        let kingdom = u.kingdom;
        if civ::found_city(w, u, tx, ty, kingdom).is_some() {
            u.task = Task::Wait { until: w.tick + 10 };
            return;
        }
    }
    wander(w, u, 12);
}

fn city_to_join(w: &World, u: &Unit) -> Option<(u32, i32, i32)> {
    let (tx, ty) = u.tile();
    let region = w.grid.region[w.grid.idx(tx, ty)];
    let loyal = u.kingdom.is_some_and(|k| w.kingdom(k).is_some());
    let mut best = None;
    let mut best_d = f32::MAX;
    for c in w.cities.iter().flatten() {
        if c.species != u.species {
            continue;
        }
        let same_realm = u.kingdom == Some(c.kingdom);
        if loyal && !same_realm || magic::barred(w, u, c.kingdom) {
            continue;
        }
        let d = u.dist2(c.cx as f32 + 0.5, c.cy as f32 + 0.5);
        let limit = if same_realm { 90.0 } else { 35.0 };
        if d > limit * limit || (!same_realm && c.pop >= c.housing + 2) {
            continue;
        }
        if region != 0 && w.grid.region[w.grid.idx(c.cx, c.cy)] != region {
            continue;
        }
        if d < best_d {
            best_d = d;
            best = Some((c.id, c.cx, c.cy));
        }
    }
    best
}

/// The region a creature stands on or, for one swimming, that of the shore
/// next to it.
pub(crate) fn land_of(g: &Grid, u: &Unit) -> Option<u32> {
    let (x, y) = u.tile();
    let (x, y) = if species::wades(u.species) { nearest_walkable(g, x, y, 5)? } else { (x, y) };
    g.in_bounds(x, y).then(|| g.region[g.idx(x, y)])
}

fn warrior(w: &mut World, u: &mut Unit, hx: i32, hy: i32) {
    match war::orders(w, u) {
        Some(Order::March(city)) => {
            let near = w.city(city).is_some_and(|c| u.dist2(c.cx as f32 + 0.5, c.cy as f32 + 0.5) <= 36.0);
            u.task = if near { Task::Siege { city } } else { Task::March { city } };
            return;
        }
        Some(Order::Gather(x, y)) => {
            if u.dist2(x as f32 + 0.5, y as f32 + 0.5) > 14.0 {
                if go_to(w, u, x, y) {
                    return;
                }
            } else if w.rng.chance(0.7) {
                u.task = Task::Wait { until: w.tick + 10 + w.rng.below(30) as u64 };
                return;
            } else {
                wander_near(w, u, x, y, 3);
                return;
            }
        }
        Some(Order::Guard) => {
            wander_near(w, u, hx, hy, 9);
            return;
        }
        None => {}
    }
    if let Some(kid) = u.kingdom {
        let target = w.kingdom(kid).and_then(|k| k.target);
        // Three in four warriors march; the rest guard home.
        if let (Some(target), true) = (target, u.id.idx % 4 != 0) {
            if let Some(tc) = w.city(target) {
                // only those who can get there on foot; the rest wait for the fleet
                let same_land = land_of(&w.grid, u).is_some_and(|r| r == w.grid.region[w.grid.idx(tc.cx, tc.cy)]);
                if same_land && w.at_war(kid, tc.kingdom) {
                    let near = u.dist2(tc.cx as f32 + 0.5, tc.cy as f32 + 0.5) <= 36.0;
                    u.task = if near { Task::Siege { city: target } } else { Task::March { city: target } };
                    return;
                }
            }
        }
    }
    wander_near(w, u, hx, hy, 9);
}

fn decide_grazer(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    if u.species == species::CRAB {
        let fertile = def.breed * u.mods.fertility * season::breeding(season::of(w)) * nature::fertility(w, u.lineage, false);
        if u.is_adult() && w.rng.chance(per_day(fertile)) && breed(w, u, def) {
            return;
        }
        scuttle(w, u);
        return;
    }
    if u.hunger > u.eat_every() {
        let now = w.tick as u32;
        let (ux, uy) = u.tile();
        let browses = browser(u.species);
        let found = search_ring(&w.grid, &mut w.rng, ux, uy, 6, |g, i, _, _| {
            // shrubs only out in the wild: the berry patches of towns are left alone
            (g.flora[i] == Flora::Grass || browses && g.flora[i] == Flora::Bush && g.owner[i] == 0)
                && g.flora_stage[i] >= 1
                && g.building[i] == 0
                && g.claim[i] <= now
                && g.walkable_i(i)
        });
        if let Some(t) = found {
            if start_work(w, u, Work::Graze, t, t, 0) {
                return;
            }
        }
    }
    if u.is_adult() && u.hunger < u.eat_every() && w.rng.chance(per_day(def.breed * u.mods.fertility * era::def(w.era.era).births * season::breeding(season::of(w)) * nature::fertility(w, u.lineage, false))) && breed(w, u, def) {
        return;
    }
    if w.rng.chance(0.5) {
        u.task = Task::Wait { until: w.tick + 20 + w.rng.below(60) as u64 };
    } else {
        wander(w, u, 5);
    }
}

/// The nearest prey in sight of a hungry hunter.
fn spot_prey(w: &World, u: &Unit, def: &SpeciesDef) -> Option<UnitId> {
    // only the big hunters dare with the young of the peoples
    let desperate = u.hunger > u.eat_every() * 2 && w.laws.get(Law::PredatorsHuntPeople) && def.hp >= 20;
    let wary = wary(u);
    let r = u.sight();
    let mut best: Option<(UnitId, f32)> = None;
    w.spatial.for_each_near(u.x, u.y, r, |idx| {
        let Some(o) = w.units.get_idx(idx).filter(|o| !o.aboard()) else { return };
        let kind = species::def(o.species).kind;
        let (ox, oy) = o.tile();
        let wading = species::swims(u.species)
            && kind == Kind::Sapient
            && w.laws.get(Law::PredatorsHuntPeople)
            && w.grid.in_bounds(ox, oy)
            && w.grid.is_water_i(w.grid.idx(ox, oy))
            && !w.grid.walkable(ox, oy);
        if wary && w.grid.in_bounds(ox, oy) && w.grid.owner[w.grid.idx(ox, oy)] != 0 {
            return;
        }
        let prey = species::can_hunt(u.species, o.species) || wading || (desperate && kind == Kind::Sapient && !o.is_adult() && !species::swims(u.species));
        if !prey {
            return;
        }
        let d2 = u.dist2(o.x, o.y);
        if d2 <= r * r && best.is_none_or(|b| d2 < b.1) && !(o.species == species::FISH && hidden(w, o)) {
            best = Some((o.id, d2));
        }
    });
    best.map(|b| b.0)
}

/// The big hunters keep off the lands of the peoples, herds and all, until
/// hunger drives them in.
fn wary(u: &Unit) -> bool {
    species::fierce(u.species) && u.hunger <= u.eat_every() / 2 * 3
}

/// Roams in search of game. The wary keep to the wild, and head back to it if
/// a town has grown around them.
fn prowl(w: &mut World, u: &mut Unit, r: i32) {
    if wary(u) {
        let (ux, uy) = u.tile();
        for _ in 0..8 {
            let (x, y) = (ux + w.rng.range(-r, r + 1), uy + w.rng.range(-r, r + 1));
            if !w.grid.walkable(x, y) || w.grid.owner[w.grid.idx(x, y)] != 0 {
                continue;
            }
            if go_to(w, u, x, y) {
                return;
            }
        }
    }
    wander(w, u, r);
}

/// Hunters see the glint of a shoal; a fish on its own goes unseen among the
/// rocks, so when fish are few it is the sharks who go hungry.
fn hidden(w: &World, fish: &Unit) -> bool {
    let mut shoal = 0;
    w.spatial.for_each_near(fish.x, fish.y, SHOAL, |idx| {
        shoal += w.units.get_idx(idx).is_some_and(|o| o.species == species::FISH && !o.dead && fish.dist2(o.x, o.y) <= SHOAL * SHOAL) as u32;
    });
    shoal < 2
}

/// An eagle over shallow water may snatch a fish; otherwise it heads for
/// the nearest shore. False if there is no water about.
fn fish_from_the_air(w: &mut World, u: &mut Unit) -> bool {
    let (x, y) = u.tile();
    let here = w.grid.in_bounds(x, y) && w.grid.terrain(x, y) == Terrain::Shallow;
    if here {
        if w.rng.chance(0.3) {
            u.hunger = 0;
            u.task = Task::Wait { until: w.tick + 20 };
        } else {
            u.task = Task::Wait { until: w.tick + 10 };
        }
        return true;
    }
    let shallow = search_ring(&w.grid, &mut w.rng, x, y, 14, |g, i, _, _| g.terrain_i(i) == Terrain::Shallow);
    match shallow {
        Some((sx, sy)) => go_to(w, u, sx, sy),
        None => false,
    }
}

/// With no rabbit in sight, a fox listens for field mice in the grass and
/// pounces. They are too small to count, but they keep it going.
fn pounce_on_voles(w: &mut World, u: &mut Unit) -> bool {
    let (x, y) = u.tile();
    let grass = w.grid.in_bounds(x, y) && w.grid.flora[w.grid.idx(x, y)] == Flora::Grass;
    if !grass {
        return false;
    }
    if w.rng.chance(0.2) {
        u.hunger = 0;
    }
    u.task = Task::Wait { until: w.tick + 15 };
    true
}

/// Goats and camels browse shrubs as well as grass.
fn browser(sp: SpeciesId) -> bool {
    sp == species::GOAT || sp == species::CAMEL
}

fn decide_predator(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    if hibernating(w, u) {
        u.task = Task::Wait { until: w.tick + 60 };
        return;
    }
    if u.hunger > u.eat_every() {
        if let Some(id) = spot_prey(w, u, def) {
            attack(u, id);
            return;
        }
        if species::flies(u.species) && fish_from_the_air(w, u) {
            return;
        }
        if u.species == species::FOX && pounce_on_voles(w, u) {
            return;
        }
        // Bears make do with berries; eagles soar off to other hunting
        // grounds; everyone else roams further afield.
        if u.species == species::BEAR && find_forage(w, u, None) {
            return;
        }
        prowl(w, u, if species::flies(u.species) { 30 } else { 16 });
        return;
    }
    // wolves and bears have bigger litters where few of them are left
    let litter = if species::fierce(u.species) { elbow_room(w, def, u.species) } else { 1.0 };
    let fertile = def.breed * u.mods.fertility * era::def(w.era.era).births * season::breeding(season::of(w)) * litter * nature::fertility(w, u.lineage, false);
    if u.is_adult() && u.hunger < u.eat_every() && w.rng.chance(per_day(fertile)) && breed(w, u, def) {
        return;
    }
    if w.rng.chance(0.4) {
        u.task = Task::Wait { until: w.tick + 20 + w.rng.below(60) as u64 };
    } else {
        prowl(w, u, 8);
    }
}

/// How many of a species the world has room for: for beasts it goes by dry
/// land, so islands do not teem with them; for the sea's creatures, by water.
pub(crate) fn animal_cap(w: &World, def: &SpeciesDef, sp: SpeciesId) -> u32 {
    let land = if w.grid.land > 0 { w.grid.land as f32 } else { w.grid.len() as f32 * 0.4 };
    let room = if species::swims(sp) { w.grid.len() as f32 - land } else { land };
    ((def.base_cap as f32 * room / 20_000.0) as u32).max(4)
}

/// How much more the survivors breed in a world with room to spare: from 1
/// when it is full to 1 + ROOM when it is empty.
fn elbow_room(w: &World, def: &SpeciesDef, sp: SpeciesId) -> f32 {
    let full = w.census.species[sp as usize] as f32 / animal_cap(w, def, sp) as f32;
    1.0 + ROOM * (1.0 - full).max(0.0)
}

/// Is there prey to spare around a hunter?
fn game_about(w: &World, u: &Unit) -> bool {
    let mut game = 0;
    w.spatial.for_each_near(u.x, u.y, 14.0, |idx| {
        game += w.units.get_idx(idx).is_some_and(|o| species::can_hunt(u.species, o.species) && u.dist2(o.x, o.y) <= 14.0 * 14.0) as u32;
    });
    game >= 4
}

fn breed(w: &mut World, u: &mut Unit, def: &SpeciesDef) -> bool {
    if !w.laws.get(Law::AnimalBreeding) || w.census.species[u.species as usize] >= animal_cap(w, def, u.species) {
        return false;
    }
    let mut near = 0;
    let mut mate: Option<(f32, Heritage)> = None;
    w.spatial.for_each_near(u.x, u.y, 6.0, |idx| {
        let Some(o) = w.units.get_idx(idx).filter(|o| o.species == u.species) else { return };
        near += 1;
        let d2 = u.dist2(o.x, o.y);
        if o.is_adult() && mate.as_ref().is_none_or(|m| d2 < m.0) {
            mate = Some((d2, o.heritage()));
        }
    });
    let crowd = if def.kind == Kind::Grazer { 10 } else { 4 };
    // wolves and bears raise no cubs where game runs short: a pack that eats
    // its island bare starves on it
    if near >= crowd || species::fierce(u.species) && !game_about(w, u) {
        return false;
    }
    let (x, y) = u.tile();
    let me = u.heritage();
    if w.spawn_child(u.species, x, y, &me, mate.as_ref().map(|m| &m.1)).is_none() {
        return false;
    }
    u.hunger = u.hunger.saturating_add(u.eat_every() / 2);
    w.push_event(Event::Born { x: u.x, y: u.y });
    u.task = Task::Wait { until: w.tick + 30 };
    true
}

// ------------------------------------------------------------ job search

fn start_work(w: &mut World, u: &mut Unit, work: Work, t: (i32, i32), spot: (i32, i32), target: u32) -> bool {
    match navigate(w, u, spot.0, spot.1, 2500) {
        Nav::Ok => {
            if work != Work::Build {
                let c = if work == Work::Fish { spot } else { t };
                let i = w.grid.idx(c.0, c.1);
                w.grid.claim[i] = w.tick as u32 + CLAIM_TICKS;
            }
            u.task = Task::Work { work, tx: t.0, ty: t.1, sx: spot.0, sy: spot.1, progress: 0, target };
            true
        }
        Nav::Busy => {
            u.task = Task::Wait { until: w.tick + 4 };
            true
        }
        Nav::Unreachable => false,
    }
}

#[inline]
fn within(x: i32, y: i32, hx: i32, hy: i32, r: i32) -> bool {
    (x - hx).pow(2) + (y - hy).pow(2) <= r * r
}

fn find_tree(w: &mut World, u: &mut Unit, cid: u32, hx: i32, hy: i32) -> bool {
    let (now, me) = (w.tick as u32, cid + 1);
    let (ux, uy) = u.tile();
    let found = search_ring(&w.grid, &mut w.rng, ux, uy, 16, |g, i, x, y| {
        g.flora[i] == Flora::Tree
            && g.flora_stage[i] >= 1
            && g.claim[i] <= now
            && g.fire[i] == 0
            && (g.owner[i] == 0 || g.owner[i] == me)
            && within(x, y, hx, hy, 24)
    });
    found.is_some_and(|t| start_work(w, u, Work::Chop, t, t, 0))
}

/// Lodes first, unless the masons are out of stone.
fn dig(w: &mut World, u: &mut Unit, cid: u32, hx: i32, hy: i32, stone_full: bool) -> bool {
    let bare = w.city(cid).is_some_and(|c| c.stone < 40) && w.rng.chance(0.7);
    if bare && find_rock(w, u, hx, hy) {
        return true;
    }
    if let Some(t) = geology::nearest_lode(w, u, cid) {
        if start_work(w, u, Work::Mine, t, t, 0) {
            return true;
        }
    }
    !stone_full && !bare && find_rock(w, u, hx, hy)
}

fn find_rock(w: &mut World, u: &mut Unit, hx: i32, hy: i32) -> bool {
    let now = w.tick as u32;
    let (ux, uy) = u.tile();
    let found = search_ring(&w.grid, &mut w.rng, ux, uy, 18, |g, i, x, y| {
        matches!(g.terrain_i(i), Terrain::Hills | Terrain::Mountain)
            && g.walkable_i(i)
            && g.building[i] == 0
            && g.claim[i] <= now
            && within(x, y, hx, hy, 28)
    });
    found.is_some_and(|t| start_work(w, u, Work::Mine, t, t, 0))
}

fn find_forage(w: &mut World, u: &mut Unit, home: Option<(i32, i32)>) -> bool {
    let now = w.tick as u32;
    let (ux, uy) = u.tile();
    let found = search_ring(&w.grid, &mut w.rng, ux, uy, 14, |g, i, x, y| {
        g.flora[i] == Flora::Bush
            && g.flora_stage[i] >= 1
            && g.claim[i] <= now
            && g.fire[i] == 0
            && home.is_none_or(|(hx, hy)| within(x, y, hx, hy, 22))
    });
    found.is_some_and(|t| start_work(w, u, Work::Forage, t, t, 0))
}

fn shallow_neighbor(g: &Grid, x: i32, y: i32) -> Option<(i32, i32)> {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(dx, dy)| (x + dx, y + dy))
        .find(|&(nx, ny)| g.in_bounds(nx, ny) && g.terrain(nx, ny) == Terrain::Shallow)
}

/// A beast of the town's herd that nobody has milked lately. It stands still
/// while the herder walks up to it.
fn find_herd(w: &mut World, u: &mut Unit, hx: i32, hy: i32) -> bool {
    if !species::herds(u.species) {
        return false;
    }
    let mut best: Option<(UnitId, (i32, i32), f32)> = None;
    w.spatial.for_each_near(u.x, u.y, 14.0, |idx| {
        let Some(o) = w.units.get_idx(idx).filter(|o| species::tame(o.species) && o.is_adult() && o.cooldown == 0) else { return };
        let (d2, t) = (u.dist2(o.x, o.y), o.tile());
        if best.is_none_or(|b| d2 < b.2) && within(t.0, t.1, hx, hy, crafts::HERD_REACH as i32 + 3) && matches!(o.task, Task::Idle | Task::Wait { .. } | Task::Move { .. }) {
            best = Some((o.id, t, d2));
        }
    });
    let Some((id, t, d2)) = best else { return false };
    if !start_work(w, u, Work::Milk, t, t, id.idx) {
        return false;
    }
    if !matches!(u.task, Task::Work { .. }) {
        return true;
    }
    let walk = (d2.sqrt() / 0.07) as u64;
    if let Some(o) = w.units.get_mut(id) {
        o.path.clear();
        o.task = Task::Wait { until: w.tick + walk + Work::Milk.duration() as u64 };
        o.cooldown = MILKED;
    }
    true
}

fn find_fish(w: &mut World, u: &mut Unit, hx: i32, hy: i32) -> bool {
    let now = w.tick as u32;
    let (ux, uy) = u.tile();
    if species::wades(u.species) {
        // straight into the water after them
        let found = search_ring(&w.grid, &mut w.rng, ux, uy, 14, |g, i, x, y| {
            g.terrain_i(i) == Terrain::Shallow && g.building[i] == 0 && g.claim[i] <= now && within(x, y, hx, hy, 22)
        });
        return found.is_some_and(|t| start_work(w, u, Work::Fish, t, t, 0));
    }
    let found = search_ring(&w.grid, &mut w.rng, ux, uy, 14, |g, i, x, y| {
        g.walkable_i(i) && g.claim[i] <= now && within(x, y, hx, hy, 22) && shallow_neighbor(g, x, y).is_some()
    });
    let Some(spot) = found else { return false };
    let water = shallow_neighbor(&w.grid, spot.0, spot.1).unwrap();
    start_work(w, u, Work::Fish, water, spot, 0)
}

fn find_farm(w: &mut World, u: &mut Unit, cid: u32) -> bool {
    let (now, me) = (w.tick as u32, cid + 1);
    let (ux, uy) = u.tile();
    let swims = species::wades(u.species);
    // Ripe crops first, then any field that needs tending.
    for pass in 0..2 {
        let found = search_ring(&w.grid, &mut w.rng, ux, uy, 16, |g, i, _, _| {
            g.owner[i] == me
                && g.surface[i] == Surface::Farmland
                && (swims || !g.is_water_i(i))
                && g.claim[i] <= now
                && g.fire[i] == 0
                && if pass == 0 {
                    g.flora[i] == Flora::Crop && g.flora_stage[i] >= 3
                } else {
                    matches!(g.flora[i], Flora::None | Flora::Crop)
                }
        });
        if let Some(t) = found {
            return start_work(w, u, Work::Farm, t, t, 0);
        }
    }
    false
}

fn find_build(w: &mut World, u: &mut Unit, cid: u32) -> bool {
    let Some(c) = w.city(cid) else { return false };
    let mut best: Option<(u32, (i32, i32), f32)> = None;
    for &b in &c.buildings {
        let Some(b) = w.building(b) else { continue };
        if b.done() {
            continue;
        }
        let (dx, dy) = b.door();
        let d = u.dist2(dx as f32, dy as f32);
        if best.is_none_or(|x| d < x.2) {
            best = Some((b.id, (b.x, b.y), d));
        }
    }
    let Some((bid, pos, _)) = best else { return false };
    let door = w.building(bid).map(|b| b.door()).unwrap();
    let afloat = species::wades(u.species) && w.grid.in_bounds(door.0, door.1) && w.grid.terrain(door.0, door.1) == Terrain::Shallow;
    let spot = if afloat { Some(door) } else { nearest_walkable(&w.grid, door.0, door.1, 2) };
    let Some(spot) = spot else { return false };
    start_work(w, u, Work::Build, pos, spot, bid)
}

/// The next tile of the road the town is opening.
fn find_road(w: &mut World, u: &mut Unit, cid: u32) -> bool {
    let Some((t, spot)) = roads::next_tile(w, cid) else { return false };
    start_work(w, u, Work::Pave, t, spot, cid)
}

/// A burning tile on the city's land, and an unburnt spot next to it to
/// fight it from.
fn find_fire(w: &mut World, u: &mut Unit, cid: u32, r: i32) -> bool {
    let (now, me) = (w.tick as u32, cid + 1);
    let (ux, uy) = u.tile();
    let found = search_ring(&w.grid, &mut w.rng, ux, uy, r, |g, i, _, _| g.fire[i] > 0 && g.owner[i] == me && g.claim[i] <= now);
    let Some((fx, fy)) = found else { return false };
    let g = &w.grid;
    let spot = [(0, 1), (1, 0), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)]
        .into_iter()
        .map(|(dx, dy)| (fx + dx, fy + dy))
        .filter(|&(x, y)| g.walkable(x, y) && g.fire[g.idx(x, y)] == 0)
        .min_by_key(|&(x, y)| (x - ux).pow(2) + (y - uy).pow(2));
    match spot {
        Some(s) => start_work(w, u, Work::Extinguish, (fx, fy), s, 0),
        None => false,
    }
}

fn find_hunt(w: &mut World, u: &mut Unit, r: i32) -> bool {
    let rr = (r * r) as f32;
    let mut best: Option<(UnitId, f32)> = None;
    w.spatial.for_each_near(u.x, u.y, r as f32, |idx| {
        let Some(o) = w.units.get_idx(idx) else { return };
        // hunters on foot leave the sea's creatures alone
        if species::def(o.species).kind != Kind::Grazer || species::swims(o.species) {
            return;
        }
        // and herders, their own herd, unless they are starving
        if species::herds(u.species) && species::tame(o.species) && u.hunger <= u.eat_every() * 2 {
            return;
        }
        let d2 = u.dist2(o.x, o.y);
        if d2 <= rr && best.is_none_or(|b| d2 < b.1) {
            best = Some((o.id, d2));
        }
    });
    match best {
        Some((id, _)) => {
            attack(u, id);
            true
        }
        None => false,
    }
}

// ------------------------------------------------------------ movement

/// Where those who go on foot can go.
#[inline]
fn ground(sp: SpeciesId) -> Medium {
    if species::wades(sp) { Medium::Shore } else { Medium::Land }
}

/// Plans a path to (gx, gy) into `u.path`.
pub fn navigate(w: &mut World, u: &mut Unit, gx: i32, gy: i32, max_nodes: u32) -> Nav {
    let start = u.tile();
    if start == (gx, gy) {
        u.path.clear();
        return Nav::Ok;
    }
    if species::flies(u.species) {
        // as the crow flies
        if !w.grid.in_bounds(gx, gy) {
            return Nav::Unreachable;
        }
        u.path.clear();
        u.path.push((gx as i16, gy as i16));
        return Nav::Ok;
    }
    if species::swims(u.species) {
        if w.path_budget < 150 {
            return Nav::Busy;
        }
        let World { pathfinder, grid, path_budget, .. } = w;
        let (res, used) = pathfinder.find_in(grid, Medium::Water, start, (gx, gy), max_nodes.min(*path_budget), &mut u.path);
        *path_budget = path_budget.saturating_sub(used.max(1));
        return match res {
            PathResult::Found | PathResult::Partial => Nav::Ok,
            PathResult::Unreachable => Nav::Unreachable,
        };
    }
    let medium = ground(u.species);
    if !medium.passable_xy(&w.grid, gx, gy) {
        return Nav::Unreachable;
    }
    let far = (start.0 - gx).abs().max((start.1 - gy).abs());
    // short trips go straight, unless the straight line climbs a mountain:
    // then the route is planned, so it goes round if it can
    if far <= 14 && line_path_in(&w.grid, medium, start, (gx, gy), &mut u.path) {
        let climbs = u.path.iter().any(|&(x, y)| w.grid.terrain(x as i32, y as i32) == Terrain::Mountain);
        if !climbs || matches!(u.species, species::GOAT | species::GOLEM) {
            return Nav::Ok;
        }
        u.path.clear();
    }
    if w.path_budget < 150 {
        return Nav::Busy;
    }
    let (res, used) = w.pathfinder.find_in(&w.grid, medium, start, (gx, gy), max_nodes.min(w.path_budget), &mut u.path);
    w.path_budget = w.path_budget.saturating_sub(used.max(1));
    match res {
        PathResult::Found | PathResult::Partial => Nav::Ok,
        PathResult::Unreachable => Nav::Unreachable,
    }
}

fn go_to(w: &mut World, u: &mut Unit, x: i32, y: i32) -> bool {
    match navigate(w, u, x, y, 3000) {
        Nav::Ok => {
            u.task = Task::Move { x, y, tries: 0 };
            true
        }
        Nav::Busy => {
            u.task = Task::Wait { until: w.tick + 3 };
            true
        }
        Nav::Unreachable => false,
    }
}

fn wander(w: &mut World, u: &mut Unit, r: i32) {
    let (x, y) = u.tile();
    wander_near(w, u, x, y, r);
}

fn wander_near(w: &mut World, u: &mut Unit, cx: i32, cy: i32, r: i32) {
    let flies = species::flies(u.species);
    for _ in 0..4 {
        let x = cx + w.rng.range(-r, r + 1);
        let y = cy + w.rng.range(-r, r + 1);
        if !(ground(u.species).passable_xy(&w.grid, x, y) || flies && w.grid.in_bounds(x, y)) {
            continue;
        }
        match navigate(w, u, x, y, 300) {
            Nav::Ok => {
                u.task = Task::Move { x, y, tries: 1 };
                return;
            }
            Nav::Busy => break,
            Nav::Unreachable => continue,
        }
    }
    u.task = Task::Wait { until: w.tick + 15 + w.rng.below(30) as u64 };
}

fn step(w: &World, u: &mut Unit, def: &SpeciesDef) {
    let Some(&(nx, ny)) = u.path.last() else { return };
    let (nx, ny) = (nx as i32, ny as i32);
    let swimmer = species::swims(u.species);
    let flier = species::flies(u.species);
    let open = if flier {
        w.grid.in_bounds(nx, ny)
    } else if swimmer {
        w.grid.in_bounds(nx, ny) && w.grid.is_water_i(w.grid.idx(nx, ny))
    } else {
        ground(u.species).passable_xy(&w.grid, nx, ny)
    };
    if !open {
        u.path.clear();
        return;
    }
    let (tx, ty) = (nx as f32 + 0.5, ny as f32 + 0.5);
    let (dx, dy) = (tx - u.x, ty - u.y);
    let d = (dx * dx + dy * dy).sqrt();
    let (cx, cy) = u.tile();
    let here = w.grid.idx(cx.clamp(0, w.grid.w - 1), cy.clamp(0, w.grid.h - 1));
    let terrain = w.grid.terrain_i(here);
    let mul = if flier {
        1.0
    } else if terrain == Terrain::Land {
        biome_pace(u.species, w.grid.biome[here])
    } else {
        terrain_pace(u.species, terrain, swimmer)
    };
    // a road beats any ground
    let road = if flier || swimmer { None } else { roads::pace(w.grid.surface[here]) };
    let mul = road.map_or(mul, |r| r.max(mul));
    let sick = if u.illness > 0 { 0.7 } else { 1.0 };
    let speed = def.speed * u.mods.speed * mul * sick * if u.is_adult() { 1.0 } else { 0.8 } * body::speed(w, u.id) * nature::pace(w, u.lineage);
    if d <= speed {
        u.x = tx;
        u.y = ty;
        u.path.pop();
    } else {
        u.x += dx / d * speed;
        u.y += dy / d * speed;
    }
    if dx.abs() > 0.01 {
        u.facing_left = dx < 0.0;
    }
    u.moving = true;
}

/// How fast a creature crosses the open land of a biome.
pub fn biome_pace(sp: SpeciesId, b: Biome) -> f32 {
    match (sp, b) {
        // saurians are at home in the mud
        (species::SAURIAN | species::CRAB | species::TIDEFOLK, Biome::Marsh) => 1.0,
        // long legs for the snow
        (species::NIVAL, Biome::Cold) => 1.1,
        (_, Biome::Marsh) => 0.65,
        (_, Biome::Savanna) => 1.1,
        _ => 1.0,
    }
}

/// How fast a creature goes over a kind of ground, against open land.
/// Mountains are hard going for nearly everyone; goats and golems are at
/// home on the crags, the stone-born almost so, camels on the sand.
pub fn terrain_pace(sp: SpeciesId, t: Terrain, swimmer: bool) -> f32 {
    match (sp, t) {
        (species::GOAT | species::GOLEM, Terrain::Hills) => 1.0,
        (species::GOAT | species::GOLEM, Terrain::Mountain) => 0.85,
        (species::STONEBORN | species::OGRE, Terrain::Hills) => 0.9,
        (species::STONEBORN | species::OGRE, Terrain::Mountain) => 0.6,
        (species::CAMEL | species::TIDEFOLK, Terrain::Sand) => 1.0,
        (species::TIDEFOLK, Terrain::Shallow) => 1.3,
        (_, Terrain::Hills) => 0.7,
        (_, Terrain::Mountain) => 0.35,
        (_, Terrain::Sand) => 0.85,
        (_, t) if t.is_water() => {
            if swimmer {
                1.0
            } else {
                0.5
            }
        }
        _ => 1.0,
    }
}

// ------------------------------------------------------------ execution

fn execute(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    match u.task.clone() {
        Task::Idle => {}
        Task::Wait { until } => {
            if w.tick >= until {
                u.task = Task::Idle;
            }
        }
        Task::Move { x, y, tries } => {
            if u.path.is_empty() {
                if u.tile() == (x, y) || tries >= 4 {
                    u.task = Task::Idle;
                    return;
                }
                match navigate(w, u, x, y, 1500) {
                    Nav::Ok if !u.path.is_empty() => u.task = Task::Move { x, y, tries: tries + 1 },
                    Nav::Busy => return,
                    _ => {
                        u.task = Task::Idle;
                        return;
                    }
                }
            }
            step(w, u, def);
        }
        Task::Work { work, tx, ty, sx, sy, progress, target } => {
            do_work(w, u, def, work, (tx, ty), (sx, sy), progress, target)
        }
        Task::Deliver => deliver(w, u, def),
        Task::Attack { target } => fight(w, u, def, target),
        Task::Flee { until } => {
            if w.tick >= until || u.path.is_empty() {
                u.task = Task::Idle;
            } else {
                step(w, u, def);
            }
        }
        Task::Settle { x, y } => settle(w, u, def, x, y),
        Task::March { city } => march(w, u, def, city),
        Task::Siege { city } => siege(w, u, def, city),
        Task::Embark { boat } => embark(w, u, def, boat),
        Task::Aboard { .. } => {}
        Task::Rampage { city, until } => rampage(w, u, def, city, until),
    }
}

/// Walks to the pier and boards the ship once it is alongside.
fn embark(w: &mut World, u: &mut Unit, def: &SpeciesDef, boat: u32) {
    let Some((dock, pier)) = sea::boarding_point(w, boat) else {
        u.task = Task::Idle;
        return;
    };
    if u.dist2(dock.0 as f32 + 0.5, dock.1 as f32 + 0.5) <= 2.3 {
        if !sea::board(w, boat, u) {
            u.task = Task::Idle;
        }
        return;
    }
    if u.path.is_empty() {
        match navigate(w, u, pier.0, pier.1, 3000) {
            Nav::Ok if !u.path.is_empty() => {}
            Nav::Busy => return,
            _ => {
                u.task = Task::Idle;
                return;
            }
        }
    }
    step(w, u, def);
}

#[allow(clippy::too_many_arguments)]
fn do_work(w: &mut World, u: &mut Unit, def: &SpeciesDef, work: Work, t: (i32, i32), spot: (i32, i32), progress: u16, target: u32) {
    if !u.path.is_empty() {
        step(w, u, def);
        return;
    }
    if u.tile() != spot {
        match navigate(w, u, spot.0, spot.1, 2000) {
            Nav::Ok if !u.path.is_empty() => step(w, u, def),
            Nav::Busy => {}
            _ => u.task = Task::Idle,
        }
        return;
    }
    if !work_valid(w, work, t, target) {
        u.task = Task::Idle;
        return;
    }
    u.acting = true;
    if t.0 != spot.0 {
        u.facing_left = t.0 < spot.0;
    }
    if work == Work::Build {
        // workshop tools and masonry speed up the builders too
        let tools = u.city.and_then(|c| w.city(c)).is_some_and(|c| c.workshop);
        let masons = u.kingdom.is_some_and(|k| lore::knows(w, k, Lore::Masonry));
        let pace = u.mods.work * heart::pace(w, u.id) * if tools { crafts::TOOLS } else { 1.0 } * if masons { 1.2 } else { 1.0 } * body::work(w, u.id) * nature::knack(w, u.lineage);
        let extra = if pace > 1.0 && w.rng.chance(pace - 1.0) {
            1
        } else if pace < 1.0 && w.rng.chance(1.0 - pace) {
            -1
        } else {
            0
        };
        let done_at = match w.buildings.get_mut(target as usize).and_then(|b| b.as_mut()) {
            Some(b) => {
                b.progress = (b.progress as i32 + 1 + extra).max(b.progress as i32) as _;
                b.done().then(|| b.center())
            }
            None => {
                u.task = Task::Idle;
                return;
            }
        };
        if let Some((x, y)) = done_at {
            u.task = Task::Idle;
            w.push_event(Event::BuildingDone { x: x as f32 + 0.5, y: y as f32 + 0.5 });
        }
        return;
    }
    let p = progress + 1;
    // a workshop's tools speed up the trades that use them, and so do the
    // plough in the fields and masonry on the building sites
    let tools = matches!(work, Work::Chop | Work::Mine | Work::Farm | Work::Build | Work::Pave) && u.city.and_then(|c| w.city(c)).is_some_and(|c| c.workshop);
    let knack = match (work, u.kingdom) {
        (Work::Farm, Some(k)) if lore::knows(w, k, Lore::Plough) => 1.2,
        (Work::Build | Work::Pave, Some(k)) if lore::knows(w, k, Lore::Masonry) => 1.2,
        _ => 1.0,
    };
    let speed = u.mods.work * heart::pace(w, u.id) * knack * if tools { crafts::TOOLS } else { 1.0 } * body::work(w, u.id) * nature::knack(w, u.lineage);
    let needed = if work == Work::Graze { work.duration() } else { (work.duration() as f32 / speed).round() as u16 };
    if p >= needed.max(1) {
        complete_work(w, u, def, work, t);
    } else {
        u.task = Task::Work { work, tx: t.0, ty: t.1, sx: spot.0, sy: spot.1, progress: p, target };
    }
}

fn work_valid(w: &World, work: Work, (tx, ty): (i32, i32), target: u32) -> bool {
    let g = &w.grid;
    if !g.in_bounds(tx, ty) {
        return false;
    }
    let i = g.idx(tx, ty);
    if g.fire[i] > 0 {
        return false;
    }
    match work {
        Work::Chop => g.flora[i] == Flora::Tree,
        Work::Mine => matches!(g.terrain_i(i), Terrain::Hills | Terrain::Mountain) || g.lode[i] != 0,
        Work::Forage => g.flora[i] == Flora::Bush && g.flora_stage[i] > 0,
        Work::Fish => g.terrain_i(i) == Terrain::Shallow,
        Work::Farm => g.surface[i] == Surface::Farmland && matches!(g.flora[i], Flora::None | Flora::Crop),
        Work::Graze => matches!(g.flora[i], Flora::Grass | Flora::Bush) && g.flora_stage[i] > 0,
        Work::Build => w.building(target).is_some_and(|b| !b.done()),
        Work::Extinguish => return g.fire[i] > 0,
        Work::Pave => roads::wanted(w, Some(target), i),
        Work::Milk => w.units.get_idx(target).is_some_and(|o| species::tame(o.species) && o.dist2(tx as f32 + 0.5, ty as f32 + 0.5) < 6.5),
    }
}

fn complete_work(w: &mut World, u: &mut Unit, def: &SpeciesDef, work: Work, (tx, ty): (i32, i32)) {
    let i = w.grid.idx(tx, ty);
    w.grid.claim[i] = 0;
    u.task = Task::Idle;
    match work {
        Work::Chop => {
            // the forest forgives those who replant what they fell
            let replants = def.plants_trees || u.kingdom.is_some_and(|k| lore::knows(w, k, Lore::Forestry));
            if !replants {
                if let Some(c) = u.city.and_then(|c| w.city_mut(c)) {
                    c.felled = c.felled.saturating_add(1);
                }
            }
            let amount = 2 + w.grid.flora_stage[i];
            w.grid.flora[i] = Flora::Grass;
            w.grid.flora_stage[i] = 1;
            w.grid.mark_dirty(tx, ty);
            u.carry = Some((Resource::Wood, amount));
            if replants {
                replant(w, tx, ty);
            }
        }
        Work::Mine => {
            // mountains hide veins of iron ore; hills are mostly bare stone
            let veins = if u.city.is_some_and(|c| society::city_has(w, c, Custom::Mining)) { 1.5 } else { 1.0 };
            let ore = veins
                * match w.grid.terrain_i(i) {
                    Terrain::Mountain => 0.35,
                    Terrain::Hills => 0.08,
                    _ => 0.0,
                };
            u.carry = if w.grid.lode[i] != 0 {
                geology::dig(w, i, u.city)
            } else if w.rng.chance(ore) {
                Some((Resource::Ore, 1 + w.rng.below(2) as u8))
            } else {
                Some((Resource::Stone, 2 + w.rng.below(2) as u8))
            };
        }
        Work::Forage => {
            let berries = w.grid.flora_stage[i];
            w.grid.flora_stage[i] = 0;
            w.grid.mark_dirty(tx, ty);
            give_food(u, berries + 1);
        }
        Work::Fish => {
            // a line by a shoal bites more often (and now and then empties it)
            let shoals = sea::net(w, tx as f32 + 0.5, ty as f32 + 0.5, 3.0, 0.15);
            let n = 3 + w.rng.below(2) as u8 + if shoals > 0 { 2 } else { 0 };
            give_food(u, n);
        }
        Work::Farm => {
            let farming = u.city.is_some_and(|c| society::city_has(w, c, Custom::Farming));
            let blessed = u.city.is_some_and(|c| religion::city_holds(w, c, Tenet::Harvest));
            let season = season::of(w);
            // a calendar tells when to sow: better harvests, milder winters
            let stars = u.kingdom.is_some_and(|k| lore::knows(w, k, Lore::Astronomy));
            let observatory = u.kingdom.is_some_and(|k| wonders::owns(w, k, Wonder::Observatory));
            // channels do most for the thirsty lands
            let water = match u.kingdom {
                Some(k) if lore::knows(w, k, Lore::Irrigation) => if matches!(w.grid.biome[i], Biome::Arid | Biome::Savanna) { 4 } else { 1 },
                _ => 0,
            };
            let harvest = 10 + water + if farming { 3 } else { 0 } + if blessed { 2 } else { 0 } + season::harvest_bonus(season) + stars as i32 + 2 * observatory as i32;
            // frozen fields in the cold lands' winter barely move along
            let field = if w.grid.is_water_i(i) { 1.0 } else { season::fieldwork(season, w.grid.biome[i]) };
            let field = if observatory { 1.0 } else if stars { (field + 1.0) / 2.0 } else { field };
            let thaw = w.rng.chance(field);
            let g = &mut w.grid;
            match g.flora[i] {
                Flora::Crop if g.flora_stage[i] >= 3 => {
                    g.flora_stage[i] = 0;
                    give_food(u, harvest.max(1) as u8);
                }
                Flora::Crop if thaw => g.flora_stage[i] += 1,
                Flora::Crop => {}
                _ => {
                    g.flora[i] = Flora::Crop;
                    g.flora_stage[i] = 0;
                }
            }
            g.mark_dirty(tx, ty);
        }
        Work::Graze => {
            let g = &mut w.grid;
            if g.flora_stage[i] > 1 {
                g.flora_stage[i] -= 1;
            } else {
                g.flora[i] = Flora::None;
                g.flora_stage[i] = 0;
            }
            g.mark_dirty(tx, ty);
            u.hunger = 0;
        }
        Work::Build => {}
        Work::Extinguish => {
            // a bucket line douses the tile and its neighbours
            for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (tx + dx, ty + dy);
                if w.grid.in_bounds(x, y) {
                    let j = w.grid.idx(x, y);
                    if w.grid.fire[j] > 0 {
                        w.grid.fire[j] = 0;
                        w.grid.mark_dirty(x, y);
                    }
                }
            }
        }
        Work::Pave => {
            if let Some(cid) = u.city {
                roads::lay(w, cid, i);
            }
        }
        Work::Milk => {
            let skilled = u.kingdom.is_some_and(|k| lore::knows(w, k, Lore::Husbandry));
            give_food(u, MILK + skilled as u8);
        }
    }
}

/// Eats part of a harvest when hungry and carries the rest home.
fn give_food(u: &mut Unit, mut amount: u8) {
    if u.hunger > u.eat_every() / 2 && amount > 0 {
        u.hunger = 0;
        amount -= 1;
    }
    if amount > 0 && u.city.is_some() {
        u.carry = Some((Resource::Food, amount));
    }
}

fn replant(w: &mut World, x: i32, y: i32) {
    for _ in 0..4 {
        let (px, py) = (x + w.rng.range(-2, 3), y + w.rng.range(-2, 3));
        if !w.grid.in_bounds(px, py) {
            continue;
        }
        let i = w.grid.idx(px, py);
        let g = &mut w.grid;
        if g.flora[i] == Flora::Grass && g.building[i] == 0 && g.surface[i] == Surface::Natural && g.terrain_i(i) == Terrain::Land && g.lode[i] == 0 {
            g.flora[i] = Flora::Sapling;
            g.flora_stage[i] = 0;
            g.mark_dirty(px, py);
            return;
        }
    }
}

fn deliver(w: &mut World, u: &mut Unit, def: &SpeciesDef) {
    let Some((cx, cy)) = u.city.and_then(|c| w.city(c)).map(|c| (c.cx, c.cy)) else {
        u.carry = None;
        u.task = Task::Idle;
        return;
    };
    if u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) <= 3.3 {
        if let (Some((res, n)), Some(c)) = (u.carry.take(), u.city.and_then(|c| w.city_mut(c))) {
            match res {
                Resource::Food => c.food += n as i32,
                Resource::Wood => c.wood += n as i32,
                Resource::Stone => c.stone += n as i32,
                Resource::Ore => c.ore += n as i32,
                Resource::Gold => trade::earn(c, n as i32),
                Resource::Salt => {
                    // salted food keeps, and what is left over sells
                    c.food += n as i32 * 2;
                    trade::earn(c, n as i32 / 2);
                }
                Resource::Gems => trade::earn(c, n as i32 * trade::GEM),
            }
            if res == Resource::Gems {
                // the finest is kept for someone dear
                let dear = w.hearts.mate(u.id).unwrap_or(u.id);
                heart::remember(w, dear, Cause::Jewel);
            }
        }
        u.task = Task::Idle;
        return;
    }
    if u.path.is_empty() {
        match navigate(w, u, cx, cy, 3000) {
            Nav::Ok if !u.path.is_empty() => {}
            Nav::Busy => return,
            _ => {
                u.carry = None;
                u.task = Task::Idle;
                return;
            }
        }
    }
    step(w, u, def);
}

fn fight(w: &mut World, u: &mut Unit, def: &SpeciesDef, target: UnitId) {
    let Some((ox, oy)) = w.units.get(target).map(|t| (t.x, t.y)) else {
        u.task = Task::Idle;
        return;
    };
    let d2 = u.dist2(ox, oy);
    let sight = u.sight() * 1.6;
    // people drive beasts off: once one runs, they let it go
    let driven_off = def.kind == Kind::Sapient
        && d2 > MELEE * MELEE
        && w.units.get(target).is_some_and(|t| species::fierce(t.species) && matches!(t.task, Task::Flee { .. }));
    if d2 > sight * sight || driven_off {
        u.task = Task::Idle;
        return;
    }
    if d2 > MELEE * MELEE {
        if u.path.is_empty() || (w.tick + u.id.idx as u64) % 12 == 0 {
            let (gx, gy) = (ox.floor() as i32, oy.floor() as i32);
            if navigate(w, u, gx, gy, 700) == Nav::Unreachable {
                u.task = Task::Idle;
                u.think = 30;
                return;
            }
        }
        step(w, u, def);
        return;
    }
    u.facing_left = ox < u.x;
    u.acting = true;
    if u.cooldown == 0 {
        strike(w, u, def, target);
    }
}

fn strike(w: &mut World, u: &mut Unit, def: &SpeciesDef, target: UnitId) {
    u.cooldown = def.attack_cooldown;
    let mut dmg = u.damage() + w.rng.range(-1, 3);
    if u.job == Job::Warrior {
        dmg += 2 + (u.kills.min(12) / 3) as i32;
        if u.kingdom.is_some_and(|k| lore::knows(w, k, Lore::Tactics)) {
            dmg += (dmg / 5).max(1);
        }
        dmg = (dmg as f32 * war::spur(w, u)).round() as i32;
    }
    dmg = (dmg as f32 * relics::edge(w, u.id)).round() as i32;
    dmg += smithy::damage(w, u);
    dmg = (dmg as f32 * body::strength(w, u.id) * nature::might(w, u.lineage) * bestiary::might(w, u.id)).round() as i32;
    if !u.is_adult() {
        dmg /= 2;
    }
    smithy::swung(w, u);
    wound(w, u, def, target, dmg);
}

/// `u` (out of its slot) deals a blow, by hand or by magic, with all that
/// may follow from it: friends who rush in, scores settled, meat and fame.
pub(crate) fn wound(w: &mut World, u: &mut Unit, def: &SpeciesDef, target: UnitId, dmg: i32) {
    let felt = |w: &World, t: &Unit| ((dmg.max(1) as f32) * body::frailty(w, t.id) * nature::hide(w, t.lineage)).round().max(1.0) as i32;
    let Some(dmg) = w.units.get(target).map(|t| defense::mitigate(w, t, felt(w, t))) else { return };
    let now = w.tick;
    let Some(t) = w.units.get_mut(target) else { return };
    t.hp -= dmg;
    t.last_hit = now;
    t.attacker = Some(u.id);
    t.think = 0;
    if t.hp <= 0 {
        t.dead = true;
    }
    let (tx, ty, killed, prey, side) = (t.x, t.y, t.dead, t.species, t.kingdom);
    let (max_hp, t_lineage) = (t.max_hp, t.lineage);
    let victim = if killed && w.hearts.sworn(u.id, target) { t.name.clone() } else { String::new() };
    body::struck(w, target, dmg, max_hp);
    smithy::battered(w, target);
    if nature::has(w, u.lineage, Nature::Venomous) || u.species == species::HORNET {
        body::give(w, target, State::Poisoned, 120);
    }
    blight::blow(w, u, target);
    if !killed && nature::has(w, t_lineage, Nature::Pack) && !species::is_sapient(prey) {
        pack_call(w, target, t_lineage, u.id);
    }
    let fighter = |s| species::is_sapient(s) || species::def(s).kind == species::Kind::Monster;
    w.push_event(Event::Hit { x: tx, y: ty, battle: fighter(u.species) && fighter(prey) });
    war::blow(w, u.kingdom, side, tx, ty);
    if !killed {
        if species::is_sapient(prey) {
            heart::rally(w, target, u.id);
        }
        return;
    }
    if w.hearts.sworn(u.id, target) {
        let name = if victim.is_empty() { species::def(prey).name.to_lowercase() } else { victim };
        heart::settle_scores(w, u, target, &name);
    }
    u.kills = u.kills.saturating_add(1);
    u.task = Task::Idle;
    smithy::blooded(w, u);
    bestiary::kill(w, u, target, species::def(prey).kind);
    if w.possession.who == Some(u.id) {
        w.possession.kills += 1;
        w.possession.order = Some(Command::Stay);
    }
    if u.kills >= VETERAN_KILLS && def.kind != Kind::Grazer {
        u.add_trait(Trait::Veteran);
    }
    let pd = species::def(prey);
    if pd.kind == Kind::Monster && def.kind == Kind::Sapient && !species::undead(prey) {
        // feminine nouns that start with a stressed a take "un": un ave
        let what = if pd.fem && !pd.name.starts_with("Ave") { "una" } else { "un" };
        let text = format!("{} abate a {what} {}", u.name, pd.name.to_lowercase());
        w.log(crate::events::LogKind::War, text, tx as i32, ty as i32);
        relics::trophy(w, u, prey);
    }
    match def.kind {
        Kind::Predator => u.hunger = 0,
        Kind::Sapient if pd.kind != Kind::Sapient => give_food(u, pd.food_value as u8),
        _ => {}
    }
}

/// A beast of a pack is attacked: up to two of its kin nearby come running.
fn pack_call(w: &mut World, victim: UnitId, lineage: u32, attacker: UnitId) {
    let Some((x, y)) = w.units.get(victim).map(|v| (v.x, v.y)) else { return };
    let mut help = Vec::new();
    w.spatial.for_each_near(x, y, 7.0, |idx| {
        let Some(o) = w.units.get_idx(idx) else { return };
        if o.id != victim && o.lineage == lineage && o.is_adult() && o.hp * 2 > o.max_hp && !matches!(o.task, Task::Attack { .. }) && o.dist2(x, y) <= 49.0 {
            help.push(o.id);
        }
    });
    for id in help.into_iter().take(2) {
        body::clear(w, id, State::Asleep);
        if let Some(o) = w.units.get_mut(id) {
            o.path.clear();
            o.task = Task::Attack { target: attacker };
        }
    }
}

fn settle(w: &mut World, u: &mut Unit, def: &SpeciesDef, x: i32, y: i32) {
    if u.dist2(x as f32 + 0.5, y as f32 + 0.5) > 2.5 {
        if u.path.is_empty() {
            match navigate(w, u, x, y, 4000) {
                Nav::Ok if !u.path.is_empty() => {}
                Nav::Busy => return,
                _ => {
                    give_up_settling(u);
                    return;
                }
            }
        }
        step(w, u, def);
        return;
    }
    // A fellow settler may already have founded the colony.
    let colony = w
        .cities
        .iter()
        .flatten()
        .find(|c| Some(c.kingdom) == u.kingdom && (c.cx - x).abs() <= 6 && (c.cy - y).abs() <= 6)
        .map(|c| c.id);
    if let Some(cid) = colony {
        civ::join_city(w, u, cid);
        u.task = Task::Idle;
        return;
    }
    let kingdom = u.kingdom;
    if w.laws.get(Law::Colonies) && civ::site_ok(w, x, y, u.species) && civ::found_city(w, u, x, y, kingdom).is_some() {
        u.task = Task::Idle;
        return;
    }
    if let Some((sx, sy)) = civ::find_site_near(w, x, y, 6, u.species) {
        u.settle = Some((sx, sy));
        u.task = Task::Settle { x: sx, y: sy };
        return;
    }
    give_up_settling(u);
}

fn give_up_settling(u: &mut Unit) {
    u.flags &= !FLAG_SETTLER;
    u.settle = None;
    u.task = Task::Idle;
}

fn enemy_city(w: &World, u: &Unit, city: u32) -> Option<(i32, i32, u32)> {
    let c = w.city(city)?;
    let k = u.kingdom?;
    w.at_war(k, c.kingdom).then_some((c.cx, c.cy, k))
}

fn march(w: &mut World, u: &mut Unit, def: &SpeciesDef, city: u32) {
    let Some((cx, cy, _)) = enemy_city(w, u, city) else {
        u.task = Task::Idle;
        return;
    };
    if war::holds(w, u, city) {
        u.task = Task::Idle;
        u.path.clear();
        return;
    }
    if u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) <= 36.0 {
        u.task = Task::Siege { city };
        return;
    }
    if !war::keeps_rank(w, u, cx as f32 + 0.5, cy as f32 + 0.5) {
        return;
    }
    if u.path.is_empty() {
        match navigate(w, u, cx, cy, 5000) {
            Nav::Ok if !u.path.is_empty() => {}
            Nav::Busy => return,
            _ => {
                u.task = Task::Wait { until: w.tick + 120 };
                return;
            }
        }
    }
    step(w, u, def);
}

fn siege(w: &mut World, u: &mut Unit, def: &SpeciesDef, city: u32) {
    let Some((cx, cy, k)) = enemy_city(w, u, city) else {
        u.task = Task::Idle;
        return;
    };
    if u.dist2(cx as f32 + 0.5, cy as f32 + 0.5) > 100.0 {
        u.task = Task::March { city };
        return;
    }
    if war::holds(w, u, city) {
        u.task = Task::Idle;
        u.path.clear();
        return;
    }
    let chore = war::chore(w, u, city).filter(|&(x, y)| u.dist2(x as f32 + 0.5, y as f32 + 0.5) > 5.0);
    if !u.path.is_empty() {
        step(w, u, def);
    } else if let Some((x, y)) = chore {
        navigate(w, u, x, y, 600);
    } else if w.rng.chance(0.04) {
        let (x, y) = (cx + w.rng.range(-3, 4), cy + w.rng.range(-3, 4));
        if w.grid.walkable(x, y) {
            navigate(w, u, x, y, 200);
        }
    } else {
        u.acting = true;
    }
    // the walls give way over days, not moments
    if (w.tick + u.id.idx as u64) % (3 * TICKS_PER_DAY) == 0 {
        civ::siege_pressure(w, city, k);
    }
}

#[cfg(test)]
mod hunting_tests {
    use super::*;
    use crate::terrain::H_LAND;

    fn meadow() -> World {
        let mut w = World::empty(48, 48, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.flora.fill(Flora::Grass);
        w.grid.flora_stage.fill(2);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w
    }

    /// How many rabbits a hunter takes: nothing else can change their number.
    fn hunt(hunter: SpeciesId) -> usize {
        let mut w = meadow();
        w.laws.set(Law::AnimalBreeding, false);
        w.laws.set(Law::Aging, false);
        let id = w.spawn_unit(hunter, 20, 20, 5.0).unwrap();
        w.units.get_mut(id).unwrap().hunger = 2000;
        for k in 0..8 {
            w.spawn_unit(species::RABBIT, 16 + k, 24, 2.0);
        }
        let before = w.units.iter().filter(|u| u.species == species::RABBIT).count();
        w.step_days(600);
        before - w.units.iter().filter(|u| u.species == species::RABBIT).count()
    }

    #[test]
    fn marshes_slow_and_glowing_woods_heal() {
        let walk = |sp: SpeciesId, b: Biome| {
            let mut w = meadow();
            w.grid.biome.fill(b);
            w.grid.flora.fill(Flora::None);
            let id = w.spawn_unit(sp, 6, 24, 25.0).unwrap();
            let mut u = w.units.take(id.idx as usize).unwrap();
            let from = u.x;
            assert!(matches!(navigate(&mut w, &mut u, 40, 24, 2000), Nav::Ok));
            for _ in 0..60 {
                step(&w, &mut u, species::def(sp));
            }
            u.x - from
        };
        let plain = walk(species::HUMAN, Biome::Temperate);
        assert!(walk(species::HUMAN, Biome::Marsh) < plain * 0.8);
        assert!(walk(species::SAURIAN, Biome::Marsh) > walk(species::SAURIAN, Biome::Temperate) * 0.95, "saurians wade happily");
        assert!(walk(species::HUMAN, Biome::Savanna) > plain);
        let mut w = meadow();
        let id = w.spawn_unit(species::BEAR, 20, 20, 5.0).unwrap();
        w.units.get_mut(id).unwrap().hp = 10;
        crate::powers::apply(&mut w, crate::powers::Power::Biome(Biome::Radiant), 24, 24, 40);
        w.step_days(10);
        assert!(w.units.get(id).unwrap().hp >= 25, "ten days mend it");
    }

    #[test]
    fn hunger_counts_days_not_steps() {
        let mut w = meadow();
        let id = w.spawn_unit(species::SHEEP, 20, 20, 3.0).unwrap();
        w.units.get_mut(id).unwrap().hunger = 0;
        w.step_days(10);
        let h = w.units.get(id).map_or(0, |u| u.hunger);
        assert!((5..=20).contains(&h), "ten days, {h} hunger");
    }

    #[test]
    fn small_hunters_catch_rabbits() {
        assert!(hunt(species::FOX) > 0, "the fox starves among rabbits");
        assert!(hunt(species::EAGLE) > 0, "the eagle starves among rabbits");
    }

    #[test]
    fn walkers_go_round_mountains_and_climbers_keep_their_pace() {
        use crate::terrain::H_MOUNTAIN;
        let mut w = meadow();
        // a ridge with a pass to the south
        for y in 0..11 {
            for x in 10..13 {
                let i = w.grid.idx(x, y);
                w.grid.height[i] = H_MOUNTAIN + 5;
            }
        }
        w.grid.compute_regions();
        let id = w.spawn_unit(species::HUMAN, 5, 8, 25.0).unwrap();
        let mut u = w.units.take(id.idx as usize).unwrap();
        assert_eq!(navigate(&mut w, &mut u, 16, 8, 5000), Nav::Ok);
        assert!(
            u.path.iter().all(|&(x, y)| w.grid.terrain(x as i32, y as i32) != Terrain::Mountain),
            "the walker takes the pass instead of climbing"
        );
        w.units.put_back(id.idx as usize, u);
        assert!(terrain_pace(species::HUMAN, Terrain::Mountain, false) < 0.4);
        assert!(terrain_pace(species::GOAT, Terrain::Mountain, false) > 0.8);
        assert!(terrain_pace(species::STONEBORN, Terrain::Mountain, false) > terrain_pace(species::HUMAN, Terrain::Mountain, false));
        assert!(terrain_pace(species::HUMAN, Terrain::Hills, false) < terrain_pace(species::HUMAN, Terrain::Land, false));
    }

    #[test]
    fn fish_never_cut_across_the_beach() {
        let mut w = World::empty(24, 24, 3);
        let mut rng = crate::rng::Rng::new(11);
        for i in 0..w.grid.len() {
            w.grid.height[i] = if rng.chance(0.12) { H_LAND + 20 } else { 40 };
        }
        let g = &w.grid;
        let (mut clear, mut blocked) = (0, 0);
        for _ in 0..4000 {
            let a = (rng.range_f32(0.0, 24.0), rng.range_f32(0.0, 24.0));
            let b = (rng.range(0, 24), rng.range(0, 24));
            // a thousand steps along the line say the same as the quick look
            let dry = (0..=1000).any(|k| {
                let t = k as f32 / 1000.0;
                let (x, y) = (a.0 + (b.0 as f32 + 0.5 - a.0) * t, a.1 + (b.1 as f32 + 0.5 - a.1) * t);
                !g.is_water_i(g.idx(x as i32, y as i32))
            });
            if water_line(g, a, b) {
                assert!(!dry, "from {a:?} to {b:?} there is land in the way");
                clear += 1;
            } else {
                blocked += 1;
            }
        }
        assert!(clear > 400 && blocked > 400, "{clear} clear, {blocked} blocked");
        assert!(water_line(&World::empty(24, 24, 3).grid, (2.3, 20.9), (21, 1)), "open sea all the way");
    }

    #[test]
    fn sharks_chase_shoals_and_miss_the_last_fish() {
        let mut w = World::empty(48, 48, 5);
        w.grid.compute_regions();
        let shark = w.spawn_unit(species::SHARK, 20, 20, 5.0).unwrap();
        w.spawn_unit(species::FISH, 24, 20, 2.0).unwrap();
        let look = |w: &mut World| {
            w.spatial.rebuild(&w.units);
            spot_prey(w, w.units.get(shark).unwrap(), species::def(species::SHARK))
        };
        assert_eq!(look(&mut w), None, "a fish on its own hides");
        w.spawn_unit(species::FISH, 25, 21, 2.0).unwrap();
        assert!(look(&mut w).is_some(), "a shoal gives itself away");
    }

    #[test]
    fn a_sea_fished_out_fills_again() {
        let mut w = World::empty(64, 64, 9);
        w.grid.compute_regions();
        for k in 0..6 {
            w.spawn_unit(species::FISH, 10 + 8 * k, 12 + 7 * k, 2.0).unwrap();
            w.spawn_unit(species::SHARK, 12 + 8 * k, 14 + 7 * k, 5.0).unwrap();
        }
        w.step_days(12 * crate::DAYS_PER_YEAR);
        let count = |sp| w.units.iter().filter(|u| u.species == sp).count();
        assert!(count(species::FISH) >= 25, "{} fish", count(species::FISH));
        assert!(count(species::SHARK) > 0);
    }

    /// A meadow whose eastern half belongs to a town.
    fn border() -> World {
        let mut w = meadow();
        for y in 0..48 {
            for x in 24..48 {
                let i = w.grid.idx(x, y);
                w.grid.owner[i] = 1;
            }
        }
        w
    }

    #[test]
    fn wolves_leave_the_herds_of_towns_until_hunger_drives_them() {
        let mut w = border();
        let wolf = w.spawn_unit(species::WOLF, 20, 24, 5.0).unwrap();
        let sheep = w.spawn_unit(species::SHEEP, 26, 24, 5.0).unwrap();
        let eat = w.units.get(wolf).unwrap().eat_every();
        let look = |w: &mut World, hunger: u16| {
            w.units.get_mut(wolf).unwrap().hunger = hunger;
            w.spatial.rebuild(&w.units);
            spot_prey(w, w.units.get(wolf).unwrap(), species::def(species::WOLF))
        };
        assert_eq!(look(&mut w, eat + 1), None, "the flock is in the town's land");
        assert_eq!(look(&mut w, eat * 2), Some(sheep), "a starving wolf dares");
        let stray = w.spawn_unit(species::SHEEP, 15, 24, 5.0).unwrap();
        assert_eq!(look(&mut w, eat + 1), Some(stray), "out in the wild it is fair game");
    }

    #[test]
    fn a_hurt_wolf_lets_go_and_runs() {
        let mut w = border();
        let wolf = w.spawn_unit(species::WOLF, 20, 24, 5.0).unwrap();
        let sheep = w.spawn_unit(species::SHEEP, 23, 24, 5.0).unwrap();
        let human = w.spawn_unit(species::HUMAN, 21, 24, 25.0).unwrap();
        w.tick = 1000;
        w.spatial.rebuild(&w.units);
        let mut u = w.units.take(wolf.idx as usize).unwrap();
        attack(&mut u, sheep);
        (u.attacker, u.last_hit, u.think) = (Some(human), w.tick, 0);
        update_unit(&mut w, &mut u);
        assert!(matches!(u.task, Task::Attack { .. }), "a scratch does not stop it");
        (u.hp, u.think) = (u.max_hp / 3, 0);
        update_unit(&mut w, &mut u);
        assert!(matches!(u.task, Task::Flee { .. }), "{:?}", u.task);
        assert!(u.path.first().is_some_and(|p| p.0 < 20), "away from the one who hit it");
    }

    #[test]
    fn fed_wolves_slip_away_from_people() {
        let mut w = border();
        let wolf = w.spawn_unit(species::WOLF, 15, 24, 5.0).unwrap();
        w.spawn_unit(species::HUMAN, 19, 24, 25.0).unwrap();
        w.spatial.rebuild(&w.units);
        let mut u = w.units.take(wolf.idx as usize).unwrap();
        let def = species::def(species::WOLF);
        react(&mut w, &mut u, def);
        assert!(matches!(u.task, Task::Flee { .. }), "{:?}", u.task);
        u.task = Task::Idle;
        u.hunger = u.eat_every() * 2;
        react(&mut w, &mut u, def);
        assert_eq!(u.task, Task::Idle, "a starving one stands its ground");
    }

    #[test]
    fn people_drive_wolves_off_and_let_them_go() {
        let mut w = border();
        let wolf = w.spawn_unit(species::WOLF, 15, 24, 5.0).unwrap();
        let human = w.spawn_unit(species::HUMAN, 19, 24, 25.0).unwrap();
        let mut u = w.units.take(human.idx as usize).unwrap();
        let def = species::def(species::HUMAN);
        attack(&mut u, wolf);
        fight(&mut w, &mut u, def, wolf);
        assert!(matches!(u.task, Task::Attack { .. }), "after a wolf that stays");
        w.units.get_mut(wolf).unwrap().task = Task::Flee { until: 100 };
        fight(&mut w, &mut u, def, wolf);
        assert_eq!(u.task, Task::Idle, "it runs: let it go");
    }

    #[test]
    fn wolves_raise_no_cubs_without_game() {
        let mut w = meadow();
        let id = w.spawn_unit(species::WOLF, 24, 24, 5.0).unwrap();
        w.spatial.rebuild(&w.units);
        let mut u = w.units.take(id.idx as usize).unwrap();
        let def = species::def(species::WOLF);
        assert!(!breed(&mut w, &mut u, def), "an island eaten bare");
        for k in 0..5 {
            w.spawn_unit(species::SHEEP, 20 + k, 28, 3.0);
        }
        w.spatial.rebuild(&w.units);
        assert!(breed(&mut w, &mut u, def));
    }

    #[test]
    fn the_last_of_a_kind_breed_more() {
        let mut w = meadow();
        let def = species::def(species::WOLF);
        let cap = animal_cap(&w, def, species::WOLF);
        let mut room = |n| {
            w.census.species[species::WOLF as usize] = n;
            elbow_room(&w, def, species::WOLF)
        };
        assert_eq!(room(cap), 1.0);
        assert_eq!(room(cap * 3), 1.0);
        assert!(room(1) > 2.0 && room(1) > room(cap / 2));
    }

    #[test]
    fn foxes_leave_bigger_game_alone() {
        assert!(!species::can_hunt(species::FOX, species::SHEEP));
        assert!(species::can_hunt(species::WOLF, species::DEER));
        assert!(!species::can_hunt(species::WOLF, species::CAMEL));
        assert!(species::can_hunt(species::BEAR, species::CAMEL));
    }
}
