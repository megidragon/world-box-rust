//! Epidemics. Crowded towns now and then breed a disease that passes from
//! person to person: in the streets, aboard ships, with marching armies.
//! The sick slow down and rest; some die; those who recover are immune.

use serde::{Deserialize, Serialize};

use crate::events::LogKind;
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::rng::Rng;
use crate::species::{self, SpeciesId};
use crate::unit::Unit;
use crate::world::World;

/// Days between two rounds of contagion and recovery.
pub const ROUND: u64 = 10;
/// Reach of contagion, in tiles.
const CONTACT: f32 = 1.6;
/// Towns smaller than this rarely breed diseases.
const CROWD: u32 = 30;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Disease {
    pub id: u32,
    pub name: String,
    /// "la" or "el".
    pub article: String,
    /// People it was born among; it catches others less easily.
    pub species: SpeciesId,
    /// Chance per round that a contact catches it.
    pub contagion: f32,
    /// Chance per round that a patient dies.
    pub lethality: f32,
    /// Ticks the illness lasts.
    pub duration: u16,
    pub origin: String,
    pub started: u64,
    pub cases: u32,
    pub deaths: u32,
    pub active: u32,
    pub over: Option<u64>,
}

impl Disease {
    /// "la tos negra", for running text.
    pub fn called(&self) -> String {
        format!("{} {}", self.article, self.name)
    }
}

fn disease_name(rng: &mut Rng) -> (&'static str, String) {
    const NOUNS: [(&str, bool); 6] = [("Fiebre", true), ("Tos", true), ("Peste", true), ("Mal", false), ("Calentura", true), ("Sarna", true)];
    const FEM: [&str; 7] = ["negra", "gris", "roja", "amarilla", "pálida", "verde", "del pantano"];
    const MASC: [&str; 7] = ["negro", "gris", "rojo", "amarillo", "pálido", "verde", "del pantano"];
    let (noun, fem) = *rng.pick(&NOUNS);
    let adj = if fem { *rng.pick(&FEM) } else { *rng.pick(&MASC) };
    let article = if fem { "la" } else { "el" };
    (article, format!("{} {adj}", noun.to_lowercase()))
}

/// A new disease born among `species` at `place`.
pub fn new_disease(w: &mut World, species: SpeciesId, place: &str) -> u32 {
    let (article, name) = loop {
        let (a, n) = disease_name(&mut w.rng);
        if !w.diseases.iter().any(|d| d.name == n && d.over.is_none()) {
            break (a, n);
        }
    };
    let id = w.diseases.len() as u32;
    let disease = Disease {
        id,
        name,
        article: article.to_string(),
        species,
        contagion: w.rng.range_f32(0.04, 0.12),
        lethality: w.rng.range_f32(0.002, 0.012),
        duration: w.rng.range(150, 320) as u16,
        origin: place.to_string(),
        started: w.day(),
        cases: 0,
        deaths: 0,
        active: 0,
        over: None,
    };
    w.diseases.push(disease);
    id
}

#[inline]
fn immune_bit(disease: u32) -> u64 {
    1 << (disease % 64)
}

/// Can this creature catch the disease?
pub fn susceptible(u: &Unit, disease: u32) -> bool {
    species::is_sapient(u.species) && u.illness == 0 && u.immune & immune_bit(disease) == 0
}

/// Makes a creature sick. False if it cannot catch it.
pub fn infect(w: &mut World, idx: u32, disease: u32) -> bool {
    let Some(duration) = w.diseases.get(disease as usize).map(|d| d.duration) else { return false };
    let Some(u) = w.units.get_idx_mut(idx) else { return false };
    if !susceptible(u, disease) {
        return false;
    }
    u.illness = disease + 1;
    u.illness_left = duration;
    let d = &mut w.diseases[disease as usize];
    d.cases += 1;
    d.active += 1;
    if d.over.is_some() {
        d.over = None;
    }
    true
}

/// Heals a creature and leaves it immune to what it had.
pub fn cure(u: &mut Unit) {
    if u.illness > 0 {
        u.immune |= immune_bit(u.illness - 1);
        u.illness = 0;
        u.illness_left = 0;
    }
}

/// Once a day: a yearly chance of new plagues, and every few days the sick
/// pass it on, recover or die.
pub fn update(w: &mut World) {
    if w.day_of_year() == 300 && w.laws.get(Law::Diseases) {
        outbreaks(w);
    }
    if w.day() % ROUND == 3 {
        spread(w);
    }
}

/// Large, crowded towns may breed a new disease.
fn outbreaks(w: &mut World) {
    let towns: Vec<(u32, u32, SpeciesId, String, i32, i32)> =
        w.living_cities().filter(|c| c.pop >= CROWD).map(|c| (c.id, c.pop, c.species, c.name.clone(), c.cx, c.cy)).collect();
    for (cid, pop, species, name, x, y) in towns {
        let crowding = pop as f32 / CROWD as f32;
        // drains and clean water keep most plagues away
        let clean = if lore::city_knows(w, cid, Lore::Sanitation) { 0.35 } else { 1.0 };
        if !w.rng.chance(0.012 * crowding * clean) {
            continue;
        }
        let disease = new_disease(w, species, &name);
        let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
        let mut sick = 0;
        for _ in 0..12 {
            if sick >= 3 || members.is_empty() {
                break;
            }
            let idx = members[w.rng.below(members.len() as u32) as usize];
            if infect(w, idx, disease) {
                sick += 1;
            }
        }
        if sick > 0 {
            let called = w.diseases[disease as usize].called();
            w.log(LogKind::Disaster, format!("Brota {called} en {name}"), x, y);
        }
    }
}

