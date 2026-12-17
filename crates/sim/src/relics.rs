//! Relics: things of which there is only one, and which outlive whoever
//! holds them. Smiths forge a legendary weapon for the best of their
//! warriors; great realms have a crown made for their rulers; the faithful
//! keep what was left of their prophet; whoever brings down a monster keeps
//! something of it.
//!
//! Each goes from hand to hand and keeps a record of it: who wore it, who
//! inherited it, who took it from a dead enemy, in which ruins it lay and
//! who dug it up. A weapon is passed on to the mate or the children of
//! whoever carried it, or taken by whoever killed them; what a town keeps is
//! carried off by its conquerors, and what lies on the ground is picked up by
//! the next to pass by, or forgotten.
//!
//! They do something too: the weapon strikes harder, the crown holds a
//! realm together (and its loss shames it), the relic of a prophet spreads
//! the faith, and a trophy makes its town proud.

use serde::{Deserialize, Serialize};

use crate::books::{capitalise, of};
use crate::events::{Event, LogKind};
use crate::heart;
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::religion::{self, Tenet};
use crate::rng::Rng;
use crate::society::NO_CLAN;
use crate::species::{self, SpeciesId};
use crate::unit::{Job, Unit, UnitId};
use crate::world::{DAYS_PER_MONTH, DAYS_PER_YEAR, TICKS_PER_DAY, World};

/// Lines of its story a relic keeps: the first, and the latest.
const MAX_DEEDS: usize = 14;
/// Yearly odds that a realm with a forge makes a legendary weapon, and how
/// many it may have about at once.
const FORGING: f32 = 0.025;
const BLADES: usize = 2;
/// What a realm needs to have a crown made: towns, and gold in its capital
/// (which the crown costs).
const CROWN_TOWNS: usize = 3;
const CROWN_GOLD: i32 = 60;
const CROWN_COST: i32 = 45;
/// How much harder a legendary weapon strikes.
const EDGE: f32 = 1.3;
/// Unrest and plots in a realm that keeps its crown, and unrest in one
/// whose crown someone else has.
const LEGITIMACY: f32 = 0.7;
const SAFE_THRONE: f32 = 0.6;
const SHAME: f32 = 1.4;
/// What the relic of a prophet does for its faith where it is kept.
const PILGRIMS: f32 = 1.8;
const STEADFAST: f32 = 0.5;
/// How near one must pass to see something on the ground, and the years it
/// lies there before it is lost to sight.
const GLIMPSE: f32 = 3.0;
const FORGOTTEN: u64 = 25;
/// Daily odds of turning up a relic while digging in ruins.
const FIND: f32 = 0.12;
/// Trophies a realm may have about: the rest are only told.
const TROPHIES: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Kind {
    Blade,
    Crown,
    Holy,
    Trophy,
}

pub const KINDS: [Kind; 4] = [Kind::Blade, Kind::Crown, Kind::Holy, Kind::Trophy];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Blade => "Arma legendaria",
            Kind::Crown => "Corona",
            Kind::Holy => "Reliquia sagrada",
            Kind::Trophy => "Trofeo",
        }
    }

    /// What it does.
    pub fn effect(self) -> &'static str {
        match self {
            Kind::Blade => "Quien la lleva golpea un 30 % más fuerte.",
            Kind::Crown => "Guardada en su capital, el reino sufre menos revueltas y complots; en manos de otro, más revueltas y rencor.",
            Kind::Holy => "Donde se guarda, su fe se extiende mejor y resiste a las demás.",
            Kind::Trophy => "La ciudad de quien lo tiene, o que lo guarda, está más contenta.",
        }
    }
}

/// Where a relic is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Place {
    /// Carried by someone.
    Held(UnitId),
    /// In a town's hall or temple.
    Kept(u32),
    /// Under some ruins.
    Buried(u32),
    /// Where whoever carried it fell.
    Ground(i32, i32),
    /// Gone for good.
    Lost,
}

/// A line of a relic's story.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Deed {
    pub day: u64,
    pub text: String,
}

impl Deed {
    pub fn year(&self) -> u64 {
        self.day / DAYS_PER_YEAR
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Relic {
    pub id: u32,
    pub kind: Kind,
    /// "la" and "Espada del Alba".
    pub article: String,
    pub name: String,
    /// Realm it crowns (crowns) or where it was made, by id and name.
    pub realm: Option<u32>,
    pub realm_name: String,
    pub color: u8,
    /// Faith of a prophet's relic.
    pub faith: Option<u32>,
    pub place: Place,
    /// Day it was made, and day it came to where it is.
    pub made: u64,
    pub since: u64,
    /// Everyone who has held it, or been crowned with it.
    pub hands: u16,
    pub story: Vec<Deed>,
}

impl Relic {
    /// "la Espada del Alba".
    pub fn the(&self) -> String {
        format!("{} {}", self.article, self.name)
    }

    /// "La Espada del Alba".
    pub fn title(&self) -> String {
        capitalise(&self.the())
    }

    /// "lo", "la", "los" or "las".
    fn pronoun(&self) -> &'static str {
        match self.article.as_str() {
            "la" => "la",
            "los" => "los",
            "las" => "las",
            _ => "lo",
        }
    }

    fn plural(&self) -> bool {
        self.article.ends_with('s')
    }

    /// Ending of the words that agree with it: "hallada", "hallados"...
    pub fn e(&self) -> &'static str {
        match self.article.as_str() {
            "la" => "a",
            "los" => "os",
            "las" => "as",
            _ => "o",
        }
    }

    pub fn year(&self) -> u64 {
        self.made / DAYS_PER_YEAR
    }

    fn tell(&mut self, day: u64, text: String) {
        if self.story.len() >= MAX_DEEDS {
            // the first line is how it all began: that one stays
            self.story.remove(1);
        }
        self.story.push(Deed { day, text });
    }

