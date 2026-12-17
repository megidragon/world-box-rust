//! The hand of a god on one creature. While possessed it does what the
//! player says and nothing of its own accord: it walks where it is told,
//! fights whom it is told, and carries the god's strength while it lasts.
//! The rest of the world goes on around it.

use crate::body::{self, State};
use crate::events::Event;
use crate::species::{self, Kind};
use crate::unit::{Task, UnitId};
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// Stand still.
    Stay,
    /// Keep walking this way, a tile at a time.
    Walk(i8, i8),
    /// Make for this tile.
    Go(i32, i32),
    Attack(UnitId),
}

#[derive(Clone, Debug, Default)]
pub struct Possession {
    pub who: Option<UnitId>,
    pub order: Option<Order>,
    /// Creatures it has slain while possessed.
    pub kills: u32,
}

/// Takes hold of a creature. False if there is none.
pub fn seize(w: &mut World, id: UnitId) -> bool {
    if w.units.get(id).is_none() {
        return false;
    }
    release(w);
    w.possession = Possession { who: Some(id), order: Some(Order::Stay), kills: 0 };
    body::give(w, id, State::Possessed, u64::MAX / 2);
    body::clear(w, id, State::Asleep);
    if let Some(u) = w.units.get_mut(id) {
        u.task = Task::Idle;
        u.path.clear();
        let (x, y) = (u.x, u.y);
        w.push_event(Event::Magic { x, y, color: 0xd070ff });
    }
    true
}

/// Lets go of the creature, which goes back to its own life.
pub fn release(w: &mut World) {
    if let Some(id) = w.possession.who.take() {
        body::clear(w, id, State::Possessed);
        if let Some(u) = w.units.get_mut(id) {
            u.task = Task::Idle;
            u.path.clear();
        }
    }
    w.possession = Possession::default();
}

/// The creature held, if it still lives.
pub fn held(w: &World) -> Option<UnitId> {
    w.possession.who.filter(|&id| w.units.get(id).is_some())
}

pub fn command(w: &mut World, order: Order) {
    if held(w).is_some() {
        w.possession.order = Some(order);
    }
}

/// The closest creature the held one could fight: anything alive within
/// reach that is not of its own realm.
pub fn nearest_foe(w: &World, r: f32) -> Option<UnitId> {
    let me = w.units.get(held(w)?)?;
    w.units
        .iter()
        .filter(|o| o.id != me.id && !o.aboard() && (me.kingdom.is_none() || o.kingdom != me.kingdom) && o.dist2(me.x, me.y) <= r * r)
        .filter(|o| species::def(o.species).kind != Kind::Grazer || species::def(me.species).kind != Kind::Sapient || o.dist2(me.x, me.y) <= 4.0)
        .min_by(|a, b| a.dist2(me.x, me.y).total_cmp(&b.dist2(me.x, me.y)))
        .map(|o| o.id)
}

/// The creature at (x, y), if any, to attack it.
pub fn creature_at(w: &World, x: f32, y: f32) -> Option<UnitId> {
    let me = held(w);
    w.units.iter().filter(|o| Some(o.id) != me && o.dist2(x, y) <= 1.2).min_by(|a, b| a.dist2(x, y).total_cmp(&b.dist2(x, y))).map(|o| o.id)
}

/// Every step: the possession lapses if the creature died.
pub fn update(w: &mut World) {
    if w.possession.who.is_some() && held(w).is_none() {
        w.possession = Possession::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::H_LAND;

    #[test]
    fn a_possessed_creature_goes_where_it_is_told() {
        let mut w = World::empty(48, 32, 2);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w.laws.set(crate::laws::Law::Disasters, false);
        let id = w.spawn_unit(species::WOLF, 10, 10, 4.0).unwrap();
        let prey = w.spawn_unit(species::SHEEP, 30, 10, 2.0).unwrap();
        assert!(seize(&mut w, id));
        assert!(body::has(&w, id, State::Possessed));
        command(&mut w, Order::Go(20, 10));
        for _ in 0..400 {
            w.step();
        }
        let u = w.units.get(id).unwrap();
        assert!((u.x - 20.5).abs() < 1.5 && (u.y - 10.5).abs() < 1.5, "at {} {}", u.x, u.y);
        command(&mut w, Order::Attack(prey));
        for _ in 0..1200 {
            w.step();
            if w.units.get(prey).is_none() {
                break;
            }
        }
        assert!(w.units.get(prey).is_none(), "the sheep was slain");
        assert!(w.possession.kills >= 1);
        release(&mut w);
        assert!(!body::has(&w, id, State::Possessed));
        assert_eq!(held(&w), None);
    }
}
