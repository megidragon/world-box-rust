//! Families and cultures: the houses people are born into (some of which
//! rule realms), and the customs that towns share, pass on and lose.

use serde::{Deserialize, Serialize};

use crate::events::LogKind;
use crate::names;
use crate::rng::Rng;
use crate::species::{HUMAN, NIVAL, SAURIAN, STONEBORN, SYLVAN, SpeciesId, TIDEFOLK};
use crate::world::{DAYS_PER_MONTH, World};

/// Clan of creatures that have none (animals).
pub const NO_CLAN: u32 = u32::MAX;

// ---------------------------------------------------------------- houses

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Clan {
    pub id: u32,
    pub name: String,
    pub species: SpeciesId,
    pub founded: u64,
    pub alive: u32,
    pub peak: u32,
    /// Rulers it has given.
    pub rulers: u32,
    pub extinct: Option<u64>,
}

/// Starts a new house.
pub fn new_clan(w: &mut World, species: SpeciesId) -> u32 {
    let id = w.clans.len() as u32;
    let name = loop {
        let n = names::clan_name(&mut w.rng, species);
        if !w.clans.iter().rev().take(200).any(|c| c.name == n) {
            break n;
        }
    };
    w.clans.push(Clan { id, name, species, founded: w.day(), alive: 1, peak: 1, rulers: 0, extinct: None });
    id
}

pub fn clan_name(w: &World, clan: u32) -> Option<&str> {
    w.clans.get(clan as usize).map(|c| c.name.as_str())
}

// ---------------------------------------------------------------- customs

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Custom {
    Warlike,
    Peaceful,
    Farming,
    Seafaring,
    Builders,
    Expansive,
    Prolific,
    Loyal,
    Mining,
    Craftsmen,
}

pub const CUSTOM_COUNT: usize = 10;

pub struct CustomInfo {
    pub c: Custom,
    pub name: &'static str,
    pub desc: &'static str,
    pub opposite: Option<Custom>,
}

const fn custom(c: Custom, name: &'static str, desc: &'static str, opposite: Option<Custom>) -> CustomInfo {
    CustomInfo { c, name, desc, opposite }
}

/// In the same order as [`Custom`].
pub const CUSTOMS: [CustomInfo; CUSTOM_COUNT] = [
    custom(Custom::Warlike, "Guerrera", "Más guerreros y más guerras.", Some(Custom::Peaceful)),
    custom(Custom::Peaceful, "Pacífica", "Menos guerras y paces más rápidas.", Some(Custom::Warlike)),
    custom(Custom::Farming, "Agrícola", "Cosechas un 30 % mayores.", None),
    custom(Custom::Seafaring, "Marinera", "Puerto desde que es campamento y una barca de pesca más.", None),
    custom(Custom::Builders, "Constructora", "Casas y murallas un 30 % más baratas.", None),
    custom(Custom::Expansive, "Expansiva", "Envía colonos mucho más a menudo.", None),
    custom(Custom::Prolific, "Prolífica", "Un 20 % más de nacimientos.", None),
    custom(Custom::Loyal, "Leal", "Sus ciudades rara vez se rebelan.", None),
    custom(Custom::Mining, "Minera", "Más mineros y un 50 % más de mineral de hierro.", None),
    custom(Custom::Craftsmen, "Artesana", "Arma a sus guerreros con menos recursos y más deprisa.", None),
];

impl Custom {
    pub const ALL: [Custom; CUSTOM_COUNT] = [
        Custom::Warlike,
        Custom::Peaceful,
        Custom::Farming,
        Custom::Seafaring,
        Custom::Builders,
        Custom::Expansive,
        Custom::Prolific,
        Custom::Loyal,
        Custom::Mining,
        Custom::Craftsmen,
    ];

    #[inline]
    pub fn bit(self) -> u16 {
        1 << self as u16
    }

    #[inline]
    pub fn info(self) -> &'static CustomInfo {
        &CUSTOMS[self as usize]
    }
}

pub fn customs_of(set: u16) -> impl Iterator<Item = Custom> {
    Custom::ALL.into_iter().filter(move |c| set & c.bit() != 0)
}

/// How likely each people is to hold a custom, relative to the rest.
fn bias(species: SpeciesId, c: Custom) -> f32 {
    match (species, c) {
        (SYLVAN, Custom::Peaceful) => 3.0,
        (SYLVAN, Custom::Farming) => 2.0,
        (STONEBORN, Custom::Mining) => 3.0,
        (STONEBORN, Custom::Builders | Custom::Craftsmen) => 2.0,
        (SAURIAN, Custom::Warlike) => 3.0,
        (SAURIAN, Custom::Prolific) => 2.0,
        (SAURIAN, Custom::Expansive) => 1.5,
        (HUMAN, Custom::Seafaring | Custom::Farming) => 1.4,
        (NIVAL, Custom::Loyal) => 3.0,
        (NIVAL, Custom::Craftsmen) => 2.0,
        (NIVAL, Custom::Seafaring) => 0.3,
        (TIDEFOLK, Custom::Seafaring) => 3.0,
        (TIDEFOLK, Custom::Expansive) => 1.5,
        (TIDEFOLK, Custom::Mining) => 0.3,
        _ => 1.0,
    }
}

