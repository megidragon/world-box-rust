//! The world: map, creatures, settlements and the tick loop.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::ai;
use crate::books;
use crate::civ::{self, Building, City, Kingdom, War};
use crate::disasters::{self, Ongoing};
use crate::defense;
use crate::ecology;
use crate::era::{self, EraState};
use crate::events::{Event, LogEntry, LogKind};
use crate::genetics::{self, Heritage, Lineage};
use crate::geology;
use crate::grid::{CHUNK, Grid, nearest_walkable, nearest_water};
use crate::health::{self, Disease};
use crate::heart;
use crate::history::{self, YearStats};
use crate::laws::Laws;
use crate::lore;
use crate::magic;
use crate::war;
use crate::wonders;
use crate::names;
use crate::path::Pathfinder;
use crate::politics::Alliance;
use crate::rng::Rng;
use crate::religion::{self, Religion};
use crate::roads;
use crate::relics;
use crate::ruins;
use crate::sea::{self, Boat};
use crate::society::{self, Clan, Culture, NO_CLAN};
use crate::spatial::SpatialGrid;
use crate::terrain::Terrain;
use crate::tongue;
use crate::trade::{self, Caravan, Route};
use crate::species::{self, Kind, SpeciesId};
use crate::unit::{Unit, UnitId, UnitStore};
use crate::worldgen::{self, GenParams};

/// Steps in a day. Creatures walk, work and fight every step; a day goes by
/// in a second at normal speed, and in that time they get a lot done.
pub const TICKS_PER_DAY: u64 = 20;
pub const DAYS_PER_YEAR: u64 = 365;
pub const TICKS_PER_YEAR: u64 = TICKS_PER_DAY * DAYS_PER_YEAR;
/// The span of the monthly reviews (censuses, taxes...), in days.
pub const DAYS_PER_MONTH: u64 = 30;
/// Recent deaths remembered, for the risen dead.
const MAX_GRAVES: usize = 400;
/// A* node expansions allowed per tick, shared by all creatures.
pub const PATH_BUDGET: u32 = 30_000;
const MAX_EVENTS: usize = 6_000;
const MAX_LOG: usize = 300;

pub struct Census {
    pub species: [u32; species::COUNT],
    /// Slot indices of the citizens of each city, refreshed every 30 days.
    pub city_members: Vec<Vec<u32>>,
    /// Mean mood of the people of each city.
    pub city_mood: Vec<i8>,
}

