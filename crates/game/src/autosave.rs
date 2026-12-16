//! Saves the world on its own: every few minutes, when the game closes and
//! when another world takes its place. The bytes are laid out between two
//! frames and written on a thread, so the game never waits for the disk.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use orbis_sim::TICKS_PER_DAY;
use orbis_sim::save::{self, SaveMeta};
use orbis_sim::world::World;

use crate::saves::{self, Slot};

/// A world that lived less than this, untouched, is not worth keeping: just
/// opening and closing the game must not push older worlds out.
const WORTH_DAYS: u64 = 60;

pub struct Autosave {
    /// Seconds since the last save.
    clock: f32,
    /// The world's tick when it arrived, and when last saved.
    start: u64,
    saved: u64,
    /// The player has had a hand in this world, or brought it from a save.
    cherished: bool,
    /// Changed by the player since the last save (even while paused).
    changed: bool,
    writing: Option<Receiver<Result<(), String>>>,
}

impl Autosave {
    /// `loaded` worlds are kept from the start.
    pub fn new(world: &World, loaded: bool) -> Autosave {
        Autosave { clock: 0.0, start: world.tick, saved: world.tick, cherished: loaded, changed: false, writing: None }
    }

    /// Notes that the player changed the world.
    pub fn touched(&mut self) {
        self.cherished = true;
        self.changed = true;
    }

    /// Whether there is something new to keep.
    pub fn pending(&self, world: &World) -> bool {
        let lived = world.tick.saturating_sub(self.start) >= WORTH_DAYS * TICKS_PER_DAY;
        (self.cherished || lived) && (self.changed || world.tick != self.saved)
    }

    /// Counts time; true when a save is due.
    pub fn due(&mut self, dt: f32, minutes: u32, world: &World) -> bool {
        self.clock += dt;
        minutes > 0 && self.clock >= minutes as f32 * 60.0 && self.writing.is_none() && self.pending(world)
    }

    /// Saves the world to its automatic slot; `wait` for the disk when the
    /// game is about to close.
    pub fn save(&mut self, world: &World, meta: &SaveMeta, wait: bool) -> Result<(), String> {
        let bytes = save::encode(world, meta)?;
        let slot = Slot::Auto(saves::auto_slot_for(meta.params.seed, &saves::read_autosaves()));
        (self.clock, self.saved, self.changed) = (0.0, world.tick, false);
        if wait {
            return saves::write(slot, &bytes);
        }
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(saves::write(slot, &bytes));
        });
        self.writing = Some(rx);
        Ok(())
    }

    /// How the last save in the background went, once it is over.
    pub fn outcome(&mut self) -> Option<Result<(), String>> {
        let done = match self.writing.as_ref()?.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("se interrumpió la escritura".into()),
        };
        self.writing = None;
        Some(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orbis_sim::GenParams;

    #[test]
    fn only_worlds_worth_keeping_are_saved() {
        let mut w = World::new(&GenParams { width: 48, height: 32, seed: 3, civilizations: false, animals: false, ..Default::default() });
        let mut a = Autosave::new(&w, false);
        w.step_days(5);
        assert!(!a.due(1e6, 5, &w), "a glance at a new world leaves no trace");
        a.touched();
        assert!(a.due(0.0, 5, &w), "but the player's hand does");
        assert!(!a.due(0.0, 0, &w), "never, if so asked");
        let mut lived = Autosave::new(&w, false);
        w.step_days(WORTH_DAYS);
        assert!(lived.due(301.0, 5, &w), "and so do years gone by");
        let mut loaded = Autosave::new(&w, true);
        assert!(!loaded.due(301.0, 5, &w), "nothing new since it was loaded");
        w.step();
        assert!(loaded.due(0.0, 5, &w));
    }
}
