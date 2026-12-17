//! The body: how tired each creature is, and the passing states it is in.
//!
//! Work, marching and fighting tire; rest restores a little and sleep a lot.
//! Worn out, a creature lies down to sleep: people by their town's hall,
//! soldiers on campaign where they are, beasts wherever they stand. Whoever
//! sleeps does not see danger coming, and wakes when it is hit. Someone who
//! cannot rest grows exhausted: slower, weaker, clumsier at work.
//!
//! States come and go, each with its effect while it lasts: a heavy blow
//! stuns, fire sets alight (water puts it out), venom poisons, a monster at
//! hand frightens, a friend struck down enrages, a rousing speech inspires,
//! winter in the open chills, a feast goes to the head.

use serde::{Deserialize, Serialize};

use crate::laws::Law;
use crate::season::{self, Season};
use crate::species::{self, Kind};
use crate::terrain::{Biome, Terrain};
use crate::traits::Trait;
use crate::unit::{Task, Unit, UnitId};
use crate::world::{TICKS_PER_DAY, World};

/// Tiredness at which a creature looks for somewhere to sleep, and at which
/// it is exhausted if it has not.
pub const SLEEPY: u8 = 70;
pub const SPENT: u8 = 88;
/// Tiredness a day of each kind of activity brings (rest takes it away).
const TOIL: u8 = 6;
const STROLL: u8 = 4;
const REST: u8 = 3;
/// Tiredness each tick asleep takes away.
const SLUMBER: u8 = 2;
/// Share of its health a blow must take for it to stun.
const STAGGER: f32 = 0.35;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum State {
    Asleep,
    Exhausted,
    Stunned,
    Burning,
    Soaked,
    Poisoned,
    Frightened,
    Enraged,
    Inspired,
    Chilled,
    Tipsy,
    /// Carrying an illness that will change it (see `infection`).
    Infected,
    /// Driven by the hand of a god (see `possess`).
    Possessed,
    /// Turned into a beast by the moon (see `blight`).
    Feral,
}

pub const STATE_COUNT: usize = 14;

pub struct StateInfo {
    pub s: State,
    pub name: &'static str,
    pub desc: &'static str,
    pub color: u32,
    pub good: bool,
    pub speed: f32,
    pub strength: f32,
    /// Damage it takes, relative to usual.
    pub frailty: f32,
    pub work: f32,
}

#[allow(clippy::too_many_arguments)]
const fn info(s: State, name: &'static str, desc: &'static str, color: u32, good: bool, speed: f32, strength: f32, frailty: f32, work: f32) -> StateInfo {
    StateInfo { s, name, desc, color, good, speed, strength, frailty, work }
}

/// In the same order as [`State`].
pub const STATES: [StateInfo; STATE_COUNT] = [
    info(State::Asleep, "Dormido", "No ve venir el peligro hasta que lo golpean.", 0x8aa0e0, false, 0.0, 0.5, 1.25, 0.0),
    info(State::Exhausted, "Agotado", "Más lento, más débil y torpe en el trabajo.", 0x9a9aa6, false, 0.8, 0.85, 1.1, 0.75),
    info(State::Stunned, "Aturdido", "No puede moverse ni defenderse.", 0xf0e060, false, 0.0, 0.0, 1.2, 0.0),
    info(State::Burning, "En llamas", "Pierde salud hasta que se apaga; el agua lo apaga.", 0xff7a20, false, 1.1, 0.8, 1.0, 0.5),
    info(State::Soaked, "Empapado", "No puede arder.", 0x5aa8f0, true, 0.95, 1.0, 1.0, 0.95),
    info(State::Poisoned, "Envenenado", "Pierde salud poco a poco.", 0x7ad040, false, 0.9, 0.85, 1.0, 0.8),
    info(State::Frightened, "Asustado", "Huye en vez de luchar.", 0xe0e0f0, false, 1.15, 0.7, 1.0, 0.8),
    info(State::Enraged, "Enfurecido", "Golpea más fuerte y no se retira.", 0xe03a3a, true, 1.05, 1.25, 1.1, 0.9),
    info(State::Inspired, "Inspirado", "Trabaja y lucha mejor.", 0xffd040, true, 1.05, 1.1, 0.95, 1.2),
    info(State::Chilled, "Helado", "El frío lo entorpece.", 0xc8ecff, false, 0.85, 0.9, 1.0, 0.85),
    info(State::Tipsy, "Achispado", "Ha bebido en la fiesta.", 0xf080c0, false, 0.85, 0.95, 1.05, 0.7),
    info(State::Infected, "Infectado", "Lleva dentro algo que lo cambiará.", 0x8a9a5a, false, 0.95, 0.95, 1.0, 0.85),
    info(State::Possessed, "Poseído", "Lo mueve la mano de un dios.", 0xd070ff, true, 1.15, 1.2, 0.9, 1.2),
    info(State::Feral, "Lobizón", "La luna llena lo ha vuelto bestia: ataca a quien encuentra.", 0xb02a2a, false, 1.25, 1.8, 0.7, 0.0),
];

