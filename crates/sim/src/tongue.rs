//! Languages. Each has words of its own for the things people name their
//! towns after. Towns that lose touch with the rest of those who speak
//! theirs (no common realm, no alliance, no trade) drift apart, and in time
//! what they speak is another language: some sounds have shifted, some words
//! are new, the rest still shows where it comes from. The tongue of the
//! capital gains ground in its realm, traders lend each other words, and one
//! that nobody speaks any more lives on only in books.

use serde::{Deserialize, Serialize};

use crate::events::LogKind;
use crate::laws::Law;
use crate::names;
use crate::politics;
use crate::rng::Rng;
use crate::sea;
use crate::species::{BURROWER, HOWLER, NIVAL, SAURIAN, SHAGGY, STONEBORN, SYLVAN, SpeciesId, TIDEFOLK, VIXEN};
use crate::terrain::{Biome, Flora, Terrain};
use crate::trade;
use crate::world::World;

/// No language: a town not looked at yet.
const NONE: u32 = u32::MAX;
/// Years out of touch after which a town may come to speak another language.
const DRIFT: u8 = 15;
/// Towns of one realm, or of allied ones, send each other word this far.
const ERRANDS: i32 = 38;
/// How close two languages must be for speakers of one to read the other.
pub const CLEAR: f32 = 0.6;

/// Something every language has a word for.
pub struct Concept {
    pub name: &'static str,
    /// "el mar".
    pub the: &'static str,
    /// "del mar".
    pub of: &'static str,
}

const fn concept(name: &'static str, the: &'static str, of: &'static str) -> Concept {
    Concept { name, the, of }
}

pub const CONCEPTS: [Concept; 32] = [
    concept("agua", "el agua", "del agua"),
    concept("mar", "el mar", "del mar"),
    concept("costa", "la costa", "de la costa"),
    concept("piedra", "la piedra", "de la piedra"),
    concept("monte", "el monte", "del monte"),
    concept("bosque", "el bosque", "del bosque"),
    concept("prado", "el prado", "del prado"),
    concept("ciénaga", "la ciénaga", "de la ciénaga"),
    concept("arena", "la arena", "de la arena"),
    concept("nieve", "la nieve", "de la nieve"),
    concept("flor", "la flor", "de la flor"),
    concept("luz", "la luz", "de la luz"),
    concept("sol", "el sol", "del sol"),
    concept("luna", "la luna", "de la luna"),
    concept("estrella", "la estrella", "de la estrella"),
    concept("viento", "el viento", "del viento"),
    concept("fuego", "el fuego", "del fuego"),
    concept("noche", "la noche", "de la noche"),
    concept("lobo", "el lobo", "del lobo"),
    concept("águila", "el águila", "del águila"),
    concept("oro", "el oro", "del oro"),
    concept("hierro", "el hierro", "del hierro"),
    concept("trono", "el trono", "del trono"),
    concept("sangre", "la sangre", "de la sangre"),
    concept("madre", "la madre", "de la madre"),
    concept("amistad", "la amistad", "de la amistad"),
    concept("dioses", "los dioses", "de los dioses"),
    concept("palabra", "la palabra", "de la palabra"),
    concept("casa", "la casa", "de la casa"),
    concept("amor", "el amor", "del amor"),
    concept("muerte", "la muerte", "de la muerte"),
    concept("camino", "el camino", "del camino"),
];

/// Places, by their index in [`CONCEPTS`].
const SEA: u8 = 1;
const COAST: u8 = 2;
const STONE: u8 = 3;
const HILL: u8 = 4;
const WOOD: u8 = 5;
const MEADOW: u8 = 6;
const MARSH: u8 = 7;
const SAND: u8 = 8;
const SNOW: u8 = 9;
const FLOWER: u8 = 10;
const LIGHT: u8 = 11;
/// From here to [`GODS`], what a place may be *of*.
const SUN: u8 = 12;
const GODS: u8 = 26;
const WORD: usize = 27;
const HOUSE: u8 = 28;
const WAY: u8 = 31;

/// The sounds a people's first words were made of.
struct Sounds {
    onset: &'static [&'static str],
    core: &'static [&'static str],
    coda: &'static [&'static str],
    /// How the names of their languages end.
    ends: &'static [&'static str],
}

