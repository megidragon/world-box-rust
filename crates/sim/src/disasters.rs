//! Spontaneous disasters: now and then the world strikes on its own,
//! more often and in different ways depending on the era.

use serde::{Deserialize, Serialize};

use crate::ecology;
use crate::era;
use crate::events::{Event, LogKind};
use crate::laws::Law;
use crate::powers::{self, Power};
use crate::species;
use crate::terrain::{Flora, Terrain};
use crate::unit::FLAG_AWAKE;
use crate::world::{DAYS_PER_YEAR, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Disaster {
    Storm,
    Meteors,
    Quake,
    Wildfire,
    Eruption,
    Locusts,
    Golem,
    Serpent,
    /// The dead rise where many fell.
    Undead,
    /// Birds of fire that set the land alight.
    Embers,
    /// An ogre comes down from the hills.
    Ogre,
}

/// In the order of `EraDef::weights`.
pub const ALL: [Disaster; 11] = [
    Disaster::Storm,
    Disaster::Meteors,
    Disaster::Quake,
    Disaster::Wildfire,
    Disaster::Eruption,
    Disaster::Locusts,
    Disaster::Golem,
    Disaster::Serpent,
    Disaster::Undead,
    Disaster::Embers,
    Disaster::Ogre,
];

impl Disaster {
    pub fn law(self) -> Law {
        match self {
            Disaster::Storm => Law::Storms,
            Disaster::Meteors => Law::Meteors,
            Disaster::Quake => Law::Quakes,
            Disaster::Wildfire => Law::Wildfires,
            Disaster::Eruption => Law::Eruptions,
            Disaster::Locusts => Law::Locusts,
            Disaster::Golem | Disaster::Serpent | Disaster::Undead | Disaster::Embers | Disaster::Ogre => Law::Monsters,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Disaster::Storm => "Tormenta eléctrica",
            Disaster::Meteors => "Lluvia de meteoritos",
            Disaster::Quake => "Terremoto",
            Disaster::Wildfire => "Incendio forestal",
            Disaster::Eruption => "Erupción volcánica",
            Disaster::Locusts => "Plaga de langosta",
            Disaster::Golem => "Despierta un gólem",
            Disaster::Serpent => "Aparece una sierpe marina",
            Disaster::Undead => "Los muertos se alzan",
            Disaster::Embers => "Aves de brasa surcan el cielo",
            Disaster::Ogre => "Un ogro baja de las colinas",
        }
    }
}

/// A disaster that unfolds over several ticks.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ongoing {
    pub kind: Disaster,
    pub x: i32,
    pub y: i32,
    pub radius: i32,
    pub left: u32,
    pub next: u64,
    pub every: u32,
}

/// How often the world considers a new disaster, and the base odds.
const CHECK_EVERY: u64 = 120;
const BASE_CHANCE: f32 = 0.05;
/// Young worlds get some years of peace before nature turns on them.
const GRACE_YEARS: u64 = 10;

/// Every step: the storms, swarms and eruptions under way.
pub fn update(w: &mut World) {
    run_ongoing(w);
}

/// Every day: the forest's patience, and now and then a new disaster.
pub fn update_day(w: &mut World) {
    if w.day_of_year() == 330 {
        forest_wrath(w);
    }
    let day = w.day();
    if day % CHECK_EVERY != 0 || day < GRACE_YEARS * DAYS_PER_YEAR || !w.laws.get(Law::Disasters) {
        return;
    }
    let def = era::def(w.era.era);
    if !w.rng.chance(BASE_CHANCE * def.disasters) {
        return;
    }
    let allowed = |w: &World, i: usize| if w.laws.get(ALL[i].law()) { def.weights[i] } else { 0.0 };
    let total: f32 = (0..ALL.len()).map(|i| allowed(w, i)).sum();
    if total <= 0.0 {
        return;
    }
    let mut r = w.rng.f32() * total;
    for i in 0..ALL.len() {
        let weight = allowed(w, i);
        if weight <= 0.0 {
            continue;
        }
        r -= weight;
        if r <= 0.0 {
            start(w, ALL[i]);
            return;
        }
    }
}

