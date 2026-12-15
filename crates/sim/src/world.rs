//! The world: map, creatures, settlements and the tick loop.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::ai;
use crate::civ::{self, Building, City, Kingdom, War};
use crate::disasters::{self, Ongoing};
use crate::ecology;
use crate::era::{self, EraState};
use crate::events::{Event, LogEntry, LogKind};
use crate::grid::{CHUNK, Grid, nearest_walkable};
use crate::laws::Laws;
use crate::names;
use crate::path::Pathfinder;
use crate::rng::Rng;
use crate::spatial::SpatialGrid;
use crate::species::{self, Kind, SpeciesId};
use crate::unit::{Unit, UnitId, UnitStore};
use crate::worldgen::{self, GenParams};

pub const TICKS_PER_YEAR: u64 = 360;
pub const TICKS_PER_MONTH: u64 = 30;
/// A* node expansions allowed per tick, shared by all creatures.
pub const PATH_BUDGET: u32 = 30_000;
const MAX_EVENTS: usize = 6_000;
const MAX_LOG: usize = 300;

#[derive(Default)]
pub struct Census {
    pub species: [u32; species::COUNT],
    /// Slot indices of the citizens of each city, refreshed every 30 ticks.
    pub city_members: Vec<Vec<u32>>,
}

#[derive(Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub grid: Grid,
    pub units: UnitStore,
    pub cities: Vec<Option<City>>,
    pub kingdoms: Vec<Option<Kingdom>>,
    pub buildings: Vec<Option<Building>>,
    pub wars: Vec<War>,
    /// Recent peace treaties: (realm a, realm b, tick).
    pub truces: Vec<(u32, u32, u64)>,
    pub tick: u64,
    pub rng: Rng,
    /// Visual cues for the client; drained every frame, never saved.
    #[serde(skip)]
    pub events: Vec<Event>,
    pub chronicle: VecDeque<LogEntry>,
    pub log_seq: u64,
    #[serde(skip)]
    pub spatial: SpatialGrid,
    #[serde(skip)]
    pub pathfinder: Pathfinder,
    pub fires: Vec<u32>,
    pub lava: Vec<u32>,
    #[serde(skip)]
    pub regions_dirty: bool,
    #[serde(skip)]
    pub path_budget: u32,
    #[serde(skip)]
    pub census: Census,
    pub laws: Laws,
    pub era: EraState,
    pub ongoing: Vec<Ongoing>,
}

impl World {
    pub fn new(params: &GenParams) -> World {
        worldgen::generate(params)
    }

    pub fn empty(w: i32, h: i32, seed: u64) -> World {
        let grid = Grid::new(w, h);
        let n = grid.len();
        let mut rng = Rng::new(seed ^ 0x5EED_0F_0B15);
        let era = EraState::new(&mut rng, 0);
        World {
            seed,
            grid,
            units: UnitStore::default(),
            cities: Vec::new(),
            kingdoms: Vec::new(),
            buildings: Vec::new(),
            wars: Vec::new(),
            truces: Vec::new(),
            tick: 0,
            rng,
            events: Vec::new(),
            chronicle: VecDeque::new(),
            log_seq: 0,
            spatial: SpatialGrid::new(w, h),
            pathfinder: Pathfinder::new(n),
            fires: Vec::new(),
            lava: Vec::new(),
            regions_dirty: true,
            path_budget: PATH_BUDGET,
            census: Census::default(),
            laws: Laws::default(),
            era,
            ongoing: Vec::new(),
        }
    }

    /// Rebuilds the caches that are not saved (spatial index, pathfinding
    /// buffers, regions, census, render flags) after loading a world.
    pub fn rebuild_runtime(&mut self) {
        let (w, h) = (self.grid.w, self.grid.h);
        self.spatial = SpatialGrid::new(w, h);
        self.pathfinder = Pathfinder::new(self.grid.len());
        self.grid.chunks_x = (w + CHUNK - 1) / CHUNK;
        self.grid.chunks_y = (h + CHUNK - 1) / CHUNK;
        self.grid.dirty = vec![true; (self.grid.chunks_x * self.grid.chunks_y) as usize];
        self.grid.compute_regions();
        self.regions_dirty = false;
        self.path_budget = PATH_BUDGET;
        self.laws.normalize();
        civ::census(self);
    }

    /// Advances the simulation by one tick (one in-game day).
    pub fn step(&mut self) {
        self.tick += 1;
        self.path_budget = PATH_BUDGET;
        if self.regions_dirty && self.tick % 8 == 0 {
            self.grid.compute_regions();
            self.regions_dirty = false;
        }
        self.spatial.rebuild(&self.units);
        for idx in 0..self.units.slot_count() {
            let Some(mut u) = self.units.take(idx) else { continue };
            if !u.dead {
                ai::update_unit(self, &mut u);
            }
            self.units.put_back(idx, u);
        }
        ecology::update(self);
        civ::update(self);
        era::update(self);
        disasters::update(self);
        self.remove_dead();
    }

