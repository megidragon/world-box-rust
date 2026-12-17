//! Armies and battles. A realm at war gathers its soldiers round a general
//! and a standard, and they march together, camp before enemy walls, build
//! engines to bring them down, run to the aid of their own towns and, when a
//! battle goes badly, fall back to lick their wounds.
//!
//! Battles are not staged: wherever enough enemies come to blows, one is
//! taken note of, with who was there, who led, who fell and who was left
//! standing. They pass into the chronicle, make the name of a general and
//! weigh on how long a realm keeps up a war. Losing the standard in one is a
//! disgrace that the realm will want to make good.

use serde::{Deserialize, Serialize};

use crate::ai;
use crate::books::{capitalise, of, of_realm, the_realm, to_realm};
use crate::civ::{self, BuildingKind};
use crate::defense;
use crate::ecology;
use crate::events::{Event, LogKind};
use crate::grid::nearest_walkable;
use crate::heart::{self, Cause};
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::species;
use crate::terrain::{Flora, Terrain};
use crate::traits::Trait;
use crate::unit::{Job, Task, Unit, UnitId};
use crate::world::{DAYS_PER_YEAR, TICKS_PER_DAY, World};

/// Soldiers an army needs to take the field.
const MUSTER: usize = 3;
/// One warrior in this many stays behind to guard the town.
const HOME_GUARD: u32 = 4;
/// Ticks between looks at armies on the move, fights and engines.
const BEAT: u64 = 10;
/// Days given to gather, and to rest after a defeat.
const GATHERING: u64 = 25;
/// Days an army waits for more to come when the enemy town is well held.
const LONG_MUSTER: u64 = 120;
const REST: u64 = 60;
/// Days after which a march or a siege that leads nowhere is given up.
const LONG_MARCH: u64 = 250;
const LONG_SIEGE: u64 = 330;
/// Days an army stays in a town it has just taken before moving on.
const GARRISON: u64 = 15;
/// How near an enemy town's hall counts as being there, in tiles squared.
const ARRIVED: f32 = 36.0;
/// Before walls an army stops farther out and pitches camp, at so many tiles
/// from the hall.
const OUTSIDE: f32 = 110.0;
const CAMP: f32 = 9.0;
/// Days it looks for something to bring the walls down before storming them
/// as they are.
const WITHOUT: u64 = 45;
/// How far the general's voice carries, in tiles.
const VOICE: f32 = 8.0;
/// Longest an army stands waiting for those behind, in ticks per march.
const PATIENCE: u16 = 300;

/// How far apart blows may land and still be part of the same fight.
const FIELD: f32 = 12.0;
/// Ticks without a blow after which a fight is over.
const LULL: u64 = 120;
/// What it takes for a fight to be called a battle: this many in all, and at
/// least so many on each side.
const BATTLE: u16 = 8;
const BATTLE_SIDE: u16 = 3;
/// From this many on, the chronicle tells of it as it breaks out.
const GREAT: u16 = 14;
/// Days after a battle during which more blows nearby are but its last throes.
const THROES: u64 = 60;
/// Battles remembered.
const ANNALS: usize = 80;
/// Years a lost standard is held against whoever took it.
const DISGRACE: u64 = 30;
/// Days before a realm that lost its standard raises another.
const NEW_STANDARD: u64 = 2 * DAYS_PER_YEAR;

/// Blows an engine must land to bring a level of wall down.
const WALL: u8 = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stage {
    /// Gathering at the camp until enough have come.
    Muster,
    March,
    Siege,
    /// Off to help a town of their own with the enemy at its gates.
    Relief,
    /// Beaten: back home to recover.
    Retreat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EngineKind {
    Ram,
    Catapult,
    Cannon,
}

pub struct EngineInfo {
    pub name: &'static str,
    /// For running text: "el ariete".
    the: &'static str,
    wood: i32,
    ore: i32,
    /// Work it takes to build.
    pub work: u16,
    /// Ticks between blows.
    period: u16,
    /// Tiles it reaches, and how far from the hall it is set up.
    range: f32,
    stand: f32,
    /// What each blow does to walls, and to towers and soldiers.
    breach: u8,
    damage: i32,
}

/// In the same order as [`EngineKind`].
pub const ENGINES: [EngineInfo; 3] = [
    EngineInfo { name: "Ariete", the: "el ariete", wood: 12, ore: 0, work: 60, period: 30, range: 0.0, stand: 8.0, breach: 2, damage: 0 },
    EngineInfo { name: "Catapulta", the: "la catapulta", wood: 20, ore: 0, work: 110, period: 70, range: 9.5, stand: 7.0, breach: 4, damage: 16 },
    EngineInfo { name: "Cañón", the: "el cañón", wood: 10, ore: 8, work: 90, period: 50, range: 11.0, stand: 8.0, breach: 6, damage: 22 },
];

impl EngineKind {
    #[inline]
    pub fn info(self) -> &'static EngineInfo {
        &ENGINES[self as usize]
    }
}

/// A siege engine, set up before an enemy town.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Engine {
    pub kind: EngineKind,
    pub x: i32,
    pub y: i32,
    pub work: u16,
    /// Ticks until it is ready to strike again.
    pub load: u16,
    /// What it has done to the wall before it.
    pub breach: u8,
    /// Where its last blow went.
    pub aim: (i32, i32),
}

impl Engine {
    pub fn done(&self) -> bool {
        self.work >= self.kind.info().work
    }

    /// Whether it has just struck.
    pub fn recoils(&self) -> bool {
        self.done() && self.load + 2 * BEAT as u16 > self.kind.info().period
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Army {
    pub realm: u32,
    pub stage: Stage,
    /// Day the stage began.
    pub since: u64,
    /// Town it marches on, or the one of its own it goes to help.
    pub goal: Option<u32>,
    /// Where it gathers.
    pub camp: (i32, i32),
    pub general: Option<UnitId>,
    /// Who carries the standard.
    pub bearer: Option<UnitId>,
    /// Soldiers who answer to it, those near the general, and how many set
    /// out on this campaign.
    pub men: u16,
    pub close: u16,
    pub set_out: u16,
    /// Ticks spent waiting for those behind.
    halted: u16,
    /// The general fell: hearts sink until this tick. And the other way
    /// round, stirred by the gods.
    shaken: u64,
    pub roused: u64,
    pub engine: Option<Engine>,
    /// No more engines before this day.
    refit: u64,
}

/// What a general has won and lost.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Record {
    pub who: UnitId,
    pub won: u16,
    pub lost: u16,
}

/// A standard taken from its realm.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trophy {
    pub of: u32,
    pub by: u32,
    /// Name and colour of the realm that lost it.
    pub name: String,
    pub color: u8,
    pub day: u64,
}

/// A fight between two sides, going on or over.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Battle {
    /// "Valdor", "las colinas de Valdor", and how many there had been there.
    pub place: String,
    pub nth: u8,
    pub x: f32,
    pub y: f32,
    /// Realms on either side; the first leads.
    pub sides: [Vec<u32>; 2],
    /// Names and colours of those that lead.
    pub names: [String; 2],
    pub colors: [u8; 2],
    /// Ticks it began and the last blow fell.
    pub since: u64,
    pub last: u64,
    /// Most soldiers each side had there, those there now and the fallen.
    pub force: [u16; 2],
    pub here: [u16; 2],
    pub fallen: [u16; 2],
    leaders: [Option<UnitId>; 2],
    pub generals: [Option<String>; 2],
    /// Big enough to have a name.
    pub named: bool,
    pub winner: Option<u8>,
}

impl Battle {
    /// "Batalla de Valdor", "Tercera batalla de las colinas de Valdor".
    pub fn title(&self) -> String {
        const NTH: [&str; 6] = ["Batalla", "Segunda batalla", "Tercera batalla", "Cuarta batalla", "Quinta batalla", "Sexta batalla"];
        format!("{} {}", NTH.get(self.nth as usize).copied().unwrap_or("Nueva batalla"), of(&self.place))
    }

    fn side(&self, realm: u32) -> Option<usize> {
        self.sides.iter().position(|s| s.contains(&realm))
    }

