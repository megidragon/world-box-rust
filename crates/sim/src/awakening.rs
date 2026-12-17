//! Awakening: the lineages of some beasts (wolves, bears, rabbits and foxes)
//! grow in wits as the generations go by: faster the cleverer they are,
//! where they can watch people at work and in the glowing woods. When a
//! lineage is wise enough and there are enough of them, it wakes up as a
//! people of its own, with names, a house, a tongue and, soon, a town.

use crate::events::Event;
use crate::genetics;
use crate::laws::Law;
use crate::names;
use crate::nature::{self, Nature};
use crate::society;
use crate::species::{self, SpeciesId};
use crate::terrain::Biome;
use crate::unit::{Job, Task};
use crate::world::{TICKS_PER_YEAR, World};

/// Wits, in hundredths, at which a lineage wakes.
pub const WAKING: u16 = 10_000;
/// Members a lineage needs to wake: fewer could not keep a people going.
pub const FEW: u32 = 6;
/// Wits a year, in hundredths, before anything else counts: a dull lineage
/// far from anyone would need three centuries.
const BASE: f32 = 33.0;
/// Towns this close teach the beasts around just by being there.
const WATCHING: i32 = 18;
/// The most that wake at once: a band, never a whole kind.
pub const BAND: usize = 16;

/// Once a year: lineages grow in wits, and the first ready wakes up.
pub fn yearly(w: &mut World) {
    if !w.laws.get(Law::Awakening) {
        return;
    }
    nature::fill(w);
    let mut acc = vec![(0.0f32, 0.0f32, 0u32); w.lineages.len()];
    for u in w.units.iter() {
        if species::awakens_as(u.species).is_some()
            && let Some(a) = acc.get_mut(u.lineage as usize)
        {
            *a = (a.0 + u.x, a.1 + u.y, a.2 + 1);
        }
    }
    let mut ready = Vec::new();
    for (lid, &(sx, sy, n)) in acc.iter().enumerate() {
        if n < 2 {
            continue;
        }
        let (cx, cy) = ((sx / n as f32) as i32, (sy / n as f32) as i32);
        let lid = lid as u32;
        let gain = BASE * wit(w, lid, cx, cy, n) * w.rng.range_f32(0.5, 1.5);
        let Some(e) = nature::entry_mut(w, lid) else { continue };
        e.wits = (e.wits as f32 + gain).min(WAKING as f32) as u16;
        if e.wits >= WAKING && n >= FEW {
            ready.push(lid);
        }
    }
    if let Some(&lid) = ready.first() {
        awaken(w, lid);
    }
}

/// How much faster than a dull, lonely lineage this one learns.
fn wit(w: &World, lineage: u32, cx: i32, cy: i32, n: u32) -> f32 {
    let mut f = if nature::has(w, lineage, Nature::Clever) { 2.5 } else { 1.0 };
    let watching = w.living_cities().any(|c| (c.cx - cx).abs() <= WATCHING && (c.cy - cy).abs() <= WATCHING);
    if watching {
        f *= 2.0;
    }
    if w.grid.in_bounds(cx, cy) && w.grid.biome[w.grid.idx(cx, cy)] == Biome::Radiant {
        f *= 3.0;
    }
    // the more of them, the more ideas going round
    f * (1.0 + n.min(40) as f32 / 40.0)
}

/// How far a lineage is from waking, 0..1 (None if it never will).
pub fn progress(w: &World, lineage: u32) -> Option<f32> {
    let l = w.lineages.get(lineage as usize)?;
    species::awakens_as(l.species)?;
    let wits = w.natures.entry(lineage).map_or(0, |e| e.wits);
    Some(wits as f32 / WAKING as f32)
}

/// A god's touch: the lineage of the creature at hand wakes, if it can and
/// there are enough of them, or comes closer to it.
pub fn nudge(w: &mut World, lineage: u32) -> bool {
    let Some(l) = w.lineages.get(lineage as usize) else { return false };
    if species::awakens_as(l.species).is_none() || l.extinct.is_some() {
        return false;
    }
    let alive = w.units.iter().filter(|u| u.lineage == lineage).count() as u32;
    nature::fill(w);
    if alive >= FEW.min(3) {
        return awaken(w, lineage);
    }
    if let Some(e) = nature::entry_mut(w, lineage) {
        e.wits = e.wits.saturating_add(WAKING / 3).min(WAKING);
    }
    true
}

/// The lineage wakes up as a people. False if it cannot.
pub fn awaken(w: &mut World, lineage: u32) -> bool {
    let Some(beast) = w.lineages.get(lineage as usize).map(|l| l.species) else { return false };
    let Some(people) = species::awakens_as(beast) else { return false };
    let members = band(w, lineage);
    if members.is_empty() {
        return false;
    }
    let new = genetics::awaken_branch(w, lineage, people, &members);
    if let Some(e) = nature::entry_mut(w, new) {
        e.bits = nature::with(e.bits, Nature::Clever);
        e.wits = 0;
    }
    // those left behind lost their brightest: they start learning again
    if let Some(e) = nature::entry_mut(w, lineage) {
        e.wits = 0;
    }
    let clan = society::new_clan(w, people);
    for &idx in &members {
        convert(w, idx, people, clan);
    }
    w.natures.awakened += 1;
    if let Some(u) = members.first().and_then(|&i| w.units.get_idx(i)) {
        let (x, y) = (u.x, u.y);
        w.push_event(Event::Magic { x, y, color: 0xfff0a0 });
    }
    true
}

