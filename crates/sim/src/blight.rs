//! Blights that change those they take.
//!
//! The moon's curse turns whoever carries it into a beast on the days of
//! the full moon, the middle three of every month: a lobizón that falls on
//! whoever it meets, its own family first, and passes the curse on with its
//! bite. The rest of the month they are themselves. They say the seventh
//! son in a row is born with it.
//!
//! The living ember burns its victims from inside: after a few days in a
//! fever they flare up, and from their ashes rises a cinder that sets alight
//! whatever it treads on and passes the ember on with its blows. Water puts
//! the ember out, if it comes in time.

use serde::{Deserialize, Serialize};

use crate::body::{self, State};
use crate::events::{Event, LogKind};
use crate::laws::Law;
use crate::species::{self, Kind};
use crate::traits::Trait;
use crate::unit::{Unit, UnitId};
use crate::world::{DAYS_PER_MONTH, TICKS_PER_DAY, World};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Blight {
    Moon,
    Ember,
}

impl Blight {
    pub fn name(self) -> &'static str {
        match self {
            Blight::Moon => "Mal de luna",
            Blight::Ember => "Brasa viva",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Blight::Moon => "Cada luna llena se vuelve lobizón y ataca a quien encuentra; su mordida lo contagia.",
            Blight::Ember => "Lo consume por dentro: en unos días arderá y de sus cenizas se alzará un ascua. El agua puede apagarla.",
        }
    }
}

/// Days of each month when the moon is full.
const FULL_MOON: std::ops::RangeInclusive<u64> = 14..=16;
/// Chance that a lobizón's bite, or a cinder's blow, passes its blight on.
const BITE: f32 = 0.15;
/// Odds that a seventh child is born with the moon's curse.
const SEVENTH: f32 = 0.12;
const SCORCH: f32 = 0.25;
/// Days the ember smoulders before it flares up.
const SMOULDER: (i32, i32) = (4, 9);
/// Chance a day that water puts the ember out.
const DOUSE: f32 = 0.5;

#[derive(Default, Serialize, Deserialize)]
pub struct Blights {
    /// Where the burnt-out will rise as cinders, at the end of the day.
    pub(crate) ashes: Vec<(i32, i32)>,
    pub cursed: u32,
    pub burnt: u32,
    pub turned: u32,
    pub cured: u32,
}

pub fn full_moon(w: &World) -> bool {
    FULL_MOON.contains(&(w.day() % DAYS_PER_MONTH))
}

pub fn of(w: &World, id: UnitId) -> Option<Blight> {
    w.bodies.get(id).and_then(|b| b.blight).map(|b| b.0)
}

/// Can the blight take hold of this creature? People and beasts of the land.
fn takes(u: &Unit, b: Blight) -> bool {
    let kind = species::def(u.species).kind;
    match b {
        Blight::Moon => kind == Kind::Sapient,
        Blight::Ember => matches!(kind, Kind::Sapient | Kind::Grazer | Kind::Predator) && !species::swims(u.species) && !u.has(Trait::Fireproof),
    }
}

/// Infects a creature. False if it could not take it, or had a blight.
pub fn catch(w: &mut World, id: UnitId, b: Blight) -> bool {
    let Some(u) = w.units.get(id) else { return false };
    if !takes(u, b) || of(w, id).is_some() {
        return false;
    }
    let today = w.day();
    w.bodies.get_mut(id).blight = Some((b, today));
    body::give(w, id, State::Infected, u64::MAX / 2);
    match b {
        Blight::Moon => w.blights.cursed += 1,
        Blight::Ember => w.blights.burnt += 1,
    }
    true
}

/// Rids a creature of its blight.
pub fn cure(w: &mut World, id: UnitId) -> bool {
    if of(w, id).is_none() {
        return false;
    }
    let b = w.bodies.get_mut(id);
    b.blight = None;
    b.states.retain(|e| !matches!(e.0, State::Infected | State::Feral));
    w.blights.cured += 1;
    true
}