    pub fn year(&self) -> u64 {
        self.since / TICKS_PER_DAY / DAYS_PER_YEAR
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Warfare {
    pub armies: Vec<Army>,
    pub records: Vec<Record>,
    /// Fights going on, and the battles of the past, the latest last.
    pub fights: Vec<Battle>,
    pub battles: Vec<Battle>,
    pub trophies: Vec<Trophy>,
    /// Battles fought in all, and walls brought down by engines.
    pub fought: u32,
    pub breaches: u32,
}

impl Warfare {
    pub fn army(&self, realm: u32) -> Option<&Army> {
        self.armies.iter().find(|a| a.realm == realm)
    }

    pub fn record(&self, who: UnitId) -> Option<&Record> {
        self.records.iter().find(|r| r.who == who)
    }

    fn record_mut(&mut self, who: UnitId) -> &mut Record {
        let k = self.records.iter().position(|r| r.who == who).unwrap_or_else(|| {
            self.records.push(Record { who, won: 0, lost: 0 });
            self.records.len() - 1
        });
        &mut self.records[k]
    }

    /// The army someone leads.
    pub fn led_by(&self, who: UnitId) -> Option<&Army> {
        self.armies.iter().find(|a| a.general == Some(who))
    }
}

// ---------------------------------------------------------------- what others ask

/// What a soldier is to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    /// Be with the rest around this spot.
    Gather(i32, i32),
    /// Off to the enemy town.
    March(u32),
    /// Stay and guard their own town.
    Guard,
}

/// Whether this rank-and-file warrior goes on campaign or guards the town.
fn marches(u: &Unit) -> bool {
    u.job == Job::Warrior && !u.is_king() && u.id.idx % HOME_GUARD != 0
}

pub fn leads(w: &World, u: &Unit) -> bool {
    w.warfare.armies.iter().any(|a| a.general == Some(u.id) && u.kingdom == Some(a.realm)) && w.laws.get(Law::Armies)
}

/// Orders for a warrior, or none if their realm has no army where they are:
/// those landed on foreign shores fend for themselves.
pub fn orders(w: &World, u: &Unit) -> Option<Order> {
    let kid = u.kingdom?;
    if !w.laws.get(Law::Armies) || w.wars_of(kid) == 0 {
        return None;
    }
    let (_, hx, hy) = seat(w, kid)?;
    if ai::land_of(&w.grid, u)? != w.grid.region[w.grid.idx(hx, hy)] {
        return None;
    }
    let Some(a) = w.warfare.army(kid).filter(|a| marches(u) || a.general == Some(u.id)) else { return Some(Order::Guard) };
    let own = |c: u32| w.city(c).is_some_and(|c| c.kingdom == kid);
    Some(match a.stage {
        Stage::Muster | Stage::Retreat => Order::Gather(a.camp.0, a.camp.1),
        Stage::Siege if outside(w, a).is_some() => {
            let (x, y) = a.engine.map_or_else(|| outside(w, a).unwrap_or(a.camp), |e| (e.x, e.y));
            Order::Gather(x, y)
        }
        Stage::March | Stage::Siege => a.goal.filter(|&c| !own(c)).map_or(Order::Gather(a.camp.0, a.camp.1), Order::March),
        Stage::Relief => a.goal.and_then(|c| w.city(c)).map_or(Order::Guard, |c| Order::Gather(c.cx, c.cy + 2)),
    })
}

/// Where an army waits for its engine to breach the walls of the town it has
/// under siege. None if it storms in: there are no walls left, or nothing to
/// bring them down with.
fn outside(w: &World, a: &Army) -> Option<(i32, i32)> {
    if a.stage != Stage::Siege || a.engine.is_none() && w.day() > a.since + WITHOUT {
        return None;
    }
    let c = a.goal.and_then(|c| w.city(c)).filter(|c| c.walls > 0)?;
    let (dx, dy) = ((a.camp.0 - c.cx) as f32, (a.camp.1 - c.cy) as f32);
    let len = dx.hypot(dy).max(1.0);
    nearest_walkable(&w.grid, c.cx + (dx / len * CAMP) as i32, c.cy + (dy / len * CAMP) as i32, 3)
}

/// Whether a soldier on their way to a town is to stop short of its walls.
pub fn holds(w: &World, u: &Unit, city: u32) -> bool {
    let Some(a) = u.kingdom.and_then(|k| w.warfare.army(k)).filter(|a| a.goal == Some(city) && outside(w, a).is_some()) else { return false };
    let mine = marches(u) || a.general == Some(u.id);
    mine && w.city(city).is_some_and(|c| u.dist2(c.cx as f32 + 0.5, c.cy as f32 + 0.5) <= OUTSIDE)
}

/// Whether some army has a town under siege.
pub fn beleaguered(w: &World, city: u32) -> bool {
    w.warfare.armies.iter().any(|a| a.stage == Stage::Siege && a.goal == Some(city))
}

/// On the march nobody gets ahead of the general, who waits in turn for
/// those lagging behind.
pub fn keeps_rank(w: &World, u: &Unit, cx: f32, cy: f32) -> bool {
    let Some(a) = u.kingdom.and_then(|k| w.warfare.army(k)).filter(|a| a.stage == Stage::March) else { return true };
    if a.general == Some(u.id) {
        return a.close * 5 >= a.men.min(a.set_out) * 3 || a.halted >= PATIENCE;
    }
    let Some(g) = a.general.and_then(|g| w.units.get(g)) else { return true };
    u.dist2(cx, cy).sqrt() + 2.5 >= g.dist2(cx, cy).sqrt()
}

/// Beaten soldiers run from the enemy instead of standing up to them.
pub fn routed(w: &World, u: &Unit) -> bool {
    u.job == Job::Warrior
        && u.kingdom.and_then(|k| w.warfare.army(k)).is_some_and(|a| a.stage == Stage::Retreat && w.day() < a.since + 12 && u.dist2(a.camp.0 as f32, a.camp.1 as f32) > 100.0)
}

/// Where a besieger is needed by the engine: everyone while it is being
/// built or there is a wall left to breach, and then a few to work it.
pub fn chore(w: &World, u: &Unit, city: u32) -> Option<(i32, i32)> {
    let a = w.warfare.army(u.kingdom?).filter(|a| a.goal == Some(city))?;
    let e = a.engine.as_ref()?;
    let walled = w.city(city).is_some_and(|c| c.walls > 0);
    (!e.done() || walled || u.id.idx % 3 == 1).then_some((e.x, e.y))
}

/// How much harder a soldier hits with their general and standard at hand.
pub fn spur(w: &World, u: &Unit) -> f32 {
    let Some(a) = u.kingdom.and_then(|k| w.warfare.army(k)) else { return 1.0 };
    let near = |id: Option<UnitId>, r: f32| id.is_some_and(|id| id == u.id || w.units.get(id).is_some_and(|o| o.dist2(u.x, u.y) <= r * r));
    let mut f = 1.0;
    if w.tick < a.shaken {
        f -= 0.15;
    }
    if w.tick < a.roused {
        f += 0.25;
    }
    if near(a.general, VOICE) {
        let won = a.general.and_then(|g| w.warfare.record(g)).map_or(0, |r| r.won.min(5));
        let charm = a.general.and_then(|g| w.units.get(g)).is_some_and(|g| g.has(Trait::Charismatic));
        f += 0.08 + 0.03 * won as f32 + if charm { 0.05 } else { 0.0 };
    }
    if near(a.bearer, 6.0) {
        f += 0.05;
    }
    f
}

/// Whether the army of a realm has a town under siege: it takes more than
/// unarmed townsfolk to keep it out.
pub fn besieges(w: &World, realm: u32, city: u32) -> bool {
    w.warfare.army(realm).is_some_and(|a| a.stage == Stage::Siege && a.goal == Some(city))
}

/// Generals fight among their own, who take many of the blows for them.
pub fn shielded(w: &World, u: &Unit) -> bool {
    if !leads(w, u) {
        return false;
    }
    let mut n = 0;
    w.spatial.for_each_near(u.x, u.y, 3.0, |idx| {
        if let Some(o) = w.units.get_idx(idx) {
            n += (o.id != u.id && o.job == Job::Warrior && o.kingdom == u.kingdom && o.dist2(u.x, u.y) <= 9.0) as u32;
        }
    });
    n >= 2
}

/// What two realms make of each other over a lost standard.
pub fn regard(w: &World, a: u32, b: u32) -> f32 {
    let held = |t: &&Trophy| (t.of == a && t.by == b || t.of == b && t.by == a) && w.day() < t.day + DISGRACE * DAYS_PER_YEAR;
    -0.15 * w.warfare.trophies.iter().filter(held).count().min(2) as f32
}

/// Battles won minus battles lost by `a` against `b` since a given day.
pub fn tide(w: &World, a: u32, b: u32, since: u64) -> i32 {
    let mut n = 0;
    for x in w.warfare.battles.iter().filter(|x| x.since / TICKS_PER_DAY >= since) {
        if let (Some(sa), Some(sb), Some(winner)) = (x.side(a), x.side(b), x.winner) {
            if sa != sb {
                n += if winner as usize == sa { 1 } else { -1 };
            }
        }
    }
    n
}

/// Someone who has led an army in battle, alive or not.
pub struct General {
    pub name: String,
    pub realm: String,
    pub color: u8,
    pub who: Option<UnitId>,
    pub won: u32,
    pub lost: u32,
}

/// Those who led in the battles remembered, the most victorious first.
pub fn generals(w: &World) -> Vec<General> {
    let mut all: Vec<(Option<UnitId>, General)> = Vec::new();
    for b in &w.warfare.battles {
        for s in 0..2 {
            let (Some(name), Some(winner)) = (&b.generals[s], b.winner) else { continue };
            let k = all.iter().position(|g| g.0 == b.leaders[s]).unwrap_or_else(|| {
                let who = b.leaders[s].filter(|&g| w.units.get(g).is_some());
                all.push((b.leaders[s], General { name: name.clone(), realm: b.names[s].clone(), color: b.colors[s], who, won: 0, lost: 0 }));
                all.len() - 1
            });
            if winner as usize == s {
                all[k].1.won += 1;
            } else {
                all[k].1.lost += 1;
            }
        }
    }
    let mut all: Vec<General> = all.into_iter().map(|g| g.1).collect();
    all.sort_by_key(|g| (std::cmp::Reverse(g.won), g.lost, g.who.is_none()));
    all
}

/// Standards a realm has taken from others.
pub fn trophies_of(w: &World, realm: u32) -> impl Iterator<Item = &Trophy> {
    w.warfare.trophies.iter().filter(move |t| t.by == realm)
}

fn seat(w: &World, kid: u32) -> Option<(u32, i32, i32)> {
    w.kingdom(kid)?.capital.and_then(|c| w.city(c)).map(|c| (c.id, c.cx, c.cy))
}

fn realm_name(w: &World, kid: u32) -> String {
    w.kingdom(kid).map(|k| k.name.clone()).unwrap_or_default()
}

// ---------------------------------------------------------------- armies

/// Every day each realm at war sees to its army.
pub fn update_day(w: &mut World) {
    if !w.laws.get(Law::Armies) {
        w.warfare.armies.clear();
        return;
    }
    let World { units, warfare, kingdoms, .. } = w;
    warfare.records.retain(|r| units.get(r.who).is_some());
    warfare.trophies.retain(|t| kingdoms.get(t.by as usize).is_some_and(|k| k.is_some()));
    let at_war: Vec<u32> = w.living_kingdoms().map(|k| k.id).filter(|&k| w.wars_of(k) > 0).collect();
    w.warfare.armies.retain(|a| at_war.contains(&a.realm));
    if at_war.is_empty() {
        return;
    }
    let mut ranks: Vec<Vec<UnitId>> = vec![Vec::new(); w.kingdoms.len()];
    for u in w.units.iter() {
        let Some(k) = u.kingdom.filter(|k| at_war.contains(k)) else { continue };
        if !u.is_adult() || u.aboard() || matches!(u.task, Task::Embark { .. }) || !(marches(u) || u.is_king()) {
            continue;
        }
        let Some((_, hx, hy)) = seat(w, k) else { continue };
        if ai::land_of(&w.grid, u) == Some(w.grid.region[w.grid.idx(hx, hy)]) {
            ranks[k as usize].push(u.id);
        }
    }
    for kid in at_war {
        let ranks = std::mem::take(&mut ranks[kid as usize]);
        command(w, kid, ranks);
    }
}

/// `ranks`: the soldiers of the realm on its own land, and its ruler.
fn command(w: &mut World, kid: u32, mut ranks: Vec<UnitId>) {
    let Some((_, hx, hy)) = seat(w, kid) else { return };
    let king = w.kingdom(kid).and_then(|k| k.king);
    let slot = w.warfare.armies.iter().position(|a| a.realm == kid);
    let leader = slot.and_then(|k| w.warfare.armies[k].general);
    ranks.retain(|&id| Some(id) != king || Some(id) == leader);
    let today = w.day();
    if ranks.len() < if slot.is_some() { 2 } else { MUSTER } {
        // too few left to call an army
        if let Some(k) = slot {
            w.warfare.armies.remove(k);
        }
        return;
    }
    let mut a = match slot {
        Some(k) => w.warfare.armies.remove(k),
        None => Army {
            realm: kid,
            stage: Stage::Muster,
            since: today,
            goal: None,
            camp: camp_by(w, hx, hy),
            general: None,
            bearer: None,
            men: 0,
            close: 0,
            set_out: 0,
            halted: 0,
            shaken: 0,
            roused: 0,
            engine: None,
            refit: 0,
        },
    };
    if !a.general.is_some_and(|g| ranks.contains(&g)) {
        let fresh = a.general.is_none() && a.set_out == 0;
        a.general = appoint(w, &ranks, king.filter(|_| fresh));
        if let Some(g) = a.general.filter(|_| !fresh && ranks.len() >= 8) {
            let (name, (x, y)) = w.units.get(g).map(|u| (u.name.clone(), u.tile())).unwrap_or_default();
            w.log(LogKind::War, format!("{name} toma el mando del ejército {}", of_realm(&realm_name(w, kid))), x, y);
        }
    }
    if !a.bearer.is_some_and(|b| ranks.contains(&b) && Some(b) != a.general) {
        let disgraced = w.warfare.trophies.iter().any(|t| t.of == kid && today < t.day + NEW_STANDARD);
        a.bearer = if disgraced { None } else { ranks.iter().copied().find(|&id| Some(id) != a.general) };
    }
    a.men = ranks.len() as u16;
    let days = today.saturating_sub(a.since);
    let begin = |a: &mut Army, stage: Stage| {
        (a.stage, a.since, a.halted) = (stage, today, 0);
        if stage != Stage::Siege {
            a.engine = None;
        }
    };
    let (gx, gy) = a.general.and_then(|g| w.units.get(g)).map_or((hx as f32, hy as f32), |g| (g.x, g.y));
    // first of all, the towns of their own
    let resting = a.stage == Stage::Retreat && days < REST / 2;
    if a.stage != Stage::Relief && !resting {
        if let Some(town) = beset(w, kid, gx, gy) {
            a.goal = Some(town);
            begin(&mut a, Stage::Relief);
        }
    }
    let there = |w: &World, a: &Army, x: f32, y: f32, r: f32| {
        ranks.iter().filter(|&&id| w.units.get(id).is_some_and(|u| u.dist2(x, y) <= r * r) || Some(id) == a.general).count() as u16
    };
    match a.stage {
        Stage::Muster => {
            a.close = there(w, &a, a.camp.0 as f32, a.camp.1 as f32, 7.0);
            let wait = if a.set_out > 0 { GARRISON } else { GATHERING };
            let ready = a.close * 4 >= a.men * 3 && days >= 4 || days >= wait;
            if ready && a.close as usize >= MUSTER.min(a.men as usize) {
                let goal = objective(w, kid);
                if goal.is_some_and(|c| days < LONG_MUSTER && garrison(w, c) > a.close as usize) {
                    // better to wait for more to come
                } else if let Some(goal) = goal {
                    a.goal = Some(goal);
                    a.set_out = a.close;
                    begin(&mut a, Stage::March);
                    set_off(w, &a);
                } else if days >= GATHERING {
                    // nobody within reach: stand ready
                    a.since = today;
                }
            }
        }
        Stage::March | Stage::Siege => {
            let goal = a.goal.and_then(|c| w.city(c)).map(|c| (c.id, c.kingdom, c.cx, c.cy));
            match goal {
                Some((_, owner, cx, cy)) if w.at_war(kid, owner) => {
                    let walled = w.city(a.goal.unwrap()).is_some_and(|c| c.walls > 0);
                    let reach = if walled { OUTSIDE } else { ARRIVED };
                    let near = a.general.and_then(|g| w.units.get(g)).is_some_and(|g| g.dist2(cx as f32 + 0.5, cy as f32 + 0.5) <= reach);
                    let spent = a.men * 5 < a.set_out * 2;
                    let long = if a.stage == Stage::March { LONG_MARCH } else { LONG_SIEGE };
                    // no sense in throwing lives away against a greater force
                    let outdone = near && w.tick >= a.roused && garrison(w, a.goal.unwrap()) * 2 > a.men as usize * 3;
                    if spent || outdone || days > long {
                        let name = w.city(a.goal.unwrap()).map(|c| c.name.clone()).unwrap_or_default();
                        if a.stage == Stage::Siege {
                            let text = format!("{} levanta el asedio de {name}", capitalise(&the_realm(&realm_name(w, kid))));
                            w.log(LogKind::War, text, cx, cy);
                        }
                        fall_back(w, &mut a, (cx, cy));
                    } else if a.stage == Stage::March && near {
                        begin(&mut a, Stage::Siege);
                    } else if a.stage == Stage::Siege {
                        raise_engine(w, &mut a);
                    }
                }
                Some((_, owner, cx, cy)) if owner == kid => {
                    // the town is theirs: rest there before going on
                    a.camp = camp_by(w, cx, cy);
                    begin(&mut a, Stage::Muster);
                }
                _ => match objective(w, kid) {
                    Some(next) => {
                        a.goal = Some(next);
                        begin(&mut a, Stage::March);
                    }
                    None => {
                        a.camp = camp_by(w, hx, hy);
                        begin(&mut a, Stage::Muster);
                    }
                },
            }
        }
        Stage::Relief => {
            let town = a.goal.and_then(|c| w.city(c)).filter(|c| c.kingdom == kid).map(|c| (c.id, c.cx, c.cy));
            match town {
                Some((c, cx, cy)) if enemies_at(w, kid, c) > 0 && days < 90 => a.close = there(w, &a, cx as f32, cy as f32, 9.0),
                Some((_, cx, cy)) => {
                    a.camp = camp_by(w, cx, cy);
                    begin(&mut a, Stage::Muster);
                }
                None => {
                    a.camp = camp_by(w, hx, hy);
                    begin(&mut a, Stage::Muster);
                }
            }
        }
        Stage::Retreat => {
            a.close = there(w, &a, a.camp.0 as f32, a.camp.1 as f32, 7.0);
            let healed = days >= REST / 2 && a.men > a.set_out;
            if days >= REST || healed {
                let lost = civ::realm_at(w, w.grid.idx(a.camp.0, a.camp.1)) != Some(kid);
                if lost {
                    a.camp = camp_by(w, hx, hy);
                }
                a.set_out = 0;
                begin(&mut a, Stage::Muster);
            }
        }
    }
    w.warfare.armies.push(a);
    w.warfare.armies.sort_by_key(|a| a.realm);
}

/// A place to gather by a town's hall.
fn camp_by(w: &World, cx: i32, cy: i32) -> (i32, i32) {
    nearest_walkable(&w.grid, cx, cy + 4, 3).unwrap_or((cx, cy))
}

/// Whoever has won most, or at least looks the part. A ruler of the fiery
/// kind takes command in person when the army is first called.
fn appoint(w: &mut World, ranks: &[UnitId], king: Option<UnitId>) -> Option<UnitId> {
    if let Some(k) = king.and_then(|k| w.units.get(k)) {
        let fiery = k.has(Trait::Warlike) || k.has(Trait::Brave) || k.has(Trait::Veteran) || k.has(Trait::Ambitious);
        let fit = k.is_adult() && k.age_years() < 55 && k.hp * 4 >= k.max_hp * 3 && !k.aboard() && k.illness == 0 && !k.has(Trait::Coward);
        let (id, kid) = (k.id, k.kingdom);
        let home = kid.and_then(|k| seat(w, k)).is_some_and(|(_, x, y)| ai::land_of(&w.grid, w.units.get(id).unwrap()) == Some(w.grid.region[w.grid.idx(x, y)]));
        if fiery && fit && home && w.rng.chance(0.5) {
            return Some(id);
        }
    }
    let worth = |u: &Unit| {
        let won = w.warfare.record(u.id).map_or(0, |r| r.won as i32 - r.lost as i32);
        let gifts = [(Trait::Charismatic, 5), (Trait::Veteran, 4), (Trait::Brave, 3), (Trait::Ambitious, 2), (Trait::Coward, -10), (Trait::Lazy, -2)];
        let of = gifts.iter().filter(|g| u.has(g.0)).map(|g| g.1).sum::<i32>();
        won * 6 + u.kills.min(12) as i32 + of + (u.age_years().min(45) / 8) as i32
    };
    ranks.iter().filter_map(|&id| w.units.get(id)).filter(|u| !u.is_king()).max_by_key(|u| (worth(u), std::cmp::Reverse(u.id.idx))).map(|u| u.id)
}

/// Enemy soldiers at a town's gates.
fn enemies_at(w: &World, kid: u32, city: u32) -> usize {
    let Some((cx, cy)) = w.city(city).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5)) else { return 0 };
    let mut n = 0;
    w.spatial.for_each_near(cx, cy, 10.0, |idx| {
        if let Some(u) = w.units.get_idx(idx) {
            n += (u.job == Job::Warrior && !u.aboard() && u.dist2(cx, cy) <= 100.0 && u.kingdom.is_some_and(|k| w.at_war(k, kid))) as usize;
        }
    });
    n
}

