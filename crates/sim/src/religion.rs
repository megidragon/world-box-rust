//! Faiths: prophets found them, towns pass them on to their neighbours,
//! temples keep them alive, and schisms split them. A realm's state faith
//! (its capital's) weighs on whom it fights and how loyal its towns are.

use serde::{Deserialize, Serialize};

use crate::civ::{self, BuildingKind};
use crate::events::LogKind;
use crate::laws::Law;
use crate::rng::Rng;
use crate::traits::Trait;
use crate::world::World;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tenet {
    HolyWar,
    Concord,
    Fertility,
    Harvest,
    Proselytism,
    Obedience,
    Tolerance,
}

pub const TENET_COUNT: usize = 7;

pub struct TenetInfo {
    pub t: Tenet,
    pub name: &'static str,
    pub desc: &'static str,
    pub opposite: Option<Tenet>,
}

/// In the same order as [`Tenet`].
pub const TENETS: [TenetInfo; TENET_COUNT] = [
    TenetInfo { t: Tenet::HolyWar, name: "Guerra santa", desc: "Sus reinos atacan mucho más a los de otras fes.", opposite: Some(Tenet::Concord) },
    TenetInfo { t: Tenet::Concord, name: "Concordia", desc: "Sus reinos declaran menos guerras.", opposite: Some(Tenet::HolyWar) },
    TenetInfo { t: Tenet::Fertility, name: "Fecundidad", desc: "Bendice las cunas: un 15 % más de nacimientos.", opposite: None },
    TenetInfo { t: Tenet::Harvest, name: "Cosecha", desc: "Sus campos dan algo más en cada cosecha.", opposite: None },
    TenetInfo { t: Tenet::Proselytism, name: "Proselitismo", desc: "Se extiende el doble de deprisa.", opposite: None },
    TenetInfo { t: Tenet::Obedience, name: "Obediencia", desc: "Sus ciudades se rebelan la mitad.", opposite: None },
    TenetInfo { t: Tenet::Tolerance, name: "Tolerancia", desc: "Convive en paz con otras fes dentro del reino.", opposite: None },
];

impl Tenet {
    pub const ALL: [Tenet; TENET_COUNT] =
        [Tenet::HolyWar, Tenet::Concord, Tenet::Fertility, Tenet::Harvest, Tenet::Proselytism, Tenet::Obedience, Tenet::Tolerance];

    #[inline]
    pub fn bit(self) -> u8 {
        1 << self as u8
    }

    #[inline]
    pub fn info(self) -> &'static TenetInfo {
        &TENETS[self as usize]
    }
}