    /// Notable enough to be told in the chronicle when it changes hands.
    fn famous(&self) -> bool {
        matches!(self.kind, Kind::Blade | Kind::Crown | Kind::Holy) || self.hands >= 3
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Relics {
    pub list: Vec<Relic>,
    /// Relics made, lost for good, and taken from a conquered town.
    pub made: u32,
    pub lost: u32,
    pub seized: u32,
}

impl Relics {
    pub fn get(&self, id: u32) -> Option<&Relic> {
        self.list.get(id as usize)
    }

    /// What someone carries.
    pub fn held_by(&self, who: UnitId) -> impl Iterator<Item = &Relic> {
        self.list.iter().filter(move |r| r.place == Place::Held(who))
    }

    /// What a town keeps.
    pub fn kept_in(&self, city: u32) -> impl Iterator<Item = &Relic> {
        self.list.iter().filter(move |r| r.place == Place::Kept(city))
    }

    /// What lies under some ruins.
    pub fn buried_in(&self, ruin: u32) -> impl Iterator<Item = &Relic> {
        self.list.iter().filter(move |r| r.place == Place::Buried(ruin))
    }

    /// Those that are still about.
    pub fn about(&self) -> impl Iterator<Item = &Relic> {
        self.list.iter().filter(|r| r.place != Place::Lost)
    }
}

// ---------------------------------------------------------------- what others ask

/// How much harder someone strikes with what they carry.
pub fn edge(w: &World, who: UnitId) -> f32 {
    if w.relics.list.is_empty() || !w.laws.get(Law::Relics) {
        return 1.0;
    }
    if w.relics.held_by(who).any(|r| r.kind == Kind::Blade) { EDGE } else { 1.0 }
}

/// The crown of a realm, if it has one about.
pub fn crown_of(w: &World, kid: u32) -> Option<&Relic> {
    w.relics.list.iter().find(|r| r.kind == Kind::Crown && r.realm == Some(kid) && r.place != Place::Lost)
}

/// Whether a realm keeps its crown in one of its towns.
fn crowned_realm(w: &World, kid: u32) -> bool {
    crown_of(w, kid).is_some_and(|c| matches!(c.place, Place::Kept(t) if w.city(t).is_some_and(|t| t.kingdom == kid)))
}

/// Whether the crown of a realm is in someone else's hands.
fn shamed(w: &World, kid: u32) -> bool {
    crown_of(w, kid).is_some_and(|c| match c.place {
        Place::Kept(t) => w.city(t).is_some_and(|t| t.kingdom != kid),
        Place::Held(u) => w.units.get(u).is_some_and(|u| u.kingdom != Some(kid)),
        _ => false,
    })
}

/// What a crown does to the unrest of its realm.
pub fn unrest(w: &World, kid: u32) -> f32 {
    if !w.laws.get(Law::Relics) {
        1.0
    } else if crowned_realm(w, kid) {
        LEGITIMACY
    } else if shamed(w, kid) {
        SHAME
    } else {
        1.0
    }
}

/// What a crown does to the plots against a ruler.
pub fn plots(w: &World, kid: u32) -> f32 {
    if w.laws.get(Law::Relics) && crowned_realm(w, kid) { SAFE_THRONE } else { 1.0 }
}

/// A town that keeps the relic of a prophet of its faith preaches it better.
pub fn pilgrims(w: &World, city: u32, faith: u32) -> f32 {
    if w.relics.kept_in(city).any(|r| r.kind == Kind::Holy && r.faith == Some(faith)) && w.laws.get(Law::Relics) { PILGRIMS } else { 1.0 }
}

/// And keeps to it.
pub fn steadfast(w: &World, city: u32, faith: Option<u32>) -> f32 {
    match faith {
        Some(f) if w.relics.kept_in(city).any(|r| r.kind == Kind::Holy && r.faith == Some(f)) && w.laws.get(Law::Relics) => STEADFAST,
        _ => 1.0,
    }
}

/// How proud a town is of the trophies it keeps or its people carry.
pub fn pride(w: &World, city: u32) -> f32 {
    if w.relics.list.is_empty() || !w.laws.get(Law::Relics) {
        return 0.0;
    }
    let ours = |r: &&Relic| match r.place {
        Place::Kept(c) => c == city,
        Place::Held(u) => w.units.get(u).is_some_and(|u| u.city == Some(city)),
        _ => false,
    };
    (w.relics.list.iter().filter(|r| r.kind == Kind::Trophy).filter(ours).count() as f32 * 2.5).min(5.0)
}

/// A realm whose crown another keeps holds it against them.
pub fn regard(w: &World, a: u32, b: u32) -> f32 {
    let holds = |x: u32, y: u32| crown_of(w, x).is_some_and(|c| matches!(c.place, Place::Kept(t) if w.city(t).is_some_and(|t| t.kingdom == y)));
    if holds(a, b) || holds(b, a) { -0.2 } else { 0.0 }
}

/// Where a relic is, for whoever looks: "La lleva Ana", "Se guarda en
/// Valdor"...
pub fn whereabouts(w: &World, r: &Relic) -> String {
    let (e, it) = (r.e(), capitalise(r.pronoun()));
    let unknown = || "En paradero desconocido".to_string();
    match r.place {
        Place::Held(u) => w.units.get(u).map_or_else(unknown, |u| format!("{it} lleva {}", u.name)),
        Place::Kept(c) => w.city(c).map_or_else(unknown, |c| format!("Se guarda{} en {}", if r.plural() { "n" } else { "" }, c.name)),
        Place::Buried(ruin) => w.ruins.get(ruin).map_or_else(unknown, |o| format!("Enterrad{e} bajo las ruinas de {}", o.name)),
        Place::Ground(x, y) => format!("Tirad{e} en el suelo, cerca de {}", near_town(w, x, y)),
        Place::Lost => format!("Perdid{e} para siempre"),
    }
}

/// Where a relic is on the map, if anywhere.
pub fn spot(w: &World, r: &Relic) -> Option<(f32, f32)> {
    match r.place {
        Place::Held(u) => w.units.get(u).map(|u| (u.x, u.y)),
        Place::Kept(c) => w.city(c).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5)),
        Place::Buried(ruin) => w.ruins.get(ruin).map(|o| (o.x as f32 + 0.5, o.y as f32 + 0.5)),
        Place::Ground(x, y) => Some((x as f32 + 0.5, y as f32 + 0.5)),
        Place::Lost => None,
    }
}