const HUMAN_S: Sounds = Sounds {
    onset: &["b", "c", "d", "f", "g", "l", "m", "n", "p", "r", "s", "t", "v", "br", "tr", "gr"],
    core: &["a", "e", "i", "o", "u", "a", "e", "o", "ia", "ie"],
    coda: &["", "", "", "n", "r", "s", "l"],
    ends: &["és", "ano", "eño", "ense"],
};
const SYLVAN_S: Sounds = Sounds {
    onset: &["l", "r", "n", "th", "s", "v", "f", "m", "y", "el", "il"],
    core: &["a", "e", "i", "ae", "ia", "ie", "o"],
    coda: &["", "", "n", "l", "r", "s", "th"],
    ends: &["í", "ino", "ico", "el"],
};
const STONE_S: Sounds = Sounds {
    onset: &["g", "k", "d", "b", "t", "dr", "gr", "kr", "m", "r", "z"],
    core: &["u", "o", "a", "u", "o", "au"],
    coda: &["", "k", "r", "m", "n", "g", "d", "rg", "nd"],
    ends: &["és", "ardo", "ico", "ol"],
};
const SAURIAN_S: Sounds = Sounds {
    onset: &["s", "ss", "z", "x", "tl", "k", "ts", "q", "h", "sh"],
    core: &["a", "i", "e", "aa", "ii", "a"],
    coda: &["", "", "ss", "x", "k", "z", "n"],
    ends: &["eco", "í", "il", "és"],
};

const NIVAL_S: Sounds = Sounds {
    onset: &["v", "f", "h", "n", "m", "l", "r", "s", "sk", "st", "br", "fr", "y"],
    core: &["a", "e", "i", "o", "ei", "a", "o"],
    coda: &["", "l", "n", "r", "rn", "ld", "lk", "s"],
    ends: &["és", "ico", "ego", "ense"],
};
const TIDE_S: Sounds = Sounds {
    onset: &["l", "m", "n", "w", "k", "p", "t", "h", "r"],
    core: &["a", "o", "u", "i", "e", "ai", "ua", "oa"],
    coda: &["", "", "", "n"],
    ends: &["ano", "eo", "iano", "és"],
};

const HOWLER_S: Sounds = Sounds {
    onset: &["w", "h", "r", "gr", "v", "k", "f", "n", "y", "rh"],
    core: &["a", "o", "u", "e", "i", "au", "a", "o"],
    coda: &["", "", "", "l", "r", "w", "n"],
    ends: &["ulo", "és", "ano", "ido"],
};
const SHAGGY_S: Sounds = Sounds {
    onset: &["b", "m", "h", "d", "br", "gr", "n", "w", "y"],
    core: &["u", "o", "a", "e", "i", "ou", "a", "o"],
    coda: &["", "", "", "m", "n", "r", "g"],
    ends: &["ón", "udo", "és", "umbo"],
};
const BURROWER_S: Sounds = Sounds {
    onset: &["p", "t", "n", "b", "m", "l", "f", "w", "y", "s"],
    core: &["i", "e", "a", "o", "u", "ee", "i"],
    coda: &["", "", "", "p", "n", "t", "k"],
    ends: &["ito", "illo", "és", "ín"],
};
const VIXEN_S: Sounds = Sounds {
    onset: &["r", "s", "v", "z", "f", "l", "x", "c", "n", "h"],
    core: &["a", "e", "i", "o", "ai", "ea", "u"],
    coda: &["", "", "", "x", "s", "n", "r"],
    ends: &["ino", "és", "ero", "ense"],
};

fn sounds(species: SpeciesId) -> &'static Sounds {
    match species {
        SYLVAN => &SYLVAN_S,
        STONEBORN => &STONE_S,
        SAURIAN => &SAURIAN_S,
        NIVAL => &NIVAL_S,
        TIDEFOLK => &TIDE_S,
        HOWLER => &HOWLER_S,
        SHAGGY => &SHAGGY_S,
        BURROWER => &BURROWER_S,
        VIXEN => &VIXEN_S,
        _ => &HUMAN_S,
    }
}

