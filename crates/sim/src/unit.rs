//! Creatures and the generational arena that stores them.

use serde::{Deserialize, Serialize};

use crate::species::{self, SpeciesId};
use crate::world::TICKS_PER_YEAR;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct UnitId {
    pub idx: u32,
    pub generation: u32,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Job {
    None,
    Farmer,
    Gatherer,
    Woodcutter,
    Miner,
    Builder,
    Warrior,
}

pub const JOB_COUNT: usize = 7;

impl Job {
    pub const ALL: [Job; JOB_COUNT] = [
        Job::None,
        Job::Farmer,
        Job::Gatherer,
        Job::Woodcutter,
        Job::Miner,
        Job::Builder,
        Job::Warrior,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Job::None => "Sin oficio",
            Job::Farmer => "Granjero",
            Job::Gatherer => "Recolector",
            Job::Woodcutter => "Leñador",
            Job::Miner => "Minero",
            Job::Builder => "Constructor",
            Job::Warrior => "Guerrero",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Resource {
    Food,
    Wood,
    Stone,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Work {
    Chop,
    Mine,
    Forage,
    Fish,
    Farm,
    Graze,
    Build,
    Extinguish,
}

impl Work {
    pub fn duration(self) -> u16 {
        match self {
            Work::Chop => 50,
            Work::Mine => 60,
            Work::Forage => 20,
            Work::Fish => 35,
            Work::Farm => 15,
            Work::Graze => 15,
            Work::Build => u16::MAX,
            Work::Extinguish => 12,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Task {
    Idle,
    Wait { until: u64 },
    Move { x: i32, y: i32, tries: u8 },
    /// Walk to the spot (sx, sy), then work on the target tile (tx, ty).
    Work { work: Work, tx: i32, ty: i32, sx: i32, sy: i32, progress: u16, target: u32 },
    Deliver,
    Attack { target: UnitId },
    Flee { until: u64 },
    Settle { x: i32, y: i32 },
    March { city: u32 },
    Siege { city: u32 },
}

pub const FLAG_KING: u8 = 1;
pub const FLAG_SETTLER: u8 = 2;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Unit {
    pub id: UnitId,
    pub species: SpeciesId,
    pub name: String,
    pub x: f32,
    pub y: f32,
    /// Position at the previous tick, for smooth rendering.
    pub px: f32,
    pub py: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub age: u32,
    pub lifespan: u32,
    pub hunger: u16,
    pub city: Option<u32>,
    pub kingdom: Option<u32>,
    pub job: Job,
    pub task: Task,
    /// Remaining path, reversed: the next step is the last element.
    pub path: Vec<(i16, i16)>,
    pub carry: Option<(Resource, u8)>,
    pub settle: Option<(i32, i32)>,
    pub kills: u16,
    pub cooldown: u16,
    pub think: u16,
    pub facing_left: bool,
    pub moving: bool,
    pub acting: bool,
    pub flags: u8,
    pub last_hit: u64,
    pub attacker: Option<UnitId>,
    pub dead: bool,
}

impl Unit {
    pub fn new(species: SpeciesId, x: f32, y: f32, age: u32, lifespan: u32, name: String) -> Self {
        let def = species::def(species);
        Unit {
            id: UnitId::default(),
            species,
            name,
            x,
            y,
            px: x,
            py: y,
            hp: def.hp,
            max_hp: def.hp,
            age,
            lifespan,
            hunger: 0,
            city: None,
            kingdom: None,
            job: Job::None,
            task: Task::Idle,
            path: Vec::new(),
            carry: None,
            settle: None,
            kills: 0,
            cooldown: 0,
            think: 0,
            facing_left: false,
            moving: false,
            acting: false,
            flags: 0,
            last_hit: 0,
            attacker: None,
            dead: false,
        }
    }

    #[inline]
    pub fn tile(&self) -> (i32, i32) {
        (self.x.floor() as i32, self.y.floor() as i32)
    }

    #[inline]
    pub fn is_adult(&self) -> bool {
        self.age >= species::def(self.species).adult_age as u32 * TICKS_PER_YEAR as u32
    }

    #[inline]
    pub fn age_years(&self) -> u32 {
        self.age / TICKS_PER_YEAR as u32
    }

    #[inline]
    pub fn is_king(&self) -> bool {
        self.flags & FLAG_KING != 0
    }

    #[inline]
    pub fn dist2(&self, x: f32, y: f32) -> f32 {
        let dx = self.x - x;
        let dy = self.y - y;
        dx * dx + dy * dy
    }

    /// Short description of what the unit is doing, for the inspector.
    pub fn activity(&self) -> &'static str {
        match &self.task {
            Task::Idle | Task::Wait { .. } => "Descansando",
            Task::Move { .. } => "Paseando",
            Task::Work { work, .. } => match work {
                Work::Chop => "Talando un árbol",
                Work::Mine => "Picando piedra",
                Work::Forage => "Recogiendo bayas",
                Work::Fish => "Pescando",
                Work::Farm => "Trabajando el campo",
                Work::Graze => "Pastando",
                Work::Build => "Construyendo",
                Work::Extinguish => "Apagando un fuego",
            },
            Task::Deliver => "Llevando recursos",
            Task::Attack { .. } => "Combatiendo",
            Task::Flee { .. } => "Huyendo",
            Task::Settle { .. } => "Buscando nuevo hogar",
            Task::March { .. } => "Marchando a la guerra",
            Task::Siege { .. } => "Asediando",
        }
    }
}

/// Generational arena. Slots are taken out while a unit is being updated,
/// so a unit can freely access the rest of the world during its own turn.
#[derive(Default, Serialize, Deserialize)]
pub struct UnitStore {
    slots: Vec<Option<Unit>>,
    gens: Vec<u32>,
    free: Vec<u32>,
    live: usize,
}

impl UnitStore {
    pub fn insert(&mut self, mut u: Unit) -> UnitId {
        let idx = match self.free.pop() {
            Some(i) => i,
            None => {
                self.slots.push(None);
                self.gens.push(0);
                (self.slots.len() - 1) as u32
            }
        };
        u.id = UnitId { idx, generation: self.gens[idx as usize] };
        let id = u.id;
        self.slots[idx as usize] = Some(u);
        self.live += 1;
        id
    }

    #[inline]
    pub fn get(&self, id: UnitId) -> Option<&Unit> {
        match self.slots.get(id.idx as usize) {
            Some(Some(u)) if u.id.generation == id.generation && !u.dead => Some(u),
            _ => None,
        }
    }

    #[inline]
    pub fn get_mut(&mut self, id: UnitId) -> Option<&mut Unit> {
        match self.slots.get_mut(id.idx as usize) {
            Some(Some(u)) if u.id.generation == id.generation && !u.dead => Some(u),
            _ => None,
        }
    }

    /// Live unit stored at a slot, whatever its generation.
    #[inline]
    pub fn get_idx(&self, idx: u32) -> Option<&Unit> {
        match self.slots.get(idx as usize) {
            Some(Some(u)) if !u.dead => Some(u),
            _ => None,
        }
    }

    #[inline]
    pub fn get_idx_mut(&mut self, idx: u32) -> Option<&mut Unit> {
        match self.slots.get_mut(idx as usize) {
            Some(Some(u)) if !u.dead => Some(u),
            _ => None,
        }
    }

    /// Takes a unit out of its slot for an update; must be followed by `put_back`.
    #[inline]
    pub fn take(&mut self, idx: usize) -> Option<Unit> {
        self.slots[idx].take()
    }

    #[inline]
    pub fn put_back(&mut self, idx: usize, u: Unit) {
        self.slots[idx] = Some(u);
    }

    #[inline]
    pub fn is_dead_at(&self, idx: usize) -> bool {
        matches!(&self.slots[idx], Some(u) if u.dead)
    }

    /// Frees a slot (the unit is gone for good).
    pub fn remove(&mut self, idx: usize) -> Option<Unit> {
        let u = self.slots[idx].take()?;
        self.gens[idx] = self.gens[idx].wrapping_add(1);
        self.free.push(idx as u32);
        self.live -= 1;
        Some(u)
    }

    #[inline]
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.live
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.live == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = &Unit> {
        self.slots.iter().filter_map(|s| s.as_ref()).filter(|u| !u.dead)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Unit> {
        self.slots.iter_mut().filter_map(|s| s.as_mut()).filter(|u| !u.dead)
    }
}
