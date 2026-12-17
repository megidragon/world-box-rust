//! Books. Towns that know how to write put down what they know, what they
//! believe, what befell them and what they dream. A book is written in the
//! language of its town and lives in copies: traders and neighbours carry
//! them from shelf to shelf, libraries keep many and translate those nobody
//! can read, and fire, ruin and zealots destroy them. With its last copy a
//! book is lost for good.
//!
//! Books do something where they are understood: treatises speed up learning,
//! chronicles bind a town to its rulers, sacred books hold a faith together,
//! travels bring realms closer, poems and tales lift the spirits.

use serde::{Deserialize, Serialize};

use crate::civ::{self, Building, BuildingKind};
use crate::events::{Emote, Event, LogKind};
use crate::heart::{self, Cause};
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::religion::{self, Tenet};
use crate::rng::Rng;
use crate::tongue::{self, CLEAR, CONCEPTS};
use crate::trade;
use crate::traits::Trait;
use crate::unit::{Job, UnitId};
use crate::wonders::Wonder;
use crate::world::{DAYS_PER_MONTH, DAYS_PER_YEAR, World};

pub const LIBRARY_WOOD: i32 = 45;
pub const LIBRARY_STONE: i32 = 25;
/// Books that fit in a town hall, and how many more in a library.
const HALL_ROOM: usize = 3;
const LIBRARY_ROOM: usize = 12;
/// Monthly chance that a town writes a book, or gets a copy of one.
const WRITING: f32 = 0.011;
const COPYING: f32 = 0.05;
/// How often what is written turns out a masterpiece.
const GREATNESS: f32 = 0.07;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Genre {
    Chronicle,
    Treatise,
    Poems,
    Sacred,
    Travels,
    Tales,
}

pub const GENRES: [Genre; 6] = [Genre::Chronicle, Genre::Treatise, Genre::Poems, Genre::Sacred, Genre::Travels, Genre::Tales];

impl Genre {
    pub fn name(self) -> &'static str {
        match self {
            Genre::Chronicle => "Crónica",
            Genre::Treatise => "Tratado",
            Genre::Poems => "Poemas",
            Genre::Sacred => "Libro sagrado",
            Genre::Travels => "Viajes",
            Genre::Tales => "Cuentos",
        }
    }

    /// What it does where people can read it.
    pub fn effect(self) -> &'static str {
        match self {
            Genre::Chronicle => "La ciudad se siente parte del reino y se rebela menos.",
            Genre::Treatise => "Su reino aprende más deprisa, y mucho más sobre lo que explica.",
            Genre::Poems | Genre::Tales => "Alegra a quienes lo leen.",
            Genre::Sacred => "Su fe se extiende mejor y resiste a las demás.",
            Genre::Travels => "Mejora lo que se piensa del reino que describe.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub genre: Genre,
    pub author: String,
    writer: UnitId,
    /// Town and realm where it was written.
    pub town: String,
    pub realm: u32,
    /// Language it was first written in.
    pub tongue: u32,
    pub written: u64,
    /// What it is about: a realm (chronicles and travels), a discovery
    /// (treatises) or a faith (sacred books).
    pub subject: u32,
    pub summary: String,
    /// A masterpiece: everyone wants a copy.
    pub great: bool,
    pub copies: u32,
    /// Most copies there ever were.
    pub peak: u32,
    /// When the last copy was lost.
    pub lost: Option<u64>,
}

/// One copy of a book, perhaps a translation.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Volume {
    pub book: u32,
    pub tongue: u32,
}

/// Every book ever written, and the copies each town keeps, by city id.
#[derive(Default, Serialize, Deserialize)]
pub struct Books {
    pub list: Vec<Book>,
    shelves: Vec<Vec<Volume>>,
}

// ---------------------------------------------------------------- reading

/// The copies a town keeps.
pub fn shelf(w: &World, city: u32) -> &[Volume] {
    w.books.shelves.get(city as usize).map_or(&[], |s| s.as_slice())
}

pub fn library_of(w: &World, city: u32) -> Option<&Building> {
    let c = w.city(city)?;
    c.buildings.iter().filter_map(|&b| w.building(b)).find(|b| b.kind == BuildingKind::Library && b.done())
}

/// Books a town has room for.
pub fn room(w: &World, city: u32) -> usize {
    let Some(c) = w.city(city) else { return 0 };
    let mut n = HALL_ROOM;
    if library_of(w, city).is_some() {
        n += LIBRARY_ROOM + if lore::knows(w, c.kingdom, Lore::Printing) { LIBRARY_ROOM } else { 0 };
    }
    if great_library(w) == Some(city) {
        n += 40;
    }
    n
}

/// Town of the Great Library, if it stands.
fn great_library(w: &World) -> Option<u32> {
    w.wonders.get(Wonder::Library as usize).and_then(|s| s.building).and_then(|b| w.building(b)).filter(|b| b.done()).map(|b| b.city)
}

/// Can the people of a town read this copy?
pub fn legible(w: &World, city: u32, v: Volume) -> bool {
    !w.laws.get(Law::Tongues) || tongue::of_city(w, city).is_none_or(|t| tongue::closeness(w, t.id, v.tongue) >= CLEAR)
}

/// The books of a town that its people can read.
pub fn readable(w: &World, city: u32) -> impl Iterator<Item = &Book> {
    let on = w.laws.get(Law::Books);
    shelf(w, city).iter().filter(move |&&v| on && legible(w, city, v)).filter_map(|v| w.books.list.get(v.book as usize))
}

/// How many books a town has in a given language.
pub fn written_in(w: &World, city: u32, tongue: u32) -> usize {
    if w.laws.get(Law::Books) { shelf(w, city).iter().filter(|v| v.tongue == tongue).count() } else { 0 }
}