/// Once a day for each creature, at its own hour: the moon turns the cursed,
/// and the ember smoulders.
pub fn daily(w: &mut World, u: &mut Unit) {
    let Some((b, since)) = w.bodies.get(u.id).and_then(|b| b.blight) else { return };
    match b {
        Blight::Moon => {
            let beast = body::feral(w, u.id);
            if full_moon(w) && w.laws.get(Law::Blights) {
                if !beast {
                    // until the end of the full moon
                    let left = *FULL_MOON.end() + 1 - w.day() % DAYS_PER_MONTH;
                    body::give(w, u.id, State::Feral, left * TICKS_PER_DAY);
                    u.task = crate::unit::Task::Idle;
                    u.path.clear();
                    w.blights.turned += 1;
                    let (x, y) = (u.x, u.y);
                    w.push_event(Event::Magic { x, y, color: 0xb02a2a });
                }
            } else if beast {
                body::clear(w, u.id, State::Feral);
            }
        }
        Blight::Ember => {
            let soaked = body::has(w, u.id, State::Soaked) || {
                let (x, y) = u.tile();
                w.grid.in_bounds(x, y) && w.grid.terrain_i(w.grid.idx(x, y)).is_water()
            };
            if soaked && w.rng.chance(DOUSE) {
                cure(w, u.id);
                return;
            }
            let days = w.day().saturating_sub(since);
            // the same victim always smoulders the same span
            let span = SMOULDER.0 as u64 + (u.id.idx as u64 + since) % (SMOULDER.1 - SMOULDER.0 + 1) as u64;
            if days + 1 >= span {
                body::scorch(w, u);
            }
            if days >= span {
                u.hp = 0;
                u.dead = true;
                let (x, y) = u.tile();
                w.blights.ashes.push((x, y));
                if species::is_sapient(u.species) {
                    let text = format!("{} arde por dentro y se consume: de sus cenizas se alza un ascua", u.name);
                    w.log(LogKind::Disaster, text, x, y);
                }
            }
        }
    }
}

/// A blow landed: a lobizón's bite and a cinder's touch pass their blight on.
pub fn blow(w: &mut World, attacker: &Unit, target: UnitId) {
    if !w.laws.get(Law::Blights) {
        return;
    }
    if body::feral(w, attacker.id) {
        if w.rng.chance(BITE)
            && catch(w, target, Blight::Moon)
            && let Some(t) = w.units.get(target)
        {
            let (x, y) = t.tile();
            let text = format!("Un lobizón muerde a {}: la próxima luna llena será uno de ellos", t.name);
            w.log(LogKind::Disaster, text, x, y);
        }
    } else if attacker.species == species::CINDER
        && let Some(t) = w.units.get(target).cloned()
    {
        body::scorch(w, &t);
        if w.rng.chance(SCORCH) {
            catch(w, target, Blight::Ember);
        }
    }
}

/// Now and then a seventh child is born with the moon's curse.
pub fn birth(w: &mut World, child: UnitId, mother_children: u16) {
    if mother_children == 7
        && w.laws.get(Law::Blights)
        && w.rng.chance(SEVENTH)
        && catch(w, child, Blight::Moon)
        && let Some(u) = w.units.get(child)
    {
        let (x, y) = u.tile();
        let text = format!("{} nace séptimo hijo: dicen que las noches de luna llena será lobizón", u.name);
        w.log(LogKind::Disaster, text, x, y);
    }
}

/// At the end of each day: cinders rise from the ashes of the burnt out.
pub fn update_day(w: &mut World) {
    let ashes = std::mem::take(&mut w.blights.ashes);
    for (x, y) in ashes {
        if let Some(id) = w.spawn_unit(species::CINDER, x, y, 0.0) {
            if let Some(u) = w.units.get_mut(id) {
                u.add_trait(Trait::Fireproof);
            }
            w.push_event(Event::Explosion { x: x as f32 + 0.5, y: y as f32 + 0.5, radius: 1.0 });
        }
    }
}

/// An eruption breathes the living ember on those who stand too close.
pub fn eruption(w: &mut World, x: i32, y: i32, r: i32) {
    if !w.laws.get(Law::Blights) {
        return;
    }
    let near: Vec<UnitId> = w.units.iter().filter(|u| (u.x - x as f32).abs() <= r as f32 && (u.y - y as f32).abs() <= r as f32).map(|u| u.id).collect();
    let mut caught = 0;
    for id in near {
        if w.rng.chance(0.15) && catch(w, id, Blight::Ember) {
            caught += 1;
        }
    }
    if caught > 0 {
        w.log(LogKind::Disaster, format!("La ceniza de la erupción deja la brasa viva en {caught} criaturas"), x, y);
    }
}