fn near_town(w: &World, x: i32, y: i32) -> String {
    let town = w.living_cities().map(|c| ((c.cx - x).pow(2) + (c.cy - y).pow(2), c.name.as_str())).min();
    match (town, w.ruins.iter().map(|o| ((o.x - x).pow(2) + (o.y - y).pow(2), o.name.as_str())).min()) {
        (Some(t), Some(o)) if o.0 < t.0 => format!("las ruinas de {}", o.1),
        (Some(t), _) => t.1.to_string(),
        (None, Some(o)) => format!("las ruinas de {}", o.1),
        (None, None) => "ninguna parte".to_string(),
    }
}

// ---------------------------------------------------------------- making them

fn make(w: &mut World, kind: Kind, article: &str, name: String, realm: Option<u32>, place: Place, first: String) -> u32 {
    let id = w.relics.list.len() as u32;
    let (realm_name, color) = realm.and_then(|k| w.kingdom(k)).map_or((String::new(), 0), |k| (k.name.clone(), k.color));
    let today = w.day();
    let held = matches!(place, Place::Held(_));
    w.relics.list.push(Relic {
        id,
        kind,
        article: article.to_string(),
        name,
        realm,
        realm_name,
        color,
        faith: None,
        place,
        made: today,
        since: today,
        hands: held as u16,
        story: vec![Deed { day: today, text: first }],
    });
    w.relics.made += 1;
    id
}

/// A name nobody has yet.
/// A name no relic bears yet, drawn again if it is taken.
pub(crate) fn unique(w: &mut World, draw: impl Fn(&mut Rng) -> (&'static str, String)) -> (&'static str, String) {
    for _ in 0..12 {
        let (a, n) = draw(&mut w.rng);
        if !w.relics.list.iter().any(|r| r.name == n) {
            return (a, n);
        }
    }
    let (a, n) = draw(&mut w.rng);
    let nth = w.relics.list.iter().filter(|r| r.name.starts_with(&n)).count() + 1;
    (a, format!("{n} {}", ["", "", "II", "III", "IV", "V", "VI"].get(nth).copied().unwrap_or("Nueva")))
}

fn blade_name(rng: &mut Rng, town: &str) -> (&'static str, String) {
    const NOUNS: [(&str, &str); 8] =
        [("la", "Espada"), ("la", "Hoja"), ("la", "Lanza"), ("la", "Maza"), ("el", "Martillo"), ("el", "Mandoble"), ("la", "Daga"), ("el", "Arco")];
    const EPITHETS: [&str; 14] = [
        "del Alba",
        "de las Tormentas",
        "Rompeescudos",
        "del Último Invierno",
        "Sin Mella",
        "de Ceniza",
        "del Lobo Gris",
        "de la Luna Roja",
        "de los Siete Ríos",
        "del Juramento",
        "Quiebrayelmos",
        "del Ocaso",
        "de las Mil Batallas",
        "del Trueno",
    ];
    let (a, n) = *rng.pick(&NOUNS);
    let tail = if rng.chance(0.2) { format!("de {town}") } else { rng.pick(&EPITHETS).to_string() };
    (a, format!("{n} {tail}"))
}

/// The smiths of a town forge a legendary weapon for one of theirs.
/// A name for a blade made in `town`, that no relic bears yet.
pub fn blade_title(w: &mut World, town: &str) -> (&'static str, String) {
    let town = town.to_string();
    unique(w, move |rng| blade_name(rng, &town))
}

/// A masterpiece of the smiths that has won enough fights becomes a legend
/// in the hands of whoever wields it (see `smithy`).
pub fn masterpiece(w: &mut World, holder: &Unit, article: &str, name: String, first: String, kills: u16) -> u32 {
    let id = make(w, Kind::Blade, article, name, holder.kingdom, Place::Held(holder.id), first);
    let r = &mut w.relics.list[id as usize];
    let today = r.made;
    r.story.push(Deed { day: today, text: format!("En manos de {} se cobra {kills} vidas: ya es leyenda", holder.name) });
    let the = r.the();
    let mut c = the.chars();
    let the = c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect());
    let text = format!("{the} de {} se ha vuelto legendari{}", holder.name, if r.article == "la" { "a" } else { "o" });
    let (x, y) = holder.tile();
    w.log(LogKind::Info, text, x, y);
    w.push_event(Event::Magic { x: holder.x, y: holder.y, color: 0xffd040 });
    id
}

fn forge(w: &mut World, cid: u32, gift: Option<UnitId>) -> Option<u32> {
    let c = w.city(cid)?;
    let (town, kid) = (c.name.clone(), c.kingdom);
    let who = match gift {
        Some(g) => g,
        None => champion(w, cid)?,
    };
    let name = w.units.get(who)?.name.clone();
    let (article, title) = unique(w, |rng| blade_name(rng, &town));
    let first = if gift.is_some() { format!("Regalo de los dioses a {name}") } else { format!("Forjad{} en {town} para {name}", if article == "la" { "a" } else { "o" }) };
    let id = make(w, Kind::Blade, article, title, Some(kid), Place::Held(who), first);
    let r = &w.relics.list[id as usize];
    let text = if gift.is_some() { format!("Los dioses entregan {} a {name}", r.the()) } else { format!("En {town} forjan {} para {name}", r.the()) };
    let (x, y) = w.units.get(who).map_or((0, 0), |u| u.tile());
    w.log(LogKind::Info, text, x, y);
    if let Some(u) = w.units.get(who) {
        let (x, y) = (u.x, u.y);
        w.push_event(Event::Magic { x, y, color: 0xffd040 });
    }
    Some(id)
}