/// Books someone has written.
pub fn by(w: &World, who: UnitId) -> impl Iterator<Item = &Book> {
    w.books.list.iter().filter(move |b| b.writer == who)
}

/// Does any town of a realm have a readable treatise on something?
pub fn explains(w: &World, kingdom: u32, l: Lore) -> bool {
    w.living_cities()
        .filter(|c| c.kingdom == kingdom)
        .any(|c| readable(w, c.id).any(|b| b.genre == Genre::Treatise && b.subject == l as u32))
}

/// Lore a realm gains each year from its books: treatises that its people
/// can read, each counted once, and the scholars of its libraries.
pub fn learning(w: &World, kingdom: u32) -> f32 {
    let mut read: Vec<u32> = Vec::new();
    let mut gain = 0.0;
    for c in w.living_cities().filter(|c| c.kingdom == kingdom) {
        read.extend(readable(w, c.id).filter(|b| b.genre == Genre::Treatise).map(|b| b.id));
        if w.laws.get(Law::Books) && library_of(w, c.id).is_some() {
            gain += 0.5;
        }
    }
    read.sort_unstable();
    read.dedup();
    gain + read.len().min(6) as f32 * 0.5
}

/// What poems and tales do for the mood of a town.
pub fn delight(w: &World, city: u32) -> f32 {
    let joy: f32 = readable(w, city).filter(|b| matches!(b.genre, Genre::Poems | Genre::Tales)).map(|b| if b.great { 2.0 } else { 0.8 }).sum();
    joy.min(4.0)
}

/// Towns that read of the deeds of their realm stand by it.
pub fn unrest(w: &World, city: u32, kingdom: u32) -> f32 {
    if readable(w, city).any(|b| b.genre == Genre::Chronicle && b.subject == kingdom) { 0.75 } else { 1.0 }
}

/// Does a town keep the sacred book of a faith where it can read it?
pub fn preaches(w: &World, city: u32, faith: u32) -> bool {
    readable(w, city).any(|b| b.genre == Genre::Sacred && b.subject == faith)
}

/// What realm `a` has read of the lands of `b`.
pub fn regard(w: &World, a: u32, b: u32) -> f32 {
    let Some(capital) = w.kingdom(a).and_then(|k| k.capital) else { return 0.0 };
    if readable(w, capital).any(|x| x.genre == Genre::Travels && x.subject == b) { 0.12 } else { 0.0 }
}

// ---------------------------------------------------------------- shelves

fn shelve(w: &mut World, city: u32, v: Volume) {
    let s = &mut w.books.shelves;
    if s.len() <= city as usize {
        s.resize_with(city as usize + 1, Vec::new);
    }
    s[city as usize].push(v);
    let b = &mut w.books.list[v.book as usize];
    b.copies += 1;
    b.peak = b.peak.max(b.copies);
    b.lost = None;
}

/// Destroys a copy; the title, if it was the last one.
fn destroy(w: &mut World, v: Volume) -> Option<String> {
    let now = w.day();
    let b = &mut w.books.list[v.book as usize];
    b.copies = b.copies.saturating_sub(1);
    (b.copies == 0).then(|| {
        b.lost = Some(now);
        b.title.clone()
    })
}

/// Destroys several copies and mourns what is gone for good.
fn destroy_all(w: &mut World, gone: Vec<Volume>, x: i32, y: i32) {
    let best = gone.iter().map(|v| &w.books.list[v.book as usize]).filter(|b| b.copies == 1).max_by_key(|b| (b.great, b.peak)).map(|b| b.id);
    let lost: Vec<String> = gone.into_iter().filter_map(|v| destroy(w, v)).collect();
    if let Some(b) = best.map(|b| &w.books.list[b as usize]) {
        let others = match lost.len() - 1 {
            0 => String::new(),
            1 => " y otro libro".to_string(),
            n => format!(" y otros {n} libros"),
        };
        let text = format!("Se pierde para siempre «{}», de {}{others}", b.title, b.author);
        w.log(LogKind::Letters, text, x, y);
    }
}

/// Makes room on a shelf by giving away something common; false if every
/// book there is too rare to part with.
fn make_room(w: &mut World, city: u32) -> bool {
    if shelf(w, city).len() < room(w, city) {
        return true;
    }
    let common = (0..shelf(w, city).len())
        .map(|i| (w.books.list[shelf(w, city)[i].book as usize].copies, i))
        .filter(|&(n, i)| n >= 3 && !w.books.list[shelf(w, city)[i].book as usize].great)
        .max();
    let Some((_, i)) = common else { return false };
    let v = w.books.shelves[city as usize].swap_remove(i);
    destroy(w, v);
    true
}

/// A building came down: if it was the library, most of its books went too.
pub fn burnt(w: &mut World, city: u32, kind: BuildingKind) {
    if kind != BuildingKind::Library && kind != BuildingKind::Wonder {
        return;
    }
    let left = room(w, city);
    let mut gone = Vec::new();
    while shelf(w, city).len() > left {
        let i = w.rng.below(shelf(w, city).len() as u32) as usize;
        gone.push(w.books.shelves[city as usize].swap_remove(i));
    }
    let Some((name, x, y)) = w.city(city).map(|c| (c.name.clone(), c.cx, c.cy)).filter(|_| !gone.is_empty()) else { return };
    let n = gone.len();
    w.log(LogKind::Letters, format!("Cae la biblioteca de {name} y se {}", if n == 1 { "destruye un libro".into() } else { format!("destruyen {n} libros") }), x, y);
    destroy_all(w, gone, x, y);
}