/// Unleashes a disaster somewhere suitable. Returns false when the world
/// offers no place for it (no forests, no mountains...).
pub fn start(w: &mut World, kind: Disaster) -> bool {
    let tick = w.tick;
    match kind {
        Disaster::Storm => {
            let Some((x, y)) = target(w, |_, _| true) else { return false };
            let left = w.rng.range(4, 9) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 10, left, next: tick, every: 12 });
            announce(w, kind, x, y);
        }
        Disaster::Meteors => {
            let Some((x, y)) = target(w, |_, _| true) else { return false };
            let left = w.rng.range(1, 4) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 14, left, next: tick, every: 30 });
            announce(w, kind, x, y);
        }
        Disaster::Quake => {
            let Some((x, y)) = target(w, |_, _| true) else { return false };
            let r = w.rng.range(6, 11);
            announce(w, kind, x, y);
            powers::apply(w, Power::Earthquake, x, y, r);
        }
        Disaster::Wildfire => {
            let Some((x, y)) = target(w, |w, i| w.grid.flora[i] == Flora::Tree && w.grid.fire[i] == 0) else { return false };
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
                if w.grid.in_bounds(x + dx, y + dy) {
                    let i = w.grid.idx(x + dx, y + dy);
                    ecology::ignite(&mut w.grid, &mut w.fires, i);
                }
            }
            announce(w, kind, x, y);
        }
        Disaster::Locusts => {
            // swarms come down where the fields are
            let fields = |w: &World, i: usize| w.grid.flora[i] == Flora::Crop || (w.grid.flora[i] == Flora::Grass && w.grid.flora_stage[i] >= 2);
            let Some((x, y)) = target(w, fields) else { return false };
            let left = w.rng.range(20, 34) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 3, left, next: tick, every: 10 });
            announce(w, kind, x, y);
        }
        Disaster::Golem => {
            let crag = |w: &World, i: usize| w.grid.terrain_i(i) == Terrain::Mountain && w.grid.walkable_i(i);
            let Some((x, y)) = target(w, crag) else { return false };
            let Some(id) = w.spawn_unit(species::GOLEM, x, y, 0.0) else { return false };
            if let Some(u) = w.units.get_mut(id) {
                u.flags |= FLAG_AWAKE;
            }
            announce(w, kind, x, y);
        }
        Disaster::Serpent => {
            let Some((x, y)) = open_sea(w) else { return false };
            if w.spawn_unit(species::SERPENT, x, y, 0.0).is_none() {
                return false;
            }
            announce(w, kind, x, y);
        }
        Disaster::Undead => {
            let Some((x, y, n)) = battlefield(w) else { return false };
            let mut risen = 0;
            for _ in 0..n * 3 {
                if risen >= n {
                    break;
                }
                let (dx, dy) = (w.rng.range(-3, 4), w.rng.range(-3, 4));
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
            if risen == 0 {
                return false;
            }
            announce(w, kind, x, y);
        }
        Disaster::Embers => {
            let Some((x, y)) = target(w, |w, i| w.grid.flora[i] == Flora::Tree && w.grid.fire[i] == 0) else { return false };
            let flock = w.rng.range(1, 4);
            let mut born = 0;
            for _ in 0..flock {
                let (dx, dy) = (w.rng.range(-2, 3), w.rng.range(-2, 3));
                if w.spawn_unit(species::EMBERBIRD, x + dx, y + dy, 0.0).is_some() {
                    born += 1;
                }
            }
            if born == 0 {
                return false;
            }
            announce(w, kind, x, y);
        }
        Disaster::Ogre => {
            let hills = |w: &World, i: usize| w.grid.terrain_i(i) == Terrain::Hills && w.grid.walkable_i(i);
            let Some((x, y)) = target(w, hills) else { return false };
            if w.spawn_unit(species::OGRE, x, y, 0.0).is_none() {
                return false;
            }
            announce(w, kind, x, y);
        }
        Disaster::Eruption => {
            let vent = |w: &World, i: usize| {
                matches!(w.grid.terrain_i(i), Terrain::Mountain | Terrain::Peak) && {
                    let (x, y) = w.grid.xy(i);
                    w.grid.count_around(x, y, 1, |j| w.grid.walkable_i(j)) > 0
                }
            };
            let Some((x, y)) = target(w, vent) else { return false };
            let left = w.rng.range(5, 10) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 2, left, next: tick, every: 14 });
            announce(w, kind, x, y);
        }
    }
    true
}