/// The best fighter of a town without a weapon of legend: the ruler or the
/// general first, then whoever has felled the most.
fn champion(w: &World, cid: u32) -> Option<UnitId> {
    let armed = |id: UnitId| w.relics.held_by(id).any(|r| r.kind == Kind::Blade);
    w.units
        .iter()
        .filter(|u| u.city == Some(cid) && u.is_adult() && species::is_sapient(u.species) && (u.job == Job::Warrior || u.is_king()) && !armed(u.id))
        .max_by_key(|u| (u.is_king() || w.warfare.led_by(u.id).is_some(), u.kills, u.id.idx))
        .map(|u| u.id)
}

/// A realm has a crown made for its rulers, and pays for it.
fn crown(w: &mut World, kid: u32) -> Option<u32> {
    let k = w.kingdom(kid)?;
    let capital = k.capital?;
    let (town, gold) = w.city(capital).map(|c| (c.name.clone(), c.gold))?;
    if gold < CROWN_GOLD {
        return None;
    }
    let realm = k.name.clone();
    let king = k.king.and_then(|u| w.units.get(u)).map(|u| u.name.clone());
    w.city_mut(capital)?.gold -= CROWN_COST;
    const METALS: [&str; 4] = ["de Oro", "de Plata", "de Hierro", "de Gemas"];
    let (article, title) = unique(w, |rng| ("la", format!("Corona {} de {town}", rng.pick(&METALS))));
    let id = make(w, Kind::Crown, article, title, Some(kid), Place::Kept(capital), format!("Labrada en {town} para los soberanos {}", crate::books::of_realm(&realm)));
    let today = w.day();
    let r = &mut w.relics.list[id as usize];
    if let Some(king) = king {
        r.tell(today, format!("Corona a {king}"));
        r.hands = 1;
    }
    let text = format!("{} labra {} para sus soberanos", capitalise(&crate::books::the_realm(&realm)), r.the());
    let (x, y) = w.city(capital).map_or((0, 0), |c| (c.cx, c.cy));
    w.log(LogKind::Info, text, x, y);
    Some(id)
}

/// A prophet died: what they left is kept as holy by their faith.
pub fn saint(w: &mut World, u: &Unit) {
    if !w.laws.get(Law::Relics) || !u.has(crate::traits::Trait::Prophet) {
        return;
    }
    let Some(faith) = w.religions.iter().find(|r| r.founder == u.name && r.extinct.is_none()).map(|r| r.id) else { return };
    // their town, if it keeps the faith, or the nearest that does
    let (x, y) = u.tile();
    let keeper = u.city.filter(|&c| w.city(c).is_some_and(|c| c.religion == Some(faith))).or_else(|| {
        w.living_cities().filter(|c| c.religion == Some(faith)).min_by_key(|c| (c.cx - x).pow(2) + (c.cy - y).pow(2)).map(|c| c.id)
    });
    let place = keeper.map_or(Place::Ground(x, y), Place::Kept);
    const THINGS: [(&str, &str); 5] = [("el", "Báculo"), ("el", "Manto"), ("la", "Túnica"), ("los", "Huesos"), ("el", "Libro de Horas")];
    let (article, thing) = *w.rng.pick(&THINGS);
    let name = format!("{thing} de {}", u.name);
    let called = w.religions[faith as usize].called();
    let realm = u.kingdom;
    let first = match keeper.and_then(|c| w.city(c)) {
        Some(c) => format!("Guardad{} en {} tras la muerte del profeta", if article == "la" { "a" } else if article == "los" { "os" } else { "o" }, c.name),
        None => "Quedan junto al profeta donde murió".to_string(),
    };
    let id = make(w, Kind::Holy, article, name, realm, place, first);
    w.relics.list[id as usize].faith = Some(faith);
    if let Some(town) = keeper.and_then(|c| w.city(c)).map(|c| (c.name.clone(), c.cx, c.cy)) {
        let text = format!("Los fieles {} guardan en {} {}", of(&called), town.0, w.relics.list[id as usize].the());
        w.log(LogKind::Faith, text, town.1, town.2);
    }
}

/// Someone brought down a monster and keeps something of it.
pub fn trophy(w: &mut World, slayer: &Unit, prey: SpeciesId) {
    if !w.laws.get(Law::Relics) || !species::is_sapient(slayer.species) {
        return;
    }
    let (article, thing) = match prey {
        species::GOLEM => ("el", "Corazón de Piedra"),
        species::SERPENT => ("el", "Colmillo de la Sierpe"),
        species::GUARDIAN => ("la", "Corteza del Guardián"),
        species::EMBERBIRD => ("la", "Pluma de Brasa"),
        species::OGRE => ("el", "Cráneo del Ogro"),
        _ => return,
    };
    let realm = slayer.kingdom;
    if realm.is_some() && w.relics.about().filter(|r| r.kind == Kind::Trophy && r.realm == realm).count() >= TROPHIES {
        return;
    }
    let town = slayer.city.and_then(|c| w.city(c)).map(|c| c.name.clone());
    let (article, name) = unique(w, |_| (article, town.as_ref().map_or(thing.to_string(), |t| format!("{thing} de {t}"))));
    let first = format!("Trofeo de {}, que abatió a la bestia", slayer.name);
    make(w, Kind::Trophy, article, name, realm, Place::Held(slayer.id), first);
}

// ---------------------------------------------------------------- hand to hand