/// A town is gone: a few of its books are saved in the nearest one. The
/// rest are handed back, still on record, to be buried in its ruins or lost.
pub fn ruined(w: &mut World, city: u32, x: i32, y: i32) -> Vec<Volume> {
    let Some(all) = w.books.shelves.get_mut(city as usize).map(std::mem::take) else { return Vec::new() };
    let refuge = w.living_cities().map(|c| ((c.cx - x).pow(2) + (c.cy - y).pow(2), c.id)).min().filter(|r| r.0 <= 60 * 60).map(|r| r.1);
    let mut gone = Vec::new();
    for v in all {
        match refuge {
            Some(r) if w.rng.chance(0.35) && !shelf(w, r).iter().any(|o| o.book == v.book) && make_room(w, r) => w.books.shelves_mut(r).push(v),
            _ => gone.push(v),
        }
    }
    gone
}

/// Copies that are gone, mourning those that were the last.
pub(crate) fn lose(w: &mut World, gone: Vec<Volume>, x: i32, y: i32) {
    destroy_all(w, gone, x, y);
}

/// Copies left under the ruins of a town. Nobody can read them there, so
/// they count as lost until someone digs them up.
pub(crate) fn bury(w: &mut World, under: &[Volume], town: &str, x: i32, y: i32) {
    let best = under.iter().map(|v| &w.books.list[v.book as usize]).filter(|b| b.copies == 1).max_by_key(|b| (b.great, b.peak)).map(|b| b.id);
    for &v in under {
        destroy(w, v);
    }
    if let Some(b) = best.map(|b| &w.books.list[b as usize]) {
        let text = format!("Queda bajo las ruinas de {town} el último ejemplar de «{}», de {}", b.title, b.author);
        w.log(LogKind::Letters, text, x, y);
    }
}

/// A copy dug up from the ruins goes on a town's shelf. None if the town
/// has it already or no room for it; otherwise the day it had been lost
/// since, if it was the only one left.
pub(crate) fn unearth(w: &mut World, city: u32, v: Volume) -> Option<Option<u64>> {
    if w.city(city).is_none() || shelf(w, city).iter().any(|o| o.book == v.book) || !make_room(w, city) {
        return None;
    }
    let lost = w.books.list[v.book as usize].lost;
    shelve(w, city, v);
    Some(lost)
}

#[cfg(test)]
pub(crate) fn tests_book(w: &mut World, cid: u32) -> u32 {
    let who = w.units.iter().find(|u| u.city == Some(cid)).unwrap().id;
    write(w, cid, Some(who), true).unwrap()
}

impl Books {
    fn shelves_mut(&mut self, city: u32) -> &mut Vec<Volume> {
        if self.shelves.len() <= city as usize {
            self.shelves.resize_with(city as usize + 1, Vec::new);
        }
        &mut self.shelves[city as usize]
    }
}

/// The victors carry the best books of a conquered town off to their
/// capital, and zealots burn those of another faith.
pub fn looted(w: &mut World, city: u32, victor: u32) {
    if !w.laws.get(Law::Books) || shelf(w, city).is_empty() {
        return;
    }
    let Some((name, x, y)) = w.city(city).map(|c| (c.name.clone(), c.cx, c.cy)) else { return };
    let faith = religion::of_realm(w, victor);
    if let Some(f) = faith.and_then(|f| w.religions.get(f as usize)).filter(|r| r.tenets & Tenet::HolyWar.bit() != 0) {
        let (id, called) = (f.id, f.called());
        let list = &w.books.list;
        let heresy = |v: &Volume| list.get(v.book as usize).is_some_and(|b| b.genre == Genre::Sacred && b.subject != id);
        let (pyre, kept): (Vec<_>, Vec<_>) = w.books.shelves[city as usize].iter().partition(|v| heresy(v));
        w.books.shelves[city as usize] = kept;
        if !pyre.is_empty() {
            w.log(LogKind::Letters, format!("Arden en {name} los libros contrarios a {called}"), x, y);
            destroy_all(w, pyre, x, y);
        }
    }
    let Some(home) = w.kingdom(victor).and_then(|k| k.capital).filter(|&h| h != city) else { return };
    for _ in 0..2 {
        let wanted = (0..shelf(w, city).len())
            .filter(|&i| !shelf(w, home).iter().any(|o| o.book == shelf(w, city)[i].book))
            .max_by_key(|&i| (w.books.list[shelf(w, city)[i].book as usize].great, i));
        let Some(i) = wanted else { break };
        if !make_room(w, home) {
            break;
        }
        let v = w.books.shelves[city as usize].swap_remove(i);
        w.books.shelves_mut(home).push(v);
    }
}

// ---------------------------------------------------------------- calendar

/// Once a month, each town on a day of its own, books are written, copied,
/// translated and read.
pub fn update(w: &mut World) {
    if !w.laws.get(Law::Books) {
        return;
    }
    let turn = w.day() % DAYS_PER_MONTH;
    let towns: Vec<u32> = w.living_cities().map(|c| c.id).filter(|&c| c as u64 * 7 % DAYS_PER_MONTH == turn).collect();
    for cid in towns {
        if lore::city_knows(w, cid, Lore::Writing) {
            let (library, press) = (library_of(w, cid).is_some(), lore::city_knows(w, cid, Lore::Printing));
            let pop = w.city(cid).map_or(0, |c| c.pop);
            // the more there is to read, the harder it is to say something new
            let read = 1.0 + w.books.list.len() as f32 / 800.0;
            let zeal = (pop as f32 / 25.0).min(1.5) * if library { 1.8 } else { 1.0 } / read;
            if w.rng.chance(WRITING * zeal) {
                write(w, cid, None, false);
            }
            if w.rng.chance(COPYING * if library { 1.6 } else { 1.0 } * if press { 2.0 } else { 1.0 }) {
                copy(w, cid);
            }
            if library {
                translate(w, cid);
            }
        }
        read(w, cid);
    }
}