/// Soldiers about a town to defend it.
fn garrison(w: &World, city: u32) -> usize {
    let Some((cx, cy, owner)) = w.city(city).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5, c.kingdom)) else { return 0 };
    let mut n = 0;
    w.spatial.for_each_near(cx, cy, 10.0, |idx| {
        if let Some(u) = w.units.get_idx(idx) {
            n += (u.job == Job::Warrior && !u.aboard() && u.kingdom == Some(owner) && u.is_adult() && u.dist2(cx, cy) <= 100.0) as usize;
        }
    });
    n
}

/// The nearest town of the realm with enough enemies at its gates to call
/// for the army.
fn beset(w: &World, kid: u32, gx: f32, gy: f32) -> Option<u32> {
    let (_, hx, hy) = seat(w, kid)?;
    let g = &w.grid;
    let land = g.region[g.idx(hx, hy)];
    let d = |c: &civ::City| ((c.cx as f32 - gx).powi(2) + (c.cy as f32 - gy).powi(2)) as i32;
    w.living_cities()
        .filter(|c| c.kingdom == kid && g.region[g.idx(c.cx, c.cy)] == land && d(c) < 60 * 60)
        .filter(|c| enemies_at(w, kid, c.id) >= 2)
        .min_by_key(|c| (d(c), c.id))
        .map(|c| c.id)
}