/// Someone who carried relics has died: whoever killed them takes them;
/// otherwise their family, their house or their town, or they stay where
/// they fell.
pub fn fallen(w: &mut World, u: &Unit) {
    if !w.relics.list.iter().any(|r| r.place == Place::Held(u.id)) {
        return;
    }
    let today = w.day();
    let (x, y) = u.tile();
    let fresh = w.tick.saturating_sub(u.last_hit) < 3 * TICKS_PER_DAY;
    let killer = u
        .attacker
        .filter(|_| fresh && u.hp <= 0)
        .and_then(|a| w.units.get(a))
        .filter(|k| species::is_sapient(k.species) && !k.dead && k.is_adult())
        .map(|k| (k.id, k.name.clone()));
    let heir = heir(w, u);
    let home = u.city.filter(|&c| w.city(c).is_some());
    let ids: Vec<u32> = w.relics.list.iter().filter(|r| r.place == Place::Held(u.id)).map(|r| r.id).collect();
    for id in ids {
        let kind = w.relics.list[id as usize].kind;
        let (place, text, told) = match (&killer, &heir, home) {
            (Some((k, name)), _, _) => (Place::Held(*k), format!("Pasa a {name}, que dio muerte a {}", u.name), Some(format!("{name} arrebata {{}} a {}", u.name))),
            // what a town owns goes back to it
            (None, _, Some(c)) if matches!(kind, Kind::Crown | Kind::Holy) => (Place::Kept(c), format!("Vuelve a {} tras la muerte de {}", town_name(w, c), u.name), None),
            (None, Some((h, name, tie)), _) => (Place::Held(*h), format!("Pasa a {name}, {tie}"), Some(format!("{name} hereda {{}} de {}", u.name))),
            (None, None, Some(c)) => (Place::Kept(c), format!("Queda en {} tras la muerte de {}", town_name(w, c), u.name), None),
            (None, None, None) => (Place::Ground(x, y), format!("Queda en el suelo donde cayó {}", u.name), None),
        };
        let r = &mut w.relics.list[id as usize];
        r.place = place;
        r.since = today;
        if matches!(place, Place::Held(_)) {
            r.hands += 1;
        }
        r.tell(today, text);
        let line = told.filter(|_| r.famous()).map(|t| t.replacen("{}", &r.the(), 1));
        if let Some(line) = line {
            let line = capitalise(&line);
            w.log(LogKind::Info, line, x, y);
        }
    }
}

fn town_name(w: &World, c: u32) -> String {
    w.city(c).map_or_else(String::new, |c| c.name.clone())
}

/// Who inherits from someone: their mate, then their eldest child in the
/// same town, then the eldest of their house there.
fn heir(w: &World, u: &Unit) -> Option<(UnitId, String, &'static str)> {
    let alive = |id: UnitId| w.units.get(id).filter(|o| !o.dead && o.is_adult() && species::is_sapient(o.species));
    if let Some(m) = w.hearts.mind(u.id).and_then(|m| m.mate).and_then(alive) {
        return Some((m.id, m.name.clone(), "su pareja"));
    }
    let near = |o: &&Unit| !o.dead && o.is_adult() && o.species == u.species && o.city.is_some() && o.city == u.city;
    let child = w.units.iter().filter(near).filter(|o| w.hearts.mind(o.id).is_some_and(|m| m.parents.contains(&Some(u.id)))).max_by_key(|o| o.age);
    if let Some(c) = child {
        return Some((c.id, c.name.clone(), "de su descendencia"));
    }
    let kin = w.units.iter().filter(near).filter(|o| u.clan != NO_CLAN && o.clan == u.clan).max_by_key(|o| o.age);
    kin.map(|k| (k.id, k.name.clone(), "de su misma casa"))
}

/// A ruler is crowned: the crown kept in their realm says so.
pub fn crowned(w: &mut World, kid: u32, name: &str) {
    let today = w.day();
    // their own crown, not one carried off from another realm
    let crown = w.relics.list.iter().position(|r| r.kind == Kind::Crown && r.realm == Some(kid) && matches!(r.place, Place::Kept(t) if w.city(t).is_some_and(|t| t.kingdom == kid)));
    if let Some(k) = crown {
        let r = &mut w.relics.list[k];
        r.hands += 1;
        r.tell(today, format!("Corona a {name}"));
    }
}

/// A town has been taken: its conquerors carry off what it kept.
pub fn seized(w: &mut World, cid: u32, new_k: u32) {
    if !w.relics.list.iter().any(|r| r.place == Place::Kept(cid)) {
        return;
    }
    let today = w.day();
    let Some((town, x, y)) = w.city(cid).map(|c| (c.name.clone(), c.cx, c.cy)) else { return };
    let winner = w.kingdom(new_k).map_or(String::new(), |k| k.name.clone());
    let by = crate::books::the_realm(&winner);
    let the_winner = capitalise(&by);
    let home = w.kingdom(new_k).and_then(|k| k.capital).filter(|&c| c != cid && w.city(c).is_some());
    let zeal = religion::of_realm(w, new_k).filter(|&f| w.religions.get(f as usize).is_some_and(|r| r.tenets & Tenet::HolyWar.bit() != 0));
    let has_crown = crown_of(w, new_k).is_some();
    let ids: Vec<u32> = w.relics.list.iter().filter(|r| r.place == Place::Kept(cid)).map(|r| r.id).collect();
    for id in ids {
        let r = &w.relics.list[id as usize];
        let (kind, faith, own) = (r.kind, r.faith, r.realm == Some(new_k));
        let to = home.map_or(Place::Kept(cid), Place::Kept);
        let dest = home.map_or(town.clone(), |h| town_name(w, h));
        let (place, deed, news) = match kind {
            Kind::Crown if own => (to, format!("{the_winner} la recupera al tomar {town}"), Some(format!("{the_winner} recupera {{}}"))),
            Kind::Crown if !has_crown => {
                (to, format!("Pasa a coronar a los soberanos {} al caer {town}", crate::books::of_realm(&winner)), Some(format!("{{}} pasa a coronar a los soberanos {}", crate::books::of_realm(&winner))))
            }
            Kind::Crown => (to, format!("{the_winner} se la lleva a {dest} como botín"), Some(format!("{the_winner} se lleva {{}} de {town}"))),
            Kind::Holy if zeal.is_some_and(|z| Some(z) != faith) => (Place::Lost, format!("Destruid{} por los conquistadores de {town}", r.e()), Some(format!("Los conquistadores de {town} destruyen {{}}"))),
            Kind::Holy => (to, format!("Llevad{} a {dest} por {by}", r.e()), Some(format!("{the_winner} se lleva {{}} de {town}"))),
            Kind::Blade | Kind::Trophy => (to, format!("Llevad{} a {dest} por {by}", r.e()), None),
        };
        let r = &mut w.relics.list[id as usize];
        r.place = place;
        r.since = today;
        r.tell(today, deed);
        if kind == Kind::Crown && !own && !has_crown {
            r.realm = Some(new_k);
            r.realm_name = winner.clone();
            r.color = w.kingdoms.get(new_k as usize).and_then(|k| k.as_ref()).map_or(r.color, |k| k.color);
        }
        let the = r.the();
        if place == Place::Lost {
            w.relics.lost += 1;
        } else if !own && kind != Kind::Trophy && kind != Kind::Blade {
            w.relics.seized += 1;
        }
        if let Some(n) = news {
            w.log(LogKind::War, capitalise(&n.replacen("{}", &the, 1)), x, y);
        }
    }
}