/// Draws a custom the set lacks (and whose opposite it lacks too).
fn draw_custom(rng: &mut Rng, species: SpeciesId, set: u16) -> Option<Custom> {
    let open: Vec<Custom> = Custom::ALL
        .into_iter()
        .filter(|c| set & c.bit() == 0 && c.info().opposite.is_none_or(|o| set & o.bit() == 0))
        .collect();
    let total: f32 = open.iter().map(|&c| bias(species, c)).sum();
    let mut r = rng.f32() * total;
    for &c in &open {
        r -= bias(species, c);
        if r <= 0.0 {
            return Some(c);
        }
    }
    open.last().copied()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Culture {
    pub id: u32,
    /// The town where it took shape.
    pub name: String,
    pub species: SpeciesId,
    pub customs: u16,
    pub parent: Option<u32>,
    pub founded: u64,
    /// Towns that hold it.
    pub cities: u32,
    pub peak: u32,
    pub extinct: Option<u64>,
}

/// A new way of life, born in `place`: two customs drawn with the people's
/// leanings, or a daughter of `parent` with one custom changed.
pub fn new_culture(w: &mut World, species: SpeciesId, place: &str, parent: Option<u32>) -> u32 {
    let customs = match parent.and_then(|p| w.cultures.get(p as usize)).map(|p| p.customs) {
        Some(mut set) => {
            let have: Vec<Custom> = customs_of(set).collect();
            if have.len() >= 2 && w.rng.chance(0.5) {
                set &= !w.rng.pick(&have).bit();
            }
            if let Some(c) = draw_custom(&mut w.rng, species, set) {
                set |= c.bit();
            }
            set
        }
        None => {
            let mut set = 0;
            for _ in 0..2 {
                if let Some(c) = draw_custom(&mut w.rng, species, set) {
                    set |= c.bit();
                }
            }
            set
        }
    };
    let id = w.cultures.len() as u32;
    w.cultures.push(Culture { id, name: place.to_string(), species, customs, parent, founded: w.day(), cities: 1, peak: 1, extinct: None });
    id
}

/// Does the town's culture hold this custom?
pub fn city_has(w: &World, city: u32, c: Custom) -> bool {
    w.city(city).and_then(|ct| w.cultures.get(ct.culture as usize)).is_some_and(|k| k.customs & c.bit() != 0)
}

/// Culture of a realm: that of its capital.
pub fn realm_culture(w: &World, kingdom: u32) -> Option<u32> {
    let k = w.kingdom(kingdom)?;
    k.capital.and_then(|c| w.city(c)).map(|c| c.culture)
}

/// Culture of a newly founded town: its realm's, unless it lies far away,
/// where it may grow a way of life of its own.
pub fn culture_for_new_city(w: &mut World, cid: u32, existing_realm: bool) -> u32 {
    let Some((name, species, kid, cx, cy)) = w.city(cid).map(|c| (c.name.clone(), c.species, c.kingdom, c.cx, c.cy)) else { return 0 };
    let home = if existing_realm {
        w.kingdom(kid).and_then(|k| k.capital).filter(|&c| c != cid).and_then(|c| w.city(c)).map(|c| (c.culture, c.cx, c.cy))
    } else {
        None
    };
    match home {
        Some((culture, hx, hy)) => {
            let far = (hx - cx).pow(2) + (hy - cy).pow(2) > 40 * 40;
            let apart = w.grid.region[w.grid.idx(hx, hy)] != w.grid.region[w.grid.idx(cx, cy)];
            if (far || apart) && w.rng.chance(0.3) {
                let parent = w.cultures.get(culture as usize).map(|c| c.name.clone()).unwrap_or_default();
                let id = new_culture(w, species, &name, Some(culture));
                w.log(LogKind::Civ, format!("En {name} nace una nueva cultura, heredera de la de {parent}"), cx, cy);
                id
            } else {
                culture
            }
        }
        None => new_culture(w, species, &name, None),
    }
}

/// Monthly count of houses, yearly count of cultures, and the slow
/// assimilation of conquered towns.
pub fn update(w: &mut World) {
    if w.day() % DAYS_PER_MONTH == 13 {
        clan_census(w);
    }
    if w.day_of_year() == 90 {
        culture_census(w);
        assimilate(w);
    }
}

fn clan_census(w: &mut World) {
    let mut alive = vec![0u32; w.clans.len()];
    for u in w.units.iter() {
        if let Some(n) = alive.get_mut(u.clan as usize) {
            *n += 1;
        }
    }
    let now = w.day();
    let mut gone = Vec::new();
    for (c, &n) in w.clans.iter_mut().zip(&alive) {
        c.alive = n;
        c.peak = c.peak.max(n);
        if n == 0 && c.extinct.is_none() {
            c.extinct = Some(now);
            if c.rulers > 0 {
                gone.push(c.name.clone());
            }
        }
    }
    for name in gone {
        w.log(LogKind::Death, format!("Se extingue la casa {name}, que dio reyes"), 0, 0);
    }
}

fn culture_census(w: &mut World) {
    let mut held = vec![0u32; w.cultures.len()];
    for c in w.living_cities() {
        if let Some(n) = held.get_mut(c.culture as usize) {
            *n += 1;
        }
    }
    let now = w.day();
    for (k, &n) in w.cultures.iter_mut().zip(&held) {
        k.cities = n;
        k.peak = k.peak.max(n);
        if n == 0 && k.extinct.is_none() {
            k.extinct = Some(now);
        }
    }
}

/// Towns under a realm of another culture slowly take it up.
fn assimilate(w: &mut World) {
    let cities: Vec<(u32, u32, u32)> = w.living_cities().map(|c| (c.id, c.kingdom, c.culture)).collect();
    for (cid, kid, culture) in cities {
        let Some(rc) = realm_culture(w, kid) else { continue };
        if rc == culture || !w.rng.chance(0.04) {
            continue;
        }
        let Some(c) = w.city_mut(cid) else { continue };
        c.culture = rc;
        let (name, x, y) = (c.name.clone(), c.cx, c.cy);
        let rname = w.cultures.get(rc as usize).map(|k| k.name.clone()).unwrap_or_default();
        w.log(LogKind::Civ, format!("{name} adopta la cultura de {rname}"), x, y);
    }
}

/// Bookkeeping when a ruler is crowned: houses keep count of their kings,
/// and a change of house on a throne is news.
pub fn crowned(w: &mut World, kid: u32, clan: u32, name: &str) {
    if clan == NO_CLAN {
        return;
    }
    if let Some(c) = w.clans.get_mut(clan as usize) {
        c.rulers += 1;
    }
    let Some(k) = w.kingdom(kid) else { return };
    let old = k.dynasty;
    if old == Some(clan) {
        return;
    }
    let realm = k.name.clone();
    let now = w.day();
    let k = w.kingdom_mut(kid).unwrap();
    k.dynasty = Some(clan);
    k.dynasty_since = now;
    if let Some(old) = old.and_then(|o| clan_name(w, o)).map(str::to_string) {
        let new = clan_name(w, clan).unwrap_or_default().to_string();
        w.log(LogKind::Info, format!("Termina en {realm} la dinastía {old}: {name} inaugura la de la casa {new}"), 0, 0);
    }
}

/// Every house and culture alive for each people, for debugging and tests.
pub fn summary(w: &World, species: SpeciesId) -> (usize, usize) {
    let houses = w.clans.iter().filter(|c| c.species == species && c.extinct.is_none() && c.alive > 0).count();
    let cultures = w.cultures.iter().filter(|c| c.species == species && c.extinct.is_none() && c.cities > 0).count();
    (houses, cultures)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::worldgen::GenParams;

    #[test]
    fn customs_table_matches_enum() {
        for (i, info) in CUSTOMS.iter().enumerate() {
            assert_eq!(info.c as usize, i, "{}", info.name);
            if let Some(o) = info.opposite {
                assert_eq!(o.info().opposite, Some(info.c));
            }
        }
    }

    #[test]
    fn cultures_never_hold_opposites() {
        let mut w = World::empty(32, 32, 9);
        for k in 0..200 {
            let parent = (k % 3 == 0 && !w.cultures.is_empty()).then(|| w.rng.below(w.cultures.len() as u32));
            let id = new_culture(&mut w, species::SAURIAN, "X", parent);
            let set = w.cultures[id as usize].customs;
            assert!(set & Custom::Warlike.bit() == 0 || set & Custom::Peaceful.bit() == 0);
            assert!(customs_of(set).count() >= 1);
        }
    }

    #[test]
    fn peoples_are_born_into_houses_and_towns_into_cultures() {
        let mut w = World::new(&GenParams { width: 128, height: 96, seed: 4, ..Default::default() });
        assert!(w.units.iter().filter(|u| species::is_sapient(u.species)).all(|u| u.clan != NO_CLAN));
        assert!(w.units.iter().filter(|u| !species::is_sapient(u.species)).all(|u| u.clan == NO_CLAN));
        w.step_days(30 * crate::world::DAYS_PER_YEAR);
        let cities: Vec<_> = w.living_cities().collect();
        assert!(!cities.is_empty());
        assert!(cities.iter().all(|c| (c.culture as usize) < w.cultures.len()));
        // children carry a house that already existed: born, not founded
        let houses = w.clans.len();
        let born = w.units.iter().filter(|u| species::is_sapient(u.species) && u.generation > 0).count();
        assert!(born > 0 && houses < born + 40, "{houses} houses for {born} children");
        assert!(w.living_kingdoms().all(|k| k.dynasty.is_some()), "every realm has a ruling house");
    }
}
