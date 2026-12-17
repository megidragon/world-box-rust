//! Creatures and the generational arena that stores them.

use serde::{Deserialize, Serialize};

use crate::species::{self, SpeciesId};
use crate::traits::{self, Mods, Trait};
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
    /// Iron ore, dug out of mountains.
    Ore,
    /// What only lodes give: gold for the treasury, salt that keeps food and
    /// sells, and gems, worth a lot and a joy to whoever is given one.
    Gold,
    Salt,
    Gems,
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
    /// Opening or paving a road.
    Pave,
    /// Milking a beast of the herd.
    Milk,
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
            Work::Pave => 70,
            Work::Milk => 30,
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
    /// Walking to the pier to board a ship.
    Embark { boat: u32 },
    /// At sea: the ship carries the creature.
    Aboard { boat: u32 },
    /// A monster on the loose, smashing a town until `until`.
    Rampage { city: u32, until: u64 },
}

pub const FLAG_KING: u8 = 1;
pub const FLAG_SETTLER: u8 = 2;
/// A monster awake and on the move.
pub const FLAG_AWAKE: u8 = 4;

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
    /// Two copies of every hereditary gene, one from each parent.
    pub genes: [u32; 2],
    /// Traits the creature shows: hereditary, character and acquired.
    pub traits: u64,
    pub lineage: u32,
    /// Generations since the first creatures of the world.
    pub generation: u16,
    /// Arms handed out by its town: see `defense::WEAPONS` and `ARMOURS`.
    pub weapon: u8,
    pub armour: u8,
    /// House (clan) it was born into; `society::NO_CLAN` for animals.
    pub clan: u32,
    pub children: u16,
    /// Disease it suffers (id + 1; 0 = healthy) and ticks left of it.
    pub illness: u32,
    pub illness_left: u16,
    /// Diseases it has overcome, one bit per disease id modulo 64.
    pub immune: u64,
    /// A monster's errand: the town it is after, and until when.
    #[serde(default)]
    pub quarry: Option<(u32, u64)>,
    /// Stat multipliers of `traits`, cached.
    #[serde(skip)]
    pub mods: Mods,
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
            genes: [0; 2],
            traits: 0,
            lineage: species as u32,
            generation: 0,
            weapon: 0,
            armour: 0,
            clan: crate::society::NO_CLAN,
            children: 0,
            illness: 0,
            illness_left: 0,
            immune: 0,
            quarry: None,
            mods: Mods::ONE,
        }
    }

    #[inline]
    pub fn has(&self, t: Trait) -> bool {
        self.traits & t.bit() != 0
    }

    /// Replaces the creature's traits, rescaling its health and lifespan to
    /// the new multipliers (a wounded creature stays as wounded).
    pub fn set_traits(&mut self, traits: u64) {
        let old = self.mods;
        self.traits = traits;
        self.mods = traits::mods_of(traits);
        let max_hp = ((species::def(self.species).hp as f32 * self.mods.hp).round() as i32).max(1);
        if self.hp > 0 {
            self.hp = ((self.hp as f32 * max_hp as f32 / self.max_hp.max(1) as f32).round() as i32).clamp(1, max_hp);
        }
        self.max_hp = max_hp;
        self.lifespan = (self.lifespan as f32 * self.mods.life / old.life) as u32;
    }

    /// Gives the creature a trait (dropping its opposite). False if it had it.
    pub fn add_trait(&mut self, t: Trait) -> bool {
        if self.has(t) {
            return false;
        }
        let drop = t.info().opposite.map_or(0, |o| o.bit());
        self.set_traits((self.traits | t.bit()) & !drop);
        true
    }

    /// Recomputes the cached multipliers (after loading a saved world).
    pub fn refresh_mods(&mut self) {
        self.mods = traits::mods_of(self.traits);
    }

    /// Ticks between meals.
    #[inline]
    pub fn eat_every(&self) -> u16 {
        ((species::def(self.species).eat_every as f32 / self.mods.hunger) as u16).max(20)
    }

    /// Melee damage before the dice roll.
    #[inline]
    pub fn damage(&self) -> i32 {
        (species::def(self.species).damage as f32 * self.mods.damage).round() as i32
    }

    /// How far it sees, in tiles.
    #[inline]
    pub fn sight(&self) -> f32 {
        species::def(self.species).sight as f32 * self.mods.sight
    }

    #[inline]
    pub fn tile(&self) -> (i32, i32) {
        (self.x.floor() as i32, self.y.floor() as i32)
    }

    #[inline]
    pub fn is_adult(&self) -> bool {
        let years = species::def(self.species).adult_age as f32 * self.mods.maturity;
        self.age as f32 >= years * TICKS_PER_YEAR as f32
    }

    #[inline]
    pub fn age_years(&self) -> u32 {
        self.age / TICKS_PER_YEAR as u32
    }

    #[inline]
    pub fn aboard(&self) -> bool {
        matches!(self.task, Task::Aboard { .. })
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
                Work::Pave => "Abriendo un camino",
                Work::Milk => "Ordeñando el rebaño",
            },
            Task::Deliver => "Llevando recursos",
            Task::Attack { .. } => "Combatiendo",
            Task::Flee { .. } => "Huyendo",
            Task::Settle { .. } => "Buscando nuevo hogar",
            Task::March { .. } => "Marchando a la guerra",
            Task::Siege { .. } => "Asediando",
            Task::Embark { .. } => "Esperando para embarcar",
            Task::Aboard { .. } => "Navegando",
            Task::Rampage { .. } => "Arrasando una ciudad",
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