/// A town is gone: what it kept lies under its ruins, or where it stood.
pub fn buried(w: &mut World, cid: u32, ruin: Option<u32>, (x, y): (i32, i32), town: &str) {
    let today = w.day();
    for r in w.relics.list.iter_mut().filter(|r| r.place == Place::Kept(cid)) {
        r.place = ruin.map_or(Place::Ground(x, y), Place::Buried);
        r.since = today;
        let e = r.e();
        r.tell(today, format!("Enterrad{e} bajo las ruinas de {town}"));
    }
}

/// Ruins that crumble away take what they hid with them.
pub fn ruin_gone(w: &mut World, ruin: u32, town: &str) {
    let today = w.day();
    let mut gone = Vec::new();
    for r in w.relics.list.iter_mut().filter(|r| r.place == Place::Buried(ruin)) {
        r.place = Place::Lost;
        r.since = today;
        r.tell(today, format!("Se pierde para siempre bajo las ruinas de {town}"));
        gone.push(r.the());
    }
    w.relics.lost += gone.len() as u32;
    for the in gone {
        w.log(LogKind::Info, format!("Las ruinas de {town} se llevan para siempre {the}"), 0, 0);
    }
}

/// A town clears the ruins on its land and keeps what it finds.
pub fn reclaimed(w: &mut World, ruin: u32, cid: u32, ruin_name: &str) {
    let today = w.day();
    let town = town_name(w, cid);
    for r in w.relics.list.iter_mut().filter(|r| r.place == Place::Buried(ruin)) {
        r.place = Place::Kept(cid);
        r.since = today;
        let e = r.e();
        r.tell(today, format!("Desenterrad{e} en {town}, entre las ruinas de {ruin_name}"));
    }
}

/// Digging in ruins: someone may turn up a relic.
pub fn unearth(w: &mut World, ruin: u32, who: UnitId) {
    if !w.relics.list.iter().any(|r| r.place == Place::Buried(ruin)) || !w.rng.chance(FIND) {
        return;
    }
    let Some(id) = w.relics.list.iter().find(|r| r.place == Place::Buried(ruin)).map(|r| r.id) else { return };
    let Some((name, x, y)) = w.units.get(who).map(|u| (u.name.clone(), u.x, u.y)) else { return };
    let ruin_name = w.ruins.get(ruin).map_or(String::new(), |o| o.name.clone());
    let today = w.day();
    let r = &mut w.relics.list[id as usize];
    r.place = Place::Held(who);
    r.since = today;
    r.hands += 1;
    let e = r.e();
    r.tell(today, format!("Desenterrad{e} por {name} en las ruinas de {ruin_name}"));
    let text = format!("{name} encuentra {} en las ruinas de {ruin_name}", r.the());
    w.log(LogKind::Info, text, x as i32, y as i32);
    w.push_event(Event::Magic { x, y, color: 0xffd040 });
}

// ---------------------------------------------------------------- calendar

pub fn update_day(w: &mut World) {
    if !w.laws.get(Law::Relics) {
        return;
    }
    let today = w.day();
    if !w.relics.list.is_empty() {
        settle(w, today);
    }
    if today.is_multiple_of(DAYS_PER_YEAR) {
        yearly(w);
    }
}

/// Where each relic ends up today: home with whoever carries it, handed to
/// a warrior by the town that keeps it, picked up from the ground.
fn settle(w: &mut World, today: u64) {
    for k in 0..w.relics.list.len() {
        let r = &w.relics.list[k];
        match r.place {
            Place::Held(u) => {
                let Some(o) = w.units.get(u) else {
                    // died today: whoever comes after them is settled when
                    // they are laid to rest
                    if w.units.is_dead_at(u.idx as usize) {
                        continue;
                    }
                    let r = &mut w.relics.list[k];
                    r.place = Place::Lost;
                    r.tell(today, "Nadie vuelve a saber de ello".to_string());
                    w.relics.lost += 1;
                    continue;
                };
                // crowns and holy relics belong to a town, not to a person
                let home = o.city.and_then(|c| w.city(c)).filter(|c| o.dist2(c.cx as f32 + 0.5, c.cy as f32 + 0.5) < 64.0).map(|c| (c.id, c.name.clone()));
                if let Some((c, town)) = home.filter(|_| matches!(r.kind, Kind::Crown | Kind::Holy)) {
                    let r = &mut w.relics.list[k];
                    r.place = Place::Kept(c);
                    r.since = today;
                    let e = r.e();
                    r.tell(today, format!("Llevad{e} a {town}"));
                }
            }
            Place::Kept(c) => {
                let Some(city) = w.city(c) else {
                    w.relics.list[k].place = Place::Lost;
                    w.relics.lost += 1;
                    continue;
                };
                let kid = city.kingdom;
                let capital = w.kingdom(kid).and_then(|k| k.capital).filter(|&cap| cap != c);
                if r.kind == Kind::Crown && r.realm == Some(kid) {
                    // the crown goes where the court is
                    if let Some(cap) = capital {
                        w.relics.list[k].place = Place::Kept(cap);
                    }
                } else if r.kind == Kind::Blade
                    && (today + k as u64).is_multiple_of(DAYS_PER_MONTH)
                    && let Some(who) = champion(w, c)
                {
                    let (town, name) = (city.name.clone(), w.units.get(who).map_or(String::new(), |u| u.name.clone()));
                    let r = &mut w.relics.list[k];
                    r.place = Place::Held(who);
                    r.since = today;
                    r.hands += 1;
                    let it = r.pronoun();
                    r.tell(today, format!("{town} se {it} entrega a {name}"));
                }
            }
            Place::Ground(x, y) => {
                if !w.grid.in_bounds(x, y) || w.grid.is_water_i(w.grid.idx(x, y)) || today > r.since + FORGOTTEN * DAYS_PER_YEAR {
                    let r = &mut w.relics.list[k];
                    r.place = Place::Lost;
                    r.tell(today, "Nadie vuelve a saber de ello".to_string());
                    w.relics.lost += 1;
                    continue;
                }
                let finder = heart::people(w, x, y, GLIMPSE as i32)
                    .into_iter()
                    .filter_map(|id| w.units.get(id))
                    .find(|u| u.is_adult() && !u.dead)
                    .map(|u| (u.id, u.name.clone()));
                if let Some((who, name)) = finder {
                    let r = &mut w.relics.list[k];
                    r.place = Place::Held(who);
                    r.since = today;
                    r.hands += 1;
                    let e = r.e();
                    r.tell(today, format!("Hallad{e} en el suelo por {name}"));
                    let text = format!("{name} encuentra {} tirad{} en el suelo", r.the(), r.e());
                    let famous = r.famous();
                    if famous {
                        w.log(LogKind::Info, text, x, y);
                    }
                }
            }
            Place::Buried(ruin) => {
                if w.ruins.get(ruin).is_none() {
                    w.relics.list[k].place = Place::Lost;
                    w.relics.lost += 1;
                }
            }
            Place::Lost => {}
        }
    }
}