fn run_ongoing(w: &mut World) {
    let mut k = 0;
    while k < w.ongoing.len() {
        let o = w.ongoing[k].clone();
        if w.tick < o.next {
            k += 1;
            continue;
        }
        let x = (o.x + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.w - 1);
        let y = (o.y + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.h - 1);
        match o.kind {
            Disaster::Storm => {
                powers::strike(w, x, y, 1.5, 25);
                let i = w.grid.idx(x, y);
                ecology::ignite(&mut w.grid, &mut w.fires, i);
                w.remove_dead();
                // thunderstorms bring real rain, which keeps their fires in check
                if w.rng.chance(0.45) {
                    let rx = (o.x + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.w - 1);
                    let ry = (o.y + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.h - 1);
                    powers::apply(w, Power::Rain, rx, ry, 5);
                }
            }
            Disaster::Meteors => {
                let r = w.rng.range(2, 5);
                powers::apply(w, Power::Meteor, x, y, r);
            }
            Disaster::Eruption => erupt(w, o.x, o.y),
            Disaster::Locusts => {
                let (nx, ny) = swarm(w, o.x, o.y, o.radius);
                (w.ongoing[k].x, w.ongoing[k].y) = (nx, ny);
            }
            Disaster::Quake | Disaster::Wildfire | Disaster::Golem | Disaster::Serpent | Disaster::Undead | Disaster::Embers | Disaster::Ogre => {}
        }
        let o = &mut w.ongoing[k];
        o.left = o.left.saturating_sub(1);
        o.next = w.tick + o.every as u64;
        if o.left == 0 {
            w.ongoing.swap_remove(k);
        } else {
            k += 1;
        }
    }
}

/// One pulse of a locust swarm: it strips the plants under it and drifts
/// on, drawn to the nearest crops. Returns where it is now.
fn swarm(w: &mut World, x: i32, y: i32, r: i32) -> (i32, i32) {
    for yy in y - r..=y + r {
        for xx in x - r..=x + r {
            if !w.grid.in_bounds(xx, yy) || (xx - x).pow(2) + (yy - y).pow(2) > r * r {
                continue;
            }
            let i = w.grid.idx(xx, yy);
            let g = &mut w.grid;
            match g.flora[i] {
                Flora::Crop => {
                    g.flora[i] = Flora::None;
                    g.flora_stage[i] = 0;
                }
                Flora::Grass | Flora::Bush => g.flora_stage[i] = 0,
                _ => continue,
            }
            g.mark_dirty(xx, yy);
        }
    }
    w.push_event(Event::Swarm { x: x as f32 + 0.5, y: y as f32 + 0.5 });
    // drift: towards fields in sight, or with the wind
    let mut best: Option<((i32, i32), i32)> = None;
    for _ in 0..12 {
        let (dx, dy) = (w.rng.range(-8, 9), w.rng.range(-8, 9));
        let (tx, ty) = (x + dx, y + dy);
        if w.grid.in_bounds(tx, ty) && w.grid.flora[w.grid.idx(tx, ty)] == Flora::Crop {
            let d = dx * dx + dy * dy;
            if best.is_none_or(|b| d < b.1) {
                best = Some(((tx, ty), d));
            }
        }
    }
    let (tx, ty) = best.map_or((x + w.rng.range(-3, 4), y + w.rng.range(-3, 4)), |b| b.0);
    let step = |a: i32, b: i32| a + (b - a).clamp(-2, 2);
    ((step(x, tx)).clamp(0, w.grid.w - 1), (step(y, ty)).clamp(0, w.grid.h - 1))
}

/// One pulse of a volcano: lava wells up on the slopes next to the vent.
fn erupt(w: &mut World, vx: i32, vy: i32) {
    for _ in 0..w.rng.range(1, 3) {
        let (x, y) = (vx + w.rng.range(-2, 3), vy + w.rng.range(-2, 3));
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if w.grid.walkable_i(i) {
            ecology::set_lava(w, i, 0);
        }
    }
    w.push_event(Event::Eruption { x: vx as f32 + 0.5, y: vy as f32 + 0.5 });
}

