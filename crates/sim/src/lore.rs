//! Knowledge. Every realm gathers lore year after year from its towns
//! (more with temples, markets, workshops and trading partners) and spends
//! it on discoveries: two dozen crafts and arts in five tiers, each with a
//! real use. What other realms already know is easier to learn; rebels
//! keep what their old realm knew, and conquerors may learn from the
//! towns they take. The more a realm knows, the later the age it lives in.

use crate::civ::BuildingKind;
use crate::events::LogKind;
use crate::laws::Law;
use crate::species::{self, SpeciesId};
use crate::trade;
use crate::world::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lore {
    Pottery,
    Plough,
    Masonry,
    Writing,
    Sailing,
    Ironwork,
    Medicine,
    Coinage,
    Astronomy,
    Architecture,
    Law,
    Cartography,
    Wheel,
    Husbandry,
    Irrigation,
    Forestry,
    Archery,
    Sanitation,
    Tactics,
    Diplomacy,
    Fortification,
    LightningRod,
    Gunpowder,
    Printing,
}

pub const COUNT: usize = 24;

impl Lore {
    #[inline]
    pub fn bit(self) -> u32 {
        1 << self as u32
    }

    pub fn info(self) -> &'static LoreInfo {
        &LORE[self as usize]
    }
}

pub struct LoreInfo {
    pub lore: Lore,
    pub name: &'static str,
    /// For running text: "domina la escritura".
    pub called: &'static str,
    pub desc: &'static str,
    pub tier: u8,
    pub needs: &'static [Lore],
}

const fn lore(lore: Lore, name: &'static str, called: &'static str, desc: &'static str, tier: u8, needs: &'static [Lore]) -> LoreInfo {
    LoreInfo { lore, name, called, desc, tier, needs }
}

/// In the same order as [`Lore`].
pub const LORE: [LoreInfo; COUNT] = [
    lore(Lore::Pottery, "Alfarería", "la alfarería", "Vasijas para guardar: cabe un 15 % más de comida.", 0, &[]),
    lore(Lore::Plough, "Arado", "el arado", "Los campos se trabajan un 20 % más deprisa.", 0, &[]),
    lore(Lore::Masonry, "Cantería", "la cantería", "Se construye un 20 % más deprisa.", 0, &[]),
    lore(Lore::Writing, "Escritura", "la escritura", "El saber se acumula un 25 % más deprisa.", 1, &[Lore::Pottery]),
    lore(Lore::Sailing, "Navegación", "la navegación", "Los barcos van un 20 % más rápido y las barcas pescan más.", 1, &[]),
    lore(Lore::Ironwork, "Herrería", "la herrería", "Permite forjar espadas de hierro y cotas de malla (con un taller).", 1, &[Lore::Masonry]),
    lore(Lore::Medicine, "Medicina", "la medicina", "Las enfermedades matan la mitad y se curan antes.", 1, &[Lore::Pottery]),
    lore(Lore::Coinage, "Moneda", "la moneda", "Los mercados recaudan un 50 % más y el comercio rinde más.", 2, &[Lore::Writing]),
    lore(Lore::Astronomy, "Astronomía", "la astronomía", "Un calendario para sembrar: mejores cosechas y menos daño del invierno.", 2, &[Lore::Writing]),
    lore(Lore::Architecture, "Arquitectura", "la arquitectura", "Cada casa aloja a una persona más, y los puentes llegan el doble de lejos, incluso sobre el mar.", 2, &[Lore::Masonry]),
    lore(Lore::Law, "Leyes", "las leyes", "Las provincias se rebelan mucho menos.", 3, &[Lore::Coinage]),
    lore(Lore::Cartography, "Cartografía", "la cartografía", "Las rutas comerciales llegan un 30 % más lejos.", 3, &[Lore::Sailing, Lore::Astronomy]),
    lore(Lore::Wheel, "Rueda", "la rueda", "Las caravanas van un 25 % más rápido y cargan la mitad más.", 0, &[]),
    lore(Lore::Husbandry, "Ganadería", "la ganadería", "Los rebaños que pastan junto a la ciudad dan leche y queso.", 0, &[]),
    lore(Lore::Irrigation, "Riego", "el riego", "Cosechas mejores, sobre todo en tierras áridas y de sabana.", 1, &[Lore::Plough]),
    lore(Lore::Forestry, "Silvicultura", "la silvicultura", "Replantan lo que talan: el bosque ni se agota ni se enfada.", 1, &[Lore::Plough]),
    lore(Lore::Archery, "Arquería", "la arquería", "Las torres disparan más lejos y la mitad más deprisa.", 1, &[]),
    lore(Lore::Sanitation, "Saneamiento", "el saneamiento", "Brotan muchas menos enfermedades y se contagian peor.", 2, &[Lore::Medicine, Lore::Masonry]),
    lore(Lore::Tactics, "Táctica", "la táctica", "Sus guerreros golpean un 20 % más fuerte.", 2, &[Lore::Ironwork]),
    lore(Lore::Diplomacy, "Diplomacia", "la diplomacia", "Los demás reinos los miran mejor: menos guerras y más alianzas.", 2, &[Lore::Writing]),
    lore(Lore::Fortification, "Fortificación", "la fortificación", "Sus ciudades resisten los asedios casi el doble.", 3, &[Lore::Architecture]),
    lore(Lore::LightningRod, "Pararrayos", "el pararrayos", "Las tormentas no queman sus tierras ni dañan sus casas.", 3, &[Lore::Astronomy, Lore::Ironwork]),
    lore(Lore::Gunpowder, "Pólvora", "la pólvora", "Sus ejércitos rinden las ciudades el doble de rápido.", 4, &[Lore::Tactics]),
    lore(Lore::Printing, "Imprenta", "la imprenta", "El saber se acumula un 30 % más deprisa, y lo ajeno cuesta la mitad.", 4, &[Lore::Law]),
];

