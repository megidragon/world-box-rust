//! The nature of each lineage: what its kind of body is made for. Unlike
//! the traits each creature inherits from its parents, a nature belongs to
//! the whole lineage: every member shares it, and it is handed down when the
//! lineage branches, now and then with one more that suits the land where
//! the new lineage took shape, or one fewer.

use serde::{Deserialize, Serialize};

use crate::laws::Law;
use crate::species::{self, SpeciesId};
use crate::terrain::{Biome, Terrain};
use crate::world::World;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nature {
    Woolly,
    Thickskin,
    Venomous,
    Wakeful,
    Drowsy,
    Litters,
    Pack,
    Clever,
    Fierce,
    Skittish,
    Amphibious,
    Hardy,
}

pub const NATURE_COUNT: usize = 12;

pub struct NatureInfo {
    pub n: Nature,
    pub name: &'static str,
    pub desc: &'static str,
    pub opposite: Option<Nature>,
}

const fn info(n: Nature, name: &'static str, desc: &'static str, opposite: Option<Nature>) -> NatureInfo {
    NatureInfo { n, name, desc, opposite }
}

/// In the same order as [`Nature`].
pub const NATURES: [NatureInfo; NATURE_COUNT] = [
    info(Nature::Woolly, "Lanudo", "El frío del invierno no lo hiela.", None),
    info(Nature::Thickskin, "Piel dura", "Recibe un 15 % menos de daño.", None),
    info(Nature::Venomous, "Venenoso", "Sus golpes envenenan.", None),
    info(Nature::Wakeful, "Desvelado", "Se cansa mucho más despacio.", Some(Nature::Drowsy)),
    info(Nature::Drowsy, "Dormilón", "Se cansa antes, pero el sueño lo cura.", Some(Nature::Wakeful)),
    info(Nature::Litters, "Camadas", "Tiene más crías y se multiplica antes.", None),
    info(Nature::Pack, "Manada", "Si atacan a uno, los suyos acuden.", None),
    info(Nature::Clever, "Astuto", "Trabaja mejor; si es animal, gana ingenio con las generaciones.", None),
    info(Nature::Fierce, "Fiero", "Golpea un 20 % más fuerte.", Some(Nature::Skittish)),
    info(Nature::Skittish, "Huidizo", "Más rápido, y antes huye que pelea.", Some(Nature::Fierce)),
    info(Nature::Amphibious, "Anfibio", "No se ahoga en el agua.", None),
    info(Nature::Hardy, "Resistente", "El veneno no le hace nada y el fuego, la mitad.", None),
];

impl Nature {
    pub const ALL: [Nature; NATURE_COUNT] = [
        Nature::Woolly,
        Nature::Thickskin,
        Nature::Venomous,
        Nature::Wakeful,
        Nature::Drowsy,
        Nature::Litters,
        Nature::Pack,
        Nature::Clever,
        Nature::Fierce,
        Nature::Skittish,
        Nature::Amphibious,
        Nature::Hardy,
    ];

    #[inline]
    pub fn bit(self) -> u16 {
        1 << self as u16
    }

    #[inline]
    pub fn info(self) -> &'static NatureInfo {
        &NATURES[self as usize]
    }
}

pub fn natures_of(set: u16) -> impl Iterator<Item = Nature> {
    Nature::ALL.into_iter().filter(move |n| set & n.bit() != 0)
}

/// What a species is made for before any of its lineages branches off.
pub fn inborn(sp: SpeciesId) -> u16 {
    use species::*;
    use Nature::*;
    let list: &[Nature] = match sp {
        SYLVAN => &[Wakeful],
        STONEBORN => &[Thickskin],
        SAURIAN => &[Hardy],
        NIVAL => &[Woolly],
        TIDEFOLK => &[Amphibious],
        SHEEP => &[Woolly],
        RABBIT => &[Litters, Skittish],
        WOLF => &[Pack],
        BEAR => &[Drowsy, Woolly],
        DEER => &[Skittish],
        GOAT => &[Hardy],
        CAMEL => &[Hardy, Wakeful],
        FOX => &[Clever, Skittish],
        EAGLE => &[Wakeful],
        CRAB => &[Thickskin],
        FISH => &[Litters],
        SHARK => &[Fierce],
        HOWLER => &[Pack, Clever],
        SHAGGY => &[Drowsy, Woolly, Clever],
        BURROWER => &[Litters, Clever],
        VIXEN => &[Clever, Skittish],
        HORNET => &[Venomous],
        _ => &[],
    };
    list.iter().fold(0, |s, n| s | n.bit())
}

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub bits: u16,
    /// How near the lineage is to waking up as a people, in hundredths (see
    /// `awakening`).
    pub wits: u16,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Natures {
    /// By lineage id.
    list: Vec<Entry>,
    /// Natures lineages gained and lost on branching.
    pub gained: u32,
    pub lost: u32,
    /// Lineages of beasts that woke up as peoples (see `awakening`).
    pub awakened: u32,
}