/// Deep water of a large sea, preferably off a port where boats sail.
fn open_sea(w: &mut World) -> Option<(i32, i32)> {
    let docks: Vec<(i32, i32)> = w.boats.iter().flatten().map(|b| b.tile()).collect();
    for attempt in 0..400 {
        let (x, y) = if attempt % 3 == 0 && !docks.is_empty() {
            let (bx, by) = docks[w.rng.below(docks.len() as u32) as usize];
            (bx + w.rng.range(-12, 13), by + w.rng.range(-12, 13))
        } else {
            (w.rng.range(0, w.grid.w), w.rng.range(0, w.grid.h))
        };
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if w.grid.terrain_i(i) == Terrain::Deep && w.grid.sea_size_at(i) >= 1500 {
            return Some((x, y));
        }
    }
    None
}

/// A random spot matching `ok`. One time in four it lands on the outskirts
/// of a settlement, so that disasters are seen and felt without razing
/// young villages outright.
fn target(w: &mut World, ok: impl Fn(&World, usize) -> bool) -> Option<(i32, i32)> {
    let centres: Vec<(i32, i32)> = w.living_cities().map(|c| (c.cx, c.cy)).collect();
    for attempt in 0..600 {
        let (x, y) = if attempt % 4 == 0 && !centres.is_empty() {
            let (cx, cy) = centres[w.rng.below(centres.len() as u32) as usize];
            let ang = w.rng.f32() * std::f32::consts::TAU;
            let dist = w.rng.range_f32(10.0, 20.0);
            (cx + (ang.cos() * dist) as i32, cy + (ang.sin() * dist) as i32)
        } else {
            (w.rng.range(0, w.grid.w), w.rng.range(0, w.grid.h))
        };
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if !w.grid.terrain_i(i).is_water() && ok(w, i) {
            return Some((x, y));
        }
    }
    None
}

/// Trees a town may fell in a year before the forest takes notice.
const FELLING: u16 = 9;

/// A town that fells too much of a great forest in a year may wake its
/// guardian, which comes after the woodcutters. At most one a year, and
/// never while another is abroad.
pub fn forest_wrath(w: &mut World) {
    let felling: Vec<(u32, u16, i32, i32, String)> = w.living_cities().map(|c| (c.id, c.felled, c.cx, c.cy, c.name.clone())).collect();
    for c in w.cities.iter_mut().flatten() {
        c.felled = 0;
    }
    if !w.laws.get(Law::Monsters) || w.units.iter().any(|u| u.species == species::GUARDIAN && u.flags & FLAG_AWAKE != 0) {
        return;
    }
    let Some((cid, _, cx, cy, name)) = felling.into_iter().filter(|f| f.1 >= FELLING).max_by_key(|f| f.1) else { return };
    let g = &w.grid;
    let woods = g.count_around(cx, cy, 15, |j| g.flora[j] == Flora::Tree);
    if woods < 120 || !w.rng.chance(0.12) {
        return;
    }
    // a sleeping guardian nearby wakes; otherwise one rises from the trees
    let sleeper = w.units.iter().filter(|u| u.species == species::GUARDIAN).map(|u| (u.id, u.dist2(cx as f32, cy as f32))).filter(|&(_, d)| d < 1600.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id);
    let id = match sleeper {
        Some(id) => Some(id),
        None => {
            let mut spot = None;
            for _ in 0..80 {
                let (x, y) = (cx + w.rng.range(-18, 19), cy + w.rng.range(-18, 19));
                if (x - cx).pow(2) + (y - cy).pow(2) >= 64 && w.grid.in_bounds(x, y) && w.grid.flora[w.grid.idx(x, y)] == Flora::Tree && w.grid.walkable(x, y) {
                    spot = Some((x, y));
                    break;
                }
            }
            spot.and_then(|(x, y)| w.spawn_unit(species::GUARDIAN, x, y, 0.0))
        }
    };
    let Some(id) = id else { return };
    // as long a rampage as ever: some three hundred and sixty steps
    let until = w.tick + 360;
    let Some(u) = w.units.get_mut(id) else { return };
    u.flags |= FLAG_AWAKE;
    u.quarry = Some((cid, until));
    u.task = crate::unit::Task::Rampage { city: cid, until };
    let (x, y) = u.tile();
    w.log(LogKind::Disaster, format!("Despierta un guardián del bosque cerca de {name}: la tala ha ido demasiado lejos"), x, y);
}