impl State {
    pub const ALL: [State; STATE_COUNT] = [
        State::Asleep,
        State::Exhausted,
        State::Stunned,
        State::Burning,
        State::Soaked,
        State::Poisoned,
        State::Frightened,
        State::Enraged,
        State::Inspired,
        State::Chilled,
        State::Tipsy,
        State::Infected,
        State::Possessed,
        State::Feral,
    ];

    #[inline]
    pub fn info(self) -> &'static StateInfo {
        &STATES[self as usize]
    }

    /// States that come from other systems and so do not depend on the law
    /// of passing states.
    fn systemic(self) -> bool {
        matches!(self, State::Asleep | State::Exhausted | State::Infected | State::Possessed | State::Feral)
    }
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Body {
    /// Generation of the creature it belongs to: slots are used again.
    generation: u32,
    /// 0 rested to 100 worn out.
    pub fatigue: u8,
    /// Each state and the tick it lasts until.
    pub states: Vec<(State, u64)>,
    /// The blight it carries (see `blight`), and the day it caught it.
    pub blight: Option<(crate::blight::Blight, u64)>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Bodies {
    list: Vec<Body>,
    /// Times someone lay down to sleep, and was stunned.
    pub sleeps: u64,
    pub stuns: u64,
}

impl Bodies {
    #[inline]
    pub fn get(&self, id: UnitId) -> Option<&Body> {
        self.list.get(id.idx as usize).filter(|b| b.generation == id.generation)
    }

    /// The body of a living creature, blank (rested, with no states) if it
    /// had none yet.
    pub(crate) fn get_mut(&mut self, id: UnitId) -> &mut Body {
        let i = id.idx as usize;
        if self.list.len() <= i {
            self.list.resize_with(i + 1, Body::default);
        }
        let b = &mut self.list[i];
        if b.generation != id.generation {
            *b = Body { generation: id.generation, ..Default::default() };
        }
        b
    }
}

/// The hand of a god is not saved with the world: whoever was held when it
/// was saved wakes up free when it is loaded.
pub(crate) fn unhand_all(w: &mut World) {
    for b in w.bodies.list.iter_mut() {
        b.states.retain(|e| e.0 != State::Possessed);
    }
}

/// Whether a kind of creature gets tired and sleeps: people and beasts on
/// land, not monsters, the dead or the creatures of the sea.
pub fn tires(sp: species::SpeciesId) -> bool {
    matches!(species::def(sp).kind, Kind::Sapient | Kind::Grazer | Kind::Predator) && !species::swims(sp)
}

#[inline]
pub fn has(w: &World, id: UnitId, s: State) -> bool {
    w.bodies.get(id).is_some_and(|b| b.states.iter().any(|&(t, until)| t == s && until > w.tick))
}

/// Puts a creature in a state for `ticks` (longer, if it already was).
pub fn give(w: &mut World, id: UnitId, s: State, ticks: u64) {
    if !s.systemic() && !w.laws.get(Law::States) {
        return;
    }
    if s == State::Poisoned && w.units.get(id).is_some_and(|u| crate::nature::has(w, u.lineage, crate::nature::Nature::Hardy)) {
        return;
    }
    let until = w.tick + ticks;
    let b = w.bodies.get_mut(id);
    match b.states.iter_mut().find(|e| e.0 == s) {
        Some(e) => e.1 = e.1.max(until),
        None => b.states.push((s, until)),
    }
}

pub fn clear(w: &mut World, id: UnitId, s: State) {
    if w.bodies.get(id).is_some_and(|b| b.states.iter().any(|e| e.0 == s)) {
        w.bodies.get_mut(id).states.retain(|e| e.0 != s);
    }
}

/// The states a creature is in, in the order of [`State`].
pub fn active(w: &World, id: UnitId) -> Vec<State> {
    let Some(b) = w.bodies.get(id) else { return Vec::new() };
    let mut v: Vec<State> = b.states.iter().filter(|e| e.1 > w.tick).map(|e| e.0).collect();
    v.sort_by_key(|&s| s as u8);
    v
}

#[inline]
pub fn fatigue(w: &World, id: UnitId) -> u8 {
    w.bodies.get(id).map_or(0, |b| b.fatigue)
}

fn product(w: &World, id: UnitId, f: impl Fn(&StateInfo) -> f32) -> f32 {
    let Some(b) = w.bodies.get(id) else { return 1.0 };
    b.states.iter().filter(|e| e.1 > w.tick).fold(1.0, |m, e| m * f(e.0.info()))
}

/// How fast a creature moves, relative to usual.
pub fn speed(w: &World, id: UnitId) -> f32 {
    product(w, id, |i| i.speed)
}

/// How hard it hits.
pub fn strength(w: &World, id: UnitId) -> f32 {
    product(w, id, |i| i.strength)
}

/// How much of a blow it feels.
pub fn frailty(w: &World, id: UnitId) -> f32 {
    product(w, id, |i| i.frailty)
}

/// How well it works.
pub fn work(w: &World, id: UnitId) -> f32 {
    product(w, id, |i| i.work)
}

/// What exhaustion does to someone's mood.
pub fn weariness(w: &World, id: UnitId) -> f32 {
    if has(w, id, State::Exhausted) { 8.0 } else { 0.0 }
}

// ---------------------------------------------------------------- each tick

/// Runs every tick for every creature, after hunger and hazards. False when
/// the creature cannot act this tick: asleep or stunned.
pub fn live(w: &mut World, u: &mut Unit) -> bool {
    let Some(b) = w.bodies.get(u.id) else {
        // nothing to keep track of yet
        return true;
    };
    if b.states.is_empty() && b.fatigue == 0 {
        return true;
    }
    let now = w.tick;
    let id = u.id;
    let mut asleep = false;
    let mut stunned = false;
    let (mut burning, mut poisoned) = (false, false);
    for &(s, until) in &b.states {
        if until <= now {
            continue;
        }
        match s {
            State::Asleep => asleep = true,
            State::Stunned => stunned = true,
            State::Burning => burning = true,
            State::Poisoned => poisoned = true,
            _ => {}
        }
    }
    if (now + id.idx as u64).is_multiple_of(TICKS_PER_DAY) {
        w.bodies.get_mut(id).states.retain(|e| e.1 > now);
    }
    if burning {
        let (x, y) = u.tile();
        let wet = w.grid.in_bounds(x, y) && w.grid.terrain_i(w.grid.idx(x, y)).is_water();
        if wet || has(w, id, State::Soaked) {
            clear(w, id, State::Burning);
        } else if !u.has(Trait::Fireproof) {
            let every = if crate::nature::has(w, u.lineage, crate::nature::Nature::Hardy) { 12 } else { 6 };
            if (now + id.idx as u64).is_multiple_of(every) {
                u.hp -= 1;
            }
        }
    }
    if poisoned && (now + id.idx as u64).is_multiple_of(20) {
        u.hp -= 1;
    }
    if asleep {
        // sleep mends, and the drowsy are made for it
        let every = if crate::nature::has(w, u.lineage, crate::nature::Nature::Drowsy) { 8 } else { 16 };
        if u.hp < u.max_hp && (now + id.idx as u64).is_multiple_of(every) {
            u.hp += 1;
        }
        let b = w.bodies.get_mut(id);
        b.fatigue = b.fatigue.saturating_sub(SLUMBER);
        if b.fatigue == 0 {
            // rested: up and about
            b.states.retain(|e| e.0 != State::Asleep);
            if matches!(u.task, Task::Wait { .. }) {
                u.task = Task::Idle;
            }
            return !stunned;
        }
    }
    !(asleep || stunned)
}

/// Once a day for each creature: tiredness, and the chill of winter.
pub fn daily(w: &mut World, u: &Unit) {
    if !tires(u.species) {
        return;
    }
    if w.laws.get(Law::Needs) {
        let asleep = has(w, u.id, State::Asleep);
        let gain = match u.task {
            _ if asleep => 0,
            Task::Work { .. } | Task::Attack { .. } | Task::March { .. } | Task::Siege { .. } | Task::Rampage { .. } => TOIL,
            Task::Move { .. } | Task::Flee { .. } | Task::Deliver | Task::Settle { .. } | Task::Embark { .. } => STROLL,
            Task::Idle | Task::Wait { .. } | Task::Aboard { .. } => 0,
        };
        let pace = crate::nature::drowsiness(w, u.lineage);
        let gain = (gain as f32 * pace).round() as u8;
        let rest = if gain == 0 && !asleep { REST } else { 0 };
        let b = w.bodies.get_mut(u.id);
        b.fatigue = b.fatigue.saturating_add(gain).saturating_sub(rest).min(100);
        let spent = b.fatigue >= SPENT;
        if spent {
            give(w, u.id, State::Exhausted, TICKS_PER_DAY + 1);
        } else {
            clear(w, u.id, State::Exhausted);
        }
    } else if w.bodies.get(u.id).is_some_and(|b| b.fatigue > 0) {
        let b = w.bodies.get_mut(u.id);
        b.fatigue = 0;
        b.states.retain(|e| !matches!(e.0, State::Asleep | State::Exhausted));
    }
    // winter in the open, in the cold lands, chills whoever is not made for it
    if w.laws.get(Law::States) && season::of(w) == Some(Season::Winter) && !species::winters_well(u.species) && !crate::nature::furred(w, u.lineage) {
        let (x, y) = u.tile();
        if w.grid.in_bounds(x, y) {
            let i = w.grid.idx(x, y);
            let cold = w.grid.biome[i] == Biome::Cold || w.grid.terrain_i(i) == Terrain::Mountain;
            let sheltered = u.city.and_then(|c| w.city(c)).is_some_and(|c| u.dist2(c.cx as f32 + 0.5, c.cy as f32 + 0.5) < 64.0);
            if cold && !sheltered {
                give(w, u.id, State::Chilled, TICKS_PER_DAY + 1);
            }
        }
    }
}

/// Whether a creature that has nothing to do should lie down to sleep.
pub fn sleepy(w: &World, u: &Unit) -> bool {
    w.laws.get(Law::Needs) && tires(u.species) && fatigue(w, u.id) >= SLEEPY && (u.last_hit == 0 || w.tick.saturating_sub(u.last_hit) > 100)
}

/// Lies down to sleep where it stands, until rested.
pub fn sleep(w: &mut World, u: &mut Unit) {
    let ticks = (fatigue(w, u.id) / SLUMBER) as u64 + 2;
    u.path.clear();
    u.task = Task::Wait { until: w.tick + ticks };
    give(w, u.id, State::Asleep, ticks);
    w.bodies.sleeps += 1;
}

/// A blow landed on `id`: it wakes, and a hard one stuns it.
pub fn struck(w: &mut World, id: UnitId, dmg: i32, max_hp: i32) {
    if has(w, id, State::Asleep) {
        clear(w, id, State::Asleep);
    }
    if w.laws.get(Law::States) && dmg as f32 >= max_hp as f32 * STAGGER && !has(w, id, State::Stunned) {
        give(w, id, State::Stunned, 8);
        w.bodies.stuns += 1;
    }
}

/// Whoever wades or swims gets soaked through.
pub fn wet(w: &mut World, u: &Unit) {
    soak(w, u.id);
}

/// Soaks a creature through: no fire takes while it lasts.
pub fn soak(w: &mut World, id: UnitId) {
    if has(w, id, State::Burning) {
        clear(w, id, State::Burning);
    }
    if !has(w, id, State::Soaked) {
        give(w, id, State::Soaked, 60);
    }
}

/// Fire catches whoever stands in it, unless soaked or made for it.
pub fn scorch(w: &mut World, u: &Unit) {
    if !u.has(Trait::Fireproof) && !has(w, u.id, State::Soaked) {
        give(w, u.id, State::Burning, 40);
    }
}

/// A creature changed into another, or came back: its body starts afresh.
pub fn reset(w: &mut World, id: UnitId) {
    let b = w.bodies.get_mut(id);
    b.fatigue = 0;
    b.states.retain(|e| e.0 == State::Possessed);
}

/// Whether a creature is in its beast form.
#[inline]
pub fn feral(w: &World, id: UnitId) -> bool {
    has(w, id, State::Feral)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::HUMAN;
    use crate::terrain::H_LAND;

    fn plain() -> (World, UnitId) {
        let mut w = World::empty(60, 40, 5);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.laws.set(Law::Disasters, false);
        let id = w.spawn_unit(HUMAN, 30, 20, 25.0).unwrap();
        (w, id)
    }

    #[test]
    fn states_table_is_in_order() {
        assert!(State::ALL.iter().enumerate().all(|(i, s)| *s as usize == i && s.info().s == *s));
    }

    #[test]
    fn states_wear_off_and_weigh_on_the_body() {
        let (mut w, id) = plain();
        give(&mut w, id, State::Inspired, 10);
        assert!(has(&w, id, State::Inspired));
        assert!(work(&w, id) > 1.0 && strength(&w, id) > 1.0);
        w.tick += 11;
        assert!(!has(&w, id, State::Inspired));
        assert_eq!(work(&w, id), 1.0);
        // without the law only the states of other systems take
        w.laws.set(Law::States, false);
        give(&mut w, id, State::Enraged, 50);
        assert!(!has(&w, id, State::Enraged));
        give(&mut w, id, State::Asleep, 50);
        assert!(has(&w, id, State::Asleep));
    }

    #[test]
    fn work_tires_and_sleep_restores() {
        let (mut w, id) = plain();
        let mut u = w.units.get(id).unwrap().clone();
        u.task = Task::Work { work: crate::unit::Work::Chop, tx: 0, ty: 0, sx: 0, sy: 0, progress: 0, target: 0 };
        for _ in 0..30 {
            daily(&mut w, &u);
        }
        assert!(fatigue(&w, id) >= SPENT);
        assert!(has(&w, id, State::Exhausted));
        assert!(speed(&w, id) < 1.0);
        assert!(sleepy(&w, &u));
        sleep(&mut w, &mut u);
        assert!(has(&w, id, State::Asleep));
        let mut ticks = 0;
        while !live(&mut w, &mut u) {
            w.tick += 1;
            ticks += 1;
            assert!(ticks < 200, "never wakes");
        }
        assert_eq!(fatigue(&w, id), 0);
        assert!(!has(&w, id, State::Asleep));
    }

    #[test]
    fn a_hard_blow_stuns_and_wakes() {
        let (mut w, id) = plain();
        give(&mut w, id, State::Asleep, 100);
        struck(&mut w, id, 3, 30);
        assert!(!has(&w, id, State::Asleep), "woken");
        assert!(!has(&w, id, State::Stunned), "a scratch does not stun");
        struck(&mut w, id, 15, 30);
        assert!(has(&w, id, State::Stunned));
        let mut u = w.units.get(id).unwrap().clone();
        assert!(!live(&mut w, &mut u));
    }

    #[test]
    fn water_puts_out_the_flames() {
        let (mut w, id) = plain();
        let mut u = w.units.get(id).unwrap().clone();
        scorch(&mut w, &u);
        assert!(has(&w, id, State::Burning));
        let hp = u.hp;
        for _ in 0..30 {
            w.tick += 1;
            live(&mut w, &mut u);
        }
        assert!(u.hp < hp, "the flames hurt");
        wet(&mut w, &u);
        assert!(!has(&w, id, State::Burning) && has(&w, id, State::Soaked));
        scorch(&mut w, &u);
        assert!(!has(&w, id, State::Burning), "a soaked body does not catch fire");
    }
}