impl Natures {
    pub fn entry(&self, lineage: u32) -> Option<&Entry> {
        self.list.get(lineage as usize)
    }
}

/// Makes sure every lineage has its entry: roots take their species' nature,
/// branches their parent's (old worlds knew no natures).
pub fn fill(w: &mut World) {
    while w.natures.list.len() < w.lineages.len() {
        let l = &w.lineages[w.natures.list.len()];
        let bits = match l.parent.and_then(|p| w.natures.list.get(p as usize)) {
            Some(p) => p.bits,
            None => inborn(l.species),
        };
        w.natures.list.push(Entry { bits, wits: 0 });
    }
}

/// The natures of a lineage, as they weigh on its members: none while the
/// law of natures is off.
#[inline]
pub fn of(w: &World, lineage: u32) -> u16 {
    if !w.laws.get(Law::Natures) {
        return 0;
    }
    stored(w, lineage)
}

/// The natures of a lineage, whether or not they weigh on anything.
pub fn stored(w: &World, lineage: u32) -> u16 {
    match w.natures.list.get(lineage as usize) {
        Some(e) => e.bits,
        None => w.lineages.get(lineage as usize).map_or(0, |l| inborn(l.species)),
    }
}

#[inline]
pub fn has(w: &World, lineage: u32, n: Nature) -> bool {
    of(w, lineage) & n.bit() != 0
}

pub fn entry_mut(w: &mut World, lineage: u32) -> Option<&mut Entry> {
    fill(w);
    w.natures.list.get_mut(lineage as usize)
}

/// A new lineage takes after its parent, and may change with the land.
pub fn inherit(w: &mut World, child: u32, parent: u32) {
    fill(w);
    let (bits, wits) = w.natures.list.get(parent as usize).map_or((0, 0), |e| (e.bits, e.wits));
    let (x, y) = w.lineages.get(child as usize).map_or((0, 0), |l| (l.x, l.y));
    let mut bits = bits;
    if w.rng.chance(0.5)
        && let Some(n) = suited(w, x, y, bits)
    {
        bits = with(bits, n);
        w.natures.gained += 1;
    }
    if bits != 0 && w.rng.chance(0.2) {
        let have: Vec<Nature> = natures_of(bits).collect();
        let n = *w.rng.pick(&have);
        bits &= !n.bit();
        w.natures.lost += 1;
    }
    if let Some(e) = w.natures.list.get_mut(child as usize) {
        *e = Entry { bits, wits };
    }
}

/// Adds a nature, dropping its opposite.
pub fn with(bits: u16, n: Nature) -> u16 {
    let bits = match n.info().opposite {
        Some(o) => bits & !o.bit(),
        None => bits,
    };
    bits | n.bit()
}