pub const ALL: [Lore; COUNT] = [
    Lore::Pottery,
    Lore::Plough,
    Lore::Masonry,
    Lore::Writing,
    Lore::Sailing,
    Lore::Ironwork,
    Lore::Medicine,
    Lore::Coinage,
    Lore::Astronomy,
    Lore::Architecture,
    Lore::Law,
    Lore::Cartography,
    Lore::Wheel,
    Lore::Husbandry,
    Lore::Irrigation,
    Lore::Forestry,
    Lore::Archery,
    Lore::Sanitation,
    Lore::Tactics,
    Lore::Diplomacy,
    Lore::Fortification,
    Lore::LightningRod,
    Lore::Gunpowder,
    Lore::Printing,
];

/// Lore a discovery costs, by tier.
const COST: [f32; TIERS] = [30.0, 75.0, 140.0, 230.0, 360.0];
pub const TIERS: usize = 5;

pub const AGES: [&str; 4] = ["Edad de los Fundadores", "Edad de los Artesanos", "Edad de los Sabios", "Edad de Oro"];

/// The age of a realm that knows these discoveries.
pub fn age(known: u32) -> usize {
    match known.count_ones() {
        0..=3 => 0,
        4..=9 => 1,
        10..=17 => 2,
        _ => 3,
    }
}

pub fn knows(w: &World, kingdom: u32, l: Lore) -> bool {
    w.kingdom(kingdom).is_some_and(|k| k.known & l.bit() != 0)
}

pub fn city_knows(w: &World, city: u32, l: Lore) -> bool {
    w.city(city).is_some_and(|c| knows(w, c.kingdom, l))
}

/// Discoveries a realm could work on now.
pub fn available(known: u32) -> impl Iterator<Item = Lore> {
    ALL.into_iter().filter(move |l| known & l.bit() == 0 && l.info().needs.iter().all(|n| known & n.bit() != 0))
}

/// What each people is drawn to.
fn leaning(species: SpeciesId, l: Lore) -> f32 {
    let liked: &[Lore] = match species {
        species::HUMAN => &[Lore::Plough, Lore::Coinage, Lore::Law, Lore::Sailing, Lore::Wheel, Lore::Diplomacy, Lore::Printing],
        species::SYLVAN => &[Lore::Medicine, Lore::Astronomy, Lore::Writing, Lore::Forestry, Lore::Archery, Lore::Sanitation],
        species::STONEBORN => &[Lore::Masonry, Lore::Ironwork, Lore::Architecture, Lore::Fortification, Lore::Gunpowder, Lore::LightningRod],
        species::NIVAL => &[Lore::Husbandry, Lore::Medicine, Lore::Ironwork, Lore::Wheel, Lore::Tactics, Lore::Law],
        species::TIDEFOLK => &[Lore::Sailing, Lore::Pottery, Lore::Cartography, Lore::Astronomy, Lore::Diplomacy, Lore::Coinage],
        _ => &[Lore::Ironwork, Lore::Sailing, Lore::Cartography, Lore::Irrigation, Lore::Husbandry, Lore::Tactics],
    };
    if liked.contains(&l) { 2.5 } else { 1.0 }
}

