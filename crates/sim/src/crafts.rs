//! Granaries and workshops. A granary keeps far more food from spoiling,
//! so a good harvest carries the town through the winter. A workshop
//! gives woodcutters, miners, farmers and builders better tools, and its
//! forge is what lets a town work iron into swords and mail.

use crate::civ::{self, BuildingKind, City};
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::species;
use crate::terrain::Terrain;
use crate::world::World;

pub const GRANARY_WOOD: i32 = 35;
pub const GRANARY_STONE: i32 = 0;
pub const WORKSHOP_WOOD: i32 = 40;
pub const WORKSHOP_STONE: i32 = 20;
/// How much faster work goes with a workshop's tools.
pub const TOOLS: f32 = 1.25;
/// How far from the hall a town's herds graze.
pub const HERD_REACH: f32 = 13.0;
/// Beasts herders bring along to a new town.
const FIRST_HERD: usize = 4;
/// Food it costs to rear one more.
const REARING: i32 = 3;

/// Food a town can keep before the surplus spoils.
pub fn food_cap(c: &City) -> i32 {
    let pop = c.pop as i32;
    40 + pop * 6 + c.granaries as i32 * (100 + pop * 4)
}

/// The same, counting what its realm knows: pottery stores more.
pub fn food_cap_in(w: &World, c: &City) -> i32 {
    let cap = food_cap(c);
    if lore::knows(w, c.kingdom, Lore::Pottery) { cap * 23 / 20 } else { cap }
}

/// Granaries a town wants as it grows.
pub fn most_granaries(tier: u8) -> u8 {
    match tier {
        0 => 0,
        1 | 2 => 1,
        _ => 2,
    }
}

fn planned(w: &World, c: &City, kind: BuildingKind) -> usize {
    c.buildings.iter().filter(|&&b| w.building(b).is_some_and(|b| b.kind == kind)).count()
}

/// Tame beasts grazing around a town.
pub fn herd(w: &World, cid: u32) -> i32 {
    let Some((x, y)) = w.city(cid).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5)) else { return 0 };
    let mut n = 0;
    w.spatial.for_each_near(x, y, HERD_REACH, |idx| {
        n += w.units.get_idx(idx).is_some_and(|u| species::tame(u.species) && u.dist2(x, y) <= HERD_REACH * HERD_REACH) as i32;
    });
    n
}

/// A beast of the herders, let loose near their hall: goats where there are
/// hills about, sheep elsewhere.
fn rear(w: &mut World, cid: u32, age: f32) {
    let Some((x, y)) = w.city(cid).map(|c| (c.cx, c.cy)) else { return };
    let hilly = w.grid.count_around(x, y, 8, |i| w.grid.terrain_i(i) == Terrain::Hills) >= 40;
    let beast = if hilly { species::GOAT } else { species::SHEEP };
    let (dx, dy) = (w.rng.range(-5, 6), w.rng.range(3, 7));
    w.spawn_unit(beast, x + dx, y + dy, age);
}

/// Herders come to a new town with their first beasts.
pub fn arrive(w: &mut World, cid: u32) {
    if w.city(cid).is_some_and(|c| species::herds(c.species)) {
        for _ in 0..FIRST_HERD {
            rear(w, cid, 2.0);
        }
    }
}

/// Herders with food to spare rear as many beasts as they can tend.
fn husband(w: &mut World, cid: u32) {
    let Some((pop, food)) = w.city(cid).filter(|c| species::herds(c.species)).map(|c| (c.pop as i32, c.food)) else { return };
    if pop == 0 || food < pop / 2 + REARING || !w.laws.get(Law::AnimalBreeding) || herd(w, cid) >= (pop * 2 / 3 + FIRST_HERD as i32).min(40) {
        return;
    }
    rear(w, cid, 0.5);
    w.city_mut(cid).unwrap().food -= REARING;
}

/// Tame herds around a town whose people keep them give milk and cheese: a
/// portion for every two beasts, as far as there are hands to milk them.
fn milk(w: &mut World, cid: u32) {
    if !lore::city_knows(w, cid, Lore::Husbandry) {
        return;
    }
    let Some(pop) = w.city(cid).map(|c| c.pop as i32) else { return };
    let herd = herd(w, cid);
    let c = w.city_mut(cid).unwrap();
    c.food += (herd / 2).min(pop / 3 + 1);
}