/// Someone picks up a book.
fn read(w: &mut World, cid: u32) {
    if !w.laws.get(Law::Feelings) || readable(w, cid).next().is_none() {
        return;
    }
    let n = w.census.city_members.get(cid as usize).map_or(0, |m| m.len() as u32);
    for _ in 0..n.div_ceil(25) {
        let idx = w.census.city_members[cid as usize][w.rng.below(n) as usize];
        if let Some(id) = w.units.get_idx(idx).filter(|u| u.city == Some(cid) && u.is_adult()).map(|u| u.id) {
            heart::remember(w, id, Cause::Read);
        }
    }
}

/// Gets a copy of something a partner or a sister town has.
fn copy(w: &mut World, cid: u32) {
    let Some(kingdom) = w.city(cid).map(|c| c.kingdom) else { return };
    let mut from: Vec<u32> = trade::routes_of(w, cid).map(|r| if r.a == cid { r.b } else { r.a }).collect();
    from.extend(w.living_cities().filter(|c| c.kingdom == kingdom && c.id != cid).map(|c| c.id));
    from.retain(|&c| !shelf(w, c).is_empty());
    if from.is_empty() {
        return;
    }
    let source = from[w.rng.below(from.len() as u32) as usize];
    // masterpieces are worth three of any other
    let mut offer: Vec<Volume> = Vec::new();
    for &v in shelf(w, source).iter().filter(|v| !shelf(w, cid).iter().any(|o| o.book == v.book)) {
        offer.extend(std::iter::repeat_n(v, if w.books.list[v.book as usize].great { 3 } else { 1 }));
    }
    if offer.is_empty() {
        return;
    }
    let v = *w.rng.pick(&offer);
    // nobody copies what they cannot read, save for a library
    if (legible(w, cid, v) || library_of(w, cid).is_some()) && make_room(w, cid) {
        shelve(w, cid, v);
    }
}

/// The scholars of a library turn a book nobody reads into their own tongue.
fn translate(w: &mut World, cid: u32) {
    let Some(mine) = tongue::of_city(w, cid).map(|t| t.id) else { return };
    let strange: Vec<usize> = (0..shelf(w, cid).len()).filter(|&i| !legible(w, cid, shelf(w, cid)[i])).collect();
    if strange.is_empty() {
        return;
    }
    let i = *w.rng.pick(&strange);
    let v = shelf(w, cid)[i];
    let Some(old) = w.tongues.list.get(v.tongue as usize) else { return };
    let (dead, called) = (old.cities == 0, old.name.clone());
    if !w.rng.chance(if dead { 0.01 } else { 0.06 }) {
        return;
    }
    w.books.shelves[cid as usize][i].tongue = mine;
    let title = w.books.list[v.book as usize].title.clone();
    if let Some((town, x, y)) = w.city(cid).map(|c| (c.name.clone(), c.cx, c.cy)).filter(|_| dead) {
        w.log(LogKind::Letters, format!("En {town} descifran el {called}, que ya nadie hablaba, y vuelve a leerse «{title}»"), x, y);
    }
}

/// Raises a library once the hall is full of books.
pub fn city_think(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    if c.tier < 2 || c.sites > 0 || c.wood < LIBRARY_WOOD + 20 || c.stone < LIBRARY_STONE || !w.laws.get(Law::Books) {
        return;
    }
    if shelf(w, cid).len() < HALL_ROOM || !lore::knows(w, c.kingdom, Lore::Writing) {
        return;
    }
    if !c.buildings.iter().any(|&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::Library)) {
        civ::place_civic(w, cid, BuildingKind::Library, LIBRARY_WOOD, LIBRARY_STONE, 110);
    }
}

// ---------------------------------------------------------------- writing

/// "de" and "a" before something with its article.
pub(crate) fn of(the: &str) -> String {
    the.strip_prefix("el ").map_or(format!("de {the}"), |s| format!("del {s}"))
}

fn to(the: &str) -> String {
    the.strip_prefix("el ").map_or(format!("a {the}"), |s| format!("al {s}"))
}

/// "el Reino de Valdor", "la Horda de Xotl".
pub(crate) fn the_realm(name: &str) -> String {
    const SHE: [&str; 11] =
        ["Marca", "Concordia", "Arboleda", "Fortaleza", "Hermandad", "Cantera", "Horda", "Estirpe", "Corona", "Marea", "Liga"];
    let first = name.split(' ').next().unwrap_or("");
    format!("{} {name}", if SHE.contains(&first) { "la" } else { "el" })
}

pub(crate) fn of_realm(name: &str) -> String {
    of(&the_realm(name))
}

/// "al Reino de Valdor", "a la Horda de Xotl".
pub(crate) fn to_realm(name: &str) -> String {
    to(&the_realm(name))
}

pub(crate) fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// Three different things to write about, none of them plural.
fn themes(rng: &mut Rng) -> [usize; 3] {
    let mut t = [0; 3];
    for i in 0..3 {
        loop {
            let k = rng.below(CONCEPTS.len() as u32) as usize;
            if CONCEPTS[k].the != "los dioses" && !t[..i].contains(&k) {
                t[i] = k;
                break;
            }
        }
    }
    t
}