/// What a discovery costs a realm: less if others already know it.
pub fn cost(w: &World, kingdom: u32, l: Lore) -> f32 {
    let spread = w.living_kingdoms().any(|k| k.id != kingdom && k.known & l.bit() != 0);
    let borrowed = if knows(w, kingdom, Lore::Printing) { 0.5 } else { 0.75 };
    // a treatise to learn it from saves a good part of the work
    let taught = if crate::books::explains(w, kingdom, l) { 0.85 } else { 1.0 };
    COST[l.info().tier as usize] * if spread { borrowed } else { 1.0 } * taught
}

/// Lore a realm gathers in a year.
pub fn yearly_gain(w: &World, kingdom: u32) -> f32 {
    let mut gain = 0.0;
    for c in w.living_cities().filter(|c| c.kingdom == kingdom) {
        gain += c.pop as f32 * 0.05 + c.tier as f32;
        for b in c.buildings.iter().filter_map(|&b| w.building(b)).filter(|b| b.done()) {
            gain += match b.kind {
                BuildingKind::Temple | BuildingKind::Market => 1.0,
                BuildingKind::Workshop => 1.5,
                _ => 0.0,
            };
        }
    }
    gain += crate::books::learning(w, kingdom);
    let partners = w.living_kingdoms().filter(|k| trade::partners(w, kingdom, k.id)).count();
    gain *= 1.0 + 0.1 * partners as f32;
    if knows(w, kingdom, Lore::Writing) {
        gain *= 1.25;
    }
    if knows(w, kingdom, Lore::Printing) {
        gain *= 1.3;
    }
    if crate::wonders::owns(w, kingdom, crate::wonders::Wonder::Library) {
        gain *= 1.5;
    }
    gain
}

pub fn update(w: &mut World) {
    if w.day_of_year() != 120 || !w.laws.get(Law::Knowledge) {
        return;
    }
    let realms: Vec<u32> = w.living_kingdoms().map(|k| k.id).collect();
    for kid in realms {
        study(w, kid);
    }
}

/// A year of study for one realm.
fn study(w: &mut World, kid: u32) {
    let gain = yearly_gain(w, kid);
    let Some((known, studying, species)) = w.kingdom(kid).map(|k| (k.known, k.studying, k.species)) else { return };
    let topic = match studying.and_then(|t| ALL.get(t as usize).copied()).filter(|l| known & l.bit() == 0) {
        Some(l) => l,
        None => {
            let options: Vec<(Lore, f32)> = available(known).map(|l| (l, leaning(species, l) / (1.0 + l.info().tier as f32))).collect();
            if options.is_empty() {
                return;
            }
            let total: f32 = options.iter().map(|o| o.1).sum();
            let mut r = w.rng.f32() * total;
            let mut pick = options[0].0;
            for (l, weight) in options {
                r -= weight;
                if r <= 0.0 {
                    pick = l;
                    break;
                }
            }
            pick
        }
    };
    let price = cost(w, kid, topic);
    let k = w.kingdom_mut(kid).unwrap();
    k.studying = Some(topic as u8);
    k.lore += gain;
    if k.lore >= price {
        k.lore -= price;
        k.studying = None;
        discover(w, kid, topic);
    }
}

/// A realm learns something; the chronicle notes the first to do so and
/// every new age.
pub fn discover(w: &mut World, kid: u32, l: Lore) {
    let first = !w.living_kingdoms().any(|k| k.known & l.bit() != 0);
    let Some(k) = w.kingdom_mut(kid) else { return };
    let before = age(k.known);
    k.known |= l.bit();
    let after = age(k.known);
    let name = k.name.clone();
    let place = k.capital.and_then(|c| w.city(c)).map_or((0, 0), |c| (c.cx, c.cy));
    if first {
        w.log(LogKind::Civ, format!("{name} es el primer reino que domina {}", l.info().called), place.0, place.1);
    }
    if after > before {
        w.log(LogKind::Civ, format!("{name} entra en la {}", AGES[after]), place.0, place.1);
    }
}

/// The gods whisper a discovery to a realm. False if it is not ready for it.
pub fn inspire(w: &mut World, kid: u32, l: Lore) -> bool {
    let Some(k) = w.kingdom(kid).filter(|k| available(k.known).any(|a| a == l)) else { return false };
    let text = format!("Los dioses inspiran a {}: ya domina {}", k.name, l.info().called);
    let place = k.capital.and_then(|c| w.city(c)).map_or((0, 0), |c| (c.cx, c.cy));
    w.log(LogKind::Civ, text, place.0, place.1);
    discover(w, kid, l);
    if let Some(k) = w.kingdom_mut(kid).filter(|k| k.studying == Some(l as u8)) {
        k.studying = None;
    }
    true
}