/// A nature the land around (x, y) favours, that the lineage lacks.
fn suited(w: &mut World, x: i32, y: i32, bits: u16) -> Option<Nature> {
    let g = &w.grid;
    if !g.in_bounds(x, y) {
        return None;
    }
    let i = g.idx(x, y);
    let mut options = Vec::new();
    match g.biome[i] {
        Biome::Cold => options.extend([Nature::Woolly, Nature::Drowsy]),
        Biome::Arid | Biome::Savanna => options.extend([Nature::Hardy, Nature::Wakeful]),
        Biome::Marsh => options.extend([Nature::Amphibious, Nature::Venomous]),
        Biome::Lush => options.extend([Nature::Venomous, Nature::Litters]),
        Biome::Radiant => options.extend([Nature::Clever, Nature::Wakeful]),
        Biome::Blossom => options.extend([Nature::Litters, Nature::Clever]),
        Biome::Temperate => options.extend([Nature::Pack, Nature::Litters]),
    }
    if matches!(g.terrain_i(i), Terrain::Mountain | Terrain::Hills) {
        options.extend([Nature::Thickskin, Nature::Hardy]);
    }
    let near_water = (-3..=3).any(|dy: i32| (-3..=3).any(|dx: i32| g.in_bounds(x + dx, y + dy) && g.is_water_i(g.idx(x + dx, y + dy))));
    if near_water {
        options.push(Nature::Amphibious);
    }
    // a hard life breeds fighters or runners
    options.extend([Nature::Fierce, Nature::Skittish, Nature::Clever]);
    options.retain(|n| bits & n.bit() == 0);
    (!options.is_empty()).then(|| *w.rng.pick(&options))
}

// ---------------------------------------------------------------- effects

/// How fast the lineage tires, relative to usual.
pub fn drowsiness(w: &World, lineage: u32) -> f32 {
    let bits = of(w, lineage);
    if bits & Nature::Wakeful.bit() != 0 {
        0.6
    } else if bits & Nature::Drowsy.bit() != 0 {
        1.5
    } else {
        1.0
    }
}

/// Thick fur against the cold.
pub fn furred(w: &World, lineage: u32) -> bool {
    has(w, lineage, Nature::Woolly)
}

/// How hard its members hit.
pub fn might(w: &World, lineage: u32) -> f32 {
    if has(w, lineage, Nature::Fierce) { 1.2 } else { 1.0 }
}

/// How much of a blow its members feel.
pub fn hide(w: &World, lineage: u32) -> f32 {
    if has(w, lineage, Nature::Thickskin) { 0.85 } else { 1.0 }
}

/// How fast its members go.
pub fn pace(w: &World, lineage: u32) -> f32 {
    if has(w, lineage, Nature::Skittish) { 1.1 } else { 1.0 }
}

/// How well its members work.
pub fn knack(w: &World, lineage: u32) -> f32 {
    if has(w, lineage, Nature::Clever) { 1.1 } else { 1.0 }
}

/// How fast it breeds: big litters for beasts, more children for peoples.
pub fn fertility(w: &World, lineage: u32, sapient: bool) -> f32 {
    match (has(w, lineage, Nature::Litters), sapient) {
        (true, true) => 1.15,
        (true, false) => 1.5,
        _ => 1.0,
    }
}

/// A short name for the natures of a lineage, for the interface: "Lanudo,
/// Manada".
pub fn describe(bits: u16) -> String {
    let v: Vec<&str> = natures_of(bits).map(|n| n.info().name).collect();
    if v.is_empty() { "Ninguna en particular".to_string() } else { v.join(", ") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genetics;
    use crate::terrain::H_LAND;

    #[test]
    fn natures_table_is_in_order() {
        assert!(Nature::ALL.iter().enumerate().all(|(i, n)| *n as usize == i && n.info().n == *n));
        for n in Nature::ALL {
            if let Some(o) = n.info().opposite {
                assert_eq!(o.info().opposite, Some(n));
            }
        }
        assert_eq!(with(Nature::Wakeful.bit(), Nature::Drowsy), Nature::Drowsy.bit());
    }

    #[test]
    fn lineages_take_after_their_parents() {
        let mut w = World::empty(48, 32, 9);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        fill(&mut w);
        let wolves = genetics::root(&w.lineages, species::WOLF);
        assert!(has(&w, wolves, Nature::Pack));
        assert_eq!(drowsiness(&w, genetics::root(&w.lineages, species::BEAR)), 1.5);
        // a branch keeps most of what its parent had
        let mut kept = 0;
        for _ in 0..40 {
            let mut child = w.lineages[wolves as usize].clone();
            child.id = w.lineages.len() as u32;
            child.parent = Some(wolves);
            w.lineages.push(child.clone());
            fill(&mut w);
            inherit(&mut w, child.id, wolves);
            kept += has(&w, child.id, Nature::Pack) as u32;
        }
        assert!(kept >= 24, "kept {kept} of 40");
        assert!(w.natures.gained > 0);
    }
}