/// Whoever in town has most to say, if anyone.
fn author(w: &mut World, cid: u32) -> Option<UnitId> {
    let n = w.census.city_members.get(cid as usize).map_or(0, |m| m.len() as u32);
    let mut best: Option<(f32, UnitId)> = None;
    for _ in 0..if n == 0 { 0 } else { 6 } {
        let idx = w.census.city_members[cid as usize][w.rng.below(n) as usize];
        let luck = w.rng.f32();
        let Some(u) = w.units.get_idx(idx).filter(|u| u.city == Some(cid) && u.is_adult() && !u.aboard()) else { continue };
        let mut score = luck * 2.0;
        for (t, v) in [(Trait::Prophet, 2.0), (Trait::Diligent, 1.0), (Trait::Gloomy, 1.0), (Trait::Charismatic, 0.6), (Trait::Ambitious, 0.6), (Trait::Lazy, -0.8)] {
            score += if u.has(t) { v } else { 0.0 };
        }
        score += if u.is_king() { 0.8 } else { 0.0 } - if u.job == Job::Warrior { 0.5 } else { 0.0 };
        // old hands at it
        score += if by(w, u.id).next().is_some() { 1.5 } else { 0.0 };
        if best.is_none_or(|b| score > b.0) {
            best = Some((score, u.id));
        }
    }
    best.map(|b| b.1)
}

/// Title, subject and summary of a book on something its author could know.
fn draft(w: &mut World, cid: u32, who: UnitId, genre: Genre) -> Option<(String, u32, String)> {
    let c = w.city(cid)?;
    let (town, kid, x, y) = (c.name.clone(), c.kingdom, c.cx, c.cy);
    let k = w.kingdom(kid)?;
    let (realm, founded, known) = (k.name.clone(), k.founded / DAYS_PER_YEAR, k.known);
    let king = k.king.and_then(|k| w.units.get(k)).map(|u| u.name.clone());
    let faith = w.city(cid).and_then(|c| c.religion);
    match genre {
        Genre::Chronicle => {
            let war = w.wars.iter().find(|r| r.a == kid || r.b == kid).map(|r| (if r.a == kid { r.b } else { r.a }, r.since / DAYS_PER_YEAR));
            let foe = war.and_then(|(f, since)| w.kingdom(f).map(|f| (f.name.clone(), since)));
            let roll = w.rng.below(6);
            Some(match (roll, foe, king) {
                (0 | 1, Some((foe, since)), _) => (
                    format!("La guerra contra {}", the_realm(&foe)),
                    kid,
                    format!("Relata la guerra que empezó en el año {since}, tal como se contaba en {town}."),
                ),
                (2, _, Some(king)) => (format!("Hechos de {king}"), kid, format!("Las obras de {king}, soberano {}, contadas por alguien que pudo verlas.", of_realm(&realm))),
                (3, ..) => (format!("Anales de {town}"), kid, format!("Lo que pasó cada año en {town}: cosechas, inviernos, bodas y entierros.")),
                (4, ..) => (format!("Los primeros años de {town}"), kid, format!("Cuenta quiénes llegaron a {town} y por qué se quedaron.")),
                _ => (format!("Crónica {}", of_realm(&realm)), kid, format!("La historia {} desde su fundación, en el año {founded}.", of_realm(&realm))),
            })
        }
        Genre::Treatise => {
            // what has no treatise yet comes first
            let topics: Vec<Lore> = lore::ALL.into_iter().filter(|l| known & l.bit() != 0).collect();
            let fresh: Vec<Lore> =
                topics.iter().copied().filter(|&l| !w.books.list.iter().any(|b| b.genre == Genre::Treatise && b.subject == l as u32 && b.copies > 0)).collect();
            let l = *w.rng.pick(if fresh.is_empty() { if topics.is_empty() { return None } else { &topics } } else { &fresh });
            let the = l.info().called;
            let title = match w.rng.below(5) {
                0 => format!("Tratado sobre {the}"),
                1 => format!("Principios {}", of(the)),
                2 => format!("Lecciones {}", of(the)),
                3 => format!("Preguntas sobre {the}"),
                _ => format!("Compendio {}", of(the)),
            };
            Some((title, l as u32, format!("Explica {the} a quien no sabe nada. {}", l.info().desc)))
        }
        Genre::Poems => {
            let t = themes(&mut w.rng);
            let [a, b, c] = t.map(|k| &CONCEPTS[k]);
            let roll = w.rng.below(8);
            let own = tongue::of_city(w, cid).filter(|_| roll < 4).map(|g| (format!("{} {}", g.word(t[0] as u8), g.words[t[1]]), g.name.clone()));
            let (title, gloss) = match (own, roll) {
                (Some((title, name)), _) => (title, format!("El título junta, en {name}, {} y {}. ", a.the, b.the)),
                (_, 5) => (format!("Cantos {}", a.of), String::new()),
                (_, 6) => (format!("Elegía {}", to(a.the)), String::new()),
                _ => (format!("Canciones {} y {}", a.of, b.of), String::new()),
            };
            let verse = match w.rng.below(4) {
                0 => format!("«Bajo {}, {}; tras {}, {}.»", a.the, b.the, b.the, c.the),
                1 => format!("«Calla {}, responde {} y {} lo sabe.»", a.the, b.the, c.the),
                2 => format!("«Sin {} no hay {}, y sin {} me queda {}.»", a.the, b.name, b.the, c.the),
                _ => format!("«Vuelve {}, vuelve {}: solo {} se queda.»", a.the, b.the, c.the),
            };
            Some((title, 0, format!("{gloss}{verse}")))
        }
        Genre::Sacred => {
            let f = w.religions.get(faith? as usize)?;
            let (id, called, founder, origin) = (f.id, f.called(), f.founder.clone(), f.origin.clone());
            let dogmas: Vec<&str> = religion::tenets_of(f.tenets).map(|t| t.info().name).collect();
            let title = match w.rng.below(5) {
                0 => format!("Las palabras de {founder}"),
                1 => format!("Himnos de {town}"),
                2 => format!("Enseñanzas de {founder}"),
                3 => format!("Comentarios {}", to(&called)),
                _ => format!("El libro {}", of(&called)),
            };
            Some((title, id, format!("Lo que {founder} predicó en {origin} y los dogmas {}: {}.", of(&called), dogmas.join(" y ").to_lowercase())))
        }
        Genre::Travels => {
            // somewhere abroad its people may have been
            let mut seen: Vec<u32> = trade::routes_of(w, cid).map(|r| if r.a == cid { r.b } else { r.a }).collect();
            seen.extend(w.living_cities().filter(|c| (c.cx - x).pow(2) + (c.cy - y).pow(2) <= 60 * 60).map(|c| c.id));
            seen.retain(|&c| w.city(c).is_some_and(|c| c.kingdom != kid));
            if seen.is_empty() {
                return None;
            }
            let there = *w.rng.pick(&seen);
            let there = w.city(there)?;
            let (name, other) = (there.name.clone(), there.kingdom);
            let land = w.kingdom(other)?.name.clone();
            let title = match w.rng.below(4) {
                0 => format!("Viaje a {name}"),
                1 => format!("Cartas desde {name}"),
                2 => format!("De {town} a {name}"),
                _ => format!("Las gentes de {name}"),
            };
            Some((title, other, format!("Describe {name}, sus mercados y sus costumbres, y las tierras {}.", of_realm(&land))))
        }
        Genre::Tales => {
            let [a, b, c] = themes(&mut w.rng).map(|k| &CONCEPTS[k]);
            let title = match w.rng.below(4) {
                0 => format!("{} y {}", capitalise(a.the), b.the),
                1 => format!("Cuentos {}", a.of),
                2 => format!("{} {}", capitalise(a.the), b.of),
                _ => format!("Fábulas {} y {}", a.of, b.of),
            };
            let hero = w.units.get(who).map(|u| u.name.clone()).unwrap_or_default();
            let summary = match w.rng.below(3) {
                0 => format!("Historias para el invierno: en una, {} engaña {} y {} paga las consecuencias.", a.the, to(b.the), c.the),
                1 => format!("Explica por qué {} huye siempre {}, según se lo contaron a {hero}.", a.the, of(b.the)),
                _ => format!("Empieza así: «Érase una vez {}, cuando todavía hablaba con {}».", a.the, b.the),
            };
            Some((title, 0, summary))
        }
    }
}