pub fn tenets_of(set: u8) -> impl Iterator<Item = Tenet> {
    Tenet::ALL.into_iter().filter(move |t| set & t.bit() != 0)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Religion {
    pub id: u32,
    pub name: String,
    /// "el", "la" or "los": the article its name takes.
    pub article: String,
    pub founder: String,
    /// Town where it was first preached.
    pub origin: String,
    pub tenets: u8,
    pub parent: Option<u32>,
    pub founded: u64,
    /// Towns that hold it.
    pub cities: u32,
    pub peak: u32,
    pub extinct: Option<u64>,
    /// Colour for temples and the interface.
    pub color: u32,
}

const COLORS: [u32; 12] = [0xf0d070, 0x70c0f0, 0xf07070, 0x90e070, 0xd090f0, 0xf0a050, 0x60e0c0, 0xe0e0e0, 0xf080c0, 0xa0a0f0, 0xc0e060, 0xe0b090];

/// Chance a town without a faith hears a prophet, per year.
const PROPHET_CHANCE: f32 = 0.012;
/// How far (in tiles) a faith reaches from a town.
const REACH: i32 = 40;
pub const TEMPLE_WOOD: i32 = 20;
pub const TEMPLE_STONE: i32 = 10;

/// A faith's name and the article it takes: ("los", "Hijos de Corion").
fn faith_name(rng: &mut Rng) -> (&'static str, String) {
    const START: [&str; 18] = ["Ath", "Bel", "Cor", "Dra", "Eon", "Far", "Gal", "Hel", "Ith", "Ka", "Lum", "Mor", "Nar", "Or", "Pha", "Sol", "Ul", "Vor"];
    const END: [&str; 10] = ["a", "on", "is", "ar", "eth", "um", "ia", "or", "el", "ion"];
    const FORMS: [(&str, &str); 7] = [
        ("el", "Culto de {}"),
        ("la", "Fe de {}"),
        ("el", "Camino de {}"),
        ("la", "Orden de {}"),
        ("la", "Iglesia de {}"),
        ("los", "Misterios de {}"),
        ("los", "Hijos de {}"),
    ];
    let deity = format!("{}{}", rng.pick(&START), rng.pick(&END));
    let (article, form) = *rng.pick(&FORMS);
    (article, form.replace("{}", &deity))
}

impl Religion {
    /// "la Fe de Sola", for running text.
    pub fn called(&self) -> String {
        format!("{} {}", self.article, self.name)
    }
}

/// Draws the dogmas of a new faith (one or two), or reforms a parent's.
fn draw_tenets(rng: &mut Rng, parent: Option<u8>) -> u8 {
    let pick = |rng: &mut Rng, set: u8| -> Option<Tenet> {
        let open: Vec<Tenet> =
            Tenet::ALL.into_iter().filter(|t| set & t.bit() == 0 && t.info().opposite.is_none_or(|o| set & o.bit() == 0)).collect();
        (!open.is_empty()).then(|| *rng.pick(&open))
    };
    match parent {
        Some(mut set) => {
            // a schism drops one dogma and embraces another
            let have: Vec<Tenet> = tenets_of(set).collect();
            if !have.is_empty() {
                set &= !rng.pick(&have).bit();
            }
            if let Some(t) = pick(rng, set) {
                set |= t.bit();
            }
            set
        }
        None => {
            let mut set = 0;
            let n = if rng.chance(0.5) { 2 } else { 1 };
            for _ in 0..n {
                if let Some(t) = pick(rng, set) {
                    set |= t.bit();
                }
            }
            set
        }
    }
}

/// Faith of a town, if any.
pub fn of_city(w: &World, city: u32) -> Option<&Religion> {
    w.city(city).and_then(|c| c.religion).and_then(|r| w.religions.get(r as usize))
}

pub fn city_holds(w: &World, city: u32, t: Tenet) -> bool {
    of_city(w, city).is_some_and(|r| r.tenets & t.bit() != 0)
}

/// State faith of a realm: that of its capital.
pub fn of_realm(w: &World, kingdom: u32) -> Option<u32> {
    w.kingdom(kingdom)?.capital.and_then(|c| w.city(c)).and_then(|c| c.religion)
}

/// Founds a faith in a town, preached by one of its adults.
/// A preacher breaks away from the faith of a town and founds another: `who`,
/// or someone of the town if not given.
pub fn schism(w: &mut World, cid: u32, who: Option<crate::unit::UnitId>) -> Option<u32> {
    let parent = w.city(cid)?.religion;
    found_by(w, cid, parent, who.filter(|&id| w.units.get(id).is_some()).map(|id| id.idx))
}

fn found(w: &mut World, cid: u32, parent: Option<u32>) -> Option<u32> {
    found_by(w, cid, parent, None)
}

fn found_by(w: &mut World, cid: u32, parent: Option<u32>, who: Option<u32>) -> Option<u32> {
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    let preachers: Vec<u32> = members.into_iter().filter(|&i| w.units.get_idx(i).is_some_and(|u| u.city == Some(cid) && u.is_adult())).collect();
    if preachers.is_empty() && who.is_none() {
        return None;
    }
    let idx = match who {
        Some(i) => i,
        None => preachers[w.rng.below(preachers.len() as u32) as usize],
    };
    let prophet = {
        let u = w.units.get_idx_mut(idx)?;
        u.add_trait(Trait::Prophet);
        u.name.clone()
    };
    let parent_tenets = parent.and_then(|p| w.religions.get(p as usize)).map(|r| r.tenets);
    let tenets = draw_tenets(&mut w.rng, parent_tenets);
    let (article, name) = loop {
        let (a, n) = faith_name(&mut w.rng);
        if !w.religions.iter().any(|r| r.name == n) {
            break (a, n);
        }
    };
    let c = w.city(cid)?;
    let (origin, x, y) = (c.name.clone(), c.cx, c.cy);
    let id = w.religions.len() as u32;
    let color = COLORS[id as usize % COLORS.len()];
    let called = format!("{article} {name}");
    w.religions.push(Religion {
        id,
        name,
        article: article.to_string(),
        founder: prophet.clone(),
        origin: origin.clone(),
        tenets,
        parent,
        founded: w.day(),
        cities: 1,
        peak: 1,
        extinct: None,
        color,
    });
    w.city_mut(cid)?.religion = Some(id);
    let text = match parent.and_then(|p| w.religions.get(p as usize)).map(|p| p.called()) {
        Some(old) => format!("Cisma en {origin}: {prophet} rompe con {old} y funda {called}"),
        None => format!("{prophet} predica en {origin} {called}"),
    };
    w.log(LogKind::Faith, text, x, y);
    Some(id)
}

/// Yearly life of faiths: prophets, schisms, conversions and the count.
pub fn update(w: &mut World) {
    if w.day_of_year() != 270 || !w.laws.get(Law::Faith) {
        return;
    }
    prophets(w);
    spread(w);
    census(w);
}

fn prophets(w: &mut World) {
    let cities: Vec<(u32, u8, Option<u32>)> = w.living_cities().map(|c| (c.id, c.tier, c.religion)).collect();
    for (cid, tier, faith) in cities {
        match faith {
            None if tier >= 1 && w.rng.chance(PROPHET_CHANCE) => {
                found(w, cid, None);
            }
            // a faith grown large and far from home may split
            Some(r) if w.religions.get(r as usize).is_some_and(|r| r.cities >= 6) && w.rng.chance(0.004) => {
                found(w, cid, Some(r));
            }
            _ => {}
        }
    }
}

fn spread(w: &mut World) {
    struct Town {
        id: u32,
        kingdom: u32,
        x: i32,
        y: i32,
        faith: Option<u32>,
        temple: bool,
        capital: bool,
    }
    let towns: Vec<Town> = w
        .living_cities()
        .map(|c| Town {
            id: c.id,
            kingdom: c.kingdom,
            x: c.cx,
            y: c.cy,
            faith: c.religion,
            temple: c.buildings.iter().any(|&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::Temple && b.done())),
            capital: w.kingdom(c.kingdom).is_some_and(|k| k.capital == Some(c.id)),
        })
        .collect();
    let mut converts: Vec<(u32, u32)> = Vec::new();
    for from in &towns {
        let Some(faith) = from.faith else { continue };
        let zeal = if w.religions.get(faith as usize).is_some_and(|r| r.tenets & Tenet::Proselytism.bit() != 0) { 2.0 } else { 1.0 };
        for to in &towns {
            if to.id == from.id || to.faith == Some(faith) || (to.x - from.x).pow(2) + (to.y - from.y).pow(2) > REACH * REACH {
                continue;
            }
            let mut p = if to.faith.is_none() { 0.06 } else { 0.02 } * zeal;
            if to.kingdom == from.kingdom {
                p *= 2.0;
            }
            if from.temple {
                p *= 2.0;
            }
            if to.temple && to.faith.is_some() {
                p *= 0.3;
            }
            // what is written converts, and keeps
            if crate::books::preaches(w, to.id, faith) {
                p *= 1.6;
            }
            if to.faith.is_some_and(|f| crate::books::preaches(w, to.id, f)) {
                p *= 0.6;
            }
            // and so do the relics of its prophets
            p *= crate::relics::pilgrims(w, from.id, faith) * crate::relics::steadfast(w, to.id, to.faith);
            if w.rng.chance(p) && !converts.iter().any(|c| c.0 == to.id) {
                converts.push((to.id, faith));
            }
        }
    }
    for (cid, faith) in converts {
        let capital = towns.iter().any(|t| t.id == cid && t.capital);
        let Some(c) = w.city_mut(cid) else { continue };
        c.religion = Some(faith);
        let (kingdom, x, y) = (c.kingdom, c.cx, c.cy);
        if capital {
            // the crown converts: a new state faith
            let realm = w.kingdom(kingdom).map(|k| k.name.clone()).unwrap_or_default();
            let name = w.religions.get(faith as usize).map(|r| r.called()).unwrap_or_default();
            w.log(LogKind::Faith, format!("{realm} abraza {name}"), x, y);
        }
    }
}