/// Where most people fell in the last fifteen years, and how many dead
/// should rise there; None if nowhere saw enough death.
fn battlefield(w: &mut World) -> Option<(i32, i32, usize)> {
    let now = w.year() as u32;
    let recent: Vec<(i32, i32)> = w.graves.iter().filter(|g| now.saturating_sub(g.2) <= 15).map(|g| (g.0 as i32, g.1 as i32)).collect();
    if recent.len() < 6 {
        return None;
    }
    let mut best: Option<(i32, i32, usize)> = None;
    for _ in 0..40 {
        let (x, y) = recent[w.rng.below(recent.len() as u32) as usize];
        let around = recent.iter().filter(|g| (g.0 - x).pow(2) + (g.1 - y).pow(2) <= 36).count();
        if best.is_none_or(|b| around > b.2) {
            best = Some((x, y, around));
        }
    }
    best.filter(|b| b.2 >= 5).map(|(x, y, n)| (x, y, (n / 2).clamp(4, 12)))
}

fn announce(w: &mut World, kind: Disaster, x: i32, y: i32) {
    let near = w
        .living_cities()
        .map(|c| ((c.cx - x).pow(2) + (c.cy - y).pow(2), c.name.clone()))
        .filter(|(d, _)| *d <= 30 * 30)
        .min_by_key(|(d, _)| *d)
        .map(|(_, n)| n);
    let place = match near {
        Some(city) => format!("cerca de {city}"),
        None if kind == Disaster::Serpent => "en alta mar".to_string(),
        None => "en tierras salvajes".to_string(),
    };
    w.log(LogKind::Disaster, format!("{} {place}", kind.name()), x, y);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    /// A human town in the middle of a forest.
    fn woodland_town() -> (World, u32) {
        use crate::civ;
        use crate::terrain::H_LAND;
        let mut w = World::empty(80, 64, 4);
        w.grid.height.fill(H_LAND + 20);
        w.grid.flora.fill(Flora::Tree);
        w.grid.compute_regions();
        w.regions_dirty = false;
        for y in 26..38 {
            for x in 34..46 {
                let i = w.grid.idx(x, y);
                w.grid.flora[i] = Flora::Grass;
            }
        }
        let id = w.spawn_unit(species::HUMAN, 40, 32, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 40, 32, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        (w, cid)
    }

    #[test]
    fn heavy_felling_wakes_the_forest_guardian() {
        use crate::unit::Job;
        let (mut w, cid) = woodland_town();
        w.city_mut(cid).unwrap().felled = 10;
        forest_wrath(&mut w);
        assert!(!w.units.iter().any(|u| u.species == species::GUARDIAN), "a little felling is forgiven");
        let mut woke = false;
        for _ in 0..30 {
            w.city_mut(cid).unwrap().felled = 80;
            forest_wrath(&mut w);
            if w.units.iter().any(|u| u.species == species::GUARDIAN) {
                woke = true;
                break;
            }
        }
        assert!(woke, "the guardian rises");
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Despierta un guardián del bosque")));
        assert_eq!(w.city(cid).unwrap().felled, 0, "the count starts afresh each year");
        // it goes after the town's woodcutters and plants trees as it goes
        let cutter = w.spawn_unit(species::HUMAN, 41, 33, 25.0).unwrap();
        {
            let u = w.units.get_mut(cutter).unwrap();
            (u.city, u.job) = (Some(cid), Job::Woodcutter);
        }
        let saplings = |w: &World| (0..w.grid.len()).filter(|&i| w.grid.flora[i] == Flora::Sapling).count();
        let before = saplings(&w);
        let mut chased = false;
        for _ in 0..1500 {
            w.step();
            if w.units.get(cutter).is_none() {
                break;
            }
            chased |= w.units.iter().any(|u| u.species == species::GUARDIAN && u.task == crate::unit::Task::Attack { target: cutter });
        }
        // a woodcutter on the run may outpace it, but it goes after him
        assert!(chased || w.units.get(cutter).is_none_or(|u| u.hp < 25), "the woodcutter was found");
        assert!(saplings(&w) > before, "saplings in its wake");
    }

    #[test]
    fn ogres_raid_small_towns_and_ember_birds_kindle_fires() {
        let (mut w, cid) = woodland_town();
        w.city_mut(cid).unwrap().food = 100;
        let ogre = w.spawn_unit(species::OGRE, 52, 32, 0.0).unwrap();
        let until = w.tick + 360;
        {
            let u = w.units.get_mut(ogre).unwrap();
            u.quarry = Some((cid, until));
            u.task = crate::unit::Task::Rampage { city: cid, until };
        }
        let raided = |w: &World| w.chronicle.iter().any(|e| e.text.starts_with("Un ogro asalta las despensas"));
        for _ in 0..1500 {
            w.step();
            if raided(&w) {
                break;
            }
        }
        assert!(raided(&w), "the ogre raided the stores");
        assert!(w.units.get(ogre).is_some_and(|u| u.quarry.is_none()), "and went home");
        let (mut w, _) = woodland_town();
        w.spawn_unit(species::EMBERBIRD, 10, 10, 0.0).unwrap();
        for _ in 0..600 {
            w.step();
            if !w.fires.is_empty() {
                break;
            }
        }
        assert!(!w.fires.is_empty(), "the forest caught fire");
    }

    #[test]
    fn the_dead_rise_where_many_fell_and_crumble_in_time() {
        use crate::terrain::H_LAND;
        let mut w = World::empty(48, 48, 2);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        assert!(!start(&mut w, Disaster::Undead), "no graves, no dead");
        for k in 0..12 {
            w.graves.push_back((20 + (k % 4) as i16, 20 + (k / 4) as i16, 0));
        }
        assert!(start(&mut w, Disaster::Undead));
        let risen: Vec<_> = w.units.iter().filter(|u| u.species == species::SKELETON).map(|u| u.id).collect();
        assert!(risen.len() >= 4, "{} risen", risen.len());
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Los muertos se alzan")));
        // the dead do not last, even in a world without old age
        w.laws.set(Law::Aging, false);
        for &id in &risen {
            let u = w.units.get_mut(id).unwrap();
            u.age = u.lifespan;
        }
        w.step();
        assert_eq!(w.units.iter().filter(|u| u.species == species::SKELETON).count(), 0);
    }

    #[test]
    fn every_disaster_runs_its_course() {
        let mut w = World::new(&GenParams { width: 128, height: 96, seed: 21, ..Default::default() });
        for _ in 0..200 {
            w.step();
        }
        for kind in ALL {
            // some maps lack forests or mountains; the common ones must always work
            let started = start(&mut w, kind);
            if matches!(kind, Disaster::Storm | Disaster::Meteors | Disaster::Quake) {
                assert!(started, "{kind:?} found no place");
            }
        }
        assert!(w.chronicle.iter().filter(|e| e.kind == LogKind::Disaster).count() >= 3);
        for _ in 0..400 {
            w.step();
        }
        assert!(w.ongoing.is_empty(), "ongoing disasters must end");
    }

    #[test]
    fn a_woken_golem_wrecks_the_nearest_town() {
        use crate::civ;
        use crate::terrain::H_LAND;
        let mut w = World::empty(64, 48, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let id = w.spawn_unit(species::HUMAN, 20, 24, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 20, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        // the founder steps aside: this is about buildings
        w.units.get_mut(id).unwrap().dead = true;
        w.remove_dead();
        let hall = w.city(cid).unwrap().hall;
        let golem = w.spawn_unit(species::GOLEM, 44, 24, 0.0).unwrap();
        w.units.get_mut(golem).unwrap().flags |= FLAG_AWAKE;
        let hp = w.building(hall).unwrap().hp;
        for _ in 0..1200 {
            w.step();
        }
        assert!(w.building(hall).is_none_or(|b| b.hp < hp), "the hall took a beating");
    }

    #[test]
    fn laws_silence_disasters() {
        let mut w = World::new(&GenParams { width: 96, height: 64, seed: 2, civilizations: false, ..Default::default() });
        w.laws.set(Law::Disasters, false);
        for _ in 0..(CHECK_EVERY * 40) {
            w.step();
        }
        assert!(!w.chronicle.iter().any(|e| e.kind == LogKind::Disaster));
    }
}