    /// Frees the slots of creatures that died, emitting their last events.
    pub fn remove_dead(&mut self) {
        for idx in 0..self.units.slot_count() {
            if !self.units.is_dead_at(idx) {
                continue;
            }
            let Some(u) = self.units.remove(idx) else { continue };
            let c = &mut self.census.species[u.species as usize];
            *c = c.saturating_sub(1);
            self.push_event(Event::Died { x: u.x, y: u.y, species: u.species });
            if u.is_king() {
                if let Some(k) = u.kingdom.and_then(|k| self.kingdom(k)) {
                    let text = format!("Muere {}, soberano de {}", u.name, k.name);
                    let (x, y) = u.tile();
                    self.log(LogKind::Death, text, x, y);
                }
            }
        }
    }

    #[inline]
    pub fn year(&self) -> u64 {
        self.tick / TICKS_PER_YEAR
    }

    #[inline]
    pub fn month(&self) -> u64 {
        (self.tick % TICKS_PER_YEAR) / TICKS_PER_MONTH
    }

    pub fn push_event(&mut self, e: Event) {
        if self.events.len() < MAX_EVENTS {
            self.events.push(e);
        }
    }

    pub fn log(&mut self, kind: LogKind, text: String, x: i32, y: i32) {
        self.log_seq += 1;
        self.chronicle.push_back(LogEntry { seq: self.log_seq, tick: self.tick, kind, text, x, y });
        while self.chronicle.len() > MAX_LOG {
            self.chronicle.pop_front();
        }
    }

    #[inline]
    pub fn city(&self, id: u32) -> Option<&City> {
        self.cities.get(id as usize).and_then(|c| c.as_ref())
    }

    #[inline]
    pub fn city_mut(&mut self, id: u32) -> Option<&mut City> {
        self.cities.get_mut(id as usize).and_then(|c| c.as_mut())
    }

    #[inline]
    pub fn kingdom(&self, id: u32) -> Option<&Kingdom> {
        self.kingdoms.get(id as usize).and_then(|k| k.as_ref())
    }

    #[inline]
    pub fn kingdom_mut(&mut self, id: u32) -> Option<&mut Kingdom> {
        self.kingdoms.get_mut(id as usize).and_then(|k| k.as_mut())
    }

    #[inline]
    pub fn building(&self, id: u32) -> Option<&Building> {
        self.buildings.get(id as usize).and_then(|b| b.as_ref())
    }

    pub fn at_war(&self, a: u32, b: u32) -> bool {
        a != b && self.wars.iter().any(|w| (w.a == a && w.b == b) || (w.a == b && w.b == a))
    }

    pub fn wars_of(&self, k: u32) -> usize {
        self.wars.iter().filter(|w| w.a == k || w.b == k).count()
    }

    /// Creates a creature on (or next to) a tile. `age_years` may be fractional.
    pub fn spawn_unit(&mut self, species: SpeciesId, x: i32, y: i32, age_years: f32) -> Option<UnitId> {
        let (x, y) = nearest_walkable(&self.grid, x, y, 3)?;
        let def = species::def(species);
        let year = TICKS_PER_YEAR as u32;
        let life_years = self.rng.range(def.lifespan.0 as i32, def.lifespan.1 as i32 + 1) as u32;
        let lifespan = life_years * year + self.rng.below(year);
        let age = ((age_years.max(0.0) * year as f32) as u32).min(lifespan.saturating_sub(2 * year));
        let name = if def.kind == Kind::Sapient { names::person_name(&mut self.rng, species) } else { String::new() };
        let fx = x as f32 + 0.3 + self.rng.f32() * 0.4;
        let fy = y as f32 + 0.3 + self.rng.f32() * 0.4;
        let mut u = Unit::new(species, fx, fy, age, lifespan, name);
        u.think = self.rng.below(20) as u16;
        u.hunger = self.rng.below(def.eat_every as u32 / 2) as u16;
        self.census.species[species as usize] += 1;
        Some(self.units.insert(u))
    }

    /// Creature closest to a point, within `r` tiles.
    pub fn unit_near(&self, x: f32, y: f32, r: f32) -> Option<UnitId> {
        let mut best = None;
        let mut bd = r * r;
        for u in self.units.iter() {
            let d = u.dist2(x, y);
            if d < bd {
                bd = d;
                best = Some(u.id);
            }
        }
        best
    }

    /// City owning a tile, if any.
    pub fn city_at(&self, x: i32, y: i32) -> Option<u32> {
        if !self.grid.in_bounds(x, y) {
            return None;
        }
        let o = self.grid.owner[self.grid.idx(x, y)];
        (o != 0).then(|| o - 1).filter(|&c| self.city(c).is_some())
    }

    pub fn sapient_population(&self) -> u32 {
        species::SAPIENTS.iter().map(|&s| self.census.species[s as usize]).sum()
    }

    pub fn living_kingdoms(&self) -> impl Iterator<Item = &Kingdom> {
        self.kingdoms.iter().flatten()
    }

    pub fn living_cities(&self) -> impl Iterator<Item = &City> {
        self.cities.iter().flatten()
    }
}
