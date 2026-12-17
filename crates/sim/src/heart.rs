//! The inner life of the thinking peoples: moods, families, friendships,
//! grudges and the memories behind them.
//!
//! Once a month everyone takes stock of their life and spends some time with
//! a neighbour. People who get along become friends, and friends may marry;
//! those who do not, quarrel, and quarrels may end in blows. Good and bad
//! turns of fortune leave memories that fade with the years. All of it shows
//! in what people do: the happy work harder, the miserable pack up and leave,
//! friends defend each other and the bereaved swear revenge.
//!
//! Minds live beside the creatures, by slot, in [`World::hearts`].

use serde::{Deserialize, Serialize};

use crate::era::Era;
use crate::events::{Emote, Event, LogKind};
use crate::laws::Law;
use crate::politics;
use crate::species;
use crate::traits::Trait;
use crate::unit::{Job, Task, Unit, UnitId};
use crate::wonders;
use crate::world::{DAYS_PER_MONTH, DAYS_PER_YEAR, World};

/// What each people holds for one another, from hatred (-100) to devotion
/// (100): friends from here up, rivals from its negative down.
pub const FRIEND: i8 = 40;
pub const RIVAL: i8 = -40;
/// Friends so close that they would kill for each other.
const DEVOTED: i8 = 80;
/// People each mind keeps track of, and memories it holds.
const MAX_BONDS: usize = 8;
const MAX_MEMORIES: usize = 6;
/// Days a feast lasts, and days until a town holds another.
const FEAST: u64 = 10;
const FEAST_REST: u64 = 200;
/// Where an ordinary life leaves the mood: what work and unrest reckon from.
const USUAL: f32 = 22.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Cause {
    Wed,
    Child,
    Friend,
    Quarrel,
    Widowed,
    LostChild,
    LostParent,
    LostFriend,
    Feast,
    Victory,
    Conquered,
    Moved,
    Avenged,
    Ruin,
    Joy,
    Crowned,
    Wrote,
    Read,
    Jewel,
    Mended,
    Consoled,
    Marvel,
    Dread,
    Banished,
    Triumph,
    Defeat,
    Roused,
    Unearthed,
    Delved,
}

pub struct CauseInfo {
    pub text: &'static str,
    /// Change of mood while the memory is fresh.
    pub weight: i8,
    /// Years it takes to fade.
    pub years: f32,
}