/// Someone in a town writes a book.
fn write(w: &mut World, cid: u32, who: Option<UnitId>, inspired: bool) -> Option<u32> {
    let who = who.or_else(|| author(w, cid))?;
    let u = w.units.get(who)?;
    let (name, king, prophet, gloomy, lively) = (u.name.clone(), u.is_king(), u.has(Trait::Prophet), u.has(Trait::Gloomy), u.has(Trait::Cheerful));
    let (x, y, ux, uy) = (u.tile().0, u.tile().1, u.x, u.y);
    let faith = w.city(cid)?.religion;
    let unsung = faith.is_some_and(|f| !w.books.list.iter().any(|b| b.genre == Genre::Sacred && b.subject == f && b.copies > 0));
    let odds = [
        2.0 + if king { 4.0 } else { 0.0 },
        3.0,
        2.0 + if gloomy { 2.0 } else { 0.0 },
        if faith.is_none() { 0.0 } else { 0.6 } + if unsung { 2.0 } else { 0.0 } + if prophet { 8.0 } else { 0.0 },
        1.5,
        2.0 + if lively { 2.0 } else { 0.0 },
    ];
    let mut done = None;
    for _ in 0..6 {
        let mut r = w.rng.f32() * odds.iter().sum::<f32>();
        let genre = GENRES.into_iter().zip(odds).find(|o| (r -= o.1, r <= 0.0).1).map_or(Genre::Tales, |o| o.0);
        if let Some((title, subject, summary)) = draft(w, cid, who, genre) {
            if !w.books.list.iter().any(|b| b.title == title) {
                done = Some((genre, title, subject, summary));
                break;
            }
        }
    }
    let (genre, title, subject, summary) = done?;
    if !make_room(w, cid) && !inspired {
        return None;
    }
    let c = w.city(cid)?;
    let (town, realm) = (c.name.clone(), c.kingdom);
    let land = w.kingdom(realm).map(|k| k.name.clone()).unwrap_or_default();
    let tongue = tongue::of_city(w, cid).map_or(0, |t| t.id);
    let great = inspired || w.rng.chance(GREATNESS);
    let first = !w.books.list.iter().any(|b| b.realm == realm);
    let id = w.books.list.len() as u32;
    let text = if great {
        format!("{name} escribe en {town} una obra maestra: «{title}»")
    } else {
        format!("{name} escribe «{title}», el primer libro {}", of_realm(&land))
    };
    let written = w.day();
    w.books.list.push(Book {
        id,
        title,
        genre,
        author: name,
        writer: who,
        town,
        realm,
        tongue,
        written,
        subject,
        summary,
        great,
        copies: 0,
        peak: 0,
        lost: None,
    });
    shelve(w, cid, Volume { book: id, tongue });
    if great || first {
        w.log(LogKind::Letters, text, x, y);
    }
    heart::remember(w, who, Cause::Wrote);
    w.push_event(Event::Emote { x: ux, y: uy, kind: Emote::Joy });
    Some(id)
}

