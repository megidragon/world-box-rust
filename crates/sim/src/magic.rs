//! Magic. A few people find, on growing up, that they have a gift for one
//! of six arts. Each art has a spell for quiet days, which helps the town
//! (crops, rain, the forge, the sick, building sites, herds), and another
//! for when there is an enemy at hand. Spells take strength, which comes
//! back with the days, and practice makes them stronger; but now and then
//! one gets out of hand, all the more from those who are still learning.
//!
//! What a realm makes of it depends on its customs, its faith, its ruler
//! and, above all, on what it has seen magic do: some look for the gifted
//! and open schools for them, others hunt them down. Those who are driven
//! out look for a realm that will take them in, or wander off and may end
//! up founding one of their own.

use serde::{Deserialize, Serialize};

use crate::ai;
use crate::books::{of, of_realm, the_realm};
use crate::civ::{self, BuildingKind};
use crate::ecology;
use crate::era::Era;
use crate::events::{Event, LogKind};
use crate::geology;
use crate::health;
use crate::heart::{self, Cause};
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::powers;
use crate::religion::{self, Tenet};
use crate::rng::hash2;
use crate::season::{self, Season};
use crate::society::{self, Custom, NO_CLAN};
use crate::species::{self, Kind, NIVAL, SAURIAN, STONEBORN, SYLVAN, SpeciesId, TIDEFOLK, WOLF};
use crate::terrain::{Flora, Surface, Terrain};
use crate::traits::Trait;
use crate::unit::{Job, Task, Unit, UnitId};
use crate::world::{DAYS_PER_MONTH, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Art {
    Sap,
    Rain,
    Ember,
    Balm,
    Stone,
    Voice,
}

pub const ART_COUNT: usize = 6;

pub struct ArtInfo {
    pub art: Art,
    pub name: &'static str,
    /// For running text: "la magia de la savia".
    called: &'static str,
    /// What it does on quiet days, and with an enemy at hand.
    pub desc: &'static str,
    pub color: u32,
    /// Strength each of the two takes.
    cost: (u8, u8),
}

const fn art(art: Art, name: &'static str, called: &'static str, desc: &'static str, color: u32, cost: (u8, u8)) -> ArtInfo {
    ArtInfo { art, name, called, desc, color, cost }
}

/// In the same order as [`Art`].
pub const ARTS: [ArtInfo; ART_COUNT] = [
    art(Art::Sap, "Savia", "la savia", "Madura los campos y, ante el peligro, ata con raíces a quien ataca.", 0x7ad860, (60, 20)),
    art(Art::Rain, "Lluvia", "la lluvia", "Apaga incendios, riega en verano y, ante el peligro, descarga centellas.", 0x6ab4ff, (55, 28)),
    art(Art::Ember, "Brasa", "la brasa", "Da calor en invierno, aviva la fragua y, ante el peligro, lanza lenguas de fuego.", 0xff8c40, (55, 16)),
    art(Art::Balm, "Bálsamo", "el bálsamo", "Cura a enfermos y heridos, también en pleno combate, y alivia las penas.", 0xffb4cc, (35, 14)),
    art(Art::Stone, "Roca", "la roca", "Adelanta las obras, saca piedra del suelo y, ante el peligro, empuja a quien se acerca.", 0xd0a860, (50, 18)),
    art(Art::Voice, "Voz", "la voz", "Hace crecer los rebaños y, ante el peligro, ahuyenta a fieras y enemigos.", 0xc896ff, (60, 20)),
];

impl Art {
    #[inline]
    pub fn info(self) -> &'static ArtInfo {
        &ARTS[self as usize]
    }

    /// "de la savia", "del bálsamo".
    pub fn of(self) -> String {
        of(self.info().called)
    }

    fn next(self) -> Art {
        ARTS[(self as usize + 1) % ART_COUNT].art
    }
}

/// How far someone has come in their art.
pub const RANKS: [&str; 3] = ["Aprendiz", "Hábil", "Eminente"];
/// Spells cast (or taught) to reach the second and the third.
const SKILLED: u16 = 15;
const EMINENT: u16 = 70;
/// What can be learnt from others: the rest comes with practice alone.
const TAUGHT: u16 = 40;
/// Chance that a quiet spell gets out of hand, by rank.
const SLIP: [f32; 3] = [0.045, 0.02, 0.006];

/// Ticks between looks around for danger.
const BEAT: u64 = 8;
/// How far spells reach, in tiles.
const REACH: f32 = 7.0;
/// Days of quiet before another spell, on average.
const LEISURE: f32 = 8.0;
/// Chance per month that the gift wakes in a young adult, and for how many
/// years it may.
const WAKING: f32 = 0.0003;
const YOUTH: u32 = 6;
/// Chance per month that the gifted are found out where they are feared.
const FOUND_OUT: f32 = 0.05;
/// Esteem from which a realm looks for the gifted, or (below its negative)
/// hunts them, and how far it must cool before it changes its mind.
const MINDED: f32 = 0.35;
const COOLED: f32 = 0.12;

/// Most that good deeds alone can win over a realm.
const GRATITUDE: f32 = 0.6;

const SCHOOL_WOOD: i32 = 45;
const SCHOOL_STONE: i32 = 40;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mage {
    pub who: UnitId,
    pub art: Art,
    /// Strength to cast, from 0 to 100.
    pub power: u8,
    pub skill: u16,
    pub casts: u32,
    pub slips: u16,
}

impl Mage {
    pub fn rank(&self) -> usize {
        (self.skill >= SKILLED) as usize + (self.skill >= EMINENT) as usize
    }

    pub fn rank_name(&self) -> &'static str {
        RANKS[self.rank()]
    }
}

/// What a realm makes of magic.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Stance {
    #[default]
    Unmoved,
    Welcome,
    Fear,
}