/// Raises a granary when the stores overflow, and a workshop once the
/// town is big enough to keep craftsmen.
pub fn city_think(w: &mut World, cid: u32) {
    milk(w, cid);
    husband(w, cid);
    let Some(c) = w.city(cid) else { return };
    if c.sites > 0 {
        return;
    }
    let granaries = planned(w, c, BuildingKind::Granary);
    let full = c.food * 5 >= food_cap_in(w, c) * 4;
    if granaries < most_granaries(c.tier) as usize && full && (c.farms >= 4 || species::herds(c.species)) && c.wood >= GRANARY_WOOD + 15 && c.stone >= GRANARY_STONE {
        civ::place_civic(w, cid, BuildingKind::Granary, GRANARY_WOOD, GRANARY_STONE, 80);
        return;
    }
    let Some(c) = w.city(cid) else { return };
    if planned(w, c, BuildingKind::Workshop) == 0 && c.tier >= 2 && c.wood >= WORKSHOP_WOOD + 20 && c.stone >= WORKSHOP_STONE {
        civ::place_civic(w, cid, BuildingKind::Workshop, WORKSHOP_WOOD, WORKSHOP_STONE, 100);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::terrain::H_LAND;
    use crate::unit::Job;

    fn town() -> (World, u32) {
        let mut w = World::empty(64, 48, 4);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let id = w.spawn_unit(species::HUMAN, 30, 24, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 30, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        // its land, so there is room to build
        for y in 16..33 {
            for x in 22..39 {
                let i = w.grid.idx(x, y);
                if w.grid.owner[i] == 0 {
                    w.grid.owner[i] = cid + 1;
                }
            }
        }
        (w, cid)
    }

    fn finish(w: &mut World, cid: u32) {
        let ids: Vec<u32> = w.city(cid).unwrap().buildings.clone();
        for b in ids {
            let b = w.buildings[b as usize].as_mut().unwrap();
            b.progress = b.needed;
        }
        civ::refresh_buildings_for_tests(w, cid);
    }

    #[test]
    fn full_stores_build_a_granary_that_holds_more() {
        let (mut w, cid) = town();
        {
            let c = w.city_mut(cid).unwrap();
            (c.pop, c.tier, c.farms, c.wood, c.stone) = (20, 1, 6, 200, 50);
            c.food = food_cap(c);
        }
        let before = food_cap(w.city(cid).unwrap());
        city_think(&mut w, cid);
        assert!(w.buildings.iter().flatten().any(|b| b.kind == BuildingKind::Granary), "a granary is planned");
        w.city_mut(cid).unwrap().sites = 0;
        finish(&mut w, cid);
        let c = w.city(cid).unwrap();
        assert_eq!(c.granaries, 1);
        assert!(food_cap(c) > before + 100);
    }

    #[test]
    fn only_a_workshop_forges_iron() {
        let (mut w, cid) = town();
        for k in w.cultures.iter_mut() {
            k.customs = 0;
        }
        let soldier = w.spawn_unit(species::HUMAN, 31, 25, 25.0).unwrap();
        {
            let u = w.units.get_mut(soldier).unwrap();
            (u.city, u.job, u.weapon, u.armour) = (Some(cid), Job::Warrior, 2, 1);
        }
        civ::census(&mut w);
        w.city_mut(cid).unwrap().ore = 50;
        crate::defense::equip_for_tests(&mut w, cid);
        assert_eq!(w.units.get(soldier).unwrap().weapon, 2, "no forge, no iron");
        {
            let c = w.city_mut(cid).unwrap();
            (c.pop, c.tier, c.wood, c.stone) = (30, 2, 200, 80);
        }
        city_think(&mut w, cid);
        w.city_mut(cid).unwrap().sites = 0;
        finish(&mut w, cid);
        assert!(w.city(cid).unwrap().workshop);
        crate::defense::equip_for_tests(&mut w, cid);
        assert_eq!(w.units.get(soldier).unwrap().weapon, 2, "a forge, but no smith who knows iron");
        let k = w.city(cid).unwrap().kingdom;
        w.kingdom_mut(k).unwrap().known |= Lore::Ironwork.bit();
        crate::defense::equip_for_tests(&mut w, cid);
        assert_eq!(w.units.get(soldier).unwrap().weapon, 3, "the forge makes a sword");
    }

    #[test]
    fn herds_feed_those_who_keep_them() {
        let (mut w, cid) = town();
        for k in 0..12 {
            w.spawn_unit(species::SHEEP, 26 + k % 6, 28 + k / 6, 3.0);
        }
        w.spatial.rebuild(&w.units);
        (w.city_mut(cid).unwrap().pop, w.city_mut(cid).unwrap().food) = (18, 10);
        milk(&mut w, cid);
        assert_eq!(w.city(cid).unwrap().food, 10, "wild sheep are just sheep");
        let k = w.city(cid).unwrap().kingdom;
        w.kingdom_mut(k).unwrap().known |= Lore::Husbandry.bit();
        milk(&mut w, cid);
        assert_eq!(w.city(cid).unwrap().food, 16, "a portion for every two");
    }
}