/// One round of contagion, deaths and recoveries.
fn spread(w: &mut World) {
    let sick: Vec<(u32, u32, f32, f32)> = w.units.iter().filter(|u| u.illness > 0).map(|u| (u.id.idx, u.illness - 1, u.x, u.y)).collect();
    if sick.is_empty() {
        return;
    }
    let mut caught: Vec<(u32, u32)> = Vec::new();
    if w.laws.get(Law::Diseases) {
        for &(idx, disease, x, y) in &sick {
            let Some(d) = w.diseases.get(disease as usize) else { continue };
            let (contagion, home) = (d.contagion, d.species);
            let mut near: Vec<(u32, bool)> = Vec::new();
            w.spatial.for_each_near(x, y, CONTACT, |o| {
                if o == idx {
                    return;
                }
                if let Some(u) = w.units.get_idx(o) {
                    if susceptible(u, disease) && u.dist2(x, y) <= CONTACT * CONTACT {
                        near.push((o, u.species == home));
                    }
                }
            });
            for (o, kin) in near {
                let clean = w.units.get_idx(o).and_then(|u| u.kingdom).is_some_and(|k| lore::knows(w, k, Lore::Sanitation));
                if w.rng.chance(contagion * if kin { 1.0 } else { 0.3 } * if clean { 0.6 } else { 1.0 }) {
                    caught.push((o, disease));
                }
            }
        }
    }
    for (o, disease) in caught {
        infect(w, o, disease);
    }
    for (idx, disease, _, _) in sick {
        let Some(lethality) = w.diseases.get(disease as usize).map(|d| d.lethality) else { continue };
        // healers who know medicine save half and cure sooner
        let healed = w.units.get_idx(idx).and_then(|u| u.kingdom).is_some_and(|k| lore::knows(w, k, Lore::Medicine));
        let dies = w.rng.chance(lethality * if healed { 0.5 } else { 1.0 });
        let Some(u) = w.units.get_idx_mut(idx) else { continue };
        if dies {
            u.dead = true;
            u.hp = 0;
            w.diseases[disease as usize].deaths += 1;
            continue;
        }
        u.illness_left = u.illness_left.saturating_sub(ROUND as u16 * if healed { 3 } else { 2 } / 2);
        if u.illness_left == 0 {
            cure(u);
        }
    }
    // tally, and close the epidemics that burnt out
    let mut active = vec![0u32; w.diseases.len()];
    for u in w.units.iter() {
        if let Some(n) = (u.illness > 0).then(|| active.get_mut(u.illness as usize - 1)).flatten() {
            *n += 1;
        }
    }
    let now = w.day();
    let mut ended = Vec::new();
    for (d, &n) in w.diseases.iter_mut().zip(&active) {
        d.active = n;
        if n == 0 && d.over.is_none() && d.cases > 0 {
            d.over = Some(now);
            if d.cases >= 8 {
                ended.push((d.called(), d.cases, d.deaths));
            }
        }
    }
    for (called, cases, deaths) in ended {
        w.log(LogKind::Info, format!("Remite {called}: {cases} enfermos, {deaths} muertos"), 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_LAND;

    fn crowd(n: usize) -> World {
        let mut w = World::empty(48, 48, 2);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        for k in 0..n {
            w.spawn_unit(species::HUMAN, 20 + (k % 6) as i32, 20 + (k / 6) as i32, 25.0);
        }
        w
    }

    #[test]
    fn sickness_spreads_by_contact_and_leaves_immunity() {
        let mut w = crowd(30);
        let d = new_disease(&mut w, species::HUMAN, "Prueba");
        w.diseases[d as usize].contagion = 0.5;
        w.diseases[d as usize].lethality = 0.0;
        let first = w.units.iter().next().unwrap().id.idx;
        assert!(infect(&mut w, first, d));
        assert!(!infect(&mut w, first, d), "no catching it twice at once");
        for _ in 0..200 {
            w.spatial.rebuild(&w.units);
            w.tick += 1;
            if w.tick % ROUND == 3 {
                spread(&mut w);
            }
        }
        let dis = &w.diseases[d as usize];
        assert!(dis.cases > 5, "it spread: {} cases", dis.cases);
        // after the illness runs its course, everyone who had it is immune
        for _ in 0..400 {
            w.spatial.rebuild(&w.units);
            w.tick += 1;
            if w.tick % ROUND == 3 {
                spread(&mut w);
            }
        }
        assert_eq!(w.diseases[d as usize].active, 0);
        assert!(w.diseases[d as usize].over.is_some());
        let immune = w.units.iter().filter(|u| u.immune & immune_bit(d) != 0).count();
        assert_eq!(immune as u32, w.diseases[d as usize].cases);
    }

    #[test]
    fn deadly_diseases_kill() {
        let mut w = crowd(12);
        let d = new_disease(&mut w, species::HUMAN, "Prueba");
        w.diseases[d as usize].lethality = 0.5;
        let ids: Vec<u32> = w.units.iter().map(|u| u.id.idx).collect();
        for idx in ids {
            infect(&mut w, idx, d);
        }
        for _ in 0..60 {
            w.spatial.rebuild(&w.units);
            w.tick += 1;
            if w.tick % ROUND == 3 {
                spread(&mut w);
            }
        }
        assert!(w.diseases[d as usize].deaths > 0);
    }
}