/// A god's touch: the blight on everyone within reach.
pub fn smite(w: &mut World, b: Blight, cx: i32, cy: i32, r: i32) -> u32 {
    let near: Vec<UnitId> = w.units.iter().filter(|u| (u.x - cx as f32).abs() <= r as f32 + 0.5 && (u.y - cy as f32).abs() <= r as f32 + 0.5).map(|u| u.id).collect();
    let mut n = 0;
    for id in near {
        if catch(w, id, b) {
            n += 1;
            if let Some(u) = w.units.get(id) {
                let (x, y) = (u.x, u.y);
                w.push_event(Event::Magic { x, y, color: if b == Blight::Moon { 0xb02a2a } else { 0xff7a20 } });
            }
        }
    }
    n
}

/// Now and then, unprompted: a town wakes up to a lobizón among its own.
pub fn monthly(w: &mut World) {
    if !w.laws.get(Law::Blights) || w.year() < 20 || !w.rng.chance(0.008) {
        return;
    }
    let towns: Vec<u32> = w.living_cities().filter(|c| c.pop >= 10).map(|c| c.id).collect();
    let Some(&cid) = (!towns.is_empty()).then(|| w.rng.pick(&towns)) else { return };
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    let adults: Vec<UnitId> = members.iter().filter_map(|&i| w.units.get_idx(i)).filter(|u| u.is_adult()).map(|u| u.id).collect();
    let Some(&who) = (!adults.is_empty()).then(|| w.rng.pick(&adults)) else { return };
    if catch(w, who, Blight::Moon) {
        let (name, (x, y)) = w.units.get(who).map(|u| (u.name.clone(), u.tile())).unwrap_or_default();
        let town = w.city(cid).map(|c| c.name.clone()).unwrap_or_default();
        w.log(LogKind::Disaster, format!("En {town} murmuran que {name} sale a aullar las noches de luna llena"), x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_LAND;

    fn plain() -> World {
        let mut w = World::empty(48, 32, 7);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w.laws.set(Law::Disasters, false);
        w
    }

    #[test]
    fn the_cursed_turn_at_full_moon_and_back() {
        let mut w = plain();
        let id = w.spawn_unit(species::HUMAN, 20, 16, 30.0).unwrap();
        assert!(catch(&mut w, id, Blight::Moon));
        assert!(!catch(&mut w, id, Blight::Ember), "one blight at a time");
        let mut u = w.units.get(id).unwrap().clone();
        w.tick = 10 * TICKS_PER_DAY;
        daily(&mut w, &mut u);
        assert!(!body::feral(&w, id));
        w.tick = 15 * TICKS_PER_DAY;
        daily(&mut w, &mut u);
        assert!(body::feral(&w, id));
        assert!(body::strength(&w, id) > 1.5);
        w.tick = 18 * TICKS_PER_DAY;
        assert!(!body::feral(&w, id), "the full moon is over");
        assert!(cure(&mut w, id));
        assert_eq!(of(&w, id), None);
    }

    #[test]
    fn the_ember_burns_out_into_a_cinder_unless_doused() {
        let mut w = plain();
        let a = w.spawn_unit(species::HUMAN, 20, 16, 30.0).unwrap();
        let b = w.spawn_unit(species::HUMAN, 24, 16, 30.0).unwrap();
        assert!(catch(&mut w, a, Blight::Ember) && catch(&mut w, b, Blight::Ember));
        let mut ua = w.units.get(a).unwrap().clone();
        let mut ub = w.units.get(b).unwrap().clone();
        let mut doused = false;
        for day in 0..12 {
            w.tick = day * TICKS_PER_DAY;
            if !ua.dead {
                daily(&mut w, &mut ua);
            }
            body::wet(&mut w, &ub);
            if of(&w, b).is_some() {
                daily(&mut w, &mut ub);
            } else {
                doused = true;
            }
        }
        assert!(ua.dead, "burnt out");
        assert!(doused && !ub.dead, "water put it out");
        w.units.put_back(a.idx as usize, ua);
        w.remove_dead();
        update_day(&mut w);
        assert!(w.units.iter().any(|u| u.species == species::CINDER));
    }
}