/// The enemy town the realm is after, if it can be reached on foot.
fn objective(w: &mut World, kid: u32) -> Option<u32> {
    let good = |w: &World| {
        let (_, hx, hy) = seat(w, kid)?;
        let c = w.kingdom(kid)?.target.and_then(|t| w.city(t))?;
        let g = &w.grid;
        (w.at_war(kid, c.kingdom) && g.region[g.idx(hx, hy)] == g.region[g.idx(c.cx, c.cy)]).then_some(c.id)
    };
    good(w).or_else(|| {
        civ::choose_target(w, kid);
        good(w)
    })
}

fn set_off(w: &mut World, a: &Army) {
    let Some((goal, x, y)) = a.goal.and_then(|c| w.city(c)).map(|c| (c.name.clone(), a.camp.0, a.camp.1)) else { return };
    let who = a.general.and_then(|g| w.units.get(g)).map(|u| (u.name.clone(), u.is_king())).unwrap_or_default();
    let lead = if who.1 { format!("{}, en persona,", who.0) } else { who.0 };
    let text = format!("{lead} sale hacia {goal} al frente del ejército {}: {} en armas", of_realm(&realm_name(w, a.realm)), a.set_out);
    w.log(LogKind::War, text, x, y);
}

/// A town to fall back on, away from a given place: the nearest of their own.
fn refuge(w: &World, kid: u32, x: i32, y: i32) -> Option<(i32, i32)> {
    let g = &w.grid;
    let land = g.region[g.idx(x.clamp(0, g.w - 1), y.clamp(0, g.h - 1))];
    let d = |c: &civ::City| (c.cx - x).pow(2) + (c.cy - y).pow(2);
    w.living_cities()
        .filter(|c| c.kingdom == kid && d(c) > 14 * 14 && (land == 0 || g.region[g.idx(c.cx, c.cy)] == land))
        .min_by_key(|c| (d(c), c.id))
        .map(|c| (c.cx, c.cy))
}

/// Back home from a given place. False if there is nowhere to go.
fn fall_back(w: &mut World, a: &mut Army, from: (i32, i32)) -> bool {
    let Some((cx, cy)) = refuge(w, a.realm, from.0, from.1) else { return false };
    a.camp = camp_by(w, cx, cy);
    (a.stage, a.since, a.halted, a.engine, a.goal) = (Stage::Retreat, w.day(), 0, None, None);
    let soldiers: Vec<UnitId> = w
        .units
        .iter()
        .filter(|u| u.kingdom == Some(a.realm) && (marches(u) || a.general == Some(u.id)) && u.dist2(from.0 as f32, from.1 as f32) < 30.0 * 30.0)
        .filter(|u| !u.aboard())
        .map(|u| u.id)
        .collect();
    for id in soldiers {
        let u = w.units.get_mut(id).unwrap();
        (u.task, u.think) = (Task::Idle, 0);
        u.path.clear();
    }
    true
}

// ---------------------------------------------------------------- the field

/// Every few ticks: columns on the move, fights and engines.
pub fn update(w: &mut World) {
    if w.tick % BEAT != 0 || w.wars.is_empty() && w.warfare.fights.is_empty() {
        return;
    }
    for k in 0..w.warfare.armies.len() {
        if w.warfare.armies[k].stage == Stage::March {
            close_up(w, k);
        }
        work_engine(w, k);
    }
    for k in (0..w.warfare.fights.len()).rev() {
        let f = w.warfare.fights.remove(k);
        if let Some(f) = watch(w, f) {
            w.warfare.fights.insert(k, f);
        }
    }
}

/// Counts those near the general, who waits if too many lag behind.
fn close_up(w: &mut World, k: usize) {
    let a = &w.warfare.armies[k];
    let (realm, general) = (a.realm, a.general);
    let Some((x, y)) = general.and_then(|g| w.units.get(g)).map(|g| (g.x, g.y)) else { return };
    let mut n = 0;
    w.spatial.for_each_near(x, y, VOICE, |idx| {
        if let Some(u) = w.units.get_idx(idx) {
            n += (u.kingdom == Some(realm) && (marches(u) || general == Some(u.id)) && u.is_adult() && u.dist2(x, y) <= VOICE * VOICE) as u16;
        }
    });
    let a = &mut w.warfare.armies[k];
    a.close = n;
    if n * 5 < a.men.min(a.set_out) * 3 {
        a.halted = a.halted.saturating_add(BEAT as u16);
    }
}

/// Someone strikes another: part of a fight if their realms are at war.
pub fn blow(w: &mut World, by: Option<u32>, at: Option<u32>, x: f32, y: f32) {
    let (Some(a), Some(b)) = (by, at) else { return };
    if a == b || !w.laws.get(Law::Armies) || !w.at_war(a, b) {
        return;
    }
    let now = w.tick;
    let near = |f: &Battle| (f.x - x).powi(2) + (f.y - y).powi(2) <= FIELD * FIELD;
    for f in w.warfare.fights.iter_mut().filter(|f| near(f)) {
        // whoever joins does so against those they strike
        match (f.side(a), f.side(b)) {
            (Some(sa), Some(sb)) if sa != sb => {}
            (Some(s), None) => f.sides[1 - s].push(b),
            (None, Some(s)) => f.sides[1 - s].push(a),
            _ => continue,
        }
        f.last = now;
        return;
    }
    let names = [realm_name(w, a), realm_name(w, b)];
    let color = |k: u32| w.kingdom(k).map_or(0, |k| k.color);
    let colors = [color(a), color(b)];
    w.warfare.fights.push(Battle {
        place: String::new(),
        nth: 0,
        x,
        y,
        sides: [vec![a], vec![b]],
        names,
        colors,
        since: now,
        last: now,
        force: [0; 2],
        here: [0; 2],
        fallen: [0; 2],
        leaders: [None; 2],
        generals: [None, None],
        named: false,
        winner: None,
    });
}