impl Cause {
    pub fn info(self) -> CauseInfo {
        let (text, weight, years) = match self {
            Cause::Wed => ("Encontró pareja", 25, 3.0),
            Cause::Child => ("Ha tenido descendencia", 20, 2.0),
            Cause::Friend => ("Hizo una buena amistad", 12, 1.0),
            Cause::Quarrel => ("Tuvo una riña", -12, 0.7),
            Cause::Widowed => ("Perdió a su pareja", -45, 4.0),
            Cause::LostChild => ("Perdió a alguien de su descendencia", -45, 4.0),
            Cause::LostParent => ("Perdió a uno de sus progenitores", -20, 1.5),
            Cause::LostFriend => ("Perdió a una amistad", -20, 1.5),
            Cause::Feast => ("Disfrutó de una fiesta", 18, 0.7),
            Cause::Victory => ("Su reino conquistó una ciudad", 15, 1.0),
            Cause::Conquered => ("Su ciudad cayó en manos enemigas", -35, 3.0),
            Cause::Moved => ("Empezó una nueva vida", 15, 1.0),
            Cause::Avenged => ("Vengó a los suyos", 25, 1.5),
            Cause::Ruin => ("Vio caer edificios de su ciudad", -15, 0.7),
            Cause::Joy => ("Los dioses le alegraron el corazón", 45, 2.0),
            Cause::Crowned => ("Recibió la corona", 25, 3.0),
            Cause::Wrote => ("Escribió un libro", 22, 3.0),
            Cause::Read => ("Leyó un libro que le llegó hondo", 8, 0.6),
            Cause::Jewel => ("Le regalaron una joya", 15, 2.0),
            Cause::Mended => ("La magia le devolvió la salud", 18, 1.5),
            Cause::Consoled => ("La magia le alivió las penas", 20, 1.5),
            Cause::Marvel => ("Vio un hechizo que ayudó a los suyos", 7, 0.6),
            Cause::Dread => ("Vio desbocarse un hechizo", -14, 0.8),
            Cause::Banished => ("Tuvo que huir por su magia", -30, 3.0),
            Cause::Triumph => ("Luchó en una batalla ganada", 16, 2.0),
            Cause::Defeat => ("Luchó en una batalla perdida", -12, 1.0),
            Cause::Roused => ("Los dioses le dieron ánimos en la guerra", 14, 1.0),
            Cause::Unearthed => ("Volvió de unas ruinas con un tesoro", 20, 2.0),
            Cause::Delved => ("Exploró unas ruinas sin hallar gran cosa", 4, 0.5),
        };
        CauseInfo { text, weight, years }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Memory {
    pub cause: Cause,
    pub day: u32,
}

impl Memory {
    /// What it still weighs on the mood.
    pub fn weight(&self, today: u64) -> f32 {
        let i = self.cause.info();
        let left = 1.0 - today.saturating_sub(self.day as u64) as f32 / (i.years * DAYS_PER_YEAR as f32);
        i.weight as f32 * left.max(0.0)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Bond {
    pub who: UnitId,
    pub feeling: i8,
}

/// An oath of revenge on whoever killed a loved one.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Feud {
    pub foe: UnitId,
    /// Who is to be avenged.
    pub victim: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mind {
    /// Generation of the creature it belongs to: slots are used again.
    generation: u32,
    /// From -100 to 100.
    pub mood: i8,
    pub mate: Option<UnitId>,
    pub parents: [Option<UnitId>; 2],
    pub bonds: Vec<Bond>,
    pub memories: Vec<Memory>,
    pub feud: Option<Feud>,
}

impl Mind {
    pub fn feeling(&self, who: UnitId) -> i8 {
        self.bonds.iter().find(|b| b.who == who).map_or(0, |b| b.feeling)
    }

    fn remember(&mut self, cause: Cause, day: u64) {
        self.memories.retain(|m| m.cause != cause);
        if self.memories.len() >= MAX_MEMORIES {
            let faintest = (0..self.memories.len()).min_by(|&a, &b| {
                let w = |i: usize| self.memories[i].weight(day).abs();
                w(a).total_cmp(&w(b))
            });
            self.memories.remove(faintest.unwrap());
        }
        self.memories.push(Memory { cause, day: day as u32 });
    }

    /// Changes what it feels for someone, forgetting whoever matters least
    /// when there are too many people to keep track of. Returns the feeling
    /// before and after.
    fn warm(&mut self, who: UnitId, by: i32) -> (i8, i8) {
        let old = self.feeling(who);
        let new = (old as i32 + by).clamp(-100, 100) as i8;
        self.bonds.retain(|b| b.who != who);
        if self.bonds.len() >= MAX_BONDS {
            let least = (0..self.bonds.len()).min_by_key(|&i| self.bonds[i].feeling.unsigned_abs()).unwrap();
            if self.bonds[least].feeling.unsigned_abs() > new.unsigned_abs() {
                return (old, 0);
            }
            self.bonds.remove(least);
        }
        self.bonds.push(Bond { who, feeling: new });
        (old, new)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Occasion {
    Harvest,
    Victory,
    Wedding,
    Wonder,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Feast {
    pub city: u32,
    /// Last day of it.
    pub until: u64,
    pub why: Occasion,
}

/// Everyone's mind, by slot, and the feasts held lately.
#[derive(Default, Serialize, Deserialize)]
pub struct Hearts {
    minds: Vec<Mind>,
    pub feasts: Vec<Feast>,
}

impl Hearts {
    #[inline]
    pub fn mind(&self, id: UnitId) -> Option<&Mind> {
        self.minds.get(id.idx as usize).filter(|m| m.generation == id.generation)
    }

    /// The mind of a *living* creature, blank if it had none yet.
    fn mind_mut(&mut self, id: UnitId) -> &mut Mind {
        let i = id.idx as usize;
        if self.minds.len() <= i {
            self.minds.resize_with(i + 1, Mind::default);
        }
        let m = &mut self.minds[i];
        if m.generation != id.generation {
            *m = Mind { generation: id.generation, ..Default::default() };
        }
        m
    }

    #[inline]
    pub fn mood(&self, id: UnitId) -> i8 {
        self.mind(id).map_or(0, |m| m.mood)
    }

    #[inline]
    pub fn mate(&self, id: UnitId) -> Option<UnitId> {
        self.mind(id).and_then(|m| m.mate)
    }

    /// Has `a` sworn to kill `b`?
    #[inline]
    pub fn sworn(&self, a: UnitId, b: UnitId) -> bool {
        self.mind(a).and_then(|m| m.feud.as_ref()).is_some_and(|f| f.foe == b)
    }

    /// Parent and child, or children of the same parent.
    pub fn kin(&self, a: UnitId, b: UnitId) -> bool {
        let of = |id| self.mind(id).map_or([None; 2], |m| m.parents);
        let (pa, pb) = (of(a), of(b));
        pa.contains(&Some(b)) || pb.contains(&Some(a)) || pa.iter().flatten().any(|p| pb.contains(&Some(*p)))
    }

    /// Would `a` drop everything to defend `b`?
    fn cares(&self, a: UnitId, b: UnitId) -> bool {
        self.mind(a).is_some_and(|m| m.mate == Some(b) || m.feeling(b) >= FRIEND)
            || self.mind(a).is_some_and(|m| m.parents.contains(&Some(b)))
            || self.mind(b).is_some_and(|m| m.parents.contains(&Some(a)))
    }
}

/// "Bajo", "alegre"...: a word for a mood.
pub fn mood_name(mood: i8) -> &'static str {
    match mood {
        ..=-50 => "Por los suelos",
        -49..=-15 => "Bajo",
        -14..=19 => "Sereno",
        20..=49 => "Alegre",
        _ => "Radiante",
    }
}

/// Mean mood of a town's people, as of the last census.
pub fn city_mood(w: &World, cid: u32) -> i8 {
    w.census.city_mood.get(cid as usize).copied().unwrap_or(0)
}

/// How much faster (or slower) someone works for being in high (or low)
/// spirits.
pub fn pace(w: &World, id: UnitId) -> f32 {
    match w.hearts.mind(id) {
        Some(m) if w.laws.get(Law::Feelings) => 1.0 + (m.mood as f32 - USUAL) * 0.0025,
        _ => 1.0,
    }
}

/// Unhappy towns rise up; content ones put up with a lot.
pub fn unrest(w: &World, cid: u32) -> f32 {
    if !w.laws.get(Law::Feelings) {
        return 1.0;
    }
    (1.0 - (city_mood(w, cid) as f32 - USUAL) / 40.0).clamp(0.4, 3.0)
}

pub fn remember(w: &mut World, id: UnitId, cause: Cause) {
    let day = w.day();
    if w.laws.get(Law::Feelings) && w.units.get(id).is_some_and(|u| species::is_sapient(u.species)) {
        w.hearts.mind_mut(id).remember(cause, day);
    }
}

/// Something the whole town will remember.
pub fn town_remembers(w: &mut World, cid: u32, cause: Cause) {
    let who: Vec<UnitId> = w.units.iter().filter(|u| u.city == Some(cid)).map(|u| u.id).collect();
    for id in who {
        remember(w, id, cause);
    }
}

fn emote(w: &mut World, id: UnitId, kind: Emote) {
    if let Some((x, y)) = w.units.get(id).map(|u| (u.x, u.y)) {
        w.push_event(Event::Emote { x, y, kind });
    }
}

// ---------------------------------------------------------------- calendar

pub fn update(w: &mut World) {
    if !w.laws.get(Law::Feelings) {
        return;
    }
    // each takes stock once a month, on a day of their own
    let mut idx = (w.day() % DAYS_PER_MONTH) as usize;
    while idx < w.units.slot_count() {
        if w.units.get_idx(idx as u32).is_some_and(|u| species::is_sapient(u.species)) {
            month(w, idx as u32);
        }
        idx += DAYS_PER_MONTH as usize;
    }
    let today = w.day();
    w.hearts.feasts.retain(|f| f.until + FEAST_REST > today);
    for k in 0..w.hearts.feasts.len() {
        let f = w.hearts.feasts[k];
        let Some(n) = w.census.city_members.get(f.city as usize).map(|m| m.len() as u32).filter(|&n| n > 0 && f.until >= today) else { continue };
        for _ in 0..1 + n / 12 {
            let idx = w.census.city_members[f.city as usize][w.rng.below(n) as usize];
            if let Some(id) = w.units.get_idx(idx).map(|u| u.id) {
                emote(w, id, Emote::Joy);
            }
        }
    }
}

/// A month in the life of someone.
fn month(w: &mut World, idx: u32) {
    let today = w.day();
    let u = w.units.get_idx(idx).unwrap();
    let (id, adult, aboard, vengeful) = (u.id, u.is_adult(), u.aboard(), u.has(Trait::Vengeful));
    let fresh = outlook(w, u);
    let foe_gone = w.hearts.mind(id).and_then(|m| m.feud.as_ref()).is_some_and(|f| w.units.get(f.foe).is_none());
    // most oaths are let go in ten years or so; not those of the vengeful
    let lets_go = !vengeful && w.rng.chance(1.0 / 120.0);
    let m = w.hearts.mind_mut(id);
    m.mood = (m.mood as f32 * 0.4 + fresh * 0.6).round().clamp(-100.0, 100.0) as i8;
    m.memories.retain(|e| e.weight(today) != 0.0);
    if foe_gone || lets_go {
        m.feud = None;
    }
    let low = m.mood <= -35;
    if aboard {
        return;
    }
    if low && adult && w.rng.chance(0.2) && leave(w, id) {
        return;
    }
    meet(w, id);
}

/// How life looks to someone right now, whatever it looked like last month.
pub fn outlook(w: &World, u: &Unit) -> f32 {
    let today = w.day();
    // some are born sunnier than others
    let mut v = scramble((u.id.idx as u64) << 32 | u.id.generation as u64) * 14.0;
    for (t, d) in [(Trait::Cheerful, 20.0), (Trait::Gloomy, -20.0), (Trait::Blessed, 10.0), (Trait::Cursed, -15.0), (Trait::Charismatic, 5.0)] {
        if u.has(t) {
            v += d;
        }
    }
    if let Some(m) = w.hearts.mind(u.id) {
        v += m.memories.iter().map(|e| e.weight(today)).sum::<f32>();
        if m.mate.is_some() {
            v += 8.0;
        }
        v += m.bonds.iter().filter(|b| b.feeling >= FRIEND).count().min(3) as f32 * 3.0;
        v -= m.bonds.iter().filter(|b| b.feeling <= RIVAL).count().min(3) as f32 * 4.0;
        if m.feud.is_some() {
            v -= 8.0;
        }
    }
    v -= crate::body::weariness(w, u.id);
    let hunger = u.hunger as f32 / u.eat_every() as f32;
    if hunger > 1.3 {
        v -= (hunger * 15.0).min(40.0);
    }
    if u.illness > 0 {
        v -= 15.0;
    }
    v += match w.era.era {
        Era::Bounty => 6.0,
        Era::Drought | Era::Frost | Era::Fire => -4.0,
        Era::Strife => -8.0,
        _ => 0.0,
    };
    match u.city.and_then(|c| w.city(c)) {
        Some(c) => {
            v += c.tier as f32 * 2.0;
            if c.pop > c.housing {
                v -= 8.0;
            }
            if c.religion.is_some() {
                v += 4.0;
            }
            if c.siege > 0 {
                v -= 20.0;
            }
            if wonders::of_realm(w, c.kingdom).next().is_some() {
                v += 4.0;
            }
            v += crate::books::delight(w, c.id);
            v += crate::relics::pride(w, c.id);
            if w.wars.iter().any(|r| r.a == c.kingdom || r.b == c.kingdom) {
                v += if u.has(Trait::Warlike) { 8.0 } else { -8.0 };
            }
        }
        None => v -= 12.0,
    }
    v += crate::magic::welcome(w, u);
    v.clamp(-100.0, 100.0)
}

// ---------------------------------------------------------------- company

/// A number from -1 to 1 drawn from `h`, always the same.
fn scramble(h: u64) -> f32 {
    let h = (h ^ h >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let h = (h ^ h >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((h ^ h >> 31) % 1000) as f32 / 500.0 - 1.0
}

/// How well two people get on, from -1 to 1: partly their character, partly
/// something nobody could explain, but always the same for the same two.
fn affinity(a: &Unit, b: &Unit) -> f32 {
    let (lo, hi) = if a.id.idx < b.id.idx { (a.id, b.id) } else { (b.id, a.id) };
    let mut h = (lo.idx as u64) << 32 | hi.idx as u64;
    h ^= (lo.generation as u64) << 40 ^ (hi.generation as u64) << 8;
    let mut v = scramble(h) * 0.75 + 0.05;
    for t in crate::traits::CHARACTER {
        if a.has(t) && b.has(t) {
            v += 0.2;
        }
        if let Some(o) = t.info().opposite {
            if a.has(t) && b.has(o) {
                v -= 0.4;
            }
        }
    }
    for u in [a, b] {
        for (t, d) in [(Trait::Charismatic, 0.3), (Trait::Cheerful, 0.15), (Trait::Forgiving, 0.2), (Trait::Gloomy, -0.1), (Trait::Vengeful, -0.15)] {
            if u.has(t) {
                v += d;
            }
        }
    }
    if a.clan == b.clan && a.clan != crate::society::NO_CLAN {
        v += 0.3;
    }
    v.clamp(-1.0, 1.0)
}

/// Spends some time with a neighbour: an old acquaintance or someone new.
fn meet(w: &mut World, id: UnitId) {
    let Some(city) = w.units.get(id).and_then(|u| u.city) else { return };
    let near = |w: &World, o: UnitId| w.units.get(o).is_some_and(|o| o.city == Some(city) && o.id != id && !o.aboard());
    let known: Vec<UnitId> = w.hearts.mind(id).map_or(Vec::new(), |m| m.bonds.iter().map(|b| b.who).filter(|&o| near(w, o)).collect());
    let other = if !known.is_empty() && w.rng.chance(0.5) {
        known[w.rng.below(known.len() as u32) as usize]
    } else {
        let Some(n) = w.census.city_members.get(city as usize).map(|m| m.len() as u32).filter(|&n| n > 1) else { return };
        let idx = w.census.city_members[city as usize][w.rng.below(n) as usize];
        match w.units.get_idx(idx).map(|o| o.id).filter(|&o| near(w, o)) {
            Some(o) => o,
            None => return,
        }
    };
    let (a, b) = (w.units.get(id).unwrap(), w.units.get(other).unwrap());
    let spirits = (w.hearts.mood(id) as f32 + w.hearts.mood(other) as f32 - 2.0 * USUAL) / 200.0;
    let party = if feasting(w, city) { 5.0 } else { 0.0 };
    let by = (affinity(a, b) + spirits * 0.5) * 10.0 + party;
    let by = by.round() as i32 + w.rng.range(-3, 4);
    let (before, after) = acquaint(w, id, other, by);
    if before < FRIEND && after >= FRIEND {
        for p in [id, other] {
            remember(w, p, Cause::Friend);
        }
        emote(w, id, Emote::Joy);
    }
    if after >= FRIEND && w.rng.chance(0.35) && may_wed(w, id, other) {
        wed(w, id, other);
    }
    if before > RIVAL && after <= RIVAL {
        for p in [id, other] {
            remember(w, p, Cause::Quarrel);
        }
        emote(w, id, Emote::Anger);
    } else if after <= RIVAL - 10 {
        brawl(w, id, other, after);
    }
}

/// Changes what two people feel for each other; returns the feeling of the
/// first before and after.
pub fn acquaint(w: &mut World, a: UnitId, b: UnitId, by: i32) -> (i8, i8) {
    w.hearts.mind_mut(b).warm(a, by);
    w.hearts.mind_mut(a).warm(b, by)
}

/// Free to marry: grown up, unattached and past mourning.
fn single(w: &World, u: &Unit) -> bool {
    u.is_adult()
        && w.hearts.mind(u.id).is_none_or(|m| {
            m.mate.is_none_or(|o| w.units.get(o).is_none()) && !m.memories.iter().any(|e| e.cause == Cause::Widowed && e.weight(w.day()) < -22.0)
        })
}

pub fn may_wed(w: &World, a: UnitId, b: UnitId) -> bool {
    let (Some(ua), Some(ub)) = (w.units.get(a), w.units.get(b)) else { return false };
    a != b && ua.species == ub.species && species::is_sapient(ua.species) && single(w, ua) && single(w, ub) && !w.hearts.kin(a, b)
}

pub fn wed(w: &mut World, a: UnitId, b: UnitId) {
    for (p, q) in [(a, b), (b, a)] {
        w.hearts.mind_mut(p).mate = Some(q);
        remember(w, p, Cause::Wed);
        emote(w, p, Emote::Love);
    }
    let (ua, ub) = (w.units.get(a).unwrap(), w.units.get(b).unwrap());
    let (king, other) = if ua.is_king() { (ua, ub) } else { (ub, ua) };
    if let Some(k) = king.kingdom.and_then(|k| w.kingdom(k)).filter(|_| king.is_king()) {
        let text = format!("{}, al frente de {}, se casa con {}", king.name, k.name, other.name);
        let ((x, y), city) = (king.tile(), king.city);
        w.log(LogKind::Info, text, x, y);
        if let Some(c) = city {
            celebrate(w, c, Occasion::Wedding);
        }
    }
}

/// Two people who cannot stand each other come to blows. Between the most
/// hot-headed, it may end in a duel to the death.
fn brawl(w: &mut World, a: UnitId, b: UnitId, feeling: i8) {
    let (Some(ua), Some(ub)) = (w.units.get(a), w.units.get(b)) else { return };
    if !w.laws.get(Law::Feuds) || !ua.is_adult() || !ub.is_adult() || ua.dist2(ub.x, ub.y) > 100.0 {
        return;
    }
    let hot = |u: &Unit| u.has(Trait::Vengeful) || u.has(Trait::Warlike);
    let cool = |u: &Unit| u.has(Trait::Forgiving) || u.has(Trait::Peaceful);
    let mut p = 0.15;
    for u in [ua, ub] {
        p *= if hot(u) { 2.0 } else if cool(u) { 0.4 } else { 1.0 };
    }
    let deadly = feeling <= -80 && hot(ua) && hot(ub) && !ua.is_king() && !ub.is_king();
    let might = |u: &Unit| (u.damage().max(1) * u.hp.max(1)) as f32;
    let odds = might(ua) / (might(ua) + might(ub));
    let (x, y, city) = (ua.x, ua.y, ua.city);
    if !w.rng.chance(p) {
        return;
    }
    w.push_event(Event::Hit { x, y, battle: false });
    for p in [a, b] {
        emote(w, p, Emote::Anger);
        remember(w, p, Cause::Quarrel);
    }
    if deadly && w.rng.chance(0.08) {
        let (winner, loser) = if w.rng.chance(odds) { (a, b) } else { (b, a) };
        let tick = w.tick;
        let l = w.units.get_mut(loser).unwrap();
        (l.hp, l.last_hit, l.attacker, l.dead) = (0, tick, Some(winner), true);
        let lname = l.name.clone();
        let wname = match w.units.get_mut(winner) {
            Some(u) => {
                u.kills = u.kills.saturating_add(1);
                u.name.clone()
            }
            None => return,
        };
        let place = city.and_then(|c| w.city(c)).map_or(String::new(), |c| format!(" en {}", c.name));
        w.log(LogKind::Death, format!("Duelo a muerte{place}: {wname} acaba con {lname}"), x as i32, y as i32);
        return;
    }
    // having it out clears the air, a little
    acquaint(w, a, b, 12);
    for p in [a, b] {
        let hurt = w.rng.range(1, 5);
        if let Some(u) = w.units.get_mut(p) {
            u.hp = (u.hp - hurt).max(u.hp.min(u.max_hp / 2).max(1));
        }
    }
}

// ---------------------------------------------------------------- kinship

/// A child is born to two people.
pub fn born(w: &mut World, child: UnitId, parents: [UnitId; 2]) {
    w.hearts.mind_mut(child).parents = parents.map(Some);
    for p in parents {
        remember(w, p, Cause::Child);
    }
}

/// Someone has died: those who loved them grieve, and some swear revenge on
/// whoever did it. The creature is already out of the world.
pub fn mourn(w: &mut World, dead: &Unit) {
    let id = dead.id;
    let mine = w.hearts.mind(id).cloned().unwrap_or_default();
    if let Some(m) = w.hearts.minds.get_mut(id.idx as usize) {
        *m = Mind::default();
    }
    if !w.laws.get(Law::Feelings) {
        return;
    }
    let today = w.day();
    let slain = dead.hp <= 0 && w.tick.saturating_sub(dead.last_hit) < 60;
    let killer = dead.attacker.filter(|&k| slain && w.laws.get(Law::Feuds) && w.units.get(k).is_some());
    // blood for blood: an avenger's family is seldom hunted in turn
    let paid = killer.and_then(|k| w.hearts.mind(k)).is_some_and(|m| m.memories.iter().any(|e| e.cause == Cause::Avenged && e.day as u64 == today));
    let old_age = dead.age >= dead.lifespan;
    let mut tears = 0;
    for i in 0..w.hearts.minds.len() {
        let Some(u) = w.units.get_idx(i as u32) else { continue };
        let Some(m) = w.hearts.mind(u.id) else { continue };
        let feeling = m.feeling(id);
        let cause = if m.mate == Some(id) {
            Cause::Widowed
        } else if mine.parents.contains(&Some(u.id)) {
            Cause::LostChild
        } else if m.parents.contains(&Some(id)) {
            Cause::LostParent
        } else if feeling >= FRIEND {
            Cause::LostFriend
        } else if feeling != 0 {
            let m = &mut w.hearts.minds[i];
            m.bonds.retain(|b| b.who != id);
            continue;
        } else {
            continue;
        };
        let (uid, close) = (u.id, cause != Cause::LostFriend || feeling >= DEVOTED);
        let grudge = if u.has(Trait::Vengeful) {
            0.8
        } else if u.has(Trait::Forgiving) || u.has(Trait::Peaceful) || u.has(Trait::Coward) {
            0.0
        } else {
            0.1
        };
        let swears = killer.filter(|&k| close && k != uid && m.feud.is_none());
        let swears = swears.filter(|_| w.rng.chance(grudge * if paid { 0.3 } else { 1.0 }));
        let m = &mut w.hearts.minds[i];
        m.bonds.retain(|b| b.who != id);
        if m.mate == Some(id) {
            m.mate = None;
        }
        // a long life is easier to let go of
        let spent = if old_age { (cause.info().years * DAYS_PER_YEAR as f32 * 0.5) as u64 } else { 0 };
        m.remember(cause, today.saturating_sub(spent));
        if let Some(foe) = swears {
            m.feud = Some(Feud { foe, victim: dead.name.clone() });
        }
        if tears < 4 {
            tears += 1;
            emote(w, uid, Emote::Sorrow);
        }
    }
}

/// `u` (out of its slot) has just killed `victim`: was it a debt of blood?
pub fn settle_scores(w: &mut World, u: &Unit, victim: UnitId, name: &str) {
    if !w.hearts.sworn(u.id, victim) {
        return;
    }
    let today = w.day();
    let m = w.hearts.mind_mut(u.id);
    let avenged = m.feud.take().map(|f| f.victim).unwrap_or_default();
    m.remember(Cause::Avenged, today);
    let (x, y) = u.tile();
    w.log(LogKind::Death, format!("Venganza: {} acaba con {name} por la muerte de {avenged}", u.name), x, y);
}

/// Family and friends of someone under attack rush to their side.
pub fn rally(w: &mut World, victim: UnitId, attacker: UnitId) {
    if !w.laws.get(Law::Feelings) || w.hearts.mind(victim).is_none() {
        return;
    }
    let Some((x, y)) = w.units.get(victim).map(|v| (v.x, v.y)) else { return };
    let mut help = Vec::new();
    w.spatial.for_each_near(x, y, 6.0, |idx| {
        let Some(o) = w.units.get_idx(idx) else { return };
        let able = o.id != victim && o.id != attacker && o.is_adult() && !o.aboard() && o.hp * 2 > o.max_hp && !o.has(Trait::Coward);
        if able && !matches!(o.task, Task::Attack { .. }) && o.dist2(x, y) <= 36.0 && w.hearts.cares(o.id, victim) {
            help.push(o.id);
        }
    });
    // two at most: the rest would only get in the way
    for id in help.into_iter().take(2) {
        if let Some(o) = w.units.get_mut(id) {
            o.path.clear();
            o.task = Task::Attack { target: attacker };
        }
        crate::body::give(w, id, crate::body::State::Enraged, 120);
        emote(w, id, Emote::Anger);
    }
}

/// Whether someone sets out today after the one they swore to kill: the spot
/// to head for.
pub fn hunt(w: &mut World, u: &Unit) -> Option<(i32, i32)> {
    let foe = w.hearts.mind(u.id)?.feud.as_ref()?.foe;
    if !w.laws.get(Law::Feuds) || !(u.has(Trait::Vengeful) || u.has(Trait::Brave)) || u.hp * 3 < u.max_hp * 2 || !w.rng.chance(0.03) {
        return None;
    }
    let o = w.units.get(foe).filter(|o| !o.aboard() && o.dist2(u.x, u.y) < 50.0 * 50.0)?;
    let (from, to) = (u.tile(), o.tile());
    let g = &w.grid;
    let reachable = g.in_bounds(from.0, from.1) && g.in_bounds(to.0, to.1) && g.region[g.idx(from.0, from.1)] == g.region[g.idx(to.0, to.1)];
    reachable.then_some(to)
}

// ---------------------------------------------------------------- towns

/// Someone miserable leaves with their family for a happier town, be it of
/// their realm or of another at peace with it.
fn leave(w: &mut World, id: UnitId) -> bool {
    let Some(u) = w.units.get(id).filter(|u| !u.is_king() && u.job != Job::Warrior && u.settle.is_none()) else { return false };
    let Some(home) = u.city.and_then(|c| w.city(c)) else { return false };
    let g = &w.grid;
    let region = |x: i32, y: i32| g.region[g.idx(x, y)];
    let here = city_mood(w, home.id) as i32;
    let best = w
        .living_cities()
        .filter(|c| c.id != home.id && c.species == u.species && c.pop < c.housing + 2 && c.food > 5 && c.siege == 0)
        .filter(|c| !w.at_war(c.kingdom, home.kingdom) && region(c.cx, c.cy) == region(home.cx, home.cy))
        .filter(|c| u.dist2(c.cx as f32, c.cy as f32) < 60.0 * 60.0)
        .map(|c| (city_mood(w, c.id) as i32, c.id, c.kingdom))
        .max()
        .filter(|c| c.0 >= here + 12);
    let Some((_, city, _)) = best else { return false };
    relocate(w, id, city);
    true
}

/// Moves someone to another town with their partner and young children.
/// Nothing happens to those who live there already.
pub fn relocate(w: &mut World, id: UnitId, city: u32) {
    let Some(old) = w.units.get(id).and_then(|u| u.city).filter(|&old| old != city) else { return };
    let Some(kingdom) = w.city(city).map(|c| c.kingdom) else { return };
    let mate = w.hearts.mate(id);
    let family: Vec<UnitId> = w
        .units
        .iter()
        .filter(|o| o.city == Some(old) && !o.is_king() && !o.aboard() && o.settle.is_none())
        .filter(|o| o.id == id || Some(o.id) == mate || !o.is_adult() && w.hearts.mind(o.id).is_some_and(|m| m.parents.contains(&Some(id))))
        .map(|o| o.id)
        .collect();
    for p in family {
        if let Some(o) = w.units.get_mut(p) {
            (o.city, o.kingdom, o.job, o.task) = (Some(city), Some(kingdom), Job::None, Task::Idle);
            o.path.clear();
        }
        remember(w, p, Cause::Moved);
    }
}

pub fn feasting(w: &World, cid: u32) -> bool {
    let today = w.day();
    w.hearts.feasts.iter().any(|f| f.city == cid && f.until >= today)
}

/// Holds a feast in a town, unless it had one lately. Work stops, the stores
/// are opened and everybody has a good time.
pub fn celebrate(w: &mut World, cid: u32, why: Occasion) -> bool {
    if !w.laws.get(Law::Feelings) || w.hearts.feasts.iter().any(|f| f.city == cid) {
        return false;
    }
    let until = w.day() + FEAST;
    let Some(c) = w.city_mut(cid) else { return false };
    c.food -= (c.pop as i32 / 3).min(c.food / 4);
    w.hearts.feasts.push(Feast { city: cid, until, why });
    town_remembers(w, cid, Cause::Feast);
    true
}

/// Towns with full granaries celebrate the harvest.
pub fn city_think(w: &mut World, cid: u32) {
    let autumn = (DAYS_PER_YEAR * 5 / 10..DAYS_PER_YEAR * 9 / 10).contains(&w.day_of_year());
    let Some(c) = w.city(cid) else { return };
    if autumn && c.pop >= 8 && c.siege == 0 && c.food * 2 >= crate::crafts::food_cap_in(w, c) {
        celebrate(w, cid, Occasion::Harvest);
    }
}

/// A town has changed hands.
pub fn conquered(w: &mut World, cid: u32, winner: u32) {
    let others: Vec<UnitId> = w.units.iter().filter(|u| u.kingdom == Some(winner) && u.city != Some(cid)).map(|u| u.id).collect();
    town_remembers(w, cid, Cause::Conquered);
    for id in others {
        remember(w, id, Cause::Victory);
    }
    if let Some(capital) = w.kingdom(winner).and_then(|k| k.capital).filter(|&c| c != cid) {
        celebrate(w, capital, Occasion::Victory);
    }
}

// ---------------------------------------------------------------- realms

/// What the private life of two rulers does to their realms: a marriage into
/// the other house brings them together, a blood feud sets them apart.
pub fn royal_tie(w: &World, a: u32, b: u32) -> f32 {
    let side = |a: u32, b: u32| {
        let (Some(ka), Some(kb)) = (w.kingdom(a), w.kingdom(b)) else { return 0.0 };
        let Some(m) = ka.king.and_then(|k| w.hearts.mind(k)) else { return 0.0 };
        let mut v = 0.0;
        if m.mate.and_then(|o| w.units.get(o)).is_some_and(|o| Some(o.clan) == kb.dynasty && kb.dynasty != ka.dynasty) {
            v += 0.3;
        }
        if m.feud.as_ref().and_then(|f| w.units.get(f.foe)).is_some_and(|o| o.kingdom == Some(b)) {
            v -= 0.3;
        }
        v
    };
    side(a, b) + side(b, a)
}

/// An unmarried ruler may look for a match in the ruling house of a friendly
/// realm.
pub fn court(w: &mut World, kid: u32) {
    if !w.laws.get(Law::Feelings) || !w.rng.chance(0.1) {
        return;
    }
    let Some(k) = w.kingdom(kid) else { return };
    let (Some(king), Some(capital)) = (k.king, k.capital) else { return };
    let Some(u) = w.units.get(king).filter(|u| single(w, u) && !u.aboard()) else { return };
    let at = |u: &Unit| {
        let (x, y) = u.tile();
        if w.grid.in_bounds(x, y) { w.grid.region[w.grid.idx(x, y)] } else { 0 }
    };
    let here = at(u);
    let mut matches: Vec<(UnitId, u32)> = Vec::new();
    for o in w.living_kingdoms().filter(|o| o.id != kid && o.species == u.species && o.dynasty != k.dynasty) {
        if w.at_war(kid, o.id) || politics::opinion(w, kid, o.id) < 0.1 {
            continue;
        }
        let heirs = w.units.iter().filter(|p| p.kingdom == Some(o.id) && Some(p.clan) == o.dynasty && !p.is_king() && !p.aboard() && at(p) == here);
        matches.extend(heirs.filter(|p| may_wed(w, king, p.id)).map(|p| (p.id, o.id)));
    }
    if matches.is_empty() {
        return;
    }
    let (heir, realm) = matches[w.rng.below(matches.len() as u32) as usize];
    let p = w.units.get_mut(heir).unwrap();
    (p.city, p.kingdom, p.job, p.task) = (Some(capital), Some(kid), Job::None, Task::Idle);
    p.path.clear();
    let heir_name = p.name.clone();
    acquaint(w, king, heir, 50);
    for (p, q) in [(king, heir), (heir, king)] {
        w.hearts.mind_mut(p).mate = Some(q);
        remember(w, p, Cause::Wed);
        emote(w, p, Emote::Love);
    }
    let name = |k: u32| w.kingdom(k).map(|k| k.name.clone()).unwrap_or_default();
    let (mine, theirs) = (name(kid), name(realm));
    let u = w.units.get(king).unwrap();
    let ((x, y), text) = (u.tile(), format!("Boda real: {}, al frente de {mine}, se casa con {heir_name}, de la casa reinante de {theirs}", u.name));
    w.log(LogKind::Peace, text, x, y);
    celebrate(w, capital, Occasion::Wedding);
}

// ---------------------------------------------------------------- gods

/// People within `r` tiles of a point.
pub(crate) fn people(w: &World, cx: i32, cy: i32, r: i32) -> Vec<UnitId> {
    let (x, y, reach) = (cx as f32 + 0.5, cy as f32 + 0.5, r as f32 + 0.5);
    w.units.iter().filter(|u| species::is_sapient(u.species) && !u.aboard() && u.dist2(x, y) <= reach * reach).map(|u| u.id).collect()
}

/// Gladdens everyone in the brush.
pub fn gladden(w: &mut World, cx: i32, cy: i32, r: i32) {
    let today = w.day();
    for id in people(w, cx, cy, r) {
        let m = w.hearts.mind_mut(id);
        m.remember(Cause::Joy, today);
        m.memories.retain(|e| e.cause.info().weight > 0);
        m.mood = m.mood.max(0).saturating_add(45).min(100);
        emote(w, id, Emote::Joy);
    }
}

/// Makes the unattached in the brush fall in love two by two, and the rest
/// fast friends.
pub fn enamour(w: &mut World, cx: i32, cy: i32, r: i32) {
    let who = people(w, cx, cy, r);
    let mut left = who.clone();
    while let Some(a) = left.pop() {
        match left.iter().position(|&b| may_wed(w, a, b)) {
            Some(i) => {
                let b = left.remove(i);
                acquaint(w, a, b, 100);
                wed(w, a, b);
            }
            None => {
                if let Some(&b) = who.iter().find(|&&b| b != a) {
                    acquaint(w, a, b, 60);
                    emote(w, a, Emote::Joy);
                }
            }
        }
    }
}

/// Sets everyone in the brush against one another.
pub fn embitter(w: &mut World, cx: i32, cy: i32, r: i32) {
    let who = people(w, cx, cy, r);
    for (i, &a) in who.iter().enumerate() {
        for k in 1..=2usize {
            let b = who[(i + k) % who.len()];
            if a != b {
                acquaint(w, a, b, -90);
            }
        }
        remember(w, a, Cause::Quarrel);
        emote(w, a, Emote::Anger);
    }
    for (i, &a) in who.iter().enumerate() {
        let b = who[(i + 1) % who.len()];
        if a != b {
            brawl(w, a, b, -90);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::species::HUMAN;
    use crate::terrain::H_LAND;
    use crate::world::TICKS_PER_YEAR;

    /// Towns of humans on a plain, each of its own realm, with `n` grown-ups.
    fn towns(at: &[(i32, i32)], n: i32) -> (World, Vec<(u32, Vec<UnitId>)>) {
        let mut w = World::empty(128, 64, 11);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let mut out = Vec::new();
        for &(x, y) in at {
            let id = w.spawn_unit(HUMAN, x, y, 25.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(&mut w, &mut founder, x, y, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            let kid = w.city(cid).unwrap().kingdom;
            let mut who = vec![id];
            for k in 1..n {
                let p = w.spawn_unit(HUMAN, x - 3 + k % 6, y + 4 + k / 6, 25.0).unwrap();
                let u = w.units.get_mut(p).unwrap();
                (u.city, u.kingdom) = (Some(cid), Some(kid));
                who.push(p);
            }
            for &p in &who {
                w.units.get_mut(p).unwrap().set_traits(0);
            }
            let c = w.city_mut(cid).unwrap();
            (c.food, c.housing) = (200, 60);
            out.push((cid, who));
        }
        civ::census(&mut w);
        w.spatial.rebuild(&w.units);
        (w, out)
    }

    fn months(w: &mut World, n: u64) {
        for _ in 0..n * DAYS_PER_MONTH {
            w.tick += crate::TICKS_PER_DAY;
            update(w);
            w.remove_dead();
            civ::census(w);
        }
    }

    #[test]
    fn neighbours_become_friends_couples_and_rivals() {
        let (mut w, t) = towns(&[(30, 30)], 24);
        months(&mut w, 36);
        let minds: Vec<&Mind> = t[0].1.iter().filter_map(|&p| w.hearts.mind(p)).collect();
        assert!(minds.iter().any(|m| m.bonds.iter().any(|b| b.feeling >= FRIEND)), "friends");
        assert!(minds.iter().any(|m| m.bonds.iter().any(|b| b.feeling <= RIVAL)), "rivals");
        assert!(minds.iter().filter(|m| m.mate.is_some()).count() >= 6, "couples");
        for &p in &t[0].1 {
            if let Some(q) = w.hearts.mate(p) {
                assert_eq!(w.hearts.mate(q), Some(p), "marriage takes two");
            }
            assert!(w.hearts.mind(p).is_none_or(|m| m.bonds.len() <= MAX_BONDS && m.memories.len() <= MAX_MEMORIES));
        }
    }

    #[test]
    fn kin_do_not_marry_and_the_married_stay_faithful() {
        let (mut w, t) = towns(&[(30, 30)], 5);
        let p = &t[0].1;
        born(&mut w, p[2], [p[0], p[1]]);
        born(&mut w, p[3], [p[0], p[1]]);
        assert!(!may_wed(&w, p[2], p[3]) && !may_wed(&w, p[0], p[2]), "siblings, parent and child");
        assert!(may_wed(&w, p[0], p[1]));
        wed(&mut w, p[0], p[1]);
        assert!(!may_wed(&w, p[0], p[4]));
        // until death
        w.units.get_mut(p[1]).unwrap().dead = true;
        w.remove_dead();
        assert_eq!(w.hearts.mate(p[0]), None);
        assert!(!may_wed(&w, p[0], p[4]), "still in mourning");
        w.tick += 4 * TICKS_PER_YEAR;
        assert!(may_wed(&w, p[0], p[4]));
    }

    #[test]
    fn the_bereaved_swear_revenge_and_take_it() {
        let (mut w, t) = towns(&[(30, 30), (90, 30)], 3);
        let (victim, avenger, killer) = (t[0].1[1], t[0].1[2], t[1].1[1]);
        w.units.get_mut(avenger).unwrap().add_trait(Trait::Vengeful);
        wed(&mut w, victim, avenger);
        let tick = w.tick;
        let v = w.units.get_mut(victim).unwrap();
        (v.hp, v.dead, v.last_hit, v.attacker) = (0, true, tick, Some(killer));
        let name = v.name.clone();
        // not everyone takes the oath, but this one does
        w.rng = (0..).map(crate::rng::Rng::new).find(|r| r.clone().chance(0.5)).unwrap();
        w.remove_dead();
        let m = w.hearts.mind(avenger).unwrap();
        assert_eq!(m.feud.as_ref().map(|f| (f.foe, f.victim.clone())), Some((killer, name)));
        assert!(m.memories.iter().any(|e| e.cause == Cause::Widowed));
        // the killer walks by, with no war between their realms
        let (x, y) = w.units.get(avenger).map(|u| (u.x, u.y)).unwrap();
        let k = w.units.get_mut(killer).unwrap();
        (k.x, k.y, k.px, k.py, k.hp) = (x + 1.0, y, x + 1.0, y, 1);
        for _ in 0..200 {
            w.step();
            if w.units.get(killer).is_none() {
                break;
            }
        }
        assert!(w.units.get(killer).is_none(), "blood for blood");
        let m = w.hearts.mind(avenger).unwrap();
        assert!(m.feud.is_none() && m.memories.iter().any(|e| e.cause == Cause::Avenged));
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Venganza:")));
    }

    #[test]
    fn nobody_dies_of_a_scuffle_and_bruises_heal() {
        let (mut w, t) = towns(&[(30, 30)], 3);
        let (a, b) = (t[0].1[1], t[0].1[2]);
        for _ in 0..300 {
            brawl(&mut w, a, b, -60);
        }
        let hp = |w: &World| w.units.get(a).map(|u| (u.hp, u.max_hp)).unwrap();
        assert!(hp(&w).0 < hp(&w).1 && hp(&w).0 >= hp(&w).1 / 2, "{:?}", hp(&w));
        let sore = hp(&w).0;
        w.laws.set(Law::Feuds, false);
        w.step_days(60);
        assert!(hp(&w).0 > sore);
    }

    #[test]
    fn friends_rush_to_the_rescue() {
        let (mut w, t) = towns(&[(30, 30), (90, 30)], 4);
        let (victim, friend, stranger, foe) = (t[0].1[1], t[0].1[2], t[0].1[3], t[1].1[1]);
        acquaint(&mut w, victim, friend, 70);
        rally(&mut w, victim, foe);
        assert_eq!(w.units.get(friend).unwrap().task, Task::Attack { target: foe });
        assert_ne!(w.units.get(stranger).unwrap().task, Task::Attack { target: foe });
    }

    #[test]
    fn spirits_decide_how_people_work_and_whether_towns_rebel() {
        let (mut w, t) = towns(&[(30, 30), (90, 30)], 6);
        for &p in &t[0].1 {
            remember(&mut w, p, Cause::Joy);
        }
        for &p in &t[1].1 {
            remember(&mut w, p, Cause::Widowed);
            remember(&mut w, p, Cause::LostChild);
        }
        months(&mut w, 2);
        assert!(city_mood(&w, t[0].0) > 15 && city_mood(&w, t[1].0) < -20, "{} {}", city_mood(&w, t[0].0), city_mood(&w, t[1].0));
        assert!(unrest(&w, t[1].0) > 1.5 && unrest(&w, t[0].0) < unrest(&w, t[1].0) / 1.5);
        assert!(pace(&w, t[0].1[1]) > 1.05 * pace(&w, t[1].1[1]));
        w.laws.set(Law::Feelings, false);
        assert_eq!((pace(&w, t[0].1[1]), unrest(&w, t[1].0)), (1.0, 1.0), "the law switches it all off");
    }

    #[test]
    fn the_miserable_move_to_a_happier_town() {
        let (mut w, t) = towns(&[(30, 30), (70, 30)], 6);
        let (a, b) = (t[0].1[1], t[0].1[2]);
        wed(&mut w, a, b);
        w.census.city_mood = vec![-40, 40];
        assert!(leave(&mut w, a));
        for p in [a, b] {
            assert_eq!(w.units.get(p).unwrap().city, Some(t[1].0), "the couple goes together");
        }
        assert_eq!(w.units.get(t[0].1[3]).unwrap().city, Some(t[0].0));
        // and they do get there
        let far = |w: &World| w.units.get(a).unwrap().dist2(70.5, 30.5);
        for _ in 0..1200 {
            w.step();
            if far(&w) < 150.0 {
                break;
            }
        }
        assert!(far(&w) < 150.0, "{}", far(&w));
    }

    #[test]
    fn full_granaries_mean_a_feast_once_a_year() {
        let (mut w, t) = towns(&[(30, 30)], 10);
        let cid = t[0].0;
        w.tick = 220 * crate::TICKS_PER_DAY;
        w.city_mut(cid).unwrap().food = 1000;
        civ::census(&mut w);
        city_think(&mut w, cid);
        assert!(feasting(&w, cid) && w.city(cid).unwrap().food < 1000);
        assert!(!celebrate(&mut w, cid, Occasion::Victory), "not two in a row");
        assert!(w.hearts.mind(t[0].1[1]).unwrap().memories.iter().any(|m| m.cause == Cause::Feast));
        // everybody comes to the square
        w.step_days(4);
        let near = t[0].1.iter().filter(|&&p| w.units.get(p).is_some_and(|u| u.dist2(30.5, 32.5) < 50.0)).count();
        assert!(near >= 7, "{near} of 10 at the feast");
        w.tick += (FEAST + 1) * crate::TICKS_PER_DAY;
        assert!(!feasting(&w, cid));
    }

    #[test]
    fn a_royal_wedding_brings_two_realms_together() {
        let (mut w, t) = towns(&[(30, 30), (70, 30)], 4);
        let (ka, kb) = (w.city(t[0].0).unwrap().kingdom, w.city(t[1].0).unwrap().kingdom);
        let (king, ruler, heir) = (t[0].1[1], t[1].1[1], t[1].1[2]);
        for (k, r, c) in [(ka, king, t[0].0), (kb, ruler, t[1].0)] {
            let clan = crate::society::new_clan(&mut w, HUMAN);
            w.units.get_mut(r).unwrap().flags |= crate::unit::FLAG_KING;
            w.units.get_mut(r).unwrap().clan = clan;
            let k = w.kingdom_mut(k).unwrap();
            (k.king, k.dynasty, k.capital) = (Some(r), Some(clan), Some(c));
        }
        w.units.get_mut(heir).unwrap().clan = w.kingdom(kb).unwrap().dynasty.unwrap();
        // neighbours of the same people and culture
        let culture = w.city(t[0].0).unwrap().culture;
        w.city_mut(t[1].0).unwrap().culture = culture;
        let before = politics::opinion(&w, ka, kb);
        for _ in 0..200 {
            court(&mut w, ka);
        }
        assert_eq!(w.hearts.mate(king), Some(heir));
        assert_eq!(w.units.get(heir).unwrap().city, Some(t[0].0), "moves in with the ruler");
        assert!(politics::opinion(&w, ka, kb) > before + 0.2);
        assert!(w.chronicle.iter().any(|e| e.text.starts_with("Boda real")));
    }

    #[test]
    fn the_gods_play_with_hearts() {
        let (mut w, t) = towns(&[(30, 30)], 8);
        let who = &t[0].1;
        enamour(&mut w, 30, 33, 10);
        assert!(who.iter().filter(|&&p| w.hearts.mate(p).is_some()).count() >= 6);
        gladden(&mut w, 30, 33, 10);
        assert!(who.iter().all(|&p| w.hearts.mood(p) >= 40));
        embitter(&mut w, 30, 33, 10);
        assert!(who.iter().any(|&p| w.hearts.mind(p).unwrap().bonds.iter().any(|b| b.feeling <= RIVAL)));
    }

    #[test]
    fn slots_used_again_start_with_a_blank_mind() {
        let (mut w, t) = towns(&[(30, 30)], 3);
        let p = t[0].1[1];
        remember(&mut w, p, Cause::Joy);
        w.units.get_mut(p).unwrap().dead = true;
        w.remove_dead();
        let q = w.spawn_unit(HUMAN, 30, 34, 20.0).unwrap();
        assert_eq!(q.idx, p.idx);
        assert!(w.hearts.mind(q).is_none() && w.hearts.mind(p).is_none_or(|m| m.memories.is_empty()));
    }
}
