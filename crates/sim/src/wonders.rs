//! Wonders: six great works, one of each in the whole world. A realm that
//! has made the right discovery may start one in a town of some size,
//! paying wood, stone and gold; building it takes its masons years. Once
//! raised it serves whoever holds the town, so wonders change hands with
//! conquest, and they can be torn down.

use serde::{Deserialize, Serialize};

use crate::civ::{self, BuildingKind};
use crate::events::LogKind;
use crate::heart;
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::sea;
use crate::world::{DAYS_PER_MONTH, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wonder {
    Library,
    Lighthouse,
    Aqueduct,
    Bazaar,
    Observatory,
    Sanctuary,
}

pub const COUNT: usize = 6;

pub const ALL: [Wonder; COUNT] = [Wonder::Library, Wonder::Lighthouse, Wonder::Aqueduct, Wonder::Bazaar, Wonder::Observatory, Wonder::Sanctuary];

pub struct WonderInfo {
    pub wonder: Wonder,
    pub name: &'static str,
    /// "la", "el".
    pub article: &'static str,
    pub desc: &'static str,
    pub needs: Lore,
    pub wood: i32,
    pub stone: i32,
    pub gold: i32,
}

const fn info(wonder: Wonder, name: &'static str, article: &'static str, desc: &'static str, needs: Lore, cost: (i32, i32, i32)) -> WonderInfo {
    WonderInfo { wonder, name, article, desc, needs, wood: cost.0, stone: cost.1, gold: cost.2 }
}

/// In the same order as [`Wonder`].
pub const WONDERS: [WonderInfo; COUNT] = [
    info(Wonder::Library, "Gran Biblioteca", "la", "Su reino acumula saber un 50 % más deprisa.", Lore::Writing, (80, 60, 60)),
    info(
        Wonder::Lighthouse,
        "Faro",
        "el",
        "Los barcos de su reino van más rápido y pescan más, y sus rutas por mar llegan más lejos. Necesita puerto.",
        Lore::Sailing,
        (60, 90, 40),
    ),
    info(Wonder::Aqueduct, "Acueducto", "el", "Cada ciudad de su reino aloja a seis personas más.", Lore::Architecture, (60, 120, 40)),
    info(Wonder::Bazaar, "Gran Bazar", "el", "Los mercados de su reino recaudan un 50 % más y abren una ruta más.", Lore::Coinage, (90, 40, 120)),
    info(Wonder::Observatory, "Observatorio", "el", "Sus campos dan dos más por cosecha y no temen al invierno.", Lore::Astronomy, (60, 80, 60)),
    info(
        Wonder::Sanctuary,
        "Santuario",
        "el",
        "Peregrinos y fieles: nacen más niños en su reino y hay menos revueltas. Necesita una fe.",
        Lore::Masonry,
        (80, 100, 40),
    ),
];

impl Wonder {
    pub fn info(self) -> &'static WonderInfo {
        &WONDERS[self as usize]
    }

    /// "la Gran Biblioteca", for running text.
    pub fn called(self) -> String {
        format!("{} {}", self.info().article, self.info().name)
    }
}

/// Work a wonder takes (a house takes 70).
pub const WORK: u16 = 3000;

/// Where each wonder stands, in the order of [`ALL`].
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Site {
    pub building: Option<u32>,
    pub finished: bool,
    /// Realm that held it at the last look, to tell when it changes hands.
    pub holder: Option<u32>,
}

fn site(w: &World, wd: Wonder) -> Option<&Site> {
    w.wonders.get(wd as usize)
}

/// Which wonder a building is.
pub fn of_building(w: &World, bid: u32) -> Option<Wonder> {
    ALL.into_iter().find(|&wd| site(w, wd).is_some_and(|s| s.building == Some(bid)))
}

/// The realm holding a finished wonder.
pub fn holder(w: &World, wd: Wonder) -> Option<u32> {
    let s = site(w, wd)?;
    let b = w.building(s.building?).filter(|b| b.done())?;
    w.city(b.city).map(|c| c.kingdom)
}

pub fn owns(w: &World, kingdom: u32, wd: Wonder) -> bool {
    holder(w, wd) == Some(kingdom)
}

/// Finished wonders held by a realm.
pub fn of_realm(w: &World, kingdom: u32) -> impl Iterator<Item = Wonder> + '_ {
    ALL.into_iter().filter(move |&wd| owns(w, kingdom, wd))
}

/// Can this town raise this wonder now?
fn fits(w: &World, cid: u32, wd: Wonder) -> bool {
    let Some(c) = w.city(cid) else { return false };
    let i = wd.info();
    site(w, wd).is_some_and(|s| s.building.is_none())
        && lore::knows(w, c.kingdom, i.needs)
        && c.wood >= i.wood + 30
        && c.stone >= i.stone + 20
        && c.gold >= i.gold
        && match wd {
            Wonder::Lighthouse => sea::port_of(w, cid).is_some_and(|p| p.done()),
            Wonder::Sanctuary => c.religion.is_some(),
            _ => true,
        }
}