/// Ways in which sounds change over the generations.
const SHIFTS: [(&str, &str); 22] = [
    ("p", "f"),
    ("t", "d"),
    ("k", "g"),
    ("b", "v"),
    ("th", "z"),
    ("a", "e"),
    ("u", "o"),
    ("o", "u"),
    ("e", "i"),
    ("l", "r"),
    ("r", "l"),
    ("s", "z"),
    ("ss", "sh"),
    ("tl", "t"),
    ("d", "t"),
    ("g", "k"),
    ("v", "f"),
    ("ae", "e"),
    ("ia", "ya"),
    ("ii", "i"),
    ("x", "s"),
    ("m", "n"),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tongue {
    pub id: u32,
    /// "thaelí": what its speakers make of their word for "word".
    pub name: String,
    /// The people who first spoke it.
    pub species: SpeciesId,
    pub parent: Option<u32>,
    /// Town where it took shape.
    pub origin: String,
    pub founded: u64,
    /// Its word for each of [`CONCEPTS`].
    pub words: Vec<String>,
    /// Sound shifts it has been through, its ancestors' included.
    shifts: Vec<u8>,
    /// Words taken from other languages, a bit for each concept.
    pub borrowed: u32,
    pub cities: u32,
    pub speakers: u32,
    /// Most towns that ever spoke it.
    pub peak: u32,
    pub extinct: Option<u64>,
}

impl Tongue {
    /// How a name sounds to its speakers.
    pub fn shape(&self, name: &str) -> String {
        capitalise(&shifted(&name.to_lowercase(), &self.shifts))
    }

    /// Its word for a concept, as a name.
    pub fn word(&self, k: u8) -> String {
        capitalise(self.words.get(k as usize).map_or("", |s| s.as_str()))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Town {
    tongue: u32,
    /// Years out of touch with the rest of its speakers.
    apart: u8,
    /// What its name means, if anything: "costa" "del lobo".
    meaning: Option<(u8, u8)>,
}

/// Every language there has been, and what each town speaks, by city id.
#[derive(Default, Serialize, Deserialize)]
pub struct Tongues {
    pub list: Vec<Tongue>,
    towns: Vec<Town>,
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

fn shifted(word: &str, shifts: &[u8]) -> String {
    smooth(&shifts.iter().filter_map(|&k| SHIFTS.get(k as usize)).fold(word.to_string(), |w, (from, to)| w.replace(from, to)))
}

/// Nobody says the same sound three times over.
fn smooth(word: &str) -> String {
    let mut out: Vec<char> = Vec::new();
    for c in word.chars() {
        if !out.ends_with(&[c, c]) {
            out.push(c);
        }
    }
    out.into_iter().collect()
}

/// A new word, as its ancestors would have made it and its speakers say it.
fn coin(rng: &mut Rng, species: SpeciesId, shifts: &[u8]) -> String {
    let s = sounds(species);
    loop {
        let mut word = String::new();
        for _ in 0..if rng.chance(0.45) { 1 } else { 2 } {
            word.push_str(rng.pick(s.onset));
            word.push_str(rng.pick(s.core));
            word.push_str(rng.pick(s.coda));
        }
        let word = shifted(&word, shifts);
        if (3..=7).contains(&word.len()) {
            return word;
        }
    }
}

// ---------------------------------------------------------------- reading

pub fn of_city(w: &World, city: u32) -> Option<&Tongue> {
    w.tongues.towns.get(city as usize).and_then(|t| w.tongues.list.get(t.tongue as usize))
}

/// The language of a realm: that of its capital.
pub fn of_realm(w: &World, kingdom: u32) -> Option<&Tongue> {
    w.kingdom(kingdom)?.capital.and_then(|c| of_city(w, c))
}

/// What a town's name means in the language of those who founded it.
pub fn meaning(w: &World, city: u32) -> Option<String> {
    let (a, b) = w.tongues.towns.get(city as usize)?.meaning?;
    Some(format!("{} {}", CONCEPTS[a as usize].name, CONCEPTS[b as usize].of))
}

/// How near two languages are, from 0 (strangers) to 1 (the same).
pub fn closeness(w: &World, a: u32, b: u32) -> f32 {
    if a == b {
        return 1.0;
    }
    let line = |t: u32| std::iter::successors(Some(t), |&t| w.tongues.list.get(t as usize).and_then(|t| t.parent)).take(64).collect::<Vec<u32>>();
    let (la, lb) = (line(a), line(b));
    let steps = la.iter().enumerate().find_map(|(i, t)| lb.iter().position(|u| u == t).map(|j| i + j));
    match steps {
        Some(1) => 0.65,
        Some(2) => 0.45,
        Some(3) => 0.3,
        Some(_) => 0.15,
        None => 0.0,
    }
}

/// How well the people of two towns understand each other; 1 when languages
/// are not in play.
pub fn between(w: &World, a: u32, b: u32) -> f32 {
    match (of_city(w, a), of_city(w, b)) {
        (Some(x), Some(y)) if w.laws.get(Law::Tongues) => closeness(w, x.id, y.id),
        _ => 1.0,
    }
}

/// What a common language does for two realms' opinion of each other.
pub fn regard(w: &World, a: u32, b: u32) -> f32 {
    let (Some(x), Some(y)) = (of_realm(w, a), of_realm(w, b)) else { return 0.0 };
    if !w.laws.get(Law::Tongues) {
        return 0.0;
    }
    match closeness(w, x.id, y.id) {
        1.0 => 0.04,
        c if c >= 0.4 => 0.02,
        _ => 0.0,
    }
}

// ---------------------------------------------------------------- birth

/// A new language: a daughter of `parent`, or one like no other.
fn new_tongue(w: &mut World, species: SpeciesId, parent: Option<u32>, origin: &str) -> u32 {
    let rng = &mut w.rng;
    let old = parent.and_then(|p| w.tongues.list.get(p as usize));
    let species = old.map_or(species, |o| o.species);
    let mut shifts = old.map_or(Vec::new(), |o| o.shifts.clone());
    let mut words = match old {
        Some(o) => o.words.clone(),
        None => {
            let mut words: Vec<String> = Vec::new();
            while words.len() < CONCEPTS.len() {
                let word = coin(rng, species, &[]);
                if !words.contains(&word) {
                    words.push(word);
                }
            }
            words
        }
    };
    if old.is_some() {
        // a couple of sounds change wherever they are found...
        let undoes = |k: usize, s: &[u8]| s.iter().any(|&j| SHIFTS[j as usize].1 == SHIFTS[k].0 || SHIFTS[j as usize].0 == SHIFTS[k].0);
        let mut new = 0;
        for _ in 0..60 {
            let k = rng.below(SHIFTS.len() as u32) as usize;
            if new == 2 || undoes(k, &shifts) || words.iter().filter(|s| s.contains(SHIFTS[k].0)).count() < 4 {
                continue;
            }
            shifts.push(k as u8);
            words.iter_mut().for_each(|s| *s = shifted(s, &[k as u8]));
            new += 1;
        }
        // ...and a few things get another name
        for _ in 0..if new == 0 { 12 } else { 4 } {
            let k = rng.below(words.len() as u32) as usize;
            words[k] = coin(rng, species, &shifts);
        }
    }
    let borrowed = old.map_or(0, |o| o.borrowed);
    let name = loop {
        let word = words[WORD].trim_end_matches(['a', 'e', 'i', 'o', 'u']);
        // no language is called with a doubled first letter
        let doubled = word.len() > 1 && word.as_bytes()[0] == word.as_bytes()[1];
        let stem = word[doubled as usize..].to_string();
        let end = *rng.pick(sounds(species).ends);
        let name = format!("{stem}{end}");
        if (2..=5).contains(&stem.len()) && !w.tongues.list.iter().any(|t| t.name == name) {
            break name;
        }
        words[WORD] = coin(rng, species, &shifts);
    };
    let id = w.tongues.list.len() as u32;
    let founded = w.tick / crate::world::TICKS_PER_DAY;
    w.tongues.list.push(Tongue {
        id,
        name,
        species,
        parent,
        origin: origin.to_string(),
        founded,
        words,
        shifts,
        borrowed,
        cities: 1,
        speakers: 0,
        peak: 1,
        extinct: None,
    });
    id
}

/// What the founders of a town at (x, y) speak: their realm's language, that
/// of the nearest town of their people, or one that grew far from any.
pub fn of_settlers(w: &mut World, species: SpeciesId, kingdom: Option<u32>, x: i32, y: i32) -> u32 {
    if let Some(t) = kingdom.and_then(|k| of_realm(w, k)) {
        return t.id;
    }
    let kin = w.living_cities().filter(|c| c.species == species && of_city(w, c.id).is_some()).map(|c| ((c.cx - x).pow(2) + (c.cy - y).pow(2), c.id)).min();
    if let Some(t) = kin.filter(|k| k.0 <= 50 * 50).and_then(|k| of_city(w, k.1)) {
        return t.id;
    }
    // those of one people all come from the same first words
    let root = w.tongues.list.iter().find(|t| t.species == species && t.parent.is_none()).map(|t| t.id);
    new_tongue(w, species, root, "")
}

/// A name for a town at (x, y) made of words of a language: what stands
/// there, and something it is of.
pub fn name_place(w: &mut World, tongue: u32, x: i32, y: i32) -> Option<(String, (u8, u8))> {
    let g = &w.grid;
    if !g.in_bounds(x, y) {
        return None;
    }
    let around = |r: i32, f: &dyn Fn(usize) -> bool| g.count_around(x, y, r, f);
    let mut heads = vec![HOUSE, WAY];
    if around(6, &|i| g.is_water_i(i)) > 12 {
        heads = vec![SEA, COAST, COAST];
    } else if around(5, &|i| matches!(g.terrain_i(i), Terrain::Hills | Terrain::Mountain)) > 25 {
        heads = vec![HILL, STONE];
    } else if around(5, &|i| g.flora[i] == Flora::Tree) > 30 {
        heads = vec![WOOD];
    } else if g.biome[g.idx(x, y)] == Biome::Temperate {
        heads.push(MEADOW);
    }
    heads.extend(match g.biome[g.idx(x, y)] {
        Biome::Cold => Some(SNOW),
        Biome::Arid => Some(SAND),
        Biome::Marsh => Some(MARSH),
        Biome::Blossom => Some(FLOWER),
        Biome::Radiant => Some(LIGHT),
        _ => None,
    });
    let World { tongues, rng, .. } = w;
    let t = tongues.list.get(tongue as usize)?;
    for _ in 0..8 {
        let (a, b) = (*rng.pick(&heads), rng.range(SUN as i32, GODS as i32 + 1) as u8);
        let name = smooth(&format!("{}{}", t.words[a as usize], t.words[b as usize]));
        if name.len() <= 11 {
            return Some((capitalise(&name), (a, b)));
        }
    }
    None
}

/// Notes what a new town speaks and what its name means.
pub fn settle(w: &mut World, cid: u32, tongue: u32, meaning: Option<(u8, u8)>) {
    let name = w.city(cid).map(|c| c.name.clone()).unwrap_or_default();
    let blank = Town { tongue: NONE, apart: 0, meaning: None };
    if w.tongues.towns.len() <= cid as usize {
        w.tongues.towns.resize(cid as usize + 1, blank);
    }
    w.tongues.towns[cid as usize] = Town { tongue, apart: 0, meaning };
    if let Some(t) = w.tongues.list.get_mut(tongue as usize).filter(|t| t.origin.is_empty()) {
        t.origin = name;
    }
}

/// A child's name in the language of its town.
pub fn child_name(w: &World, city: u32, name: &str) -> String {
    of_city(w, city).map_or_else(|| name.to_string(), |t| t.shape(name))
}

/// A name for a town of a species, said the way its language does.
pub fn plain_name(w: &mut World, species: SpeciesId, tongue: u32) -> String {
    let name = names::city_name(&mut w.rng, species);
    w.tongues.list.get(tongue as usize).map_or(name.clone(), |t| t.shape(&name))
}

// ---------------------------------------------------------------- calendar

/// Once a year languages are counted, drift apart, spread and lend words.
pub fn update(w: &mut World) {
    // towns of worlds older than languages find their voice at once
    let mute: Vec<(u32, SpeciesId, u32, i32, i32)> =
        w.living_cities().filter(|c| of_city(w, c.id).is_none()).map(|c| (c.id, c.species, c.kingdom, c.cx, c.cy)).collect();
    let woken = !mute.is_empty();
    for (cid, species, kingdom, x, y) in mute {
        let t = of_settlers(w, species, Some(kingdom), x, y);
        settle(w, cid, t, None);
    }
    if w.day_of_year() != 140 {
        if woken {
            census(w);
        }
        return;
    }
    if w.laws.get(Law::Tongues) {
        drift(w);
        spread(w);
        lend(w);
    }
    census(w);
}

fn census(w: &mut World) {
    let mut held = vec![(0u32, 0u32); w.tongues.list.len()];
    for c in w.living_cities() {
        if let Some(h) = of_city(w, c.id).and_then(|t| held.get_mut(t.id as usize)) {
            h.0 += 1;
            h.1 += c.pop;
        }
    }
    let now = w.day();
    let mut gone = Vec::new();
    for (t, &(cities, speakers)) in w.tongues.list.iter_mut().zip(&held) {
        (t.cities, t.speakers, t.peak) = (cities, speakers, t.peak.max(cities));
        if cities == 0 && t.extinct.is_none() {
            t.extinct = Some(now);
            if t.peak >= 3 {
                gone.push(t.name.clone());
            }
        }
    }
    for name in gone {
        w.log(LogKind::Letters, format!("Muere una lengua: ya nadie habla el {name}"), 0, 0);
    }
}

/// Do the people of two towns meet and talk?
fn in_touch(w: &World, a: u32, b: u32) -> bool {
    let (Some(ca), Some(cb)) = (w.city(a), w.city(b)) else { return false };
    let region = |x: i32, y: i32| w.grid.region[w.grid.idx(x, y)];
    let ashore = region(ca.cx, ca.cy) == region(cb.cx, cb.cy);
    let d2 = (ca.cx - cb.cx).pow(2) + (ca.cy - cb.cy).pow(2);
    let port = |c: u32| sea::port_of(w, c).is_some_and(|p| p.done());
    let one = ca.kingdom == cb.kingdom || politics::allied(w, ca.kingdom, cb.kingdom);
    one && d2 <= ERRANDS * ERRANDS && (ashore || port(a) && port(b)) || trade::routes_of(w, a).any(|r| r.a == b || r.b == b)
}

/// Towns out of touch with most of those who speak their language end up
/// speaking one of their own.
fn drift(w: &mut World) {
    for t in 0..w.tongues.list.len() as u32 {
        let towns: Vec<(u32, u32)> = w.living_cities().filter(|c| of_city(w, c.id).is_some_and(|x| x.id == t)).map(|c| (c.id, c.pop)).collect();
        // groups of towns in touch with one another, the most peopled first
        let mut groups: Vec<Vec<(u32, u32)>> = Vec::new();
        let mut left = towns;
        while let Some(first) = left.pop() {
            let (mut group, mut k) = (vec![first], 0);
            while k < group.len() {
                let from = group[k].0;
                let (met, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(|c| in_touch(w, from, c.0));
                group.extend(met);
                left = rest;
                k += 1;
            }
            groups.push(group);
        }
        groups.sort_by_key(|g| std::cmp::Reverse((g.iter().map(|c| c.1).sum::<u32>(), g[0].0)));
        for (k, group) in groups.into_iter().enumerate() {
            let mut far = 0;
            for &(c, _) in &group {
                let town = &mut w.tongues.towns[c as usize];
                town.apart = if k == 0 { town.apart.saturating_sub(2) } else { town.apart.saturating_add(1) };
                far = far.max(town.apart);
            }
            if far >= DRIFT && w.rng.chance(0.08) {
                split(w, t, &group);
            }
        }
    }
}

/// A group of towns finds that what they speak is another language.
fn split(w: &mut World, old: u32, group: &[(u32, u32)]) {
    let Some(&(heart, _)) = group.iter().max_by_key(|c| c.1) else { return };
    let Some((origin, species, x, y)) = w.city(heart).map(|c| (c.name.clone(), c.species, c.cx, c.cy)) else { return };
    let new = new_tongue(w, species, Some(old), &origin);
    for &(c, _) in group {
        let town = &mut w.tongues.towns[c as usize];
        (town.tongue, town.apart) = (new, 0);
    }
    let name = |t: u32| w.tongues.list[t as usize].name.clone();
    let text = format!("En {origin} ya no se habla el {}: ha nacido el {}", name(old), name(new));
    w.log(LogKind::Letters, text, x, y);
}

/// The capital's language gains ground in its realm, and that of the many
/// along the trade routes.
fn spread(w: &mut World) {
    let towns: Vec<(u32, u32)> = w.living_cities().map(|c| (c.id, c.kingdom)).collect();
    for (cid, kingdom) in towns {
        let Some(mine) = of_city(w, cid).map(|t| t.id) else { continue };
        let mut lure: Vec<(u32, f32)> = Vec::new();
        if let Some(t) = of_realm(w, kingdom).filter(|t| t.id != mine) {
            // school books make it easier
            lure.push((t.id, 0.015 + 0.01 * crate::books::written_in(w, cid, t.id).min(3) as f32));
        }
        let speakers = w.tongues.list[mine as usize].speakers;
        for r in trade::routes_of(w, cid) {
            if let Some(t) = of_city(w, if r.a == cid { r.b } else { r.a }).filter(|t| t.id != mine && t.speakers > speakers * 2) {
                lure.push((t.id, 0.006));
            }
        }
        for (t, p) in lure {
            if !w.rng.chance(p) {
                continue;
            }
            let town = &mut w.tongues.towns[cid as usize];
            (town.tongue, town.apart) = (t, 0);
            let name = |t: u32| w.tongues.list[t as usize].name.clone();
            let (old, new) = (name(mine), name(t));
            if let Some((town, x, y)) = w.city(cid).map(|c| (c.name.clone(), c.cx, c.cy)) {
                w.log(LogKind::Letters, format!("{town} deja de hablar el {old} y adopta el {new}"), x, y);
            }
            break;
        }
    }
}

/// Trading towns take words from each other.
fn lend(w: &mut World) {
    let routes: Vec<(u32, u32)> = trade::open_routes(w).map(|r| (r.a, r.b)).collect();
    for (a, b) in routes {
        let (Some(x), Some(y)) = (of_city(w, a), of_city(w, b)) else { continue };
        let (taker, giver) = if x.speakers < y.speakers { (x.id, y.id) } else { (y.id, x.id) };
        if taker == giver || !w.rng.chance(0.03) {
            continue;
        }
        let k = w.rng.below(WORD as u32) as usize;
        let word = w.tongues.list[giver as usize].words[k].clone();
        let t = &mut w.tongues.list[taker as usize];
        if t.words[k] != word {
            t.words[k] = word;
            t.borrowed |= 1 << k;
        }
    }
}

/// The gods confuse a town's speech: nobody else understands it now.
pub fn confuse(w: &mut World, cid: u32) -> bool {
    let Some((name, x, y)) = w.city(cid).map(|c| (c.name.clone(), c.cx, c.cy)) else { return false };
    let people = *w.rng.pick(&crate::species::SAPIENTS);
    let new = new_tongue(w, people, None, &name);
    let meaning = w.tongues.towns.get(cid as usize).and_then(|t| t.meaning);
    settle(w, cid, new, meaning);
    let called = w.tongues.list[new as usize].name.clone();
    w.log(LogKind::Letters, format!("Los dioses confunden las lenguas: {name} despierta hablando el {called}, que nadie más entiende"), x, y);
    census(w);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::species::{HUMAN, all_peoples};
    use crate::terrain::H_LAND;
    use crate::world::DAYS_PER_YEAR;

    /// A plain with towns at the given places, each its own realm.
    fn towns(at: &[(i32, i32)]) -> World {
        let mut w = World::empty(220, 64, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        for &(x, y) in at {
            let id = w.spawn_unit(HUMAN, x, y, 30.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            civ::found_city(&mut w, &mut founder, x, y, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
        }
        w
    }

    /// Turns the calendar of languages `n` times.
    fn years(w: &mut World, n: u64) {
        for _ in 0..n {
            w.tick += (DAYS_PER_YEAR - w.day_of_year() + 140) % DAYS_PER_YEAR * crate::world::TICKS_PER_DAY;
            update(w);
            w.tick += crate::world::TICKS_PER_DAY;
        }
    }

    #[test]
    fn places_are_the_concepts_they_say() {
        let names = [
            (SEA, "mar"),
            (COAST, "costa"),
            (STONE, "piedra"),
            (HILL, "monte"),
            (WOOD, "bosque"),
            (MEADOW, "prado"),
            (MARSH, "ciénaga"),
            (SAND, "arena"),
            (SNOW, "nieve"),
            (FLOWER, "flor"),
            (LIGHT, "luz"),
            (SUN, "sol"),
            (GODS, "dioses"),
            (WORD as u8, "palabra"),
            (HOUSE, "casa"),
            (WAY, "camino"),
        ];
        for (k, name) in names {
            assert_eq!(CONCEPTS[k as usize].name, name);
        }
    }

    #[test]
    fn daughters_resemble_their_mother() {
        let mut w = World::empty(32, 32, 3);
        for people in all_peoples() {
            let mother = new_tongue(&mut w, people, None, "A");
            let a = new_tongue(&mut w, people, Some(mother), "B");
            let b = new_tongue(&mut w, people, Some(mother), "C");
            let words = |t: u32| w.tongues.list[t as usize].words.clone();
            let same = |x: u32, y: u32| words(x).iter().zip(words(y)).filter(|(p, q)| **p == *q).count();
            assert!(words(mother).iter().all(|s| !s.is_empty()));
            assert!((4..CONCEPTS.len() - 3).contains(&same(mother, a)), "{} words alike", same(mother, a));
            let names: Vec<&str> = [mother, a, b].iter().map(|&t| w.tongues.list[t as usize].name.as_str()).collect();
            assert!(names[0] != names[1] && names[1] != names[2] && names[0] != names[2], "{names:?}");
            assert!(closeness(&w, mother, mother) > closeness(&w, mother, a));
            assert!(closeness(&w, mother, a) >= CLEAR && closeness(&w, a, b) < CLEAR && closeness(&w, a, b) > 0.0);
        }
        // peoples start out strangers to one another
        assert_eq!(closeness(&w, 0, 3), 0.0);
    }

    #[test]
    fn towns_out_of_touch_drift_apart() {
        // two towns of one realm and a third far away, all of one tongue
        let mut w = towns(&[(20, 32), (36, 32), (80, 32)]);
        w.city_mut(1).unwrap().kingdom = 0;
        w.tongues.towns.iter_mut().for_each(|t| t.tongue = 0);
        assert_eq!(between(&w, 0, 2), 1.0);
        years(&mut w, DRIFT as u64 - 1);
        assert_eq!(between(&w, 0, 2), 1.0, "languages take their time");
        years(&mut w, 150);
        assert!(between(&w, 0, 2) < 1.0, "far away they speak otherwise");
        assert_eq!(between(&w, 0, 1), 1.0, "those of one realm still understand each other");
        assert!(w.chronicle.iter().any(|e| e.kind == LogKind::Letters && e.text.contains("ha nacido el")));
        // and not at all if the law says so
        w.laws.set(Law::Tongues, false);
        assert_eq!(between(&w, 0, 2), 1.0);
    }

    #[test]
    fn the_capital_teaches_its_tongue_to_its_realm() {
        let mut w = towns(&[(20, 32), (36, 32)]);
        let capital = w.city(0).unwrap().kingdom;
        assert!(confuse(&mut w, 1));
        assert!(between(&w, 0, 1) < CLEAR && regard(&w, 0, 1) == 0.0);
        w.city_mut(1).unwrap().kingdom = capital;
        years(&mut w, 400);
        assert_eq!(between(&w, 0, 1), 1.0);
        let dead = &w.tongues.list[w.tongues.list.len() - 1];
        assert!(dead.cities == 0 && dead.extinct.is_some());
    }

    #[test]
    fn places_are_named_after_what_is_there() {
        let mut w = towns(&[(20, 32)]);
        for y in 0..64 {
            for x in 60..80 {
                let i = w.grid.idx(x, y);
                w.grid.height[i] = 0;
            }
        }
        for _ in 0..10 {
            let (name, (a, b)) = name_place(&mut w, 0, 57, 32).unwrap();
            assert!(a == SEA || a == COAST);
            let t = &w.tongues.list[0];
            assert_eq!(name.to_lowercase(), smooth(&format!("{}{}", t.words[a as usize], t.words[b as usize])));
        }
    }

    #[test]
    fn towns_older_than_languages_learn_to_speak() {
        let mut w = towns(&[(20, 32), (36, 32)]);
        w.tongues = Tongues::default();
        years(&mut w, 1);
        assert!(of_city(&w, 0).is_some() && between(&w, 0, 1) == 1.0);
        assert_eq!(w.tongues.list[0].cities, 2);
    }
}