fn census(w: &mut World) {
    let mut held = vec![0u32; w.religions.len()];
    for c in w.living_cities() {
        if let Some(n) = c.religion.and_then(|r| held.get_mut(r as usize)) {
            *n += 1;
        }
    }
    let now = w.day();
    let mut gone = Vec::new();
    for (r, &n) in w.religions.iter_mut().zip(&held) {
        r.cities = n;
        r.peak = r.peak.max(n);
        if n == 0 && r.extinct.is_none() {
            r.extinct = Some(now);
            if r.peak >= 3 {
                gone.push(r.called());
            }
        }
    }
    for name in gone {
        w.log(LogKind::Faith, format!("Ya nadie profesa {name}"), 0, 0);
    }
}

/// Raises a temple in a town of faith that can afford it.
pub fn city_think(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    if c.religion.is_none() || c.tier < 2 || c.sites > 0 || c.wood < TEMPLE_WOOD + 30 || c.stone < TEMPLE_STONE {
        return;
    }
    let has_temple = c.buildings.iter().any(|&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::Temple));
    if !has_temple {
        civ::place_temple(w, cid);
    }
}

/// War appetite between two realms given their faiths.
pub fn war_factor(w: &World, a: u32, b: u32) -> f32 {
    let (fa, fb) = (of_realm(w, a), of_realm(w, b));
    let tenets = fa.and_then(|f| w.religions.get(f as usize)).map_or(0, |r| r.tenets);
    let mut p = 1.0;
    match (fa, fb) {
        (Some(x), Some(y)) if x == y => p *= 0.6,
        (Some(_), _) if tenets & Tenet::HolyWar.bit() != 0 => p *= 1.8,
        _ => {}
    }
    if tenets & Tenet::Concord.bit() != 0 {
        p *= 0.6;
    }
    p
}