/// How a fight is going. Gives it back unless it is over.
fn watch(w: &mut World, mut f: Battle) -> Option<Battle> {
    let (mut here, mut sum, mut n) = ([0u16; 2], (0.0f32, 0.0f32), 0.0f32);
    let reach = FIELD - 1.0;
    w.spatial.for_each_near(f.x, f.y, reach, |idx| {
        let Some(u) = w.units.get_idx(idx).filter(|u| species::is_sapient(u.species) && u.is_adult() && !u.aboard() && u.hp > 0) else { return };
        let Some(s) = u.kingdom.and_then(|k| f.side(k)).filter(|_| u.dist2(f.x, f.y) <= reach * reach) else { return };
        let fights = matches!(u.task, Task::Attack { .. });
        if fights || u.job == Job::Warrior || u.is_king() {
            here[s] += 1;
            let weight = if fights { 3.0 } else { 1.0 };
            sum = (sum.0 + u.x * weight, sum.1 + u.y * weight);
            n += weight;
        }
    });
    f.here = here;
    if n > 0.0 {
        // the thick of it drifts
        f.x += (sum.0 / n - f.x) * 0.2;
        f.y += (sum.1 / n - f.y) * 0.2;
    }
    for s in 0..2 {
        f.force[s] = f.force[s].max(here[s] + f.fallen[s]);
        for &realm in &f.sides[s] {
            let Some(g) = w.warfare.army(realm).and_then(|a| a.general).and_then(|g| w.units.get(g)) else { continue };
            if f.leaders[s].is_none() && g.dist2(f.x, f.y) <= FIELD * FIELD {
                f.leaders[s] = Some(g.id);
                f.generals[s] = Some(g.name.clone());
            }
        }
    }
    let (x, y) = (f.x as i32, f.y as i32);
    if !f.named && f.fallen[0] + f.fallen[1] > 0 && f.force[0] + f.force[1] >= BATTLE && f.force[0].min(f.force[1]) >= BATTLE_SIDE && !aftermath(w, &f) {
        f.named = true;
        f.place = place_name(w, f.x, f.y);
        f.nth = w.warfare.battles.iter().filter(|b| b.place == f.place).count() as u8;
        if f.force[0] + f.force[1] >= GREAT {
            let text = format!("¡Batalla! {} y {} chocan en {}", capitalise(&the_realm(&f.names[0])), the_realm(&f.names[1]), f.place);
            w.log(LogKind::War, text, x, y);
        }
        w.push_event(Event::Clash { x: f.x, y: f.y });
    }
    let quiet = w.tick.saturating_sub(f.last);
    if f.named {
        for s in 0..2 {
            let broken = w.warfare.armies.iter().any(|a| f.sides[s].contains(&a.realm) && w.tick < a.shaken);
            let spent = here[s] as f32 <= f.force[s] as f32 * if broken { 0.6 } else { 0.4 };
            if spent && f.fallen[s] >= 2 && here[1 - s] > here[s] {
                // with nowhere to run to, they fight to the last
                if rout(w, &f, s) || here[s] == 0 {
                    finish(w, f, Some(1 - s as u8));
                    return None;
                }
            }
        }
    }
    if quiet > LULL || quiet > LULL / 3 && here[0].min(here[1]) == 0 {
        if f.named {
            let winner = match (here[0], here[1]) {
                (a, 0) if a > 0 => Some(0),
                (0, b) if b > 0 => Some(1),
                _ => {
                    let toll = |s: usize| f.fallen[s] as f32 / f.force[s].max(1) as f32;
                    if toll(0) + 0.2 < toll(1) {
                        Some(0)
                    } else if toll(1) + 0.2 < toll(0) {
                        Some(1)
                    } else {
                        None
                    }
                }
            };
            finish(w, f, winner);
        }
        return None;
    }
    Some(f)
}

/// Whether a fight is but the tail of a battle just fought there.
fn aftermath(w: &World, f: &Battle) -> bool {
    let recent = |b: &&Battle| f.since < b.last + THROES * TICKS_PER_DAY && (b.x - f.x).powi(2) + (b.y - f.y).powi(2) < 400.0;
    w.warfare.battles.iter().rev().take(12).filter(recent).any(|b| b.side(f.sides[0][0]).is_some_and(|s| b.sides[1 - s].contains(&f.sides[1][0])))
}

/// The armies of a side give way, if they have somewhere to go.
fn rout(w: &mut World, f: &Battle, s: usize) -> bool {
    let mut ran = false;
    for k in 0..w.warfare.armies.len() {
        let a = &w.warfare.armies[k];
        let present = a.general.and_then(|g| w.units.get(g)).is_some_and(|g| g.dist2(f.x, f.y) < 400.0) || f.leaders[s].is_some() && a.general == f.leaders[s] || a.general.is_none();
        if !f.sides[s].contains(&a.realm) || !present || a.stage == Stage::Retreat {
            continue;
        }
        let mut a = a.clone();
        ran |= fall_back(w, &mut a, (f.x as i32, f.y as i32));
        w.warfare.armies[k] = a;
    }
    ran
}

/// Into the annals.
fn finish(w: &mut World, mut f: Battle, winner: Option<u8>) {
    f.winner = winner;
    let (x, y) = (f.x as i32, f.y as i32);
    for s in 0..2 {
        let won = winner.map(|k| k as usize == s);
        if let (Some(g), Some(won)) = (f.leaders[s].filter(|&g| w.units.get(g).is_some()), won) {
            let r = w.warfare.record_mut(g);
            if won {
                r.won += 1;
            } else {
                r.lost += 1;
            }
        }
        let Some(won) = won else { continue };
        for id in heart::people(w, x, y, 12) {
            let took_part = w.units.get(id).is_some_and(|u| u.job == Job::Warrior && u.kingdom.is_some_and(|k| f.sides[s].contains(&k)));
            if took_part {
                heart::remember(w, id, if won { Cause::Triumph } else { Cause::Defeat });
            }
        }
    }
    let (a, b) = (&f.names[0], &f.names[1]);
    let text = match winner {
        Some(k) => {
            let (k, o) = (k as usize, 1 - k as usize);
            format!(
                "{}: {} vence {} ({} contra {}; caen {} y {})",
                f.title(),
                the_realm(&f.names[k]),
                to_realm(&f.names[o]),
                f.force[k],
                f.force[o],
                f.fallen[k],
                f.fallen[o]
            )
        }
        None => format!("{}: {} y {} se retiran sin vencedor (caen {} y {})", f.title(), the_realm(a), the_realm(b), f.fallen[0], f.fallen[1]),
    };
    w.log(LogKind::War, text, x, y);
    if let Some(k) = winner {
        recover(w, &f.sides[k as usize], &f.sides[1 - k as usize], (x, y));
    }
    w.warfare.fought += 1;
    w.warfare.battles.push(f);
    if w.warfare.battles.len() > ANNALS {
        w.warfare.battles.remove(0);
    }
}

/// Those who beat whoever holds their standard win it back.
fn recover(w: &mut World, winners: &[u32], losers: &[u32], at: (i32, i32)) {
    let mut back = Vec::new();
    w.warfare.trophies.retain(|t| {
        let won = winners.contains(&t.of) && losers.contains(&t.by);
        if won {
            back.push(t.name.clone());
        }
        !won
    });
    for name in back {
        w.log(LogKind::War, format!("{} recupera su estandarte", capitalise(&the_realm(&name))), at.0, at.1);
    }
}

/// A town has changed hands.
pub fn taken(w: &mut World, old: u32, new: u32, x: i32, y: i32) {
    recover(w, &[new], &[old], (x, y));
}

/// Someone of `realm` fell to its enemies at a given spot.
pub fn fallen(w: &mut World, realm: u32, x: f32, y: f32) {
    for f in w.warfare.fights.iter_mut() {
        if let Some(s) = f.side(realm).filter(|_| (f.x - x).powi(2) + (f.y - y).powi(2) <= FIELD * FIELD * 1.5) {
            f.fallen[s] += 1;
            return;
        }
    }
}

/// `u` has died: perhaps the one who led, or who carried the standard.
pub fn lost(w: &mut World, u: &Unit) {
    let Some(k) = w.warfare.armies.iter().position(|a| a.general == Some(u.id) || a.bearer == Some(u.id)) else { return };
    let (x, y) = u.tile();
    let now = w.tick;
    let realm = w.warfare.armies[k].realm;
    let name = realm_name(w, realm);
    // a soldier's death, or one of those that come to everybody
    let foe = u.attacker.and_then(|a| w.units.get(a)).and_then(|a| a.kingdom).filter(|&f| w.at_war(f, realm));
    let fell = u.hp <= 0 && now.saturating_sub(u.last_hit) < 60;
    if w.warfare.armies[k].general == Some(u.id) {
        w.warfare.armies[k].general = None;
        if fell {
            w.warfare.armies[k].shaken = now + 200;
            let at = w.warfare.fights.iter().find(|f| f.named && f.side(realm).is_some() && (f.x - u.x).powi(2) + (f.y - u.y).powi(2) <= 200.0);
            let place = at.map_or(String::new(), |f| format!(" en la batalla {}", of(&f.place)));
            w.log(LogKind::Death, format!("Cae {}, al mando del ejército {}{place}", u.name, of_realm(&name)), x, y);
        }
    } else {
        w.warfare.armies[k].bearer = None;
        if let Some(foe) = foe.filter(|_| fell) {
            let color = w.kingdom(realm).map_or(0, |k| k.color);
            // only the last one lost is mourned
            w.warfare.trophies.retain(|t| t.of != realm);
            w.warfare.trophies.push(Trophy { of: realm, by: foe, name: name.clone(), color, day: w.day() });
            let text = format!("{} arrebata su estandarte {}", capitalise(&the_realm(&realm_name(w, foe))), to_realm(&name));
            w.log(LogKind::War, text, x, y);
        }
    }
}