/// A big town of a realm with nothing else under way may start a wonder.
pub fn city_think(w: &mut World, cid: u32) {
    if !w.laws.get(Law::Knowledge) {
        return;
    }
    let Some(c) = w.city(cid) else { return };
    if c.tier < 2 || c.sites > 0 || c.gold < 40 {
        return;
    }
    let kingdom = c.kingdom;
    // one great work at a time in each realm
    let busy = ALL.into_iter().any(|wd| {
        site(w, wd).and_then(|s| s.building).and_then(|b| w.building(b)).is_some_and(|b| !b.done() && w.city(b.city).is_some_and(|t| t.kingdom == kingdom))
    });
    if busy || !w.rng.chance(0.25) {
        return;
    }
    let options: Vec<Wonder> = ALL.into_iter().filter(|&wd| fits(w, cid, wd)).collect();
    if options.is_empty() {
        return;
    }
    let wd = options[w.rng.below(options.len() as u32) as usize];
    let i = wd.info();
    let Some(bid) = civ::place_great_work(w, cid, BuildingKind::Wonder, i.wood, i.stone, WORK) else { return };
    let c = w.city_mut(cid).unwrap();
    c.gold -= i.gold;
    let (town, x, y) = (c.name.clone(), c.cx, c.cy);
    w.wonders[wd as usize] = Site { building: Some(bid), finished: false, holder: Some(kingdom) };
    let realm = w.kingdom(kingdom).map(|k| k.name.clone()).unwrap_or_default();
    w.log(LogKind::Civ, format!("{realm} comienza a levantar {} en {town}", wd.called()), x, y);
}

/// Notes wonders finished, lost or changing hands.
pub fn update(w: &mut World) {
    if w.day() % DAYS_PER_MONTH != 27 {
        return;
    }
    if w.wonders.len() < COUNT {
        w.wonders.resize_with(COUNT, Site::default);
    }
    for wd in ALL {
        let s = w.wonders[wd as usize].clone();
        let Some(bid) = s.building else { continue };
        let Some(b) = w.building(bid) else {
            // torn down, or a site abandoned with its town
            w.wonders[wd as usize] = Site::default();
            if s.finished {
                w.log(LogKind::Disaster, format!("Se derrumba {}", wd.called()), 0, 0);
            }
            continue;
        };
        let (done, city) = (b.done(), b.city);
        let (cx, cy) = b.center();
        let Some((kingdom, town)) = w.city(city).map(|c| (c.kingdom, c.name.clone())) else { continue };
        let realm = w.kingdom(kingdom).map(|k| k.name.clone()).unwrap_or_default();
        if done && !s.finished {
            w.log(LogKind::Civ, format!("Se alza {} de {town}, maravilla de {realm}", wd.called()), cx, cy);
            heart::celebrate(w, city, heart::Occasion::Wonder);
        } else if done && s.holder != Some(kingdom) {
            w.log(LogKind::War, format!("{} de {town} pasa a manos de {realm}", capitalise(&wd.called())), cx, cy);
        }
        w.wonders[wd as usize] = Site { building: Some(bid), finished: done, holder: Some(kingdom) };
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::terrain::H_LAND;

    fn town() -> (World, u32, u32) {
        let mut w = World::empty(64, 48, 9);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let id = w.spawn_unit(species::HUMAN, 30, 24, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 30, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        for y in 12..37 {
            for x in 18..43 {
                let i = w.grid.idx(x, y);
                if w.grid.owner[i] == 0 {
                    w.grid.owner[i] = cid + 1;
                }
            }
        }
        let kid = w.city(cid).unwrap().kingdom;
        let c = w.city_mut(cid).unwrap();
        (c.tier, c.pop, c.wood, c.stone, c.gold) = (2, 40, 400, 400, 400);
        (w, cid, kid)
    }

    #[test]
    fn a_learned_realm_raises_a_wonder_that_serves_it() {
        let (mut w, cid, kid) = town();
        for _ in 0..40 {
            city_think(&mut w, cid);
        }
        assert!(w.wonders.iter().all(|s| s.building.is_none()), "nothing without the knowledge");
        w.kingdom_mut(kid).unwrap().known = Lore::Writing.bit() | Lore::Pottery.bit();
        for _ in 0..40 {
            city_think(&mut w, cid);
        }
        let bid = w.wonders[Wonder::Library as usize].building.expect("a library is begun");
        assert!(w.chronicle.iter().any(|e| e.text.contains("comienza a levantar la Gran Biblioteca")));
        assert!(!owns(&w, kid, Wonder::Library), "not before it stands");
        let b = w.buildings[bid as usize].as_mut().unwrap();
        b.progress = b.needed;
        w.tick = 27 * crate::world::TICKS_PER_DAY;
        update(&mut w);
        assert!(owns(&w, kid, Wonder::Library));
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Se alza la Gran Biblioteca")));
        // one of each in the world: no second library
        let before = w.buildings.iter().flatten().count();
        w.city_mut(cid).unwrap().sites = 0;
        for _ in 0..40 {
            city_think(&mut w, cid);
        }
        assert_eq!(w.buildings.iter().flatten().filter(|b| b.kind == BuildingKind::Wonder).count(), 1);
        assert!(w.buildings.iter().flatten().count() >= before);
    }

    #[test]
    fn wonders_fall_and_free_their_place() {
        let (mut w, cid, kid) = town();
        w.kingdom_mut(kid).unwrap().known = Lore::Writing.bit() | Lore::Pottery.bit();
        for _ in 0..40 {
            city_think(&mut w, cid);
        }
        let bid = w.wonders[Wonder::Library as usize].building.unwrap();
        let b = w.buildings[bid as usize].as_mut().unwrap();
        b.progress = b.needed;
        w.tick = 27 * crate::world::TICKS_PER_DAY;
        update(&mut w);
        civ::destroy_building(&mut w, bid);
        update(&mut w);
        assert!(w.wonders[Wonder::Library as usize].building.is_none());
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Se derrumba la Gran Biblioteca")));
    }
}
