//! The great beasts. A quake may wake a worm as long as a river, that goes
//! under the ground and opens chasms on its way to swallow towns; giant
//! hives hang deep in the woods and send out their hornets until someone
//! brings them down; a storm that strikes twice in the same place may give
//! birth to a thunderer, a spirit that roams under black clouds hurling
//! bolts. And now and then a monster is born a lord: bigger, stronger and
//! with a name of its own, which the world will remember, and the hand that
//! brings it down too.

use serde::{Deserialize, Serialize};

use crate::civ;
use crate::events::{Event, LogKind};
use crate::laws::Law;
use crate::powers::{self, Power};
use crate::rng::Rng;
use crate::species::{self, Kind, SpeciesId};
use crate::terrain::{Flora, Terrain};
use crate::unit::{FLAG_AWAKE, Unit, UnitId};
use crate::world::World;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lord {
    pub unit: UnitId,
    pub species: SpeciesId,
    pub name: String,
    pub title: String,
    pub born: u64,
    pub died: Option<u64>,
    pub kills: u32,
    pub slayer: Option<String>,
    pub x: i32,
    pub y: i32,
}

impl Lord {
    /// "Brugo el Rompemuros".
    pub fn called(&self) -> String {
        format!("{} {}", self.name, self.title)
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Bestiary {
    pub lords: Vec<Lord>,
    pub worms: u32,
    pub hives: u32,
    pub thunderers: u32,
    pub chasms: u32,
}

/// Chance that a monster called up by a disaster is born a lord.
const LORDLY: f32 = 0.12;
/// How much tougher and stronger a lord is.
const LORD_HP: f32 = 2.5;
pub const LORD_MIGHT: f32 = 1.5;
/// Hornets a hive keeps out at once.
const SWARM: usize = 5;
/// Tiles a worm burrows between two chasms.
const CHASM_EVERY: u64 = 90;

pub fn lord_of(w: &World, id: UnitId) -> Option<&Lord> {
    w.bestiary.lords.iter().rev().find(|l| l.unit == id && l.died.is_none())
}

/// How hard a creature hits, for being a lord.
pub fn might(w: &World, id: UnitId) -> f32 {
    if lord_of(w, id).is_some() { LORD_MIGHT } else { 1.0 }
}

fn lord_name(rng: &mut Rng, sp: SpeciesId) -> (String, &'static str) {
    const START: [&str; 14] = ["Gor", "Brun", "Ul", "Mag", "Thar", "Kru", "Vol", "Zar", "Om", "Gra", "Mor", "Sku", "Hab", "Yr"];
    const END: [&str; 12] = ["go", "dak", "mor", "ith", "oth", "uz", "ak", "rim", "on", "ax", "ul", "esh"];
    let name = format!("{}{}", rng.pick(&START), rng.pick(&END));
    let titles: &[&str] = match sp {
        species::GOLEM => &["el Rompemuros", "Puño de Roca", "el que Camina Montañas"],
        species::OGRE => &["el Tragaovejas", "el Rompehuesos", "Barriga de Hierro"],
        species::SERPENT => &["el Hundenaves", "Anillo del Abismo", "el de las Mil Escamas"],
        species::WORM => &["el Tragapueblos", "Boca de Sima", "el que Hace Temblar"],
        species::THUNDERER => &["Voz del Trueno", "el que Parte el Cielo", "Ojo de la Tormenta"],
        species::EMBERBIRD => &["Ala de Brasa", "el que Incendia", "Pico de Fuego"],
        species::GUARDIAN => &["el Viejo Raíz", "Corteza Negra", "el que No Olvida"],
        species::HIVE => &["el Avispero Negro", "la Colmena Hambrienta", "el Zumbido"],
        _ => &["el Terrible", "el Hambriento", "el Innombrable"],
    };
    (name, rng.pick(titles))
}

/// Makes a monster a lord, with a name and the strength to match.
pub fn crown(w: &mut World, id: UnitId) -> Option<String> {
    let sp = w.units.get(id).filter(|u| species::def(u.species).kind == Kind::Monster)?.species;
    if lord_of(w, id).is_some() {
        return None;
    }
    let (name, title) = lord_name(&mut w.rng, sp);
    let u = w.units.get_mut(id)?;
    u.max_hp = (u.max_hp as f32 * LORD_HP) as i32;
    u.hp = u.max_hp;
    u.name = name.clone();
    let (x, y) = u.tile();
    let (fx, fy) = (u.x, u.y);
    let lord = Lord { unit: id, species: sp, name, title: title.to_string(), born: w.day(), died: None, kills: 0, slayer: None, x, y };
    let called = lord.called();
    w.bestiary.lords.push(lord);
    let what = species::def(sp);
    let article = if what.fem { "una" } else { "un" };
    w.log(LogKind::Disaster, format!("Nace {called}, {article} {} de leyenda", what.name.to_lowercase()), x, y);
    w.push_event(Event::Magic { x: fx, y: fy, color: 0xe0a0ff });
    Some(called)
}

/// A monster called up by a disaster may be born a lord.
pub fn maybe_crown(w: &mut World, id: UnitId) {
    if w.laws.get(Law::Legends) && w.rng.chance(LORDLY) {
        crown(w, id);
    }
}

/// A blow from `killer` felled `victim`: lords keep count, and their death is
/// news.
pub fn kill(w: &mut World, killer: &Unit, victim: UnitId, victim_kind: Kind) {
    if victim_kind != Kind::Monster {
        if let Some(l) = w.bestiary.lords.iter_mut().rev().find(|l| l.unit == killer.id && l.died.is_none()) {
            l.kills += 1;
        }
        return;
    }
    let today = w.day();
    let slayer = if killer.name.is_empty() { species::def(killer.species).name.to_lowercase() } else { killer.name.clone() };
    let Some(l) = w.bestiary.lords.iter_mut().rev().find(|l| l.unit == victim && l.died.is_none()) else { return };
    l.died = Some(today);
    l.slayer = Some(slayer.clone());
    let (called, kills) = (l.called(), l.kills);
    let (x, y) = killer.tile();
    let deeds = match kills {
        0 => String::new(),
        1 => ", que se había cobrado una vida".to_string(),
        n => format!(", que se había cobrado {n} vidas"),
    };
    w.log(LogKind::War, format!("{slayer} abate a {called}{deeds}"), x, y);
}

/// Lords that died of old age, or otherwise unseen, are marked gone.
fn bury(w: &mut World) {
    let today = w.day();
    let gone: Vec<usize> = w.bestiary.lords.iter().enumerate().filter(|(_, l)| l.died.is_none() && w.units.get(l.unit).is_none()).map(|(i, _)| i).collect();
    for i in gone {
        w.bestiary.lords[i].died = Some(today);
    }
}

// ---------------------------------------------------------------- the beasts

/// A quake may wake a worm under the ground.
pub fn quake(w: &mut World, x: i32, y: i32) {
    if !w.laws.get(Law::Legends) || !w.rng.chance(0.3) {
        return;
    }
    let Some(id) = w.spawn_unit(species::WORM, x, y, 0.0) else { return };
    if let Some(u) = w.units.get_mut(id) {
        u.flags |= FLAG_AWAKE;
    }
    w.bestiary.worms += 1;
    w.log(LogKind::Disaster, "El terremoto despierta a un tragatierras".to_string(), x, y);
    maybe_crown(w, id);
}

/// Where a worm goes, the ground gives way now and then: a chasm opens,
/// swallowing what stood there, and the water may fill it.
pub fn burrow(w: &mut World, u: &Unit) {
    if u.species != species::WORM || !u.moving || !(w.tick + u.id.idx as u64).is_multiple_of(CHASM_EVERY) {
        return;
    }
    let (x, y) = u.tile();
    if !w.grid.in_bounds(x, y) || w.grid.terrain_i(w.grid.idx(x, y)).is_water() {
        return;
    }
    chasm(w, x, y);
}

pub fn chasm(w: &mut World, x: i32, y: i32) {
    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (bx, by) = (x + dx, y + dy);
        if w.grid.in_bounds(bx, by) {
            let b = w.grid.building[w.grid.idx(bx, by)];
            if b != 0 {
                civ::damage_building(w, b - 1, 60);
            }
        }
    }
    powers::apply(w, Power::Lower, x, y, 1);
    powers::apply(w, Power::Lower, x, y, 1);
    w.push_event(Event::Explosion { x: x as f32 + 0.5, y: y as f32 + 0.5, radius: 1.5 });
    w.bestiary.chasms += 1;
}

/// A bolt may give birth to a thunderer.
pub fn thunder(w: &mut World, x: i32, y: i32) {
    if !w.laws.get(Law::Legends) || !w.rng.chance(0.006) || w.units.iter().filter(|u| u.species == species::THUNDERER).count() >= 3 {
        return;
    }
    let Some(id) = w.spawn_unit(species::THUNDERER, x, y, 0.0) else { return };
    if let Some(u) = w.units.get_mut(id) {
        u.flags |= FLAG_AWAKE;
    }
    w.bestiary.thunderers += 1;
    w.log(LogKind::Disaster, "Un rayo cae dos veces en el mismo sitio y nace un tronador".to_string(), x, y);
    maybe_crown(w, id);
}

/// A thunderer hurls a bolt at whatever it sees below.
pub fn hurl(w: &mut World, u: &Unit) {
    let (ux, uy) = u.tile();
    let near = w
        .units
        .iter()
        .filter(|o| o.id != u.id && species::def(o.species).kind != Kind::Monster && !o.aboard() && o.dist2(u.x, u.y) < 36.0)
        .map(|o| o.tile())
        .next();
    let (x, y) = near.unwrap_or((ux + w.rng.range(-4, 5), uy + w.rng.range(-4, 5)));
    if w.grid.in_bounds(x, y) {
        powers::strike(w, x, y, 1.4, (14.0 * might(w, u.id)) as i32);
    }
}

/// A hive hangs in a forest far enough from any town to grow unnoticed.
fn hang_hive(w: &mut World) {
    if w.units.iter().filter(|u| u.species == species::HIVE).count() >= 2 {
        return;
    }
    for _ in 0..40 {
        let (x, y) = (w.rng.range(2, w.grid.w - 2), w.rng.range(2, w.grid.h - 2));
        let i = w.grid.idx(x, y);
        if w.grid.flora[i] != Flora::Tree || w.grid.terrain_i(i) != Terrain::Land {
            continue;
        }
        let far = w.living_cities().all(|c| (c.cx - x).pow(2) + (c.cy - y).pow(2) > 18 * 18);
        let near = w.living_cities().any(|c| (c.cx - x).pow(2) + (c.cy - y).pow(2) < 45 * 45);
        if !far || !near {
            continue;
        }
        let Some(id) = w.spawn_unit(species::HIVE, x, y, 0.0) else { return };
        let town = w
            .living_cities()
            .min_by_key(|c| (c.cx - x).pow(2) + (c.cy - y).pow(2))
            .map(|c| c.name.clone())
            .unwrap_or_default();
        w.bestiary.hives += 1;
        w.log(LogKind::Disaster, format!("En los bosques de {town} cuelga un avispero gigante"), x, y);
        maybe_crown(w, id);
        return;
    }
}

/// Each hive sends out its hornets.
fn swarm(w: &mut World) {
    let hives: Vec<(UnitId, i32, i32, bool)> = w.units.iter().filter(|u| u.species == species::HIVE).map(|u| (u.id, u.tile().0, u.tile().1, lord_of(w, u.id).is_some())).collect();
    for (_, x, y, lordly) in hives {
        let out = w.units.iter().filter(|u| u.species == species::HORNET && u.settle == Some((x, y))).count();
        let most = if lordly { SWARM + 2 } else { SWARM };
        if out >= most || !w.rng.chance(0.35) {
            continue;
        }
        if let Some(id) = w.spawn_unit(species::HORNET, x, y, 0.0)
            && let Some(h) = w.units.get_mut(id)
        {
            h.settle = Some((x, y));
            h.flags |= FLAG_AWAKE;
        }
    }
}

/// A rite calls up a lord from the wild: the strongest beast the land
/// around can give. Returns what came, in words.
pub fn summon(w: &mut World, x: i32, y: i32) -> Option<String> {
    if !w.laws.get(Law::Legends) {
        return None;
    }
    let sp = *w.rng.pick(&[species::GOLEM, species::OGRE, species::WORM, species::THUNDERER]);
    let (sx, sy) = (x + w.rng.range(-8, 9), y + w.rng.range(-8, 9));
    let id = w.spawn_unit(sp, sx, sy, 0.0)?;
    if let Some(u) = w.units.get_mut(id) {
        u.flags |= FLAG_AWAKE;
    }
    crown(w, id)
}

/// Once a day: hives swarm, the dead lords are counted, and now and then a
/// new hive is hung.
pub fn update_day(w: &mut World) {
    if w.day().is_multiple_of(7) {
        bury(w);
    }
    if !w.laws.get(Law::Legends) {
        return;
    }
    swarm(w);
    if w.year() >= 8 && w.rng.chance(0.0005) {
        hang_hive(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_LAND;

    fn plain() -> World {
        let mut w = World::empty(64, 48, 13);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w.laws.set(Law::Disasters, false);
        w
    }

    #[test]
    fn a_lord_is_stronger_and_remembered() {
        let mut w = plain();
        let id = w.spawn_unit(species::OGRE, 30, 20, 0.0).unwrap();
        let hp = w.units.get(id).unwrap().max_hp;
        let called = crown(&mut w, id).unwrap();
        assert!(w.units.get(id).unwrap().max_hp > hp * 2);
        assert_eq!(might(&w, id), LORD_MIGHT);
        let hero = w.spawn_unit(species::HUMAN, 31, 20, 30.0).unwrap();
        let h = w.units.get(hero).unwrap().clone();
        kill(&mut w, &h, id, Kind::Monster);
        assert!(lord_of(&w, id).is_none());
        assert!(w.chronicle.iter().any(|e| e.text.contains(&called) && e.text.contains("abate")));
    }

    #[test]
    fn hives_send_out_hornets_and_worms_open_chasms() {
        let mut w = plain();
        let hive = w.spawn_unit(species::HIVE, 20, 20, 0.0).unwrap();
        let at = w.units.get(hive).unwrap().tile();
        for _ in 0..80 {
            swarm(&mut w);
        }
        let hornets = w.units.iter().filter(|u| u.species == species::HORNET && u.settle == Some(at)).count();
        assert_eq!(hornets, SWARM);
        let before = w.grid.height[w.grid.idx(40, 30)];
        chasm(&mut w, 40, 30);
        assert!(w.grid.height[w.grid.idx(40, 30)] < before);
        assert_eq!(w.bestiary.chasms, 1);
    }
}
