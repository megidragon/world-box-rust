//! The world's yearbook: a snapshot of its numbers at the end of every year,
//! for the history charts.

use serde::{Deserialize, Serialize};

use crate::sea::BoatKind;
use crate::species;
use crate::world::{TICKS_PER_YEAR, World};

/// Years kept; older ones are thinned out to one in two.
const KEEP: usize = 800;
/// Realms remembered each year (the most populous).
const REALMS: usize = 12;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct YearStats {
    pub year: u32,
    /// Living creatures of each species.
    pub species: Vec<u32>,
    pub cities: u16,
    pub kingdoms: u16,
    pub wars: u16,
    pub boats: u16,
    pub faiths: u16,
    /// Open trade routes and gold in all treasuries.
    pub routes: u16,
    pub gold: u32,
    /// The most populous realms: (kingdom id, population).
    pub realms: Vec<(u32, u32)>,
}

impl YearStats {
    /// People of the thinking species.
    pub fn people(&self) -> u32 {
        species::SAPIENTS.iter().map(|&s| self.species.get(s as usize).copied().unwrap_or(0)).sum()
    }

    pub fn realm_pop(&self, kingdom: u32) -> Option<u32> {
        self.realms.iter().find(|r| r.0 == kingdom).map(|r| r.1)
    }
}

/// Records the year that just ended.
pub fn update(w: &mut World) {
    if w.tick % TICKS_PER_YEAR != TICKS_PER_YEAR - 1 {
        return;
    }
    let mut realms: Vec<(u32, u32)> = w.living_kingdoms().map(|k| (k.id, k.pop)).collect();
    realms.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    realms.truncate(REALMS);
    let stats = YearStats {
        year: w.year() as u32,
        species: w.census.species.to_vec(),
        cities: w.living_cities().count() as u16,
        kingdoms: w.living_kingdoms().count() as u16,
        wars: w.wars.len() as u16,
        boats: w.boats.iter().flatten().filter(|b| b.kind == BoatKind::Fishing || b.kind == BoatKind::Transport).count() as u16,
        faiths: w.religions.iter().filter(|r| r.cities > 0).count() as u16,
        routes: crate::trade::open_routes(w).count() as u16,
        gold: w.living_cities().map(|c| c.gold.max(0) as u32).sum(),
        realms,
    };
    w.history.push(stats);
    if w.history.len() > KEEP {
        // keep the long view: drop every other year of the oldest half
        let half = w.history.len() / 2;
        let mut k = 0;
        w.history.retain(|_| {
            k += 1;
            k > half || k % 2 == 0
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    #[test]
    fn every_year_is_recorded() {
        let mut w = World::new(&GenParams { width: 96, height: 64, seed: 2, ..Default::default() });
        for _ in 0..(5 * TICKS_PER_YEAR) {
            w.step();
        }
        assert_eq!(w.history.len(), 5);
        assert_eq!(w.history.iter().map(|y| y.year).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]);
        let last = w.history.last().unwrap();
        assert_eq!(last.species.len(), species::COUNT);
        assert!(last.people() > 0);
    }

    #[test]
    fn long_histories_are_thinned_not_lost() {
        let mut w = World::empty(16, 16, 1);
        for year in 0..(KEEP as u64 + 10) {
            w.tick = year * TICKS_PER_YEAR + TICKS_PER_YEAR - 1;
            update(&mut w);
        }
        assert!(w.history.len() <= KEEP);
        assert_eq!(w.history.first().unwrap().year, 1, "the first years stay, thinned");
        assert_eq!(w.history.last().unwrap().year as usize, KEEP + 9);
    }
}