/// Taking a town of a realm that knew more teaches the victors something.
pub fn learn_by_conquest(w: &mut World, loser: u32, victor: u32) {
    let (Some(lk), Some(vk)) = (w.kingdom(loser).map(|k| k.known), w.kingdom(victor).map(|k| k.known)) else { return };
    let new: Vec<Lore> = ALL.into_iter().filter(|l| lk & l.bit() != 0 && vk & l.bit() == 0 && l.info().needs.iter().all(|n| vk & n.bit() != 0)).collect();
    if new.is_empty() || !w.rng.chance(0.5) {
        return;
    }
    let l = new[w.rng.below(new.len() as u32) as usize];
    discover(w, victor, l);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::terrain::H_LAND;

    fn realm() -> (World, u32, u32) {
        let mut w = World::empty(64, 48, 8);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let id = w.spawn_unit(species::HUMAN, 30, 24, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 30, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        let kid = w.city(cid).unwrap().kingdom;
        (w, kid, cid)
    }

    #[test]
    fn table_matches_enum_order_and_needs_come_first() {
        for (i, info) in LORE.iter().enumerate() {
            assert_eq!(info.lore as usize, i, "{}", info.name);
            assert_eq!(ALL[i], info.lore);
            for n in info.needs {
                assert!(n.info().tier < info.tier, "{} needs {} of a later tier", info.name, n.info().name);
            }
        }
    }

    #[test]
    fn realms_discover_in_order_and_grow_into_new_ages() {
        let (mut w, kid, cid) = realm();
        w.city_mut(cid).unwrap().pop = 60;
        w.city_mut(cid).unwrap().tier = 3;
        for year in 0..700u64 {
            w.tick = (year * crate::world::DAYS_PER_YEAR + 120) * crate::world::TICKS_PER_DAY;
            update(&mut w);
        }
        let known = w.kingdom(kid).unwrap().known;
        assert_eq!(known.count_ones() as usize, COUNT, "a big town learns everything in seven centuries");
        assert_eq!(age(known), 3);
        assert!(w.chronicle.iter().any(|e| e.text.contains("es el primer reino que domina")));
        assert!(w.chronicle.iter().any(|e| e.text.contains("entra en la Edad de Oro")));
    }

    #[test]
    fn nothing_is_learnt_before_what_it_needs() {
        assert!(available(0).all(|l| l.info().tier == 0 || l.info().needs.is_empty()));
        assert!(!available(0).any(|l| l == Lore::Writing));
        assert!(available(Lore::Pottery.bit()).any(|l| l == Lore::Writing));
    }

    #[test]
    fn what_others_know_comes_cheaper_and_conquest_teaches() {
        let (mut w, a, _) = realm();
        let id = w.spawn_unit(species::HUMAN, 10, 10, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let other = civ::found_city(&mut w, &mut founder, 10, 10, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        let b = w.city(other).unwrap().kingdom;
        let fresh = cost(&w, a, Lore::Pottery);
        w.kingdom_mut(b).unwrap().known = Lore::Pottery.bit() | Lore::Plough.bit();
        assert!(cost(&w, a, Lore::Pottery) < fresh);
        let mut learnt = false;
        for _ in 0..20 {
            learn_by_conquest(&mut w, b, a);
            learnt |= w.kingdom(a).unwrap().known != 0;
        }
        assert!(learnt, "taking their towns teaches the victors");
    }

    #[test]
    fn the_gods_can_only_teach_what_a_realm_is_ready_for() {
        let (mut w, kid, _) = realm();
        assert!(!inspire(&mut w, kid, Lore::Writing), "no pots, no letters");
        assert!(inspire(&mut w, kid, Lore::Pottery));
        assert!(!inspire(&mut w, kid, Lore::Pottery), "already known");
        assert!(inspire(&mut w, kid, Lore::Writing));
        assert_eq!(w.kingdom(kid).unwrap().known, Lore::Pottery.bit() | Lore::Writing.bit());
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Los dioses inspiran a")));
    }

    #[test]
    fn printing_makes_learning_cheap() {
        let (mut w, a, _) = realm();
        w.city_mut(0).unwrap().pop = 40;
        let before = yearly_gain(&w, a);
        w.kingdom_mut(a).unwrap().known = Lore::Printing.bit();
        assert!(yearly_gain(&w, a) > before * 1.2);
    }
}