impl Default for Census {
    fn default() -> Self {
        Census { species: [0; species::COUNT], city_members: Vec::new(), city_mood: Vec::new() }
    }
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
    /// Recent peace treaties: (realm a, realm b, day).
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
    /// Family tree of every species; `genetics::root` finds where each starts.
    pub lineages: Vec<Lineage>,
    /// Every boat afloat, by id (slots are never reused).
    pub boats: Vec<Option<Boat>>,
    /// Houses of the thinking peoples, by id.
    pub clans: Vec<Clan>,
    pub cultures: Vec<Culture>,
    pub religions: Vec<Religion>,
    pub diseases: Vec<Disease>,
    pub alliances: Vec<Alliance>,
    /// One snapshot per year, for the history charts.
    pub history: Vec<YearStats>,
    /// Trade routes and the convoys that travel them, by id.
    pub routes: Vec<Option<Route>>,
    pub caravans: Vec<Option<Caravan>>,
    /// Where people died by violence, sickness or hunger lately: (x, y, year).
    pub graves: VecDeque<(i16, i16, u32)>,
    /// The world's great works, one of each.
    pub wonders: Vec<wonders::Site>,
    /// The road each town is working on, by city id. New fields go last and
    /// `save::MISSING` fills them in when loading older saves.
    pub roadworks: Vec<roads::Works>,
    /// What everyone feels: see `heart`.
    pub hearts: heart::Hearts,
    pub tongues: tongue::Tongues,
    pub books: books::Books,
    /// Lodes, and what the sea has taken.
    pub earth: geology::Earth,
    /// Those with the gift of magic, and what the realms make of them.
    pub magic: magic::Arcana,
    /// Armies in the field and battles past.
    pub warfare: war::Warfare,
    /// What fallen towns left behind, and those who go to dig it up.
    pub ruins: ruins::Ruins,
    pub relics: relics::Relics,
    /// How tired everyone is, and the passing states they are in.
    pub bodies: crate::body::Bodies,
    /// The nature of each lineage, and how near beasts are to waking.
    pub natures: crate::nature::Natures,
    /// Arms made by hand, and the star iron the towns keep.
    pub armoury: crate::smithy::Armoury,
    pub blights: crate::blight::Blights,
    /// Great beasts with a name.
    pub bestiary: crate::bestiary::Bestiary,
    pub plots: crate::plots::Plots,
    /// The creature a god is driving, if any: not saved.
    #[serde(skip)]
    pub possession: crate::possess::Possession,
    /// How warm each place is, and the biomes that win ground.
    pub climate: crate::climate::Climate,
    /// Water frozen over.
    pub frost: crate::frost::Frost,
    /// Walls, trenches and borders drawn by hand.
    pub shaping: crate::shaping::Shaping,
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
            lineages: genetics::roots(),
            boats: Vec::new(),
            clans: Vec::new(),
            cultures: Vec::new(),
            religions: Vec::new(),
            diseases: Vec::new(),
            alliances: Vec::new(),
            history: Vec::new(),
            routes: Vec::new(),
            caravans: Vec::new(),
            graves: VecDeque::new(),
            wonders: vec![wonders::Site::default(); wonders::COUNT],
            roadworks: Vec::new(),
            hearts: Default::default(),
            tongues: Default::default(),
            books: Default::default(),
            earth: Default::default(),
            magic: Default::default(),
            warfare: Default::default(),
            ruins: Default::default(),
            relics: Default::default(),
            bodies: Default::default(),
            natures: Default::default(),
            armoury: Default::default(),
            blights: Default::default(),
            bestiary: Default::default(),
            plots: Default::default(),
            possession: Default::default(),
            climate: Default::default(),
            frost: Default::default(),
            shaping: Default::default(),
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
        geology::index(self);
        if !self.earth.surveyed {
            geology::survey(self);
        }
        genetics::graft(&mut self.lineages);
        crate::nature::fill(self);
        crate::climate::fill(self);
        crate::frost::lay(self);
        if self.possession.who.is_none() {
            crate::body::unhand_all(self);
        }
        for u in self.units.iter_mut() {
            u.refresh_mods();
        }
        civ::census(self);
    }

    /// Advances the simulation by one step (a twentieth of a day). The
    /// creatures, ships, caravans, towers, fires and storms move every step;
    /// the calendar (cities, realms, faiths, plants, seasons...) turns once a
    /// day, at the first step of each.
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
        sea::update(self);
        trade::update(self);
        defense::update(self);
        war::update(self);
        magic::update(self);
        ecology::update(self);
        disasters::update(self);
        crate::possess::update(self);
        if self.new_day() {
            ecology::update_day(self);
            geology::update_day(self);
            trade::update_day(self);
            civ::update(self);
            war::update_day(self);
            genetics::update(self);
            society::update(self);
            tongue::update(self);
            lore::update(self);
            books::update(self);
            wonders::update(self);
            religion::update(self);
            health::update(self);
            heart::update(self);
            magic::update_day(self);
            ruins::update_day(self);
            relics::update_day(self);
            crate::blight::update_day(self);
            crate::bestiary::update_day(self);
            crate::plots::update(self);
            crate::climate::update_day(self);
            crate::frost::update_day(self);
            crate::shaping::update_day(self);
            if self.day() % DAYS_PER_YEAR == 200 {
                crate::awakening::yearly(self);
            }
            if self.day() % DAYS_PER_MONTH == 3 {
                crate::blight::monthly(self);
            }
            era::update(self);
            disasters::update_day(self);
        }
        self.remove_dead();
        if self.new_day() {
            history::update(self);
        }
    }

    /// Runs whole days, for tests and tools.
    pub fn step_days(&mut self, days: u64) {
        for _ in 0..days * TICKS_PER_DAY {
            self.step();
        }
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
            if u.hp <= 0 && species::is_sapient(u.species) {
                // fallen to the enemy: by a blow, or an arrow from the walls
                if let Some(realm) = u.kingdom.filter(|_| self.tick.saturating_sub(u.last_hit) < 60) {
                    let foe = u.attacker.and_then(|a| self.units.get(a)).and_then(|a| a.kingdom);
                    if foe.is_none_or(|f| self.at_war(realm, f)) {
                        civ::war_loss(self, realm, foe);
                        war::fallen(self, realm, u.x, u.y);
                    }
                }
                let (x, y) = u.tile();
                self.graves.push_back((x as i16, y as i16, self.year() as u32));
                if self.graves.len() > MAX_GRAVES {
                    self.graves.pop_front();
                }
            }
            if species::is_sapient(u.species) {
                // before they are mourned: their mate and children inherit
                relics::fallen(self, &u);
                relics::saint(self, &u);
                heart::mourn(self, &u);
                magic::lost(self, &u);
                war::lost(self, &u);
            }
            if u.is_king() {
                if let Some(k) = u.kingdom.and_then(|k| self.kingdom(k)) {
                    let text = format!("Muere {}, soberano de {}", u.name, k.name);
                    let (x, y) = u.tile();
                    self.log(LogKind::Death, text, x, y);
                }
            }
        }
    }

    /// Days since the world began: the clock of the calendar (cities,
    /// realms, wars, faiths, seasons). Creatures keep to `tick`.
    #[inline]
    pub fn day(&self) -> u64 {
        self.tick / TICKS_PER_DAY
    }

    /// Day of the year, 0 to 364.
    #[inline]
    pub fn day_of_year(&self) -> u64 {
        self.day() % DAYS_PER_YEAR
    }

    /// Whether this step opens a new day (when the calendar turns).
    #[inline]
    pub fn new_day(&self) -> bool {
        self.tick % TICKS_PER_DAY == 0
    }

    #[inline]
    pub fn year(&self) -> u64 {
        self.tick / TICKS_PER_YEAR
    }

    /// Month of the year, 0 to 11.
    #[inline]
    pub fn month(&self) -> u64 {
        self.day_of_year() * 12 / DAYS_PER_YEAR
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

    /// Creates a creature with no known parents (one of the first of its
    /// kind, or a gift of the gods) on or next to a tile. `age_years` may be
    /// fractional.
    pub fn spawn_unit(&mut self, species: SpeciesId, x: i32, y: i32, age_years: f32) -> Option<UnitId> {
        // monsters are one of a kind: no genes worth speaking of
        let monster = species::def(species).kind == Kind::Monster;
        let genes = if monster { [0; 2] } else { genetics::founder_genes(&mut self.rng, species) };
        let mut traits = genetics::express(genes);
        let mut clan = NO_CLAN;
        if species::is_sapient(species) {
            traits |= genetics::character(&mut self.rng, &[]);
            clan = society::new_clan(self, species);
        }
        let root = genetics::root(&self.lineages, species);
        self.spawn_with(species, x, y, age_years, (genes, traits), root, 0, clan)
    }

    /// Creates a newborn of one or two parents.
    pub fn spawn_child(&mut self, species: SpeciesId, x: i32, y: i32, a: &Heritage, b: Option<&Heritage>) -> Option<UnitId> {
        let child = genetics::conceive(self, species, a, b);
        self.spawn_with(species, x, y, 0.0, (child.genes, child.traits), child.lineage, child.generation, child.clan)
    }

    /// A copy of a creature beside it: same blood, traits, age and home (but
    /// never its crown).
    pub fn spawn_copy(&mut self, id: UnitId) -> Option<UnitId> {
        let o = self.units.get(id)?.clone();
        let (x, y) = o.tile();
        let age = o.age as f32 / TICKS_PER_YEAR as f32;
        let id = self.spawn_with(o.species, x, y, age, (o.genes, o.traits), o.lineage, o.generation, o.clan)?;
        let u = self.units.get_mut(id)?;
        (u.city, u.kingdom, u.job) = (o.city, o.kingdom, o.job);
        (u.weapon, u.armour, u.hunger) = (o.weapon, o.armour, o.hunger);
        u.flags |= o.flags & crate::unit::FLAG_AWAKE;
        Some(id)
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_with(
        &mut self,
        species: SpeciesId,
        x: i32,
        y: i32,
        age_years: f32,
        (genes, traits): ([u32; 2], u64),
        lineage: u32,
        generation: u16,
        clan: u32,
    ) -> Option<UnitId> {
        let (x, y) = if species::swims(species) {
            nearest_water(&self.grid, x, y, 6)?
        } else if species::wades(species) && self.grid.in_bounds(x, y) && self.grid.terrain(x, y) == Terrain::Shallow {
            (x, y)
        } else {
            nearest_walkable(&self.grid, x, y, 3)?
        };
        let def = species::def(species);
        let year = if species::fleeting(species) { 18 * TICKS_PER_DAY as u32 } else { TICKS_PER_YEAR as u32 };
        let life_years = self.rng.range(def.lifespan.0 as i32, def.lifespan.1 as i32 + 1) as u32;
        let lifespan = life_years * year + self.rng.below(year);
        let name = if def.kind == Kind::Sapient { names::person_name(&mut self.rng, species) } else { String::new() };
        let fx = x as f32 + 0.3 + self.rng.f32() * 0.4;
        let fy = y as f32 + 0.3 + self.rng.f32() * 0.4;
        let mut u = Unit::new(species, fx, fy, 0, lifespan, name);
        u.genes = genes;
        u.lineage = lineage;
        u.generation = generation;
        u.clan = clan;
        u.set_traits(traits);
        u.age = ((age_years.max(0.0) * year as f32) as u32).min(u.lifespan.saturating_sub(2 * year));
        u.think = self.rng.below(20) as u16;
        u.hunger = self.rng.below(u.eat_every() as u32 / 2) as u16;
        if def.kind == Kind::Monster {
            // monsters remember their lair
            u.settle = Some((x, y));
        }
        self.census.species[species as usize] += 1;
        if let Some(l) = self.lineages.get_mut(lineage as usize) {
            // the gods can bring a species back from extinction
            l.extinct = None;
        }
        Some(self.units.insert(u))
    }

    /// Creature closest to a point, within `r` tiles.
    pub fn unit_near(&self, x: f32, y: f32, r: f32) -> Option<UnitId> {
        let mut best = None;
        let mut bd = r * r;
        for u in self.units.iter().filter(|u| !u.aboard()) {
            let d = u.dist2(x, y);
            if d < bd {
                bd = d;
                best = Some(u.id);
            }
        }
        best
    }

    /// Boat closest to a point, within `r` tiles.
    pub fn boat_near(&self, x: f32, y: f32, r: f32) -> Option<u32> {
        self.boats
            .iter()
            .flatten()
            .map(|b| (b.id, (b.x - x).powi(2) + (b.y - y).powi(2)))
            .filter(|&(_, d)| d <= r * r)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// The caravan or merchant ship closest to (x, y) within `r`.
    pub fn caravan_near(&self, x: f32, y: f32, r: f32) -> Option<u32> {
        self.caravans
            .iter()
            .flatten()
            .map(|c| (c.id, (c.x - x).powi(2) + (c.y - y).powi(2)))
            .filter(|&(_, d)| d <= r * r)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// City owning a tile, if any.
    pub fn city_at(&self, x: i32, y: i32) -> Option<u32> {
        if !self.grid.in_bounds(x, y) {
            return None;
        }
        let o = self.grid.owner[self.grid.idx(x, y)];
        (o != 0).then(|| o - 1).filter(|&c| self.city(c).is_some())
    }

    /// People of every thinking species, the awakened included.
    pub fn sapient_population(&self) -> u32 {
        species::all_peoples().map(|s| self.census.species[s as usize]).sum()
    }

    pub fn living_kingdoms(&self) -> impl Iterator<Item = &Kingdom> {
        self.kingdoms.iter().flatten()
    }

    pub fn living_cities(&self) -> impl Iterator<Item = &City> {
        self.cities.iter().flatten()
    }
}