/// The gods breathe a masterpiece into someone near a point.
pub fn inspire(w: &mut World, cx: i32, cy: i32, r: i32) -> Option<u32> {
    let (x, y, reach) = (cx as f32 + 0.5, cy as f32 + 0.5, r as f32 + 0.5);
    let near = |w: &World, cid: Option<u32>| cid.is_some_and(|c| w.city(c).is_some());
    let who = w
        .units
        .iter()
        .filter(|u| near(w, u.city) && u.is_adult() && !u.aboard() && u.dist2(x, y) <= reach * reach)
        .min_by(|a, b| a.dist2(x, y).total_cmp(&b.dist2(x, y)))
        .map(|u| (u.id, u.city.unwrap()))?;
    write(w, who.1, Some(who.0), true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::HUMAN;
    use crate::terrain::H_LAND;

    /// Towns of twelve on a plain, each its own realm, who can write.
    fn towns(at: &[(i32, i32)]) -> World {
        let mut w = World::empty(160, 64, 21);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        for &(x, y) in at {
            let id = w.spawn_unit(HUMAN, x, y, 25.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(&mut w, &mut founder, x, y, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            let kid = w.city(cid).unwrap().kingdom;
            w.kingdom_mut(kid).unwrap().known = Lore::Writing.bit() | Lore::Pottery.bit();
            for k in 0..11 {
                let p = w.spawn_unit(HUMAN, x - 3 + k % 6, y + 4 + k / 6, 25.0).unwrap();
                let u = w.units.get_mut(p).unwrap();
                (u.city, u.kingdom) = (Some(cid), Some(kid));
            }
        }
        civ::census(&mut w);
        w
    }

    fn months(w: &mut World, n: u64) {
        for _ in 0..n * DAYS_PER_MONTH {
            w.tick += crate::TICKS_PER_DAY;
            update(w);
        }
    }

    fn library(w: &mut World, cid: u32) -> u32 {
        let (x, y) = w.city(cid).map(|c| (c.cx + 5, c.cy)).unwrap();
        let bid = civ::place_building(w, cid, BuildingKind::Library, x, y, 2, 2, 110);
        w.buildings[bid as usize].as_mut().unwrap().progress = 110;
        assert!(library_of(w, cid).is_some());
        bid
    }

    /// A book of the given kind about something, in the town's shelf.
    fn book(w: &mut World, cid: u32, genre: Genre, subject: u32) -> u32 {
        let who = w.units.iter().find(|u| u.city == Some(cid)).unwrap().id;
        let id = write(w, cid, Some(who), true).unwrap();
        let b = &mut w.books.list[id as usize];
        (b.genre, b.subject) = (genre, subject);
        id
    }

    /// The copies each book says it has are those on the shelves.
    fn tally(w: &World) {
        for b in &w.books.list {
            let n = w.books.shelves.iter().flatten().filter(|v| v.book == b.id).count();
            assert_eq!((b.copies as usize, b.copies == 0), (n, b.lost.is_some()), "{}", b.title);
        }
    }

    #[test]
    fn those_who_can_write_do() {
        let mut w = towns(&[(30, 30), (120, 30)]);
        w.kingdom_mut(1).unwrap().known = 0;
        months(&mut w, 12 * 60);
        let books = &w.books.list;
        assert!(books.len() >= 3 && books.iter().all(|b| b.realm == 0), "{} books", books.len());
        assert!(shelf(&w, 0).len() == 3 && shelf(&w, 1).is_empty(), "a hall only has room for three");
        assert!(books.iter().all(|b| !b.title.is_empty() && !b.summary.contains(" de el ") && !b.summary.contains(" a el ") && !b.title.contains(" a el ")));
        assert!(books.iter().any(|b| by(&w, b.writer).count() >= 1));
        assert!(w.chronicle.iter().any(|e| e.kind == LogKind::Letters && e.text.contains("el primer libro")));
        assert!(w.units.iter().any(|u| w.hearts.mind(u.id).is_some_and(|m| m.memories.iter().any(|m| m.cause == Cause::Read))));
        tally(&w);
        // the law stops it all, and what is written goes unread
        let n = books.len();
        w.laws.set(Law::Books, false);
        months(&mut w, 12 * 20);
        assert!(w.books.list.len() == n && readable(&w, 0).next().is_none());
    }

    #[test]
    fn words_take_the_right_articles() {
        assert_eq!((of("el mar"), of("la luz"), to("el mar"), to("la luz")), ("del mar".into(), "de la luz".into(), "al mar".into(), "a la luz".into()));
        assert_eq!(of_realm("Reino de Coría"), "del Reino de Coría");
        assert_eq!(of_realm("Horda de Xotl"), "de la Horda de Xotl");
    }

    #[test]
    fn every_kind_of_book_can_be_written() {
        let mut w = towns(&[(30, 30), (60, 30)]);
        let who = w.units.iter().find(|u| u.city == Some(0)).unwrap().id;
        w.religions = vec![religion::Religion {
            id: 0,
            name: "Culto de Sola".into(),
            article: "el".into(),
            founder: "Nuño".into(),
            origin: "Coría".into(),
            tenets: Tenet::HolyWar.bit(),
            parent: None,
            founded: 0,
            cities: 1,
            peak: 1,
            extinct: None,
            color: 0,
        }];
        w.city_mut(0).unwrap().religion = Some(0);
        for genre in GENRES {
            for _ in 0..40 {
                let (title, _, summary) = draft(&mut w, 0, who, genre).unwrap();
                for t in [&title, &summary] {
                    assert!(!t.is_empty() && !t.contains(" de el ") && !t.contains(" a el ") && !t.contains("  "), "{t}");
                }
            }
        }
        // nothing to preach and nowhere to have been
        w.city_mut(0).unwrap().religion = None;
        civ::destroy_city(&mut w, 1);
        assert!(draft(&mut w, 0, who, Genre::Sacred).is_none() && draft(&mut w, 0, who, Genre::Travels).is_none());
    }

    #[test]
    fn copies_travel_to_those_who_can_read_them() {
        let mut w = towns(&[(30, 30), (60, 30)]);
        trade::open_route(&mut w, 0, 1, false);
        w.laws.set(Law::Feelings, false);
        book(&mut w, 0, Genre::Tales, 0);
        (0..400).for_each(|_| copy(&mut w, 1));
        assert_eq!(shelf(&w, 1).len(), 1);
        tally(&w);
        // a town that speaks something else has no use for them...
        w.books = Books::default();
        tongue::confuse(&mut w, 1);
        book(&mut w, 0, Genre::Tales, 0);
        (0..400).for_each(|_| copy(&mut w, 1));
        assert!(shelf(&w, 1).is_empty());
        // ...until it has scholars who keep them, and translate them in time
        library(&mut w, 1);
        (0..400).for_each(|_| copy(&mut w, 1));
        assert!(shelf(&w, 1).len() == 1 && readable(&w, 1).next().is_none());
        (0..400).for_each(|_| translate(&mut w, 1));
        assert_eq!(readable(&w, 1).count(), 1);
        tally(&w);
    }

    #[test]
    fn fire_and_ruin_destroy_books() {
        let mut w = towns(&[(30, 30), (60, 30)]);
        let hall = library(&mut w, 0);
        for _ in 0..10 {
            book(&mut w, 0, Genre::Tales, 0);
        }
        civ::destroy_building(&mut w, hall);
        assert_eq!(shelf(&w, 0).len(), 3);
        assert_eq!(w.books.list.iter().filter(|b| b.lost.is_some()).count(), 7);
        assert!(w.chronicle.iter().any(|e| e.text.contains("destruyen 7 libros")));
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Se pierde para siempre «") && e.text.ends_with(" y otros 6 libros")));
        tally(&w);
        civ::destroy_city(&mut w, 0);
        assert!(shelf(&w, 0).is_empty() && shelf(&w, 1).len() <= 3);
        tally(&w);
    }

    #[test]
    fn conquerors_take_books_home_and_zealots_burn_them() {
        let mut w = towns(&[(30, 30), (60, 30)]);
        let tale = book(&mut w, 0, Genre::Tales, 0);
        let heresy = book(&mut w, 0, Genre::Sacred, 7);
        w.city_mut(1).unwrap().religion = Some(0);
        w.religions.push(religion::Religion {
            id: 0,
            name: "Culto de Sola".into(),
            article: "el".into(),
            founder: "Nuño".into(),
            origin: "Coría".into(),
            tenets: Tenet::HolyWar.bit(),
            parent: None,
            founded: 0,
            cities: 1,
            peak: 1,
            extinct: None,
            color: 0,
        });
        looted(&mut w, 0, 1);
        assert!(w.books.list[heresy as usize].lost.is_some());
        assert!(shelf(&w, 0).is_empty() && shelf(&w, 1)[0].book == tale);
        tally(&w);
    }

    #[test]
    fn books_do_what_they_say() {
        let mut w = towns(&[(30, 30), (60, 30)]);
        library(&mut w, 0);
        let gain = lore::yearly_gain(&w, 0);
        let price = lore::cost(&w, 0, Lore::Coinage);
        book(&mut w, 0, Genre::Treatise, Lore::Coinage as u32);
        assert!(lore::yearly_gain(&w, 0) > gain && lore::cost(&w, 0, Lore::Coinage) < price);
        assert_eq!((delight(&w, 0), unrest(&w, 0, 0), regard(&w, 0, 1)), (0.0, 1.0, 0.0));
        book(&mut w, 0, Genre::Poems, 0);
        book(&mut w, 0, Genre::Chronicle, 0);
        book(&mut w, 0, Genre::Travels, 1);
        book(&mut w, 0, Genre::Sacred, 4);
        assert!(delight(&w, 0) > 0.0 && unrest(&w, 0, 0) < 1.0 && unrest(&w, 0, 1) == 1.0 && regard(&w, 0, 1) > 0.0 && preaches(&w, 0, 4));
        // all of it in vain for those who cannot read them
        tongue::confuse(&mut w, 0);
        assert!(delight(&w, 0) == 0.0 && unrest(&w, 0, 0) == 1.0 && !preaches(&w, 0, 4));
    }

    #[test]
    fn the_muse_needs_no_school() {
        let mut w = towns(&[(30, 30)]);
        w.kingdom_mut(0).unwrap().known = 0;
        let id = inspire(&mut w, 30, 34, 4).unwrap();
        assert!(w.books.list[id as usize].great && shelf(&w, 0).len() == 1);
        assert!(inspire(&mut w, 120, 10, 4).is_none());
    }

    #[test]
    fn a_library_rises_once_the_hall_is_full() {
        let mut w = towns(&[(30, 30)]);
        let c = w.city_mut(0).unwrap();
        (c.tier, c.wood, c.stone) = (2, 200, 100);
        for y in 18..43 {
            for x in 18..43 {
                let i = w.grid.idx(x, y);
                w.grid.owner[i] = 1;
            }
        }
        city_think(&mut w, 0);
        assert_eq!(w.city(0).unwrap().sites, 0);
        for _ in 0..3 {
            book(&mut w, 0, Genre::Tales, 0);
        }
        city_think(&mut w, 0);
        assert!(w.buildings.iter().flatten().any(|b| b.kind == BuildingKind::Library));
    }
}
