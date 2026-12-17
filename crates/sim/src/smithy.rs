//! Smithing: arms made by hand, each one its own. A town's smiths make
//! weapons and armour for its warriors out of what the town has: wood and
//! stone anywhere, iron and steel at a workshop's forge, and star iron when
//! a falling star lands nearby. Each piece has a maker, a material and a
//! quality, from crude to masterly; it wears with every blow and in the end
//! breaks. A masterpiece that wins enough fights becomes a legend (see
//! `relics`).

use serde::{Deserialize, Serialize};

use crate::civ::BuildingKind;
use crate::defense;
use crate::events::{Event, LogKind};
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::relics;
use crate::society::{self, Custom};
use crate::traits::Trait;
use crate::unit::{Job, Unit, UnitId};
use crate::world::World;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Material {
    Wood,
    Stone,
    Iron,
    Steel,
    Star,
}

impl Material {
    pub const ALL: [Material; 5] = [Material::Wood, Material::Stone, Material::Iron, Material::Steel, Material::Star];

    pub fn name(self) -> &'static str {
        ["madera", "piedra", "hierro", "acero", "hierro estelar"][self as usize]
    }

    /// Extra damage of a common weapon of it.
    fn might(self) -> f32 {
        [1.5, 2.5, 4.5, 6.0, 8.0][self as usize]
    }

    /// Share of each blow a common armour of it stops.
    fn guard(self) -> f32 {
        [0.18, 0.18, 0.3, 0.36, 0.44][self as usize]
    }

    /// Blows a common piece of it lasts.
    fn wear(self) -> u16 {
        [50, 80, 160, 260, 600][self as usize]
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Form {
    Spear,
    Axe,
    Sword,
    Mace,
    Shield,
    Mail,
    Plate,
}

impl Form {
    pub fn name(self) -> &'static str {
        ["lanza", "hacha", "espada", "maza", "escudo", "cota de malla", "coraza"][self as usize]
    }

    /// Grammatical gender of its name: feminine?
    pub fn fem(self) -> bool {
        !matches!(self, Form::Shield)
    }

    pub fn weapon(self) -> bool {
        (self as u8) < Form::Shield as u8
    }

    fn might(self) -> f32 {
        [1.0, 1.15, 1.1, 1.05, 0.0, 0.0, 0.0][self as usize]
    }

    fn guard(self) -> f32 {
        [0.0, 0.0, 0.0, 0.0, 0.8, 1.0, 1.15][self as usize]
    }

    fn wear(self) -> f32 {
        [1.1, 0.9, 1.0, 1.3, 0.9, 1.0, 1.2][self as usize]
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Quality {
    Crude,
    Common,
    Fine,
    Superb,
    Masterly,
}

impl Quality {
    pub const ALL: [Quality; 5] = [Quality::Crude, Quality::Common, Quality::Fine, Quality::Superb, Quality::Masterly];

    /// The adjective, in the gender of the piece.
    pub fn name(self, fem: bool) -> &'static str {
        match (self, fem) {
            (Quality::Crude, true) => "tosca",
            (Quality::Crude, false) => "tosco",
            (Quality::Common, _) => "corriente",
            (Quality::Fine, true) => "buena",
            (Quality::Fine, false) => "bueno",
            (Quality::Superb, _) => "excelente",
            (Quality::Masterly, _) => "magistral",
        }
    }

    fn worth(self) -> f32 {
        [0.8, 1.0, 1.15, 1.3, 1.5][self as usize]
    }

    fn wear(self) -> f32 {
        [0.7, 1.0, 1.2, 1.5, 2.0][self as usize]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub form: Form,
    pub material: Material,
    pub quality: Quality,
    /// Blows it has left in it.
    pub wear: u16,
    pub maker: String,
    pub town: String,
    pub made: u64,
    pub kills: u16,
    /// Masterpieces get a name: (article, name).
    pub name: Option<(String, String)>,
}

impl Item {
    /// Extra damage per blow, for a weapon.
    pub fn damage(&self) -> i32 {
        (self.material.might() * self.form.might() * self.quality.worth()).round() as i32
    }

    /// Share of each blow it stops, for an armour.
    pub fn guard(&self) -> f32 {
        (self.material.guard() * self.form.guard() * self.quality.worth()).min(0.55)
    }

    fn worth(&self) -> f32 {
        if self.form.weapon() { self.damage() as f32 } else { self.guard() * 20.0 }
    }

    /// "espada de acero buena", or for a masterpiece "Colmillo de Ardel,
    /// espada de acero magistral".
    pub fn title(&self) -> String {
        let plain = format!("{} de {} {}", self.form.name(), self.material.name(), self.quality.name(self.form.fem()));
        match &self.name {
            Some((_, n)) => format!("{n}, {plain}"),
            None => plain,
        }
    }

    /// The look it gives its bearer, as the old arms: see `defense::WEAPONS`
    /// and `ARMOURS`.
    pub fn looks(&self) -> u8 {
        match self.form {
            Form::Spear => 1,
            Form::Axe => 2,
            Form::Sword | Form::Mace => 3,
            Form::Shield => 1,
            Form::Mail | Form::Plate => 2,
        }
    }
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Kit {
    generation: u32,
    pub weapon: Option<Item>,
    pub armour: Option<Item>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Armoury {
    kits: Vec<Kit>,
    /// Star iron each town keeps: (town, pieces' worth).
    pub star: Vec<(u32, u16)>,
    pub made: u32,
    pub broken: u32,
    pub masterpieces: u32,
    pub legends: u32,
    /// Pieces of each material made, in the order of [`Material`].
    pub by_material: [u32; 5],
}

impl Armoury {
    pub fn kit(&self, id: UnitId) -> Option<&Kit> {
        self.kits.get(id.idx as usize).filter(|k| k.generation == id.generation)
    }

    fn kit_mut(&mut self, id: UnitId) -> &mut Kit {
        let i = id.idx as usize;
        if self.kits.len() <= i {
            self.kits.resize_with(i + 1, Kit::default);
        }
        let k = &mut self.kits[i];
        if k.generation != id.generation {
            *k = Kit { generation: id.generation, ..Default::default() };
        }
        k
    }

    fn star_of(&self, city: u32) -> u16 {
        self.star.iter().find(|s| s.0 == city).map_or(0, |s| s.1)
    }
}

pub fn weapon_of(w: &World, id: UnitId) -> Option<&Item> {
    w.armoury.kit(id).and_then(|k| k.weapon.as_ref())
}

pub fn armour_of(w: &World, id: UnitId) -> Option<&Item> {
    w.armoury.kit(id).and_then(|k| k.armour.as_ref())
}

/// Extra damage of the weapon a creature carries.
pub fn damage(w: &World, u: &Unit) -> i32 {
    match weapon_of(w, u.id).filter(|_| !wields_relic(w, u.id)) {
        Some(i) => i.damage(),
        None => defense::WEAPONS[u.weapon.min(3) as usize].1,
    }
}

/// Whoever carries a weapon of legend fights with it, not with what the
/// smiths made.
pub fn wields_relic(w: &World, id: UnitId) -> bool {
    w.relics.held_by(id).any(|r| r.kind == relics::Kind::Blade)
}

/// Share of each blow the armour of a creature stops.
pub fn guard(w: &World, u: &Unit) -> f32 {
    match armour_of(w, u.id) {
        Some(i) => i.guard(),
        None => defense::ARMOURS[u.armour.min(2) as usize].1,
    }
}

/// A blow struck: the weapon wears.
pub fn swung(w: &mut World, u: &mut Unit) {
    if wields_relic(w, u.id) {
        return;
    }
    let broke = {
        let Some(item) = w.armoury.kits.get_mut(u.id.idx as usize).filter(|k| k.generation == u.id.generation).and_then(|k| k.weapon.as_mut()) else { return };
        item.wear = item.wear.saturating_sub(1);
        item.wear == 0
    };
    if broke {
        let item = w.armoury.kit_mut(u.id).weapon.take();
        u.weapon = 0;
        w.armoury.broken += 1;
        if let Some(i) = item {
            told_broken(w, u, &i);
        }
    }
}

/// A blow taken: the armour wears.
pub fn battered(w: &mut World, target: UnitId) {
    let broke = {
        let Some(item) = w.armoury.kits.get_mut(target.idx as usize).filter(|k| k.generation == target.generation).and_then(|k| k.armour.as_mut()) else { return };
        item.wear = item.wear.saturating_sub(1);
        item.wear == 0
    };
    if broke {
        let item = w.armoury.kit_mut(target).armour.take();
        w.armoury.broken += 1;
        if let Some(t) = w.units.get_mut(target) {
            t.armour = 0;
        }
        if let (Some(i), Some(t)) = (item, w.units.get(target).cloned()) {
            told_broken(w, &t, &i);
        }
    }
}

fn told_broken(w: &mut World, u: &Unit, i: &Item) {
    if let Some((article, name)) = &i.name {
        let (x, y) = u.tile();
        let text = format!("Se rompe {article} {name} en manos de {}", u.name);
        w.log(LogKind::War, text, x, y);
    }
}

/// Kills needed for a masterpiece to become a legend.
pub const LEGEND: u16 = 6;

/// A kill: the weapon remembers it, and a masterpiece may become a legend.
pub fn blooded(w: &mut World, u: &mut Unit) {
    let ready = {
        let Some(item) = w.armoury.kits.get_mut(u.id.idx as usize).filter(|k| k.generation == u.id.generation).and_then(|k| k.weapon.as_mut()) else { return };
        item.kills = item.kills.saturating_add(1);
        item.quality == Quality::Masterly && item.kills >= LEGEND && item.name.is_some()
    };
    if !ready || !w.laws.get(Law::Relics) {
        return;
    }
    let Some(item) = w.armoury.kit_mut(u.id).weapon.take() else { return };
    let (article, name) = item.name.clone().unwrap();
    let first = format!("{} la forja en {}: {} de {} magistral", item.maker, item.town, item.form.name(), item.material.name());
    relics::masterpiece(w, u, &article, name, first, item.kills);
    w.armoury.legends += 1;
    u.weapon = 3;
}

/// Where the forge of a town is.
fn forge_door(w: &World, cid: u32) -> Option<(i32, i32)> {
    let c = w.city(cid)?;
    c.buildings.iter().filter_map(|&b| w.building(b)).find(|b| b.kind == BuildingKind::Workshop).map(|b| b.door())
}

/// What a town can make out of its stores, best first: (material, wood,
/// stone, ore, star iron). Each keeps a margin for building.
fn means(w: &World, cid: u32, weapon: bool) -> Vec<(Material, i32, i32, i32, u16)> {
    let Some(c) = w.city(cid) else { return Vec::new() };
    let forge = c.workshop && (!w.laws.get(Law::Knowledge) || lore::city_knows(w, cid, Lore::Ironwork));
    let mut v = Vec::new();
    if forge && w.armoury.star_of(cid) > 0 {
        v.push((Material::Star, 0, 0, 0, 1));
    }
    if forge && c.tier >= 3 && c.ore >= 8 {
        v.push((Material::Steel, 0, 0, 6, 0));
    }
    if forge && c.ore >= 3 {
        v.push((Material::Iron, 0, 0, 3, 0));
    }
    if weapon && c.stone >= 25 && c.wood >= 10 {
        v.push((Material::Stone, 1, 3, 0, 0));
    }
    if c.wood >= if weapon { 30 } else { 35 } {
        v.push((Material::Wood, 3, 0, 0, 0));
    }
    v
}

/// The piece a material is most often made into, to weigh what it is worth.
fn usual_form(material: Material, weapon: bool) -> Form {
    match (material, weapon) {
        (Material::Wood, true) => Form::Spear,
        (Material::Stone, true) => Form::Axe,
        (_, true) => Form::Sword,
        (Material::Wood | Material::Stone, false) => Form::Shield,
        (Material::Iron, false) => Form::Mail,
        (_, false) => Form::Plate,
    }
}

fn form_for(rng: &mut crate::rng::Rng, material: Material, weapon: bool) -> Form {
    if weapon {
        match material {
            Material::Wood => Form::Spear,
            Material::Stone => *rng.pick(&[Form::Axe, Form::Mace]),
            _ => *rng.pick(&[Form::Sword, Form::Sword, Form::Axe, Form::Mace, Form::Spear]),
        }
    } else {
        match material {
            Material::Wood | Material::Stone => Form::Shield,
            Material::Iron => *rng.pick(&[Form::Mail, Form::Mail, Form::Shield]),
            _ => Form::Plate,
        }
    }
}

/// How skilled the smiths of a town are: a bonus to the roll of quality.
fn skill(w: &World, cid: u32) -> f32 {
    let Some(c) = w.city(cid) else { return 0.0 };
    let mut s = c.tier as f32 * 0.04;
    if c.workshop {
        s += 0.06;
    }
    if society::city_has(w, cid, Custom::Craftsmen) {
        s += 0.1;
    }
    s
}

/// How a piece comes out. Skill bends the odds towards the better pieces
/// without making masterpieces common: from 1.5 % with no skill to some
/// 2.5 % in the best workshops.
fn roll(w: &mut World, bonus: f32) -> Quality {
    let r = w.rng.f32().powf(1.0 - bonus.clamp(0.0, 0.45));
    match r {
        r if r < 0.15 => Quality::Crude,
        r if r < 0.62 => Quality::Common,
        r if r < 0.87 => Quality::Fine,
        r if r < 0.985 => Quality::Superb,
        _ => Quality::Masterly,
    }
}

/// Who makes it: a diligent citizen if there is one, else any grown one.
fn smith(w: &mut World, cid: u32) -> String {
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    let grown: Vec<(String, bool)> = members.iter().filter_map(|&i| w.units.get_idx(i)).filter(|u| u.is_adult() && u.job != Job::Warrior).map(|u| (u.name.clone(), u.has(Trait::Diligent))).collect();
    let diligent: Vec<&(String, bool)> = grown.iter().filter(|g| g.1).collect();
    if !diligent.is_empty() {
        return diligent[w.rng.below(diligent.len() as u32) as usize].0.clone();
    }
    if grown.is_empty() {
        let town = w.city(cid).map_or("", |c| &c.name).to_string();
        return format!("los herreros de {town}");
    }
    grown[w.rng.below(grown.len() as u32) as usize].0.clone()
}

/// Makes a piece in a town for one of its warriors.
fn make(w: &mut World, cid: u32, who: UnitId, (material, wood, stone, ore, star): (Material, i32, i32, i32, u16), weapon: bool, thrift: bool) {
    let shave = |n: i32| if thrift { (n * 2 + 2) / 3 } else { n };
    {
        let Some(c) = w.city_mut(cid) else { return };
        c.wood -= shave(wood);
        c.stone -= shave(stone);
        c.ore -= shave(ore);
    }
    if star > 0 {
        if let Some(s) = w.armoury.star.iter_mut().find(|s| s.0 == cid) {
            s.1 = s.1.saturating_sub(star);
        }
        w.armoury.star.retain(|s| s.1 > 0);
    }
    let bonus = skill(w, cid) + if material == Material::Star { 0.1 } else { 0.0 };
    let quality = roll(w, bonus);
    let form = form_for(&mut w.rng, material, weapon);
    let maker = smith(w, cid);
    let town = w.city(cid).map_or(String::new(), |c| c.name.clone());
    let wear = (material.wear() as f32 * form.wear() * quality.wear()).round() as u16;
    let name = (quality == Quality::Masterly).then(|| {
        let place = town.clone();
        let (a, n) = relics::unique(w, move |rng| masterwork_name(rng, form, &place));
        (a.to_string(), n)
    });
    let item = Item { form, material, quality, wear, maker: maker.clone(), town: town.clone(), made: w.day(), kills: 0, name: name.clone() };
    let looks = item.looks();
    w.armoury.made += 1;
    w.armoury.by_material[material as usize] += 1;
    if quality == Quality::Masterly {
        w.armoury.masterpieces += 1;
    }
    let owner = w.units.get(who).map(|u| (u.name.clone(), u.tile()));
    if let (Some((article, n)), Some((owner, (x, y)))) = (&name, &owner) {
        let text = format!("En {town}, {maker} forja {article} {n}, {} de {} magistral, para {owner}", form.name(), material.name());
        w.log(LogKind::Info, text, *x, *y);
    }
    let kit = w.armoury.kit_mut(who);
    if weapon {
        kit.weapon = Some(item);
    } else {
        kit.armour = Some(item);
    }
    if let Some(u) = w.units.get_mut(who) {
        if weapon {
            u.weapon = looks;
        } else {
            u.armour = looks;
        }
    }
    if material >= Material::Iron
        && let Some((x, y)) = forge_door(w, cid)
    {
        w.push_event(Event::Forge { x: x as f32 + 0.5, y: y as f32 - 0.5 });
    }
}

/// A name for a masterpiece that fits what it is: "la Segur del Alba",
/// "el Broquel de Valdor".
fn masterwork_name(rng: &mut crate::rng::Rng, form: Form, town: &str) -> (&'static str, String) {
    let nouns: &[(&'static str, &str)] = match form {
        Form::Spear => &[("la", "Lanza"), ("la", "Pica"), ("el", "Venablo")],
        Form::Axe => &[("la", "Segur"), ("la", "Hachuela"), ("el", "Destral")],
        Form::Sword => &[("la", "Espada"), ("la", "Hoja"), ("el", "Mandoble")],
        Form::Mace => &[("la", "Maza"), ("el", "Martillo"), ("el", "Mangual")],
        Form::Shield => &[("el", "Escudo"), ("la", "Rodela"), ("el", "Broquel")],
        Form::Mail | Form::Plate => &[("la", "Cota"), ("la", "Coraza"), ("el", "Peto")],
    };
    const EPITHETS: [&str; 16] = [
        "del Alba",
        "de las Tormentas",
        "Rompeescudos",
        "del Último Invierno",
        "Sin Mella",
        "de Ceniza",
        "del Lobo Gris",
        "de la Luna Roja",
        "del Juramento",
        "Quiebrayelmos",
        "del Ocaso",
        "del Trueno",
        "de la Fragua Honda",
        "del Primer Fuego",
        "de las Siete Forjas",
        "del Yunque Callado",
    ];
    let (a, n) = *rng.pick(nouns);
    let tail = if rng.chance(0.2) { format!("de {town}") } else { rng.pick(&EPITHETS).to_string() };
    (a, format!("{n} {tail}"))
}

/// Pieces handed out per city review.
const PER_REVIEW: usize = 3;

/// The smiths of a town arm its warriors and its ruler, a few at each review,
/// replacing what they carry when they can make something better.
pub fn equip(w: &mut World, cid: u32) {
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    let thrift = society::city_has(w, cid, Custom::Craftsmen);
    let per_review = PER_REVIEW + if thrift { 2 } else { 0 };
    let mut handed = 0;
    for idx in members {
        if handed >= per_review {
            break;
        }
        let Some(u) = w.units.get_idx(idx) else { continue };
        if u.city != Some(cid) || !u.is_adult() || !(u.job == Job::Warrior || u.is_king()) {
            continue;
        }
        let id = u.id;
        let legend = w.relics.held_by(id).any(|r| r.kind == relics::Kind::Blade);
        let carried_w = weapon_of(w, id).map_or(defense::WEAPONS[u.weapon.min(3) as usize].1 as f32, |i| i.worth());
        let carried_a = armour_of(w, id).map_or(defense::ARMOURS[u.armour.min(2) as usize].1 * 20.0, |i| i.worth());
        // the best it can make, if it beats what the warrior carries
        let better = |w: &World, weapon: bool, carried: f32| {
            means(w, cid, weapon).into_iter().find(|m| {
                let form = usual_form(m.0, weapon);
                let common = Item { form, material: m.0, quality: Quality::Common, wear: 1, maker: String::new(), town: String::new(), made: 0, kills: 0, name: None };
                common.worth() > carried + 0.5
            })
        };
        if !legend && let Some(m) = better(w, true, carried_w) {
            make(w, cid, id, m, true, thrift);
            handed += 1;
            continue;
        }
        if let Some(m) = better(w, false, carried_a) {
            make(w, cid, id, m, false, thrift);
            handed += 1;
        }
    }
}

/// A star falls near a town: its smiths keep the iron for their best work.
pub fn star_fall(w: &mut World, x: i32, y: i32) {
    if !w.laws.get(Law::Smithing) {
        return;
    }
    let near = w.living_cities().map(|c| (c.id, (c.cx - x).pow(2) + (c.cy - y).pow(2))).filter(|c| c.1 <= 18 * 18).min_by_key(|c| c.1).map(|c| c.0);
    let Some(cid) = near else { return };
    match w.armoury.star.iter_mut().find(|s| s.0 == cid) {
        Some(s) => s.1 = s.1.saturating_add(2),
        None => w.armoury.star.push((cid, 2)),
    }
    let town = w.city(cid).map(|c| c.name.clone()).unwrap_or_default();
    w.log(LogKind::Info, format!("Cae una estrella cerca de {town}: sus herreros recogen hierro estelar"), x, y);
}

/// What a creature carries, in words, for the interface.
pub fn describe(w: &World, id: UnitId) -> Vec<String> {
    let mut v = Vec::new();
    for item in [weapon_of(w, id), armour_of(w, id)].into_iter().flatten() {
        let mut s = item.title();
        if item.kills > 0 {
            s.push_str(&format!(" · {} {}", item.kills, if item.kills == 1 { "muerte" } else { "muertes" }));
        }
        v.push(s);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::species;
    use crate::terrain::H_LAND;

    fn forge_town() -> (World, u32, Vec<UnitId>) {
        let mut w = World::empty(64, 48, 4);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w.laws.set(Law::Knowledge, false);
        let id = w.spawn_unit(species::HUMAN, 30, 24, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 30, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        let mut warriors = Vec::new();
        for k in 0..5 {
            let id = w.spawn_unit(species::HUMAN, 28 + k, 27, 25.0).unwrap();
            let mut u = w.units.take(id.idx as usize).unwrap();
            civ::join_city(&w, &mut u, cid);
            u.job = Job::Warrior;
            w.units.put_back(id.idx as usize, u);
            warriors.push(id);
        }
        civ::census(&mut w);
        let c = w.city_mut(cid).unwrap();
        (c.workshop, c.tier, c.ore, c.wood, c.stone) = (true, 3, 200, 200, 200);
        (w, cid, warriors)
    }

    #[test]
    fn smiths_make_arms_of_the_best_they_can() {
        let (mut w, cid, warriors) = forge_town();
        for _ in 0..6 {
            equip(&mut w, cid);
        }
        for id in &warriors {
            let wpn = weapon_of(&w, *id).expect("armed");
            assert_eq!(wpn.material, Material::Steel);
            assert!(wpn.damage() >= 4 && !wpn.maker.is_empty());
            assert_eq!(w.units.get(*id).unwrap().weapon, wpn.looks());
            assert!(armour_of(&w, *id).is_some());
        }
        assert!(w.armoury.made >= 10);
        assert!(w.city(cid).unwrap().ore < 200);
    }

    #[test]
    fn arms_wear_out_and_masterpieces_become_legends() {
        let (mut w, cid, warriors) = forge_town();
        equip(&mut w, cid);
        let id = warriors[0];
        let mut u = w.units.get(id).unwrap().clone();
        let left = weapon_of(&w, id).unwrap().wear;
        for _ in 0..left {
            swung(&mut w, &mut u);
        }
        assert!(weapon_of(&w, id).is_none(), "broken");
        assert_eq!(u.weapon, 0);
        // a masterpiece that kills enough
        let (a, n) = relics::blade_title(&mut w, "Prueba");
        let item = Item { form: Form::Sword, material: Material::Iron, quality: Quality::Masterly, wear: 99, maker: "Ana".into(), town: "Prueba".into(), made: 0, kills: 0, name: Some((a.to_string(), n)) };
        w.armoury.kit_mut(id).weapon = Some(item);
        for _ in 0..LEGEND {
            blooded(&mut w, &mut u);
        }
        assert!(weapon_of(&w, id).is_none());
        assert_eq!(w.armoury.legends, 1);
        assert!(w.relics.held_by(id).any(|r| r.kind == relics::Kind::Blade));
    }
}