/// Unrest of a town given its faith and its realm's.
pub fn unrest_factor(w: &World, city: u32, kingdom: u32) -> f32 {
    let mine = w.city(city).and_then(|c| c.religion);
    let state = of_realm(w, kingdom);
    let mut p = 1.0;
    if let (Some(m), Some(s)) = (mine, state) {
        let tolerant = w.religions.get(s as usize).is_some_and(|r| r.tenets & Tenet::Tolerance.bit() != 0);
        if m != s && !tolerant {
            p *= 1.5;
        }
    }
    if mine.and_then(|m| w.religions.get(m as usize)).is_some_and(|r| r.tenets & Tenet::Obedience.bit() != 0) {
        p *= 0.5;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    #[test]
    fn tenets_table_matches_enum() {
        for (i, info) in TENETS.iter().enumerate() {
            assert_eq!(info.t as usize, i, "{}", info.name);
        }
        let mut rng = Rng::new(5);
        for _ in 0..300 {
            let set = draw_tenets(&mut rng, None);
            assert!(set != 0);
            assert!(!(set & Tenet::HolyWar.bit() != 0 && set & Tenet::Concord.bit() != 0));
            let reformed = draw_tenets(&mut rng, Some(set));
            assert!(!(reformed & Tenet::HolyWar.bit() != 0 && reformed & Tenet::Concord.bit() != 0));
        }
    }

    #[test]
    fn faiths_are_born_and_spread() {
        let mut w = World::new(&GenParams { width: 160, height: 120, seed: 12, ..Default::default() });
        w.step_days(25 * crate::world::DAYS_PER_YEAR);
        let towns: Vec<u32> = w.living_cities().map(|c| c.id).collect();
        assert!(towns.len() >= 3);
        // a prophet in the town with most neighbours, and years for the word to travel
        let near = |a: &crate::civ::City, b: &crate::civ::City| (a.cx - b.cx).pow(2) + (a.cy - b.cy).pow(2) <= REACH * REACH;
        let neighbours = |c: &crate::civ::City| w.living_cities().filter(|o| o.id != c.id && near(c, o)).count();
        let big = w.living_cities().filter(|c| c.adults > 0).max_by_key(|c| neighbours(c)).unwrap();
        assert!(neighbours(big) >= 1, "some towns lie close together");
        let big = big.id;
        // a world without faiths yet, so that no rival creed gets in the way
        for c in w.cities.iter_mut().flatten() {
            c.religion = None;
        }
        let faith = found(&mut w, big, None).expect("someone preaches");
        assert!(w.units.iter().any(|u| u.has(Trait::Prophet)));
        // a zealous faith, so that the test does not hang on luck
        w.religions[faith as usize].tenets = Tenet::Proselytism.bit();
        for _ in 0..60 {
            w.tick = ((w.year() + 1) * crate::world::DAYS_PER_YEAR + 270) * crate::world::TICKS_PER_DAY;
            spread(&mut w);
            census(&mut w);
        }
        assert!(w.religions[faith as usize].cities >= 2, "the faith reached other towns");
        assert!(w.chronicle.iter().any(|e| e.kind == LogKind::Faith));
    }
}