impl Stance {
    pub fn name(self) -> &'static str {
        match self {
            Stance::Unmoved => "Ni se busca ni se teme",
            Stance::Welcome => "Se busca y se enseña",
            Stance::Fear => "Se teme y se persigue",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Standing {
    pub stance: Stance,
    /// What magic has done for the realm lately, good or bad.
    pub deeds: f32,
    /// Day it last changed its mind.
    pub since: u64,
    /// Who serves at court.
    pub court: Option<UnitId>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Arcana {
    pub mages: Vec<Mage>,
    /// By kingdom id.
    standings: Vec<Standing>,
    /// People who ever had the gift, spells cast, spells out of hand, people
    /// driven out and people taken in.
    pub gifted: u32,
    pub cast: u32,
    pub slips: u32,
    pub banished: u32,
    pub sheltered: u32,
}

impl Arcana {
    pub fn mage(&self, who: UnitId) -> Option<&Mage> {
        self.mages.iter().find(|m| m.who == who)
    }

    pub fn standing(&self, kingdom: u32) -> Standing {
        self.standings.get(kingdom as usize).copied().unwrap_or_default()
    }

    fn standing_mut(&mut self, kingdom: u32) -> &mut Standing {
        let k = kingdom as usize;
        if self.standings.len() <= k {
            self.standings.resize(k + 1, Standing::default());
        }
        &mut self.standings[k]
    }
}

// ---------------------------------------------------------------- what others ask

/// What a realm makes of magic right now.
pub fn stance(w: &World, kingdom: u32) -> Stance {
    if w.laws.get(Law::Magic) { w.magic.standing(kingdom).stance } else { Stance::Unmoved }
}

/// The gifted keep away from the towns of realms that hunt them.
pub fn barred(w: &World, u: &Unit, kingdom: u32) -> bool {
    u.has(Trait::Mage) && stance(w, kingdom) == Stance::Fear
}

/// The gifted people of a realm.
pub fn of_kingdom(w: &World, kingdom: u32) -> impl Iterator<Item = &Mage> {
    w.magic.mages.iter().filter(move |m| w.units.get(m.who).is_some_and(|u| u.kingdom == Some(kingdom)))
}

/// Mood of the gifted, who know whether they are wanted where they live.
pub fn welcome(w: &World, u: &Unit) -> f32 {
    match u.kingdom.filter(|_| u.has(Trait::Mage)).map(|k| stance(w, k)) {
        Some(Stance::Welcome) => 8.0,
        Some(Stance::Fear) if !u.is_king() => -15.0,
        _ => 0.0,
    }
}

/// What two realms make of each other for how they treat the gifted.
pub fn regard(w: &World, a: u32, b: u32) -> f32 {
    match (stance(w, a), stance(w, b)) {
        (Stance::Welcome, Stance::Welcome) => 0.1,
        (Stance::Welcome, Stance::Fear) | (Stance::Fear, Stance::Welcome) => -0.2,
        _ => 0.0,
    }
}

fn school(w: &World, city: u32) -> bool {
    w.city(city).is_some_and(|c| c.buildings.iter().any(|&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::School && b.done())))
}

// ---------------------------------------------------------------- the gift

/// Someone gifted, where they stand and whom they serve.
#[derive(Clone, Copy)]
struct Caster {
    id: UnitId,
    art: Art,
    rank: usize,
    x: f32,
    y: f32,
    city: Option<u32>,
    realm: Option<u32>,
}

impl Caster {
    fn tile(&self) -> (i32, i32) {
        (self.x.floor() as i32, self.y.floor() as i32)
    }
}

fn caster(w: &World, k: usize) -> Option<Caster> {
    let m = w.magic.mages.get(k)?;
    let u = w.units.get(m.who).filter(|u| !u.aboard() && u.is_adult() && u.hp > 0 && !u.dead)?;
    Some(Caster { id: m.who, art: m.art, rank: m.rank(), x: u.x, y: u.y, city: u.city.filter(|&c| w.city(c).is_some()), realm: u.kingdom })
}

/// The art someone is born to: often that of their house, or else one that
/// comes easily to their people.
fn vocation(w: &mut World, species: SpeciesId, clan: u32) -> Art {
    if clan != NO_CLAN && w.rng.chance(0.5) {
        let kin = w.magic.mages.iter().find(|m| w.units.get(m.who).is_some_and(|u| u.clan == clan)).map(|m| m.art);
        if let Some(a) = kin {
            return a;
        }
    }
    let home = match species {
        SYLVAN => Art::Sap,
        STONEBORN => Art::Stone,
        SAURIAN => Art::Ember,
        NIVAL => Art::Voice,
        TIDEFOLK => Art::Rain,
        _ => Art::Balm,
    };
    if w.rng.chance(0.3) { home } else { ARTS[w.rng.below(ART_COUNT as u32) as usize].art }
}

/// Gives someone the gift, with an art of their own unless one is given.
/// False if they cannot have it, or have it already.
pub fn endow(w: &mut World, id: UnitId, art: Option<Art>) -> bool {
    let Some((species, clan)) = w.units.get(id).filter(|u| species::is_sapient(u.species)).map(|u| (u.species, u.clan)) else { return false };
    if w.magic.mage(id).is_some() {
        return false;
    }
    let art = art.unwrap_or_else(|| vocation(w, species, clan));
    w.units.get_mut(id).unwrap().add_trait(Trait::Mage);
    w.magic.mages.push(Mage { who: id, art, power: 60, skill: 0, casts: 0, slips: 0 });
    w.magic.gifted += 1;
    true
}

/// Forgets those who lost the gift and takes in those who came by it some
/// other way (copies, or the hand of a god).
pub fn muster(w: &mut World) {
    let World { units, magic, .. } = w;
    magic.mages.retain(|m| units.get(m.who).is_some_and(|u| u.has(Trait::Mage)));
    let new: Vec<UnitId> = units.iter().filter(|u| u.has(Trait::Mage) && species::is_sapient(u.species)).map(|u| u.id).collect();
    if new.len() != magic.mages.len() {
        for id in new {
            endow(w, id, None);
        }
    }
}

/// Each month the gift may wake in those who have just come of age.
fn awaken(w: &mut World) {
    let mut idx = (w.day() % DAYS_PER_MONTH) as usize;
    while idx < w.units.slot_count() {
        let i = idx as u32;
        idx += DAYS_PER_MONTH as usize;
        let Some(u) = w.units.get_idx(i).filter(|u| species::is_sapient(u.species) && !u.has(Trait::Mage) && !u.aboard() && u.is_adult()) else { continue };
        if u.age_years() > species::def(u.species).adult_age as u32 + YOUTH {
            continue;
        }
        let (id, species, clan, city) = (u.id, u.species, u.clan, u.city);
        let mut odds = WAKING
            * match species {
                SYLVAN => 1.6,
                TIDEFOLK => 1.3,
                SAURIAN => 0.8,
                STONEBORN => 0.5,
                _ => 1.0,
            };
        if u.has(Trait::Blessed) {
            odds *= 3.0;
        }
        // it runs in the blood of some houses
        if w.magic.mages.iter().any(|m| w.units.get(m.who).is_some_and(|o| o.clan == clan)) {
            odds *= 5.0;
        }
        if !w.rng.chance(odds) && !(city.is_some_and(|c| school(w, c)) && w.rng.chance(odds)) {
            continue;
        }
        if endow(w, id, None) {
            herald(w, id);
        }
    }
}

/// Word of someone's gift gets around.
fn herald(w: &mut World, id: UnitId) {
    let Some(art) = w.magic.mage(id).map(|m| m.art) else { return };
    let Some(u) = w.units.get(id) else { return };
    let (x, y) = u.tile();
    let (ux, uy, name) = (u.x, u.y, u.name.clone());
    let home = u.city.and_then(|c| w.city(c)).map_or(String::new(), |c| format!(", de {},", c.name));
    let hides = u.kingdom.is_some_and(|k| stance(w, k) == Stance::Fear) && !u.is_king();
    let after = if hides { ", y lo esconde" } else { "" };
    w.log(LogKind::Arcane, format!("{name}{home} descubre que tiene el don de la magia {}{after}", art.of()), x, y);
    w.push_event(Event::Magic { x: ux, y: uy, color: art.info().color });
}

/// `u` has died: its art goes with it.
pub fn lost(w: &mut World, u: &Unit) {
    let Some(k) = w.magic.mages.iter().position(|m| m.who == u.id) else { return };
    let m = w.magic.mages.remove(k);
    if m.rank() == 2 {
        let (x, y) = u.tile();
        w.log(LogKind::Arcane, format!("Muere {}, eminencia de la magia {}", u.name, m.art.of()), x, y);
    }
}

// ---------------------------------------------------------------- spells

/// Every few steps the gifted look around: if there is someone to fend off
/// or a fire to put out, they do not wait.
pub fn update(w: &mut World) {
    if w.magic.mages.is_empty() || !w.laws.get(Law::Magic) {
        return;
    }
    for k in 0..w.magic.mages.len() {
        if (w.tick + k as u64) % BEAT != 0 {
            continue;
        }
        let Some(power) = w.magic.mages.get(k).map(|m| m.power) else { continue };
        let Some(c) = caster(w, k) else { continue };
        let cost = c.art.info().cost.1;
        if power >= cost && fend(w, &c) {
            spend(w, &c, cost);
        } else if c.art == Art::Rain && !w.fires.is_empty() && power >= 30 && douse(w, &c) {
            spend(w, &c, 30);
            credit(w, &c, 0.06);
        }
    }
}

/// Once a day the gifted recover some strength and, when they have plenty
/// and nothing presses, lend a hand. Realms take stock of it once a year.
pub fn update_day(w: &mut World) {
    if !w.laws.get(Law::Magic) {
        return;
    }
    muster(w);
    awaken(w);
    for k in 0..w.magic.mages.len() {
        tend(w, k);
    }
    if w.day() % DAYS_PER_MONTH == 7 {
        hunt(w);
    }
    if w.day_of_year() == 200 && w.magic.gifted > 0 {
        take_stock(w);
    }
}

fn tend(w: &mut World, k: usize) {
    let Some(c) = caster(w, k) else { return };
    let day = w.day();
    let schooled = c.city.is_some_and(|t| school(w, t));
    let at_court = c.realm.is_some_and(|r| w.magic.standing(r).court == Some(c.id));
    let gain = 1 + ((schooled || at_court) && day % 2 == 0) as u8;
    let m = &mut w.magic.mages[k];
    m.power = (m.power + gain).min(100);
    let (power, skill) = (m.power, m.skill);
    // those who know more teach the rest
    if (day + k as u64) % 60 == 0 && skill < TAUGHT {
        let mentor = schooled || w.magic.mages.iter().any(|o| o.skill > skill + 10 && w.units.get(o.who).is_some_and(|u| u.city.is_some() && u.city == c.city));
        if mentor {
            practise(w, &c);
        }
    }
    let hiding = c.realm.is_some_and(|r| stance(w, r) == Stance::Fear) && w.units.get(c.id).is_some_and(|u| !u.is_king());
    let cost = c.art.info().cost.0;
    // always keeps a little for a rainy day
    if hiding || c.city.is_none() || power < cost + 20 || !w.rng.chance(1.0 / LEISURE) || !help(w, &c) {
        return;
    }
    spend(w, &c, cost);
    credit(w, &c, 0.012);
    if w.rng.chance(SLIP[c.rank]) {
        slip(w, &c);
    }
}

/// Pays for a spell, and learns something from it.
fn spend(w: &mut World, c: &Caster, cost: u8) {
    w.magic.cast += 1;
    if let Some(m) = w.magic.mages.iter_mut().find(|m| m.who == c.id) {
        m.power = m.power.saturating_sub(cost);
        m.casts += 1;
    }
    practise(w, c);
}

fn practise(w: &mut World, c: &Caster) {
    let Some(m) = w.magic.mages.iter_mut().find(|m| m.who == c.id) else { return };
    m.skill = m.skill.saturating_add(1);
    if m.skill == EMINENT {
        let name = w.units.get(c.id).map(|u| u.name.clone()).unwrap_or_default();
        let (x, y) = c.tile();
        w.log(LogKind::Arcane, format!("{name} alcanza la cima de la magia {}", c.art.of()), x, y);
    }
}

/// The realm takes note of what its magic does, and so do those who saw it.
fn credit(w: &mut World, c: &Caster, deed: f32) {
    if let Some(r) = c.realm {
        let s = w.magic.standing_mut(r);
        // good turns are soon taken for granted; slips are not forgotten
        s.deeds += deed * (1.0 - s.deeds.max(0.0) / GRATITUDE);
    }
    witness(w, c, 5, 4, Cause::Marvel);
}

fn witness(w: &mut World, c: &Caster, r: i32, most: usize, cause: Cause) {
    let (x, y) = c.tile();
    for id in heart::people(w, x, y, r).into_iter().filter(|&id| id != c.id).take(most) {
        heart::remember(w, id, cause);
    }
}

fn weave(w: &mut World, c: &Caster, x: f32, y: f32) {
    w.push_event(Event::Spell { x0: c.x, y0: c.y, x1: x, y1: y, color: c.art.info().color });
}

/// The spell for quiet days. False if there is nothing to use it on.
fn help(w: &mut World, c: &Caster) -> bool {
    let Some(cid) = c.city else { return false };
    match c.art {
        Art::Sap => ripen(w, c, cid),
        Art::Rain => water(w, c, cid),
        Art::Ember => kindle(w, c, cid),
        Art::Balm => mend(w, c),
        Art::Stone => raise(w, c, cid),
        Art::Voice => gather(w, c, cid),
    }
}

/// The town's fields and berry patches still to ripen, the nearest first.
fn growing(w: &World, c: &Caster, cid: u32, r: i32) -> Vec<usize> {
    let (cx, cy) = c.tile();
    let g = &w.grid;
    let mut out = Vec::new();
    for y in (cy - r).max(0)..=(cy + r).min(g.h - 1) {
        for x in (cx - r).max(0)..=(cx + r).min(g.w - 1) {
            let i = g.idx(x, y);
            let field = g.surface[i] == Surface::Farmland && g.flora[i] == Flora::Crop || g.flora[i] == Flora::Bush;
            if field && g.owner[i] == cid + 1 && g.flora_stage[i] < 3 && g.fire[i] == 0 {
                out.push((((x - cx) * (x - cx) + (y - cy) * (y - cy)), i));
            }
        }
    }
    out.sort_unstable();
    out.into_iter().map(|t| t.1).collect()
}

fn ripen(w: &mut World, c: &Caster, cid: u32) -> bool {
    if season::of(w) == Some(Season::Winter) {
        return false;
    }
    let fields = growing(w, c, cid, 9);
    if fields.len() < 3 {
        return false;
    }
    for &i in fields.iter().take(5 + 3 * c.rank) {
        w.grid.flora_stage[i] = 3;
        w.grid.mark_dirty_i(i);
        let (x, y) = w.grid.xy(i);
        w.push_event(Event::Magic { x: x as f32 + 0.5, y: y as f32 + 0.5, color: c.art.info().color });
    }
    let (x, y) = w.grid.xy(fields[0]);
    weave(w, c, x as f32 + 0.5, y as f32 + 0.5);
    true
}

/// Rain over the thirsty fields of summer or of a drought.
fn water(w: &mut World, c: &Caster, cid: u32) -> bool {
    if w.era.era != Era::Drought && season::of(w) != Some(Season::Summer) {
        return false;
    }
    let fields = growing(w, c, cid, 10);
    if fields.len() < 5 {
        return false;
    }
    let (x, y) = w.grid.xy(fields[fields.len() / 3]);
    shower(w, x, y, 4 + c.rank as i32, 0.5);
    weave(w, c, x as f32 + 0.5, y as f32 - 1.0);
    true
}

/// Puts out the nearest fire in sight.
fn douse(w: &mut World, c: &Caster) -> bool {
    let near = w.fires.iter().map(|&i| w.grid.xy(i as usize)).map(|(x, y)| ((x as f32 - c.x).powi(2) + (y as f32 - c.y).powi(2), x, y));
    let Some((_, x, y)) = near.filter(|f| f.0 <= 11.0 * 11.0).min_by(|a, b| a.0.total_cmp(&b.0)) else { return false };
    shower(w, x, y, 4 + c.rank as i32, 0.0);
    weave(w, c, x as f32 + 0.5, y as f32 - 1.0);
    true
}

/// A cloudburst, which puts out fires and may bring crops on.
fn shower(w: &mut World, cx: i32, cy: i32, r: i32, growth: f32) {
    w.push_event(Event::Rain { x: cx as f32 + 0.5, y: cy as f32 + 0.5, radius: r as f32 });
    for y in (cy - r).max(0)..=(cy + r).min(w.grid.h - 1) {
        for x in (cx - r).max(0)..=(cx + r).min(w.grid.w - 1) {
            if (x - cx).pow(2) + (y - cy).pow(2) > r * r {
                continue;
            }
            let i = w.grid.idx(x, y);
            w.grid.fire[i] = 0;
            geology::wash(w, i);
            if growth > 0.0 && matches!(w.grid.flora[i], Flora::Crop | Flora::Bush) && w.grid.flora_stage[i] < 3 && w.rng.chance(growth) {
                w.grid.flora_stage[i] += 1;
            }
            w.grid.mark_dirty(x, y);
        }
    }
}

/// Warm hearths in winter; the rest of the year, a hotter forge.
fn kindle(w: &mut World, c: &Caster, cid: u32) -> bool {
    let Some((workshop, full, hx, hy)) = w.city(cid).map(|t| (t.workshop, t.ore >= civ::ore_cap(t), t.cx, t.cy)) else { return false };
    if season::of(w) == Some(Season::Winter) || w.era.era == Era::Frost {
        let (x, y) = c.tile();
        let cold: Vec<UnitId> = heart::people(w, x, y, 8).into_iter().filter(|&id| id != c.id).collect();
        if cold.len() < 4 {
            return false;
        }
        for (n, id) in cold.into_iter().enumerate() {
            heart::remember(w, id, Cause::Marvel);
            if let Some((x, y)) = w.units.get(id).map(|u| (u.x, u.y)).filter(|_| n < 4) {
                weave(w, c, x, y);
            }
        }
        return true;
    }
    if !workshop || full {
        return false;
    }
    w.city_mut(cid).unwrap().ore += 4 + 2 * c.rank as i32;
    weave(w, c, hx as f32 + 0.5, hy as f32 + 0.5);
    true
}

/// Cures the sick and the wounded around, the worst off first.
fn mend(w: &mut World, c: &Caster) -> bool {
    let (x, y) = c.tile();
    let mut ill: Vec<(i32, UnitId)> = heart::people(w, x, y, 10)
        .into_iter()
        .filter_map(|id| w.units.get(id))
        .filter(|u| u.id == c.id || u.kingdom == c.realm)
        .map(|u| (u.hp * 100 / u.max_hp.max(1) - if u.illness > 0 { 60 } else { 0 }, u.id))
        .filter(|p| p.0 < 65)
        .collect();
    if ill.is_empty() {
        return console(w, c);
    }
    ill.sort_unstable_by_key(|p| (p.0, p.1.idx));
    for (_, id) in ill.into_iter().take(1 + c.rank) {
        let u = w.units.get_mut(id).unwrap();
        health::cure(u);
        u.hp = u.hp.max(u.max_hp * 9 / 10);
        let (x, y) = (u.x, u.y);
        weave(w, c, x, y);
        if id != c.id {
            heart::remember(w, id, Cause::Mended);
            heart::acquaint(w, id, c.id, 35);
        }
    }
    true
}

/// With nobody to heal, it eases the sorrows of the saddest around.
fn console(w: &mut World, c: &Caster) -> bool {
    let (x, y) = c.tile();
    let sad = heart::people(w, x, y, 10).into_iter().filter(|&id| id != c.id).min_by_key(|&id| (w.hearts.mood(id), id.idx));
    let Some(id) = sad.filter(|&id| w.hearts.mood(id) <= -10) else { return false };
    heart::remember(w, id, Cause::Consoled);
    heart::acquaint(w, id, c.id, 25);
    if let Some((x, y)) = w.units.get(id).map(|u| (u.x, u.y)) {
        weave(w, c, x, y);
    }
    true
}

/// Carries on with a building site, or else patches up a battered building
/// or brings stone up out of the ground.
fn raise(w: &mut World, c: &Caster, cid: u32) -> bool {
    let Some(t) = w.city(cid) else { return false };
    let site = t.buildings.iter().filter_map(|&b| w.building(b)).find(|b| !b.done() && b.progress + 1 < b.needed).map(|b| b.id);
    let hurt = || t.buildings.iter().filter_map(|&b| w.building(b)).find(|b| b.done() && b.hp * 3 < b.max_hp * 2).map(|b| b.id);
    let Some(id) = site.or_else(hurt) else {
        if t.stone >= civ::stone_cap(t) / 2 {
            return false;
        }
        w.city_mut(cid).unwrap().stone += 4 + 2 * c.rank as i32;
        let (dx, dy) = (w.rng.range_f32(-2.5, 2.5), w.rng.range_f32(1.0, 2.5));
        weave(w, c, c.x + dx, c.y + dy);
        return true;
    };
    let Some(b) = w.buildings[id as usize].as_mut() else { return false };
    if b.done() {
        b.hp = b.max_hp;
    } else {
        // someone has to lay the last stone by hand
        b.progress = (b.progress + 30 + 20 * c.rank as u16).min(b.needed - 1);
    }
    let (x, y) = b.center();
    weave(w, c, x as f32 + 0.5, y as f32 + 0.5);
    true
}

/// The beasts grazing around have young, if the world has room for them.
fn gather(w: &mut World, c: &Caster, _cid: u32) -> bool {
    if !w.laws.get(Law::AnimalBreeding) {
        return false;
    }
    let mut herd = Vec::new();
    w.spatial.for_each_near(c.x, c.y, 12.0, |idx| {
        if let Some(u) = w.units.get_idx(idx).filter(|u| species::tame(u.species) && u.is_adult() && u.dist2(c.x, c.y) <= 144.0) {
            herd.push(u.id);
        }
    });
    let mut born = 0;
    for id in herd {
        if born > c.rank {
            break;
        }
        let Some(u) = w.units.get(id) else { continue };
        let (sp, x, y, (tx, ty), blood) = (u.species, u.x, u.y, u.tile(), u.heritage());
        if w.census.species[sp as usize] >= ai::animal_cap(w, species::def(sp), sp) {
            continue;
        }
        if w.spawn_child(sp, tx, ty, &blood, None).is_some() {
            born += 1;
            weave(w, c, x, y);
            w.push_event(Event::Born { x, y });
        }
    }
    born > 0
}

// ---------------------------------------------------------------- danger

/// Armed enemies, beasts on the prowl and monsters; never neighbours who
/// have come to blows, nor unarmed folk.
fn menace(w: &World, u: &Unit) -> Option<UnitId> {
    let mut best: Option<(f32, UnitId)> = None;
    w.spatial.for_each_near(u.x, u.y, REACH, |idx| {
        let Some(o) = w.units.get_idx(idx).filter(|o| o.id != u.id && !o.aboard() && o.hp > 0 && !o.dead) else { return };
        let d2 = u.dist2(o.x, o.y);
        if d2 > REACH * REACH || best.is_some_and(|b| b.0 <= d2) || !ai::threat(w, u, o, d2) {
            return;
        }
        let after_someone = matches!(o.task, Task::Attack { .. } | Task::March { .. } | Task::Siege { .. });
        let armed = match species::def(o.species).kind {
            Kind::Sapient => (o.job == Job::Warrior || after_someone) && (u.city.is_none() || o.city != u.city),
            Kind::Monster => true,
            _ => after_someone,
        };
        if armed {
            best = Some((d2, o.id));
        }
    });
    best.map(|b| b.1)
}

/// The spell for when there is danger. False if there is none, or nothing to
/// be done about it.
fn fend(w: &mut World, c: &Caster) -> bool {
    if c.art == Art::Balm {
        return staunch(w, c);
    }
    let Some(foe) = w.units.get(c.id).and_then(|u| menace(w, u)) else { return false };
    let (fx, fy, sp) = w.units.get(foe).map(|o| (o.x, o.y, o.species)).unwrap();
    let huge = species::def(sp).kind == Kind::Monster;
    let rank = c.rank as i32;
    match c.art {
        Art::Sap => {
            // held fast by the roots; big ones break free sooner
            let held = (50 + 20 * c.rank as u16) / if huge { 2 } else { 1 };
            let until = w.tick + held as u64;
            let o = w.units.get_mut(foe).unwrap();
            if o.cooldown > held / 2 {
                return false;
            }
            (o.think, o.cooldown) = (held, held);
            o.task = Task::Wait { until };
            o.path.clear();
        }
        Art::Rain => {
            w.push_event(Event::Lightning { x: fx, y: fy });
            burn(w, c, foe, 12 + 5 * rank);
        }
        Art::Ember => {
            burn(w, c, foe, 8 + 4 * rank);
            let (x, y) = (fx.floor() as i32, fy.floor() as i32);
            if w.grid.in_bounds(x, y) {
                let i = w.grid.idx(x, y);
                // never on the land they are defending
                if c.realm.is_none() || civ::realm_at(w, i) != c.realm {
                    ecology::ignite(&mut w.grid, &mut w.fires, i);
                }
            }
        }
        Art::Stone => {
            let (dx, dy) = (fx - c.x, fy - c.y);
            let len = (dx * dx + dy * dy).sqrt().max(0.1);
            let far = (3.0 + c.rank as f32) / if huge { 2.0 } else { 1.0 };
            let (nx, ny) = (fx + dx / len * far, fy + dy / len * far);
            let lands = w.grid.in_bounds(nx.floor() as i32, ny.floor() as i32) && w.grid.walkable(nx.floor() as i32, ny.floor() as i32);
            let o = w.units.get_mut(foe).unwrap();
            if lands {
                (o.x, o.y) = (nx, ny);
            }
            o.path.clear();
            o.task = Task::Idle;
            o.cooldown = o.cooldown.max(20);
            burn(w, c, foe, 3 + 2 * rank);
        }
        Art::Voice => {
            // the dead and the stones do not hear it, nor the fearless
            if species::undead(sp) || sp == species::GOLEM || w.units.get(foe).is_some_and(|o| o.has(Trait::Brave) || matches!(o.task, Task::Flee { .. })) {
                return false;
            }
            let Some(mut o) = w.units.take(foe.idx as usize) else { return false };
            o.think = 60 + 20 * c.rank as u16;
            ai::flee_from(w, &mut o, c.x, c.y, 60 + 20 * c.rank as u64);
            w.units.put_back(foe.idx as usize, o);
        }
        Art::Balm => unreachable!(),
    }
    weave(w, c, fx, fy);
    true
}

/// A blow struck by magic, as if by the caster's own hand.
fn burn(w: &mut World, c: &Caster, foe: UnitId, dmg: i32) {
    let Some(mut u) = w.units.take(c.id.idx as usize) else { return };
    let task = u.task.clone();
    let def = species::def(u.species);
    let dmg = dmg + w.rng.range(-2, 3);
    ai::wound(w, &mut u, def, foe, dmg);
    if u.task == Task::Idle && task != (Task::Attack { target: foe }) {
        u.task = task;
    }
    w.units.put_back(c.id.idx as usize, u);
}

/// Closes the wounds of whoever of their own is being hit nearby.
fn staunch(w: &mut World, c: &Caster) -> bool {
    let mut worst: Option<(i32, UnitId, f32, f32)> = None;
    let now = w.tick;
    w.spatial.for_each_near(c.x, c.y, REACH, |idx| {
        let Some(o) = w.units.get_idx(idx).filter(|o| species::is_sapient(o.species) && o.dist2(c.x, c.y) <= REACH * REACH) else { return };
        let ours = o.id == c.id || c.realm.is_some() && o.kingdom == c.realm;
        let health = o.hp * 100 / o.max_hp.max(1);
        if ours && o.hp > 0 && health < 60 && now.saturating_sub(o.last_hit) < 80 && worst.is_none_or(|b| health < b.0) {
            worst = Some((health, o.id, o.x, o.y));
        }
    });
    let Some((_, id, x, y)) = worst else { return false };
    let o = w.units.get_mut(id).unwrap();
    o.hp = (o.hp + 10 + 6 * c.rank as i32).min(o.max_hp);
    weave(w, c, x, y);
    if id != c.id {
        heart::remember(w, id, Cause::Mended);
    }
    true
}

/// A spell gets out of hand.
fn slip(w: &mut World, c: &Caster) {
    let Some(name) = w.units.get(c.id).map(|u| u.name.clone()) else { return };
    let town = c.city.and_then(|t| w.city(t)).map_or("tierra de nadie".into(), |t| t.name.clone());
    let (x, y) = c.tile();
    let what = match c.art {
        Art::Sap => {
            overgrow(w, x, y);
            "y la maleza se come los campos"
        }
        Art::Rain => {
            for _ in 0..2 {
                let (dx, dy) = (w.rng.range(-5, 6), w.rng.range(3, 7) * if w.rng.chance(0.5) { 1 } else { -1 });
                if w.grid.in_bounds(x + dx, y + dy) {
                    powers::strike(w, x + dx, y + dy, 1.2, 16);
                }
            }
            "y la tormenta cae sobre los tejados"
        }
        Art::Ember => {
            for _ in 0..4 {
                let (tx, ty) = (x + w.rng.range(-3, 4), y + w.rng.range(-3, 4));
                if w.grid.in_bounds(tx, ty) {
                    let i = w.grid.idx(tx, ty);
                    ecology::ignite(&mut w.grid, &mut w.fires, i);
                }
            }
            "y prende fuego a lo que tiene cerca"
        }
        Art::Balm => {
            let u = w.units.get_mut(c.id).unwrap();
            u.hp = (u.hp / 4).max(1);
            "y carga con el mal que curaba"
        }
        Art::Stone => {
            powers::quake(w, x, y, 3);
            "y la tierra tiembla bajo las casas"
        }
        Art::Voice => {
            for _ in 0..2 {
                let (dx, dy) = (w.rng.range(5, 9) * if w.rng.chance(0.5) { 1 } else { -1 }, w.rng.range(-6, 7));
                let wolf = w.spawn_unit(WOLF, x + dx, y + dy, 3.0);
                if let Some(u) = wolf.and_then(|id| w.units.get_mut(id)) {
                    u.hunger = u.eat_every() + 1;
                }
            }
            "y acuden los lobos"
        }
    };
    w.magic.slips += 1;
    if let Some(m) = w.magic.mages.iter_mut().find(|m| m.who == c.id) {
        m.slips += 1;
    }
    if let Some(r) = c.realm {
        let s = w.magic.standing_mut(r);
        s.deeds = (s.deeds - if c.art == Art::Balm { 0.05 } else { 0.22 }).max(-1.0);
    }
    if c.art != Art::Balm {
        witness(w, c, 8, 30, Cause::Dread);
    }
    w.log(LogKind::Arcane, format!("A {name} se le va de las manos un hechizo {} en {town}, {what}", c.art.of()), x, y);
}

/// Saplings break out all around, fields included.
fn overgrow(w: &mut World, cx: i32, cy: i32) {
    for y in (cy - 4).max(0)..=(cy + 4).min(w.grid.h - 1) {
        for x in (cx - 4).max(0)..=(cx + 4).min(w.grid.w - 1) {
            let i = w.grid.idx(x, y);
            let g = &mut w.grid;
            let soil = matches!(g.terrain_i(i), Terrain::Land | Terrain::Hills) && matches!(g.surface[i], Surface::Natural | Surface::Farmland);
            if soil && g.building[i] == 0 && g.lode[i] == 0 && g.flora[i] != Flora::Tree && w.rng.chance(0.35) {
                g.surface[i] = Surface::Natural;
                g.surface_timer[i] = 0;
                (g.flora[i], g.flora_stage[i]) = (Flora::Sapling, 0);
                g.mark_dirty(x, y);
            }
        }
    }
}

// ---------------------------------------------------------------- realms

/// How a realm feels about magic, from dread (-1) to wonder (1).
pub fn esteem(w: &World, kid: u32) -> f32 {
    let Some(k) = w.kingdom(kid) else { return 0.0 };
    let mut v = w.magic.standing(kid).deeds;
    v += match k.species {
        SYLVAN => 0.2,
        TIDEFOLK => 0.1,
        STONEBORN => -0.15,
        SAURIAN => -0.05,
        _ => 0.0,
    };
    if let Some(c) = society::realm_culture(w, kid) {
        // what their elders told them, each people its own tales
        v += (hash2(c as i32, 977, w.seed as u32) % 1000) as f32 / 1000.0 * 0.6 - 0.3;
        let customs = w.cultures.get(c as usize).map_or(0, |c| c.customs);
        for (custom, d) in [(Custom::Peaceful, 0.1), (Custom::Craftsmen, 0.1), (Custom::Loyal, -0.12), (Custom::Warlike, -0.05)] {
            if customs & custom.bit() != 0 {
                v += d;
            }
        }
    }
    if let Some(f) = religion::of_realm(w, kid).and_then(|f| w.religions.get(f as usize)) {
        for (tenet, d) in [(Tenet::Tolerance, 0.25), (Tenet::Concord, 0.1), (Tenet::HolyWar, -0.25), (Tenet::Obedience, -0.2)] {
            if f.tenets & tenet.bit() != 0 {
                v += d;
            }
        }
    }
    let ruler = civ::ruler_traits(w, kid);
    for (t, d) in [(Trait::Mage, 0.8), (Trait::Ambitious, 0.15), (Trait::Forgiving, 0.1), (Trait::Coward, -0.2), (Trait::Cursed, -0.2), (Trait::Prophet, -0.15)] {
        if ruler & t.bit() != 0 {
            v += d;
        }
    }
    if lore::knows(w, kid, Lore::Astronomy) {
        v += 0.08;
    }
    v.clamp(-1.0, 1.0)
}

/// Once a year every realm makes up its mind about magic.
fn take_stock(w: &mut World) {
    let realms: Vec<u32> = w.living_kingdoms().map(|k| k.id).collect();
    for &kid in &realms {
        let v = esteem(w, kid);
        let now = w.day();
        let s = w.magic.standing_mut(kid);
        s.deeds *= 0.9;
        let old = s.stance;
        let new = match old {
            _ if v >= MINDED => Stance::Welcome,
            _ if v <= -MINDED => Stance::Fear,
            Stance::Welcome if v > COOLED => old,
            Stance::Fear if v < -COOLED => old,
            _ => Stance::Unmoved,
        };
        if new != old {
            (s.stance, s.since) = (new, now);
            proclaim(w, kid, old, new);
        }
        court(w, kid);
    }
}

fn seat(w: &World, kid: u32) -> Option<(u32, i32, i32)> {
    w.kingdom(kid)?.capital.and_then(|c| w.city(c)).map(|c| (c.id, c.cx, c.cy))
}

fn proclaim(w: &mut World, kid: u32, old: Stance, new: Stance) {
    let Some((_, x, y)) = seat(w, kid) else { return };
    let realm = w.kingdom(kid).map(|k| k.name.clone()).unwrap_or_default();
    let text = match (old, new) {
        (_, Stance::Welcome) => format!("{realm} abre sus puertas a quien tenga el don de la magia"),
        (_, Stance::Fear) => format!("{realm} teme la magia y empieza a perseguirla"),
        (Stance::Fear, _) => format!("{realm} deja de perseguir la magia"),
        _ => format!("{realm} pierde el interés por la magia"),
    };
    w.log(LogKind::Arcane, text, x, y);
}

/// Realms that value magic keep someone gifted at court, and send for one if
/// they have none.
fn court(w: &mut World, kid: u32) {
    let s = w.magic.standing(kid);
    let serves = |w: &World, id: UnitId| w.units.get(id).is_some_and(|u| u.kingdom == Some(kid) && u.has(Trait::Mage));
    if s.stance != Stance::Welcome {
        w.magic.standing_mut(kid).court = None;
        return;
    }
    if s.court.is_some_and(|id| serves(w, id)) {
        return;
    }
    let Some((capital, cx, cy)) = seat(w, kid) else { return };
    let ours = of_kingdom(w, kid).filter(|m| w.units.get(m.who).is_some_and(|u| u.is_adult() && !u.is_king())).max_by_key(|m| (m.skill, m.who.idx)).map(|m| m.who);
    let who = match ours {
        Some(id) => {
            heart::relocate(w, id, capital);
            id
        }
        None if w.rng.chance(0.3) => {
            let Some((id, old)) = invite(w, kid, cx, cy) else { return };
            let (name, to) = (w.units.get(id).map(|u| u.name.clone()).unwrap_or_default(), w.kingdom(kid).map(|k| of_realm(&k.name)).unwrap_or_default());
            heart::relocate(w, id, capital);
            w.log(LogKind::Arcane, format!("{name} deja {old} y acude a la llamada {to}, que busca gente con magia"), cx, cy);
            id
        }
        None => return,
    };
    w.magic.standing_mut(kid).court = Some(who);
    if ours.is_some() {
        let name = w.units.get(who).map(|u| u.name.clone()).unwrap_or_default();
        let to = w.kingdom(kid).map(|k| of_realm(&k.name)).unwrap_or_default();
        w.log(LogKind::Arcane, format!("{name} entra en la corte {to} por su magia"), cx, cy);
    }
}

/// Someone gifted from a realm that does not care for magic, willing to move
/// to another, and the name of the town they leave.
fn invite(w: &World, kid: u32, cx: i32, cy: i32) -> Option<(UnitId, String)> {
    let species = w.kingdom(kid)?.species;
    let g = &w.grid;
    let here = g.region[g.idx(cx, cy)];
    w.magic
        .mages
        .iter()
        .filter_map(|m| w.units.get(m.who))
        .filter(|u| u.species == species && u.kingdom != Some(kid) && u.is_adult() && !u.is_king() && !u.aboard() && u.job != Job::Warrior)
        .filter(|u| u.kingdom.is_none_or(|k| stance(w, k) != Stance::Welcome && !w.at_war(k, kid)) && u.dist2(cx as f32, cy as f32) < 80.0 * 80.0)
        .filter(|u| u.city.and_then(|c| w.city(c)).is_some_and(|c| g.region[g.idx(c.cx, c.cy)] == here))
        .min_by(|a, b| a.dist2(cx as f32, cy as f32).total_cmp(&b.dist2(cx as f32, cy as f32)))
        .map(|u| (u.id, u.city.and_then(|c| w.city(c)).map(|c| c.name.clone()).unwrap_or_default()))
}

/// Where magic is feared, the gifted are found out sooner or later.
fn hunt(w: &mut World) {
    let hidden: Vec<(UnitId, u32)> = w
        .magic
        .mages
        .iter()
        .filter_map(|m| w.units.get(m.who))
        .filter(|u| u.is_adult() && !u.is_king() && !u.aboard() && u.city.is_some())
        .filter_map(|u| u.kingdom.filter(|&k| stance(w, k) == Stance::Fear).map(|k| (u.id, k)))
        .collect();
    for (id, kid) in hidden {
        if w.rng.chance(FOUND_OUT) {
            banish(w, id, kid);
        }
    }
}

/// Drives someone out of a realm for their magic: to a town that will have
/// them, if there is one within reach, or else into the wild.
fn banish(w: &mut World, id: UnitId, kid: u32) {
    let Some(u) = w.units.get(id) else { return };
    let (x, y) = u.tile();
    let (name, species, city) = (u.name.clone(), u.species, u.city);
    let realm = w.kingdom(kid).map(|k| the_realm(&k.name)).unwrap_or_default();
    let g = &w.grid;
    let region = |c: &civ::City| g.region[g.idx(c.cx, c.cy)];
    let home = city.and_then(|c| w.city(c)).map(region);
    let refuge = w
        .living_cities()
        .filter(|c| c.species == species && c.kingdom != kid && stance(w, c.kingdom) != Stance::Fear && c.siege == 0)
        .filter(|c| Some(region(c)) == home && c.pop < c.housing + 4 && u.dist2(c.cx as f32, c.cy as f32) < 100.0 * 100.0)
        .max_by_key(|c| (stance(w, c.kingdom) == Stance::Welcome, -(u.dist2(c.cx as f32, c.cy as f32) as i32)))
        .map(|c| (c.id, c.kingdom, c.name.clone()));
    w.magic.banished += 1;
    heart::remember(w, id, Cause::Banished);
    match refuge {
        Some((town, host, called)) => {
            heart::relocate(w, id, town);
            w.magic.sheltered += 1;
            let s = w.magic.standing_mut(host);
            s.deeds = (s.deeds + 0.05).min(GRATITUDE);
            w.log(LogKind::Arcane, format!("{name} huye {}, donde se persigue la magia, y halla refugio en {called}", of(&realm)), x, y);
        }
        None => {
            let u = w.units.get_mut(id).unwrap();
            (u.city, u.kingdom, u.job, u.task, u.carry) = (None, None, Job::None, Task::Idle, None);
            u.path.clear();
            w.log(LogKind::Arcane, format!("{name} sale al destierro: {realm} no quiere magia en sus tierras"), x, y);
        }
    }
}

/// A realm that values magic raises a school once it has someone to teach.
pub fn city_think(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let kid = c.kingdom;
    if c.tier < 2 || c.sites > 0 || c.wood < SCHOOL_WOOD + 15 || c.stone < SCHOOL_STONE || stance(w, kid) != Stance::Welcome || of_kingdom(w, kid).next().is_none() {
        return;
    }
    let has = |c: &civ::City| c.buildings.iter().any(|&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::School));
    if w.living_cities().any(|c| c.kingdom == kid && has(c)) {
        return;
    }
    civ::place_civic(w, cid, BuildingKind::School, SCHOOL_WOOD, SCHOOL_STONE, 120);
}

// ---------------------------------------------------------------- gods

/// Gives the gift to whoever is nearest within the brush; those who have it
/// already change to the next art.
pub fn bestow(w: &mut World, cx: i32, cy: i32, r: i32) {
    let (x, y) = (cx as f32 + 0.5, cy as f32 + 0.5);
    let near = |id: &UnitId| w.units.get(*id).map_or(f32::MAX, |u| u.dist2(x, y));
    let Some(id) = heart::people(w, cx, cy, r.max(1)).into_iter().min_by(|a, b| near(a).total_cmp(&near(b))) else { return };
    let given = endow(w, id, None);
    if !given {
        let m = w.magic.mages.iter_mut().find(|m| m.who == id).unwrap();
        m.art = m.art.next();
    }
    let m = w.magic.mages.iter_mut().find(|m| m.who == id).unwrap();
    m.power = 100;
    let art = m.art;
    let u = w.units.get(id).unwrap();
    let (name, ux, uy) = (u.name.clone(), u.x, u.y);
    w.push_event(Event::Magic { x: ux, y: uy, color: art.info().color });
    if given {
        w.log(LogKind::Arcane, format!("Los dioses dan a {name} el don de la magia {}", art.of()), cx, cy);
    }
}

/// Puts out the gift of everyone in the brush.
pub fn silence(w: &mut World, cx: i32, cy: i32, r: i32) {
    for id in heart::people(w, cx, cy, r.max(1)) {
        let Some(k) = w.magic.mages.iter().position(|m| m.who == id) else { continue };
        w.magic.mages.remove(k);
        let u = w.units.get_mut(id).unwrap();
        u.set_traits(u.traits & !Trait::Mage.bit());
        let (name, x, y) = (u.name.clone(), u.x, u.y);
        w.push_event(Event::Magic { x, y, color: 0x9098a8 });
        w.log(LogKind::Arcane, format!("Los dioses apagan la magia de {name}"), cx, cy);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::{HUMAN, OGRE, SHEEP};
    use crate::terrain::H_LAND;

    /// Towns of a dozen adults each, every one a realm of its own.
    fn towns(at: &[(i32, i32)]) -> World {
        let mut w = World::empty(160, 64, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        for &(x, y) in at {
            let id = w.spawn_unit(HUMAN, x, y, 25.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(&mut w, &mut founder, x, y, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            let kid = w.city(cid).unwrap().kingdom;
            for k in 0..11 {
                let p = w.spawn_unit(HUMAN, x - 3 + k % 6, y + 4 + k / 6, 25.0).unwrap();
                let u = w.units.get_mut(p).unwrap();
                (u.city, u.kingdom) = (Some(cid), Some(kid));
                u.set_traits(0);
            }
        }
        civ::census(&mut w);
        w.spatial.rebuild(&w.units);
        w
    }

    /// Someone of the town with the gift, rested and no longer a beginner.
    fn gifted(w: &mut World, cid: u32, art: Art) -> (UnitId, usize) {
        let id = w.units.iter().find(|u| u.city == Some(cid) && !u.is_king() && !u.has(Trait::Mage)).unwrap().id;
        assert!(endow(w, id, Some(art)) && !endow(w, id, None));
        let k = w.magic.mages.len() - 1;
        (w.magic.mages[k].power, w.magic.mages[k].skill) = (100, EMINENT);
        (id, k)
    }

    fn field(w: &mut World, cid: u32, stage: u8) -> Vec<usize> {
        let (cx, cy) = w.city(cid).map(|c| (c.cx, c.cy)).unwrap();
        (0..8)
            .map(|k| {
                let i = w.grid.idx(cx - 4 + k, cy + 6);
                w.grid.owner[i] = cid + 1;
                (w.grid.surface[i], w.grid.flora[i], w.grid.flora_stage[i]) = (Surface::Farmland, Flora::Crop, stage);
                i
            })
            .collect()
    }

    #[test]
    fn quiet_spells_lend_a_hand() {
        let mut w = towns(&[(30, 30)]);
        w.laws.set(Law::Seasons, false);
        // sap: the fields ripen
        let fields = field(&mut w, 0, 1);
        let (_, k) = gifted(&mut w, 0, Art::Sap);
        let c = caster(&w, k).unwrap();
        assert!(help(&mut w, &c));
        assert!(fields.iter().all(|&i| w.grid.flora_stage[i] == 3));
        assert!(!help(&mut w, &c), "nothing left to ripen");
        // balm: the sick and the wounded get well
        let (_, k) = gifted(&mut w, 0, Art::Balm);
        let d = health::new_disease(&mut w, HUMAN, "Allá");
        let ill = w.units.iter().find(|u| u.city == Some(0) && !u.has(Trait::Mage)).unwrap().id;
        assert!(health::infect(&mut w, ill.idx, d));
        let c = caster(&w, k).unwrap();
        assert!(help(&mut w, &c) && w.units.get(ill).unwrap().illness == 0);
        assert!(w.hearts.mind(ill).unwrap().memories.iter().any(|m| m.cause == Cause::Mended));
        // stone: a house goes up, all but the last stone
        let site = civ::place_building(&mut w, 0, BuildingKind::House, 38, 30, 2, 2, 40);
        let (_, k) = gifted(&mut w, 0, Art::Stone);
        let c = caster(&w, k).unwrap();
        assert!(help(&mut w, &c) && w.building(site).unwrap().progress == 39);
        // voice: the herd grows
        for _ in 0..2 {
            w.spawn_unit(SHEEP, 30, 37, 3.0);
        }
        w.spatial.rebuild(&w.units);
        let (_, k) = gifted(&mut w, 0, Art::Voice);
        let (c, sheep) = (caster(&w, k).unwrap(), w.census.species[SHEEP as usize]);
        assert!(help(&mut w, &c) && w.census.species[SHEEP as usize] > sheep);
        // ember: the forge, if there is one
        let (_, k) = gifted(&mut w, 0, Art::Ember);
        let (c, ore) = (caster(&w, k).unwrap(), w.city(0).unwrap().ore);
        assert!(!help(&mut w, &c));
        w.city_mut(0).unwrap().workshop = true;
        assert!(help(&mut w, &c) && w.city(0).unwrap().ore > ore);
    }

    #[test]
    fn rain_puts_fires_out_at_once() {
        let mut w = towns(&[(30, 30)]);
        let (id, _) = gifted(&mut w, 0, Art::Rain);
        let (x, y) = w.units.get(id).unwrap().tile();
        let i = w.grid.idx(x + 3, y);
        (w.grid.flora[i], w.grid.flora_stage[i]) = (Flora::Tree, 3);
        assert!(ecology::ignite(&mut w.grid, &mut w.fires, i));
        for _ in 0..BEAT {
            w.tick += 1;
            update(&mut w);
        }
        assert_eq!((w.grid.fire[i], w.magic.cast, w.magic.mage(id).unwrap().power), (0, 1, 70));
        assert!(w.magic.standing(0).deeds > 0.0, "the realm is grateful");
    }

    #[test]
    fn danger_calls_for_stronger_spells() {
        for art in ARTS.iter().map(|a| a.art) {
            let mut w = towns(&[(30, 30)]);
            let (id, k) = gifted(&mut w, 0, art);
            let (x, y) = w.units.get(id).unwrap().tile();
            let c = caster(&w, k).unwrap();
            assert!(!fend(&mut w, &c), "nobody to fear yet");
            let ogre = w.spawn_unit(OGRE, x + 3, y, 5.0).unwrap();
            let o = w.units.get_mut(ogre).unwrap();
            o.task = Task::Attack { target: id };
            let (hp, from) = (o.hp, o.x);
            let now = w.tick;
            let u = w.units.get_mut(id).unwrap();
            (u.hp, u.last_hit) = (u.max_hp / 3, now);
            let hurt = u.hp;
            w.spatial.rebuild(&w.units);
            let c = caster(&w, k).unwrap();
            assert!(fend(&mut w, &c), "{art:?}");
            let (o, u) = (w.units.get(ogre).unwrap(), w.units.get(id).unwrap());
            match art {
                Art::Sap => assert!(matches!(o.task, Task::Wait { .. }) && o.think > 20 && o.cooldown > 20),
                Art::Rain | Art::Ember => assert!(o.hp < hp && o.attacker == Some(id)),
                Art::Balm => assert!(u.hp > hurt),
                Art::Stone => assert!(o.x > from && o.hp < hp),
                Art::Voice => assert!(matches!(o.task, Task::Flee { .. })),
            }
            assert!(w.events.iter().any(|e| matches!(e, Event::Spell { .. })));
        }
        // a neighbour in a brawl is no enemy, and neither are unarmed strangers
        let mut w = towns(&[(30, 30), (70, 30)]);
        civ::declare_war(&mut w, 0, 1);
        let (id, _) = gifted(&mut w, 0, Art::Ember);
        assert_eq!(menace(&w, w.units.get(id).unwrap()), None);
        let foe = w.units.iter().find(|u| u.kingdom == Some(1)).unwrap().id;
        w.units.get_mut(foe).unwrap().job = Job::Warrior;
        let (x, y) = w.units.get(id).map(|u| (u.x, u.y)).unwrap();
        let f = w.units.get_mut(foe).unwrap();
        (f.x, f.y) = (x + 2.0, y);
        w.spatial.rebuild(&w.units);
        assert_eq!(menace(&w, w.units.get(id).unwrap()), Some(foe));
    }

    #[test]
    fn slips_cost_the_realm_its_trust() {
        for art in ARTS.iter().map(|a| a.art) {
            let mut w = towns(&[(30, 30)]);
            let (_, k) = gifted(&mut w, 0, art);
            let c = caster(&w, k).unwrap();
            slip(&mut w, &c);
            assert!(w.magic.standing(0).deeds < 0.0 && w.magic.slips == 1);
            assert!(w.chronicle.iter().any(|e| e.kind == LogKind::Arcane && e.text.contains("se le va de las manos")));
        }
    }

    #[test]
    fn realms_look_for_magic_or_hunt_it() {
        let mut w = towns(&[(30, 30), (90, 30)]);
        let (id, _) = gifted(&mut w, 0, Art::Balm);
        (w.magic.standing_mut(0).deeds, w.magic.standing_mut(1).deeds) = (-1.0, 0.6);
        // only what they have seen counts here
        for c in w.cultures.iter_mut() {
            c.customs = Custom::Craftsmen.bit();
        }
        take_stock(&mut w);
        let fear = stance(&w, 0);
        assert_eq!(fear, Stance::Fear);
        w.magic.standing_mut(1).stance = Stance::Welcome;
        assert!(barred(&w, w.units.get(id).unwrap(), 0) && regard(&w, 0, 1) < 0.0);
        assert!(welcome(&w, w.units.get(id).unwrap()) < 0.0);
        w.city_mut(1).unwrap().housing = 20;
        // found out, they flee to whoever will have them, who soon calls them to court
        for _ in 0..400 {
            hunt(&mut w);
        }
        assert_eq!((w.units.get(id).unwrap().city, w.magic.banished, w.magic.sheltered), (Some(1), 1, 1));
        court(&mut w, 1);
        assert_eq!(w.magic.standing(1).court, Some(id));
        // with nowhere to go, they take to the wild
        w.magic.standing_mut(1).stance = Stance::Fear;
        banish(&mut w, id, 1);
        let u = w.units.get(id).unwrap();
        assert_eq!((u.city, u.kingdom, w.magic.banished, w.magic.sheltered), (None, None, 2, 1));
        assert!(w.chronicle.iter().any(|e| e.text.contains("sale al destierro")));
        // the law puts an end to both
        w.laws.set(Law::Magic, false);
        assert!(stance(&w, 0) == Stance::Unmoved && !barred(&w, w.units.get(id).unwrap(), 0));
    }

    #[test]
    fn the_gift_wakes_in_the_young_and_dies_with_them() {
        let mut w = towns(&[(30, 30)]);
        for u in w.units.iter_mut() {
            u.age = (species::def(HUMAN).adult_age as u32 + 1) * crate::TICKS_PER_YEAR as u32;
        }
        let mut woken = 0;
        for _ in 0..400 * DAYS_PER_MONTH {
            w.tick += crate::TICKS_PER_DAY;
            awaken(&mut w);
            woken = w.magic.mages.len();
            if woken > 0 {
                break;
            }
        }
        assert!(woken == 1 && w.magic.gifted == 1);
        assert!(w.chronicle.iter().any(|e| e.kind == LogKind::Arcane && e.text.contains("descubre que tiene el don")));
        let id = w.magic.mages[0].who;
        w.units.get_mut(id).unwrap().dead = true;
        w.remove_dead();
        assert!(w.magic.mages.is_empty());
        // copies of the gifted are gifted too
        let (id, _) = gifted(&mut w, 0, Art::Rain);
        let copy = w.spawn_copy(id).unwrap();
        muster(&mut w);
        assert!(w.magic.mage(copy).is_some() && w.magic.mages.len() == 2);
    }

    #[test]
    fn gods_grant_change_and_quench_the_gift() {
        use crate::powers::{Power, apply};
        let mut w = towns(&[(30, 30)]);
        let (id, x, y) = w.units.iter().map(|u| (u.id, u.tile())).map(|(id, (x, y))| (id, x, y)).next().unwrap();
        apply(&mut w, Power::Gift, x, y, 0);
        let who = w.magic.mages[0].who;
        let art = w.magic.mages[0].art;
        assert!(w.units.get(who).unwrap().has(Trait::Mage) && w.units.get(id).is_some());
        let (x, y) = w.units.get(who).unwrap().tile();
        w.units.get_mut(who).map(|u| (u.x, u.y) = (x as f32 + 0.5, y as f32 + 0.5));
        apply(&mut w, Power::Gift, x, y, 0);
        assert_eq!((w.magic.mages.len(), w.magic.mages[0].art), (1, art.next()));
        apply(&mut w, Power::Silence, x, y, 4);
        assert!(w.magic.mages.is_empty() && !w.units.get(who).unwrap().has(Trait::Mage));
    }

    #[test]
    fn schools_rise_where_magic_is_welcome() {
        let mut w = towns(&[(30, 30)]);
        let (cx, cy) = (30, 30);
        for y in cy - 8..cy + 9 {
            for x in cx - 8..cx + 9 {
                let i = w.grid.idx(x, y);
                w.grid.owner[i] = 1;
            }
        }
        let c = w.city_mut(0).unwrap();
        (c.tier, c.wood, c.stone, c.sites) = (2, 200, 200, 0);
        gifted(&mut w, 0, Art::Sap);
        city_think(&mut w, 0);
        assert!(!w.buildings.iter().flatten().any(|b| b.kind == BuildingKind::School));
        w.magic.standing_mut(0).stance = Stance::Welcome;
        city_think(&mut w, 0);
        let id = w.buildings.iter().flatten().find(|b| b.kind == BuildingKind::School).expect("a school is planned").id;
        assert!(!school(&w, 0));
        let b = w.buildings[id as usize].as_mut().unwrap();
        b.progress = b.needed;
        assert!(school(&w, 0));
        w.city_mut(0).unwrap().sites = 0;
        city_think(&mut w, 0);
        assert_eq!(w.buildings.iter().flatten().filter(|b| b.kind == BuildingKind::School).count(), 1, "one to a realm");
    }
}