/// What people will call a battlefield: the town nearby or, farther out, the
/// lie of the land.
fn place_name(w: &World, x: f32, y: f32) -> String {
    let d = |c: &civ::City| ((c.cx as f32 - x).powi(2) + (c.cy as f32 - y).powi(2)) as i32;
    let Some((dist, name)) = w.living_cities().min_by_key(|c| (d(c), c.id)).map(|c| (d(c), c.name.clone())) else { return "las tierras sin nombre".into() };
    if dist <= 11 * 11 {
        return name;
    }
    let g = &w.grid;
    let (tx, ty) = (x as i32, y as i32);
    let count = |f: &dyn Fn(usize) -> bool| g.count_around(tx.clamp(0, g.w - 1), ty.clamp(0, g.h - 1), 3, f);
    let what = if count(&|i| g.flora[i] == Flora::Tree) >= 14 {
        "el bosque"
    } else if count(&|i| matches!(g.terrain_i(i), Terrain::Mountain | Terrain::Peak)) >= 12 {
        "las montañas"
    } else if count(&|i| g.terrain_i(i) == Terrain::Hills) >= 16 {
        "las colinas"
    } else if count(&|i| g.is_water_i(i)) >= 8 {
        "la ribera"
    } else if count(&|i| g.terrain_i(i) == Terrain::Sand) >= 16 {
        "los arenales"
    } else {
        "los campos"
    };
    format!("{what} de {name}")
}

// ---------------------------------------------------------------- engines

/// An army before walls or towers sets about building something to bring
/// them down, the best its realm knows how to make.
fn raise_engine(w: &mut World, a: &mut Army) {
    let today = w.day();
    if a.engine.is_some() || today < a.refit || (a.men as usize) < MUSTER || today < a.since + 2 {
        return;
    }
    let Some(c) = a.goal.and_then(|c| w.city(c)) else { return };
    let towers = || c.buildings.iter().any(|&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::Tower && b.done()));
    if c.walls == 0 && !towers() {
        return;
    }
    let (walls, hx, hy) = (c.walls, c.cx, c.cy);
    let knows = |l: Lore| !w.laws.get(Law::Knowledge) || lore::knows(w, a.realm, l);
    let kinds = [(EngineKind::Cannon, knows(Lore::Gunpowder)), (EngineKind::Catapult, knows(Lore::Wheel) && knows(Lore::Masonry)), (EngineKind::Ram, walls > 0)];
    // the nearest town of theirs that can spare the wood
    let mut plan = None;
    for (kind, _) in kinds.into_iter().filter(|k| k.1) {
        let i = kind.info();
        let d = |c: &civ::City| (c.cx - hx).pow(2) + (c.cy - hy).pow(2);
        let from = w.living_cities().filter(|c| c.kingdom == a.realm && c.wood >= i.wood + 8 && c.ore >= i.ore).min_by_key(|c| (d(c), c.id)).map(|c| c.id);
        if let Some(from) = from {
            plan = Some((kind, from));
            break;
        }
    }
    let Some((kind, from)) = plan else { return };
    let Some((gx, gy)) = a.general.and_then(|g| w.units.get(g)).map(|g| (g.x, g.y)) else { return };
    let (cx, cy) = (hx as f32 + 0.5, hy as f32 + 0.5);
    let toward = (gy - cy).atan2(gx - cx);
    let g = &w.grid;
    let clear = |x: i32, y: i32| g.walkable(x, y) && g.building[g.idx(x, y)] == 0 && g.region[g.idx(x, y)] == g.region[g.idx(hx, hy)] && !g.surface[g.idx(x, y)].is_bridge();
    let spot = (0..16).find_map(|k| {
        let turn = (k + 1) / 2 * if k % 2 == 0 { 1 } else { -1 };
        let a = toward + turn as f32 * 0.4;
        let (x, y) = ((cx + a.cos() * kind.info().stand).floor() as i32, (cy + a.sin() * kind.info().stand).floor() as i32);
        (g.in_bounds(x, y) && clear(x, y)).then_some((x, y))
    });
    let Some((x, y)) = spot else {
        a.refit = today + 20;
        return;
    };
    let c = w.city_mut(from).unwrap();
    c.wood -= kind.info().wood;
    c.ore -= kind.info().ore;
    a.engine = Some(Engine { kind, x, y, work: 0, load: 0, breach: 0, aim: (hx, hy) });
}

fn work_engine(w: &mut World, k: usize) {
    let a = &w.warfare.armies[k];
    let (realm, Some(mut e), Some(town)) = (a.realm, a.engine, a.goal) else { return };
    let i = e.kind.info();
    let (ex, ey) = (e.x as f32 + 0.5, e.y as f32 + 0.5);
    let (mut crew, mut foes) = (0u16, 0u16);
    w.spatial.for_each_near(ex, ey, 4.0, |idx| {
        let Some(u) = w.units.get_idx(idx).filter(|u| u.is_adult() && !u.aboard()) else { return };
        let d = u.dist2(ex, ey);
        if u.kingdom == Some(realm) && d <= 16.0 {
            crew += 1;
        } else if d <= 3.3 && u.kingdom.is_some_and(|k| w.at_war(k, realm)) && (u.job == Job::Warrior || matches!(u.task, Task::Attack { .. })) {
            foes += 1;
        }
    });
    let tile = w.grid.idx(e.x, e.y);
    if foes > 0 && crew == 0 || w.grid.fire[tile] > 0 {
        ecology::ignite(&mut w.grid, &mut w.fires, tile);
        let text = format!("Arde {} con que {} asediaba {}", i.the, the_realm(&realm_name(w, realm)), w.city(town).map_or("la ciudad", |c| &c.name));
        w.log(LogKind::War, text, e.x, e.y);
        w.push_event(Event::BuildingLost { x: ex, y: ey });
        let refit = w.day() + 60;
        let a = &mut w.warfare.armies[k];
        (a.engine, a.refit) = (None, refit);
        return;
    }
    if !e.done() {
        e.work = (e.work + crew.min(6)).min(i.work);
        if e.done() {
            w.push_event(Event::BuildingDone { x: ex, y: ey });
        }
    } else if e.load > 0 {
        e.load = e.load.saturating_sub(BEAT as u16);
    } else if crew > 0 && !push(w, town, &mut e) {
        strike(w, realm, town, &mut e);
    }
    w.warfare.armies[k].engine = Some(e);
}

/// A ram has to be taken to the foot of the wall, a tile at a time. False
/// once it is there, or cannot get any nearer.
fn push(w: &World, town: u32, e: &mut Engine) -> bool {
    let Some(c) = w.city(town).filter(|c| e.kind == EngineKind::Ram && c.walls > 0) else { return false };
    let d = |x: i32, y: i32| ((x - c.cx) as f32).hypot((y - c.cy) as f32);
    let here = d(e.x, e.y);
    if here <= 4.3 {
        return false;
    }
    let g = &w.grid;
    let free = |&(x, y): &(i32, i32)| g.in_bounds(x, y) && g.walkable(x, y) && g.building[g.idx(x, y)] == 0;
    let around = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).map(|(dx, dy)| (e.x + dx, e.y + dy));
    let Some((x, y)) = around.filter(free).filter(|p| d(p.0, p.1) < here - 0.2).min_by(|a, b| d(a.0, a.1).total_cmp(&d(b.0, b.1))) else { return false };
    (e.x, e.y, e.load) = (x, y, 2 * BEAT as u16);
    true
}

/// One blow: at a tower in reach, at the walls or at the enemy's ranks.
fn strike(w: &mut World, realm: u32, town: u32, e: &mut Engine) {
    let i = e.kind.info();
    let Some(c) = w.city(town) else { return };
    let (walls, cx, cy, owner, name) = (c.walls, c.cx, c.cy, c.kingdom, c.name.clone());
    let (ex, ey) = (e.x as f32 + 0.5, e.y as f32 + 0.5);
    let fire = e.kind == EngineKind::Cannon;
    let d2 = |x: f32, y: f32| (x - ex).powi(2) + (y - ey).powi(2);
    if i.range > 0.0 {
        let towers = c.buildings.iter().filter_map(|&b| w.building(b)).filter(|b| b.kind == BuildingKind::Tower && b.done());
        let near = towers.map(|b| (b.id, b.x as f32 + 0.5, b.y as f32 + 0.5)).filter(|b| d2(b.1, b.2) <= i.range * i.range);
        if let Some((id, x, y)) = near.min_by(|a, b| d2(a.1, a.2).total_cmp(&d2(b.1, b.2))) {
            w.push_event(Event::Boulder { x0: ex, y0: ey, x1: x, y1: y, fire });
            civ::damage_building(w, id, i.damage);
            (e.load, e.aim) = (i.period, (x as i32, y as i32));
            return;
        }
    }
    if walls > 0 {
        // the stretch of wall in front of it, three tiles from the hall
        let (dx, dy) = (ex - cx as f32 - 0.5, ey - cy as f32 - 0.5);
        let len = dx.hypot(dy).max(0.1);
        let (x, y) = (cx as f32 + 0.5 + dx / len * 3.0, cy as f32 + 0.5 + dy / len * 3.0);
        if i.range > 0.0 {
            w.push_event(Event::Boulder { x0: ex, y0: ey, x1: x, y1: y, fire });
        } else {
            w.push_event(Event::Batter { x, y });
        }
        e.breach += i.breach;
        (e.load, e.aim) = (i.period, (x as i32, y as i32));
        if e.breach >= WALL {
            e.breach = 0;
            w.city_mut(town).unwrap().walls -= 1;
            w.warfare.breaches += 1;
            w.push_event(Event::BuildingLost { x, y });
            let what = if walls == 2 { "la muralla" } else { "la empalizada" };
            let text = format!("{} {} abre brecha en {what} de {name}", capitalise(i.the), of_realm(&realm_name(w, realm)));
            w.log(LogKind::War, text, cx, cy);
        }
        return;
    }
    if i.range > 0.0 {
        let mut best: Option<(f32, UnitId, f32, f32)> = None;
        w.spatial.for_each_near(ex, ey, i.range, |idx| {
            let Some(u) = w.units.get_idx(idx).filter(|u| u.kingdom == Some(owner) && u.is_adult() && !u.aboard()) else { return };
            let d = d2(u.x, u.y);
            if d > 9.0 && d <= i.range * i.range && best.is_none_or(|b| d < b.0) && (u.job == Job::Warrior || matches!(u.task, Task::Attack { .. })) {
                best = Some((d, u.id, u.x, u.y));
            }
        });
        if let Some((_, id, x, y)) = best {
            w.push_event(Event::Boulder { x0: ex, y0: ey, x1: x, y1: y, fire });
            let now = w.tick;
            let dmg = w.units.get(id).map_or(0, |t| defense::mitigate(w, t, i.damage / 2));
            let t = w.units.get_mut(id).unwrap();
            t.hp -= dmg;
            (t.last_hit, t.think) = (now, 0);
            t.dead = t.hp <= 0;
            (e.load, e.aim) = (i.period, (x as i32, y as i32));
        }
    }
}