/// The members of a lineage that wake together: up to a band of them,
/// around the one with the most kin close by.
fn band(w: &World, lineage: u32) -> Vec<u32> {
    let kin: Vec<(u32, f32, f32)> = w.units.iter().filter(|u| u.lineage == lineage && !u.dead && !u.aboard()).map(|u| (u.id.idx, u.x, u.y)).collect();
    let near = |a: &(u32, f32, f32), b: &(u32, f32, f32)| (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2);
    let Some(heart) = kin.iter().max_by_key(|a| kin.iter().filter(|b| near(a, b) < 100.0).count()).copied() else { return Vec::new() };
    let mut kin = kin;
    kin.sort_by(|a, b| near(a, &heart).total_cmp(&near(b, &heart)));
    kin.into_iter().take(BAND).map(|k| k.0).collect()
}

/// A beast becomes one of the people it woke up as: it keeps its blood,
/// its age (as a share of its life) and its ties, and gets a name and a
/// house. It is free to settle or to join a town of its own people.
fn convert(w: &mut World, idx: u32, people: SpeciesId, clan: u32) {
    let def = species::def(people);
    let years = w.rng.range(def.lifespan.0 as i32, def.lifespan.1 as i32 + 1) as u32;
    let lifespan = years * TICKS_PER_YEAR as u32 + w.rng.below(TICKS_PER_YEAR as u32);
    let name = names::person_name(&mut w.rng, people);
    let character = genetics::character(&mut w.rng, &[]);
    let Some(u) = w.units.get_idx_mut(idx) else { return };
    let lived = u.age as f32 / u.lifespan.max(1) as f32;
    let id = u.id;
    u.species = people;
    u.name = name;
    u.clan = clan;
    u.lifespan = lifespan;
    u.age = (lived.min(0.8) * lifespan as f32) as u32;
    u.max_hp = def.hp;
    u.set_traits(u.traits | character);
    u.hp = u.max_hp;
    (u.job, u.task, u.city, u.kingdom, u.carry, u.settle) = (Job::None, Task::Idle, None, None, None, None);
    (u.hunger, u.flags, u.weapon, u.armour) = (0, 0, 0, 0);
    u.path.clear();
    crate::body::reset(w, id);
}

/// A line for the chronicle of the lineage panel.
pub fn describe(w: &World, lineage: u32) -> Option<String> {
    let p = progress(w, lineage)?;
    let people = w.lineages.get(lineage as usize).and_then(|l| species::awakens_as(l.species))?;
    Some(format!("Despertar como {}: {:.0} %", species::def(people).plural.to_lowercase(), p * 100.0))
}

/// Lineages that have woken up so far.
pub fn count(w: &World) -> u32 {
    w.natures.awakened
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_LAND;

    #[test]
    fn a_pack_of_wolves_wakes_up_as_a_people() {
        let mut w = World::empty(64, 40, 3);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let mut ids = Vec::new();
        for k in 0..8 {
            ids.push(w.spawn_unit(species::WOLF, 20 + k, 20, 4.0).unwrap());
        }
        let lineage = w.units.get(ids[0]).unwrap().lineage;
        nature::fill(&mut w);
        nature::entry_mut(&mut w, lineage).unwrap().wits = WAKING - 1;
        w.laws.set(Law::Awakening, true);
        yearly(&mut w);
        let u = w.units.get(ids[3]).unwrap();
        assert_eq!(u.species, species::HOWLER);
        assert!(!u.name.is_empty() && u.clan != society::NO_CLAN);
        assert_eq!(u.hp, u.max_hp);
        let l = &w.lineages[u.lineage as usize];
        assert_eq!((l.species, l.parent), (species::HOWLER, Some(lineage)));
        assert!(w.lineages[lineage as usize].extinct.is_some());
        assert!(nature::has(&w, u.lineage, Nature::Clever) && nature::has(&w, u.lineage, Nature::Pack));
        assert!(w.chronicle.iter().any(|e| e.text.contains("despiertan")));
        assert_eq!(count(&w), 1);
        // and they get on with life as people: they found a town
        w.laws.set(Law::Disasters, false);
        w.step_days(60);
        assert!(w.living_cities().any(|c| c.species == species::HOWLER), "no town");
    }

    #[test]
    fn only_a_band_wakes_and_the_rest_stay_beasts() {
        let mut w = World::empty(96, 40, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let mut ids = Vec::new();
        for k in 0..30 {
            ids.push(w.spawn_unit(species::RABBIT, 10 + (k % 6), 10 + k / 6, 2.0).unwrap());
        }
        // a few strays far away
        for k in 0..6 {
            ids.push(w.spawn_unit(species::RABBIT, 80 + k, 30, 2.0).unwrap());
        }
        let lineage = w.units.get(ids[0]).unwrap().lineage;
        assert!(ids.iter().all(|&id| w.units.get(id).unwrap().lineage == lineage));
        assert!(awaken(&mut w, lineage));
        let woke: Vec<_> = ids.iter().filter(|&&id| w.units.get(id).unwrap().species == species::BURROWER).collect();
        assert_eq!(woke.len(), BAND);
        assert!(ids[30..].iter().all(|&id| w.units.get(id).unwrap().species == species::RABBIT), "the strays sleep on");
        assert!(w.lineages[lineage as usize].extinct.is_none());
        assert_eq!(progress(&w, lineage), Some(0.0));
    }

    #[test]
    fn sheep_never_wake() {
        let mut w = World::empty(32, 32, 3);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        let id = w.spawn_unit(species::SHEEP, 10, 10, 2.0).unwrap();
        let lineage = w.units.get(id).unwrap().lineage;
        assert!(!awaken(&mut w, lineage));
        assert!(progress(&w, lineage).is_none());
    }
}