/// Once a year: new weapons and crowns.
fn yearly(w: &mut World) {
    let realms: Vec<u32> = w.living_kingdoms().map(|k| k.id).collect();
    for kid in realms {
        let blades = w.relics.about().filter(|r| r.kind == Kind::Blade && r.realm == Some(kid)).count();
        if blades < BLADES && lore::knows(w, kid, Lore::Ironwork) && w.rng.chance(FORGING) {
            let smithy = w.living_cities().find(|c| c.kingdom == kid && c.workshop).map(|c| c.id);
            if let Some(cid) = smithy {
                forge(w, cid, None);
            }
        }
        let towns = w.living_cities().filter(|c| c.kingdom == kid).count();
        if towns >= CROWN_TOWNS && crown_of(w, kid).is_none() && w.rng.chance(0.25) {
            crown(w, kid);
        }
    }
}

// ---------------------------------------------------------------- gods

/// The gods give a legendary weapon to whoever is nearest within the brush.
pub fn bestow(w: &mut World, cx: i32, cy: i32, r: i32) -> bool {
    let (x, y) = (cx as f32 + 0.5, cy as f32 + 0.5);
    let near = |id: &UnitId| w.units.get(*id).map_or(f32::MAX, |u| u.dist2(x, y));
    let Some(who) = heart::people(w, cx, cy, r.max(1)).into_iter().filter(|&id| w.units.get(id).is_some_and(|u| u.is_adult())).min_by(|a, b| near(a).total_cmp(&near(b)))
    else {
        return false;
    };
    let Some(cid) = w.units.get(who).and_then(|u| u.city) else {
        // a wanderer: forged nowhere
        let name = w.units.get(who).map_or(String::new(), |u| u.name.clone());
        let (article, title) = unique(w, |rng| blade_name(rng, "los Dioses"));
        let kid = w.units.get(who).and_then(|u| u.kingdom);
        let id = make(w, Kind::Blade, article, title, kid, Place::Held(who), format!("Regalo de los dioses a {name}"));
        let text = format!("Los dioses entregan {} a {name}", w.relics.list[id as usize].the());
        w.log(LogKind::Info, text, cx, cy);
        return true;
    };
    forge(w, cid, Some(who)).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::species::HUMAN;
    use crate::terrain::H_LAND;
    use crate::traits::Trait;

    /// Two realms of a town each on a plain, twelve souls in each.
    fn realms() -> (World, u32, u32) {
        let mut w = World::empty(120, 60, 9);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w.laws.set(Law::Disasters, false);
        let mut ids = Vec::new();
        for &(x, y) in &[(25, 30), (75, 30)] {
            let id = w.spawn_unit(HUMAN, x, y, 25.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(&mut w, &mut founder, x, y, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            let kid = w.city(cid).unwrap().kingdom;
            for k in 0..11 {
                let p = w.spawn_unit(HUMAN, x - 3 + k % 6, y + 3 + k / 6, 25.0).unwrap();
                let u = w.units.get_mut(p).unwrap();
                (u.city, u.kingdom, u.job) = (Some(cid), Some(kid), Job::Warrior);
            }
            w.city_mut(cid).unwrap().food = 5000;
            ids.push(cid);
        }
        civ::census(&mut w);
        (w, ids[0], ids[1])
    }

    fn citizen(w: &World, cid: u32, skip: usize) -> UnitId {
        w.units.iter().filter(|u| u.city == Some(cid)).nth(skip).unwrap().id
    }

    #[test]
    fn a_forged_blade_strikes_harder_and_is_taken_by_whoever_kills() {
        let (mut w, a, b) = realms();
        let id = forge(&mut w, a, None).expect("forged");
        let r = &w.relics.list[id as usize];
        let Place::Held(owner) = r.place else { panic!("{:?}", r.place) };
        assert!(r.story[0].text.starts_with("Forjad"));
        assert_eq!(edge(&w, owner), EDGE);
        let foe = citizen(&w, b, 2);
        let mut u = w.units.get(owner).unwrap().clone();
        (u.hp, u.attacker, u.last_hit) = (0, Some(foe), w.tick);
        fallen(&mut w, &u);
        assert_eq!(w.relics.list[id as usize].place, Place::Held(foe));
        assert_eq!(w.relics.list[id as usize].hands, 2);
        assert!(w.chronicle.iter().any(|e| e.text.contains(" arrebata ")));
    }

    #[test]
    fn the_family_inherits_and_then_the_town() {
        let (mut w, a, _) = realms();
        let owner = citizen(&w, a, 1);
        let id = forge(&mut w, a, Some(owner)).unwrap();
        // nobody of theirs: the town keeps it, and hands it to a warrior
        let u = w.units.get(owner).unwrap().clone();
        w.units.get_mut(owner).unwrap().dead = true;
        fallen(&mut w, &u);
        let place = w.relics.list[id as usize].place;
        let mate_or_kin = matches!(place, Place::Held(h) if h != owner);
        assert!(mate_or_kin || place == Place::Kept(a), "{place:?}");
    }

    #[test]
    fn a_crown_holds_the_realm_together_until_it_is_taken() {
        let (mut w, a, b) = realms();
        let ka = w.city(a).unwrap().kingdom;
        let kb = w.city(b).unwrap().kingdom;
        w.city_mut(a).unwrap().gold = 100;
        let id = crown(&mut w, ka).expect("a crown");
        assert_eq!(w.city(a).unwrap().gold, 100 - CROWN_COST);
        assert_eq!(unrest(&w, ka), LEGITIMACY);
        assert_eq!(plots(&w, ka), SAFE_THRONE);
        // the other realm has none: it takes this one for its own
        w.city_mut(a).unwrap().kingdom = kb;
        seized(&mut w, a, kb);
        let r = &w.relics.list[id as usize];
        assert_eq!(r.realm, Some(kb));
        assert_eq!(r.place, Place::Kept(b), "carried to their capital");
        assert!(w.chronicle.iter().any(|e| e.text.contains("pasa a coronar")));
    }

    #[test]
    fn a_stolen_crown_shames_its_realm() {
        let (mut w, a, b) = realms();
        let (ka, kb) = (w.city(a).unwrap().kingdom, w.city(b).unwrap().kingdom);
        w.city_mut(a).unwrap().gold = 100;
        w.city_mut(b).unwrap().gold = 100;
        crown(&mut w, ka).unwrap();
        let theirs = crown(&mut w, kb).unwrap();
        w.relics.list[theirs as usize].place = Place::Kept(a);
        assert_eq!(unrest(&w, kb), SHAME);
        assert!(regard(&w, ka, kb) < 0.0);
        // booty crowns nobody
        crowned(&mut w, ka, "Nadie");
        assert!(!w.relics.list[theirs as usize].story.iter().any(|d| d.text == "Corona a Nadie"));
        assert!(w.relics.list.iter().any(|r| r.realm == Some(ka) && r.story.iter().any(|d| d.text == "Corona a Nadie")));
    }

    #[test]
    fn prophets_leave_holy_relics_that_spread_the_faith() {
        let (mut w, a, _) = realms();
        let p = citizen(&w, a, 3);
        w.units.get_mut(p).unwrap().add_trait(Trait::Prophet);
        let name = w.units.get(p).unwrap().name.clone();
        w.religions.push(crate::religion::Religion {
            id: 0,
            name: "Fe".into(),
            article: "la".into(),
            founder: name,
            origin: String::new(),
            tenets: 0,
            parent: None,
            founded: 0,
            cities: 1,
            peak: 1,
            extinct: None,
            color: 0,
        });
        w.city_mut(a).unwrap().religion = Some(0);
        let u = w.units.get(p).unwrap().clone();
        saint(&mut w, &u);
        let r = w.relics.list.last().unwrap();
        assert_eq!((r.kind, r.place, r.faith), (Kind::Holy, Place::Kept(a), Some(0)));
        assert_eq!(pilgrims(&w, a, 0), PILGRIMS);
        assert_eq!(steadfast(&w, a, Some(0)), STEADFAST);
    }

    #[test]
    fn what_falls_is_found_or_forgotten() {
        let (mut w, a, _) = realms();
        let owner = citizen(&w, a, 0);
        let id = forge(&mut w, a, Some(owner)).unwrap();
        // far from anyone, out on the plain
        w.relics.list[id as usize].place = Place::Ground(100, 10);
        let today = w.day();
        settle(&mut w, today);
        assert_eq!(w.relics.list[id as usize].place, Place::Ground(100, 10));
        // someone walks by
        let passer = citizen(&w, a, 4);
        let u = w.units.get_mut(passer).unwrap();
        (u.x, u.y) = (100.5, 11.5);
        let today = w.day();
        settle(&mut w, today);
        assert_eq!(w.relics.list[id as usize].place, Place::Held(passer));
        // and, much later, what nobody finds is lost
        w.relics.list[id as usize].place = Place::Ground(5, 5);
        w.relics.list[id as usize].since = 0;
        settle(&mut w, FORGOTTEN * DAYS_PER_YEAR + 1);
        assert_eq!(w.relics.list[id as usize].place, Place::Lost);
    }

    #[test]
    fn relics_lie_in_ruins_until_dug_up() {
        let (mut w, a, b) = realms();
        let id = forge(&mut w, a, None).unwrap();
        w.relics.list[id as usize].place = Place::Kept(a);
        w.city_mut(a).unwrap().housing = 30;
        civ::destroy_city(&mut w, a);
        let Place::Buried(ruin) = w.relics.list[id as usize].place else { panic!("{:?}", w.relics.list[id as usize].place) };
        let digger = citizen(&w, b, 0);
        for _ in 0..200 {
            unearth(&mut w, ruin, digger);
        }
        assert_eq!(w.relics.list[id as usize].place, Place::Held(digger));
        assert!(w.relics.list[id as usize].story.iter().any(|d| d.text.starts_with("Desenterrad")));
    }

    #[test]
    fn monsters_leave_trophies_that_make_towns_proud() {
        let (mut w, a, _) = realms();
        let slayer = w.units.get(citizen(&w, a, 0)).unwrap().clone();
        trophy(&mut w, &slayer, species::OGRE);
        assert!(w.relics.list[0].name.starts_with("Cráneo del Ogro"));
        assert!(pride(&w, a) > 0.0);
        w.laws.set(Law::Relics, false);
        assert_eq!(pride(&w, a), 0.0);
    }

    #[test]
    fn kinds_are_in_order() {
        assert!(KINDS.iter().enumerate().all(|(i, k)| *k as usize == i));
    }
}