// ---------------------------------------------------------------- gods

/// Puts the nearest warrior in the brush at the head of their realm's army.
/// False if there is none whose realm is at war.
pub fn promote(w: &mut World, cx: i32, cy: i32, r: i32) -> bool {
    let (x, y) = (cx as f32 + 0.5, cy as f32 + 0.5);
    let pick = heart::people(w, cx, cy, r.max(1))
        .into_iter()
        .filter_map(|id| w.units.get(id))
        .filter(|u| u.is_adult() && u.kingdom.is_some_and(|k| w.warfare.army(k).is_some_and(|a| a.general != Some(u.id))))
        .min_by(|a, b| a.dist2(x, y).total_cmp(&b.dist2(x, y)))
        .map(|u| (u.id, u.kingdom.unwrap(), u.name.clone(), u.x, u.y));
    let Some((id, realm, name, ux, uy)) = pick else { return false };
    // those on home guard would not march: make sure they do
    let u = w.units.get_mut(id).unwrap();
    if !u.is_king() {
        u.job = Job::Warrior;
    }
    (u.task, u.think) = (Task::Idle, 0);
    if let Some(a) = w.warfare.armies.iter_mut().find(|a| a.realm == realm) {
        a.general = Some(id);
        if a.bearer == Some(id) {
            a.bearer = None;
        }
    }
    w.push_event(Event::Magic { x: ux, y: uy, color: 0xffd860 });
    w.log(LogKind::War, format!("Los dioses ponen a {name} al mando del ejército {}", of_realm(&realm_name(w, realm))), cx, cy);
    true
}

/// Stirs the soldiers in the brush: their wounds close, and for a month
/// their armies hit harder and forget about retreating.
pub fn rouse(w: &mut World, cx: i32, cy: i32, r: i32) {
    let now = w.tick;
    for id in heart::people(w, cx, cy, r) {
        let Some(u) = w.units.get_mut(id).filter(|u| u.job == Job::Warrior || u.is_king()) else { continue };
        u.hp = u.max_hp;
        let (x, y, realm) = (u.x, u.y, u.kingdom);
        w.push_event(Event::Magic { x, y, color: 0xffa040 });
        crate::body::give(w, id, crate::body::State::Inspired, 30 * TICKS_PER_DAY);
        heart::remember(w, id, Cause::Roused);
        if let Some(a) = w.warfare.armies.iter_mut().find(|a| Some(a.realm) == realm) {
            (a.roused, a.shaken) = (now + 30 * TICKS_PER_DAY, 0);
            if a.stage == Stage::Retreat {
                (a.stage, a.since, a.set_out) = (Stage::Muster, now / TICKS_PER_DAY, 0);
            }
        }
    }
}

/// What an army is doing: "asedia Valdor".
pub fn status(w: &World, a: &Army) -> String {
    let goal = a.goal.and_then(|c| w.city(c)).map_or("el enemigo", |c| &c.name);
    let camp = w.city_at(a.camp.0, a.camp.1).and_then(|c| w.city(c)).map_or("su campamento", |c| &c.name);
    match a.stage {
        Stage::Muster => format!("se reúne en {camp}"),
        Stage::March => format!("marcha hacia {goal}"),
        Stage::Siege => format!("asedia {goal}"),
        Stage::Relief => format!("acude en ayuda de {goal}"),
        Stage::Retreat => format!("se repliega a {camp}"),
    }
}

/// Where an army has pitched its tents: about its camp, or out of bowshot
/// of the town it has under siege. None on the march.
pub fn tents(w: &World, a: &Army) -> Vec<(i32, i32)> {
    let (cx, cy) = match (a.stage, a.goal.and_then(|c| w.city(c))) {
        (Stage::Muster | Stage::Retreat, _) => a.camp,
        (Stage::Siege, Some(c)) => {
            let (dx, dy) = ((a.camp.0 - c.cx) as f32, (a.camp.1 - c.cy) as f32);
            let len = dx.hypot(dy).max(1.0);
            (c.cx + (dx / len * CAMP) as i32, c.cy + (dy / len * CAMP) as i32)
        }
        _ => return Vec::new(),
    };
    let g = &w.grid;
    let free = |&(x, y): &(i32, i32)| g.walkable(x, y) && g.building[g.idx(x, y)] == 0 && !g.surface[g.idx(x, y)].is_road();
    let spots = [(-2, 1), (2, 1), (0, 2), (-3, -1), (3, -1), (0, -2), (-1, 3), (2, 3)].map(|(x, y)| (cx + x, cy + y));
    spots.into_iter().filter(free).take((a.men as usize).div_ceil(4).clamp(1, 4)).collect()
}

/// Every engine in the field, and whose it is.
pub fn engines(w: &World) -> impl Iterator<Item = (&Army, &Engine)> {
    w.warfare.armies.iter().filter_map(|a| a.engine.as_ref().map(|e| (a, e)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::HUMAN;
    use crate::terrain::H_LAND;

    /// Two realms at war on a plain, with so many warriors each (fit to
    /// march, none of them on home guard).
    fn foes(at: [i32; 2], men: [usize; 2]) -> (World, [u32; 2], [u32; 2]) {
        let mut w = World::empty(128, 64, 4);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let (mut ks, mut cs) = ([0; 2], [0; 2]);
        for n in 0..2 {
            let id = w.spawn_unit(HUMAN, at[n], 32, 25.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            founder.set_traits(0);
            cs[n] = civ::found_city(&mut w, &mut founder, at[n], 32, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            ks[n] = w.city(cs[n]).unwrap().kingdom;
            w.city_mut(cs[n]).unwrap().food = 400;
        }
        for k in w.cultures.iter_mut() {
            k.customs = 0;
        }
        for n in 0..2 {
            soldiers(&mut w, cs[n], men[n], at[n], 38);
        }
        civ::census(&mut w);
        civ::declare_war(&mut w, ks[0], ks[1]);
        w.spatial.rebuild(&w.units);
        (w, ks, cs)
    }

    fn soldiers(w: &mut World, city: u32, n: usize, x: i32, y: i32) -> Vec<UnitId> {
        let kid = w.city(city).unwrap().kingdom;
        let mut out = Vec::new();
        while out.len() < n {
            let id = w.spawn_unit(HUMAN, x + out.len() as i32 % 5 - 2, y, 25.0).unwrap();
            let u = w.units.get_mut(id).unwrap();
            if id.idx % HOME_GUARD == 0 {
                u.dead = true;
                continue;
            }
            u.set_traits(0);
            (u.city, u.kingdom, u.job) = (Some(city), Some(kid), Job::Warrior);
            out.push(id);
        }
        out
    }

    /// Runs on, with the soldiers kept as such whatever their towns think.
    fn days(w: &mut World, n: u64) {
        for _ in 0..n * TICKS_PER_DAY {
            for c in w.cities.iter_mut().flatten() {
                c.next_think = u64::MAX;
            }
            w.step();
        }
    }

    fn run_until(w: &mut World, most: u64, done: impl Fn(&World) -> bool) -> bool {
        for _ in 0..most {
            days(w, 1);
            if done(w) {
                return true;
            }
        }
        false
    }

    #[test]
    fn armies_gather_round_a_general_and_march_together() {
        let (mut w, [a, _], [_, cb]) = foes([22, 104], [9, 0]);
        update_day(&mut w);
        let army = w.warfare.army(a).expect("an army is called");
        assert_eq!((army.stage, army.men), (Stage::Muster, 9));
        let (g, b) = (army.general.unwrap(), army.bearer.unwrap());
        assert_ne!(g, b);
        assert!(run_until(&mut w, 60, |w| w.warfare.army(a).is_some_and(|x| x.stage == Stage::March)), "it sets off");
        assert_eq!(w.warfare.army(a).unwrap().goal, Some(cb));
        days(&mut w, 18);
        let g = w.units.get(w.warfare.army(a).unwrap().general.unwrap()).unwrap();
        let (gx, gy) = (g.x, g.y);
        assert!(gx > 35.0, "well on their way: {gx}");
        let close = w.units.iter().filter(|u| u.kingdom == Some(a) && marches(u) && u.dist2(gx, gy) < 100.0).count();
        assert!(close >= 7, "they keep together: {close}");
        assert!(w.units.iter().filter(|u| u.kingdom == Some(a) && marches(u)).all(|u| u.x < gx + 5.0), "nobody runs ahead");
        assert!(w.chronicle.iter().any(|e| e.text.contains("al frente del ejército")));
    }

    #[test]
    fn too_few_stay_home_and_without_the_law_there_are_no_armies() {
        let (mut w, [a, b], _) = foes([22, 104], [2, 6]);
        update_day(&mut w);
        assert!(w.warfare.army(a).is_none() && w.warfare.army(b).is_some());
        let one = w.units.iter().find(|u| u.kingdom == Some(a) && marches(u)).unwrap().clone();
        assert_eq!(orders(&w, &one), Some(Order::Guard));
        w.laws.set(Law::Armies, false);
        update_day(&mut w);
        assert!(w.warfare.armies.is_empty());
        assert_eq!(orders(&w, &one), None);
    }

    #[test]
    fn battles_are_named_and_won() {
        let (mut w, ks, cs) = foes([22, 104], [0, 0]);
        // both meet halfway, one side far stronger
        soldiers(&mut w, cs[0], 10, 60, 32);
        soldiers(&mut w, cs[1], 5, 66, 32);
        assert!(run_until(&mut w, 60, |w| !w.warfare.battles.is_empty()), "a battle is fought");
        let f = &w.warfare.battles[0];
        assert_eq!(f.winner.map(|k| f.sides[k as usize][0]), Some(ks[0]), "{f:?}");
        assert!(f.fallen[0] + f.fallen[1] >= 2 && f.force[0] + f.force[1] >= BATTLE, "{f:?}");
        assert!(f.title().starts_with("Batalla de los campos de "), "{}", f.title());
        assert_eq!(tide(&w, ks[0], ks[1], 0), 1);
        assert_eq!(tide(&w, ks[1], ks[0], 0), -1);
        let g = f.leaders[f.winner.unwrap() as usize].unwrap();
        assert!(w.units.get(g).is_none() || w.warfare.record(g).is_some_and(|r| r.won == 1));
        assert!(w.chronicle.iter().any(|e| e.text.contains("vence a")));
    }

    #[test]
    fn a_beaten_army_falls_back_to_another_town() {
        let (mut w, [a, _], _) = foes([22, 104], [9, 0]);
        update_day(&mut w);
        let mut army = w.warfare.army(a).unwrap().clone();
        assert!(!fall_back(&mut w, &mut army, (24, 32)), "their only town is right there");
        for u in w.units.iter_mut().filter(|u| u.kingdom == Some(a) && marches(u)) {
            (u.x, u.y) = (60.0, 32.0);
        }
        w.spatial.rebuild(&w.units);
        assert!(fall_back(&mut w, &mut army, (60, 32)));
        assert_eq!(army.stage, Stage::Retreat);
        assert!((army.camp.0 - 22).abs() <= 3);
        w.warfare.armies = vec![army];
        let u = w.units.iter().find(|u| u.kingdom == Some(a) && marches(u)).unwrap();
        assert!(routed(&w, u), "they run");
        assert!(matches!(orders(&w, u), Some(Order::Gather(..))));
        assert!(run_until(&mut w, 40, |w| w.units.iter().filter(|u| u.kingdom == Some(a) && marches(u)).all(|u| u.x < 34.0)), "back home");
    }

    #[test]
    fn an_army_runs_to_help_its_own_town() {
        let (mut w, [a, _], [ca, cb]) = foes([22, 104], [9, 0]);
        days(&mut w, 1);
        soldiers(&mut w, cb, 4, 24, 28);
        w.spatial.rebuild(&w.units);
        update_day(&mut w);
        let army = w.warfare.army(a).unwrap();
        assert_eq!((army.stage, army.goal), (Stage::Relief, Some(ca)));
        assert!(run_until(&mut w, 60, |w| w.warfare.army(a).is_some_and(|x| x.stage != Stage::Relief)), "the danger passes");
    }

    #[test]
    fn a_general_and_a_standard_lend_strength() {
        let (mut w, [a, _], _) = foes([22, 104], [6, 0]);
        update_day(&mut w);
        let army = w.warfare.army(a).unwrap().clone();
        let u = w.units.iter().find(|u| u.kingdom == Some(a) && marches(u) && Some(u.id) != army.general && Some(u.id) != army.bearer).unwrap().clone();
        let with = spur(&w, &u);
        assert!(with > 1.1, "{with}");
        w.warfare.record_mut(army.general.unwrap()).won = 4;
        assert!(spur(&w, &u) > with + 0.1, "a famous name is worth more");
        let mut far = u.clone();
        far.x += 40.0;
        assert_eq!(spur(&w, &far), 1.0);
        w.warfare.armies[0].shaken = w.tick + 10;
        assert!(spur(&w, &far) < 1.0);
    }

    #[test]
    fn standards_are_lost_and_won_back() {
        let (mut w, [a, b], _) = foes([22, 104], [6, 6]);
        update_day(&mut w);
        let before = crate::politics::opinion(&w, a, b);
        let bearer = w.warfare.army(a).unwrap().bearer.unwrap();
        let foe = w.units.iter().find(|u| u.kingdom == Some(b) && marches(u)).unwrap().id;
        let now = w.tick;
        let u = w.units.get_mut(bearer).unwrap();
        (u.hp, u.dead, u.attacker, u.last_hit) = (0, true, Some(foe), now);
        w.remove_dead();
        assert_eq!(trophies_of(&w, b).map(|t| t.of).collect::<Vec<_>>(), [a]);
        assert!(crate::politics::opinion(&w, a, b) < before);
        update_day(&mut w);
        assert!(w.warfare.army(a).unwrap().bearer.is_none(), "no other for a while");
        taken(&mut w, b, a, 5, 5);
        assert!(w.warfare.trophies.is_empty());
        assert!(w.chronicle.iter().any(|e| e.text.contains("recupera su estandarte")));
        // a general's fall shakes the rest
        let g = w.warfare.army(a).unwrap().general.unwrap();
        let u = w.units.get_mut(g).unwrap();
        (u.hp, u.dead, u.attacker, u.last_hit) = (0, true, Some(foe), now);
        w.remove_dead();
        assert!(w.warfare.army(a).unwrap().shaken > w.tick);
        update_day(&mut w);
        assert!(w.warfare.army(a).unwrap().general.is_some_and(|n| n != g), "someone takes over");
    }

    #[test]
    fn engines_bring_walls_down_and_burn_if_left_alone() {
        for (known, kind) in [(0, EngineKind::Ram), (Lore::Wheel.bit() | Lore::Masonry.bit(), EngineKind::Catapult), (Lore::Gunpowder.bit(), EngineKind::Cannon)] {
            let (mut w, [a, b], [ca, cb]) = foes([22, 104], [0, 0]);
            soldiers(&mut w, ca, 7, 100, 36);
            w.kingdom_mut(a).unwrap().known = known;
            let c = w.city_mut(ca).unwrap();
            (c.wood, c.ore) = (200, 50);
            w.city_mut(cb).unwrap().walls = 2;
            // nobody home
            for u in w.units.iter_mut().filter(|u| u.kingdom == Some(b)) {
                (u.x, u.y) = (104.0, 4.0);
            }
            civ::choose_target(&mut w, a);
            update_day(&mut w);
            let today = w.day();
            let army = &mut w.warfare.armies[0];
            (army.stage, army.goal, army.set_out, army.since) = (Stage::Siege, Some(cb), 7, today);
            let built = run_until(&mut w, 40, |w| w.warfare.army(a).is_some_and(|x| x.engine.is_some_and(|e| e.done())));
            assert!(built, "{kind:?} is built: {:?}", w.warfare.army(a));
            assert_eq!(w.warfare.army(a).unwrap().engine.unwrap().kind, kind);
            assert!(w.city(ca).unwrap().wood < 200);
            // nobody storms the town until there is a way in
            let u = w.units.iter().find(|u| u.kingdom == Some(a) && marches(u)).unwrap();
            assert!(matches!(orders(&w, u), Some(Order::Gather(..))) && holds(&w, u, cb));
            assert!(u.dist2(104.5, 32.5) > 25.0);
            assert!(run_until(&mut w, 60, |w| w.city(cb).is_some_and(|c| c.walls < 2)), "the {kind:?} breaches the wall");
            assert_eq!(w.warfare.breaches, 1);
            // the enemy finds it unguarded
            let Some(e) = w.warfare.army(a).and_then(|x| x.engine) else { continue };
            for u in w.units.iter_mut().filter(|u| u.kingdom == Some(a)) {
                (u.x, u.y) = (22.0, 40.0);
            }
            soldiers(&mut w, cb, 1, e.x + 2, e.y);
            w.spatial.rebuild(&w.units);
            work_engine(&mut w, 0);
            assert!(w.warfare.armies[0].engine.is_none());
            assert!(w.chronicle.iter().any(|e| e.text.starts_with("Arde ")));
        }
    }

    #[test]
    fn the_gods_choose_generals_and_stir_hearts() {
        let (mut w, [a, _], _) = foes([22, 104], [6, 0]);
        assert!(!promote(&mut w, 60, 10, 3), "nobody there");
        update_day(&mut w);
        let old = w.warfare.army(a).unwrap().general;
        let (id, x, y) = w.units.iter().find(|u| u.kingdom == Some(a) && Some(u.id) != old && marches(u)).map(|u| (u.id, u.tile().0, u.tile().1)).unwrap();
        // the brush takes the nearest to its centre who does not lead yet
        assert!(promote(&mut w, x, y, 1));
        assert_ne!(w.warfare.army(a).unwrap().general, old);
        w.units.get_mut(id).unwrap().hp = 5;
        rouse(&mut w, x, y, 4);
        let u = w.units.get(id).unwrap();
        assert_eq!(u.hp, u.max_hp);
        assert!(w.warfare.army(a).unwrap().roused > w.tick);
    }
}
