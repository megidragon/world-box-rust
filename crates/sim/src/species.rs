//! Species catalogue: every creature in the world is one of these.

pub type SpeciesId = u8;

pub const HUMAN: SpeciesId = 0;
pub const SYLVAN: SpeciesId = 1;
pub const STONEBORN: SpeciesId = 2;
pub const SAURIAN: SpeciesId = 3;
pub const SHEEP: SpeciesId = 4;
pub const RABBIT: SpeciesId = 5;
pub const WOLF: SpeciesId = 6;
pub const BEAR: SpeciesId = 7;
pub const COUNT: usize = 8;

pub const SAPIENTS: [SpeciesId; 4] = [HUMAN, SYLVAN, STONEBORN, SAURIAN];
pub const ANIMALS: [SpeciesId; 4] = [SHEEP, RABBIT, WOLF, BEAR];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sapient,
    Grazer,
    Predator,
}

/// Preferred surroundings, used when picking spawn and settlement sites.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Habitat {
    Lowland,
    Forest,
    Highland,
    Arid,
}

#[derive(Debug)]
pub struct SpeciesDef {
    pub name: &'static str,
    pub plural: &'static str,
    pub description: &'static str,
    pub kind: Kind,
    pub hp: i32,
    pub damage: i32,
    /// Ticks between two attacks.
    pub attack_cooldown: u16,
    /// Tiles per tick on open ground.
    pub speed: f32,
    /// Lifespan range in years.
    pub lifespan: (u16, u16),
    pub adult_age: u16,
    /// Ticks between meals.
    pub eat_every: u16,
    /// Birth chance per city review (sapients) or per decision (animals).
    pub breed: f32,
    /// Appetite for war, 0..1.
    pub aggression: f32,
    pub sight: i32,
    pub habitat: Habitat,
    /// Population cap per 50k tiles (animals only).
    pub base_cap: u32,
    pub farms: bool,
    /// Grows berry orchards instead of fields.
    pub orchards: bool,
    pub plants_trees: bool,
    pub house_wood: i32,
    pub house_stone: i32,
    /// Food obtained when hunted.
    pub food_value: i32,
}

pub static SPECIES: [SpeciesDef; COUNT] = [
    SpeciesDef {
        name: "Humano",
        plural: "Humanos",
        description: "Versátiles y ambiciosos. Cultivan la tierra y construyen con madera.",
        kind: Kind::Sapient,
        hp: 30,
        damage: 5,
        attack_cooldown: 18,
        speed: 0.11,
        lifespan: (60, 85),
        adult_age: 16,
        eat_every: 200,
        breed: 0.35,
        aggression: 0.45,
        sight: 8,
        habitat: Habitat::Lowland,
        base_cap: 0,
        farms: true,
        orchards: false,
        plants_trees: false,
        house_wood: 10,
        house_stone: 0,
        food_value: 0,
    },
    SpeciesDef {
        name: "Silvano",
        plural: "Silvanos",
        description: "Pueblo del bosque, longevo y pacífico. Cuida huertos de bayas y replanta lo que tala.",
        kind: Kind::Sapient,
        hp: 30,
        damage: 5,
        attack_cooldown: 16,
        speed: 0.13,
        lifespan: (150, 230),
        adult_age: 20,
        eat_every: 230,
        breed: 0.34,
        aggression: 0.2,
        sight: 10,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: false,
        orchards: true,
        plants_trees: true,
        house_wood: 6,
        house_stone: 0,
        food_value: 0,
    },
    SpeciesDef {
        name: "Pétreo",
        plural: "Pétreos",
        description: "Robustos moradores de colinas y montañas. Construyen con piedra.",
        kind: Kind::Sapient,
        hp: 42,
        damage: 6,
        attack_cooldown: 20,
        speed: 0.09,
        lifespan: (120, 180),
        adult_age: 18,
        eat_every: 220,
        breed: 0.3,
        aggression: 0.4,
        sight: 7,
        habitat: Habitat::Highland,
        base_cap: 0,
        farms: true,
        orchards: false,
        plants_trees: false,
        house_wood: 2,
        house_stone: 8,
        food_value: 0,
    },
    SpeciesDef {
        name: "Saurio",
        plural: "Saurios",
        description: "Reptiles belicosos de tierras cálidas. Cultivan, cazan y se multiplican rápido.",
        kind: Kind::Sapient,
        hp: 34,
        damage: 7,
        attack_cooldown: 18,
        speed: 0.12,
        lifespan: (40, 55),
        adult_age: 12,
        eat_every: 180,
        breed: 0.38,
        aggression: 0.75,
        sight: 8,
        habitat: Habitat::Arid,
        base_cap: 0,
        farms: true,
        orchards: false,
        plants_trees: false,
        house_wood: 8,
        house_stone: 0,
        food_value: 0,
    },
    SpeciesDef {
        name: "Oveja",
        plural: "Ovejas",
        description: "Pastan en las praderas. Presa habitual de lobos y cazadores.",
        kind: Kind::Grazer,
        hp: 12,
        damage: 1,
        attack_cooldown: 30,
        speed: 0.06,
        lifespan: (10, 14),
        adult_age: 1,
        eat_every: 140,
        breed: 0.09,
        aggression: 0.0,
        sight: 5,
        habitat: Habitat::Lowland,
        base_cap: 320,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 5,
    },
    SpeciesDef {
        name: "Conejo",
        plural: "Conejos",
        description: "Pequeños, rápidos y prolíficos.",
        kind: Kind::Grazer,
        hp: 5,
        damage: 0,
        attack_cooldown: 30,
        speed: 0.12,
        lifespan: (4, 7),
        adult_age: 1,
        eat_every: 110,
        breed: 0.12,
        aggression: 0.0,
        sight: 6,
        habitat: Habitat::Lowland,
        base_cap: 320,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 2,
    },
    SpeciesDef {
        name: "Lobo",
        plural: "Lobos",
        description: "Cazadores de los bosques. Atacan a los débiles cuando el hambre aprieta.",
        kind: Kind::Predator,
        hp: 22,
        damage: 5,
        attack_cooldown: 16,
        speed: 0.13,
        lifespan: (10, 14),
        adult_age: 2,
        eat_every: 360,
        breed: 0.05,
        aggression: 0.6,
        sight: 10,
        habitat: Habitat::Forest,
        base_cap: 40,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 3,
    },
    SpeciesDef {
        name: "Oso",
        plural: "Osos",
        description: "Solitarios, omnívoros y muy fuertes. Mejor no despertarlos.",
        kind: Kind::Predator,
        hp: 55,
        damage: 9,
        attack_cooldown: 24,
        speed: 0.09,
        lifespan: (20, 30),
        adult_age: 4,
        eat_every: 400,
        breed: 0.04,
        aggression: 0.5,
        sight: 8,
        habitat: Habitat::Forest,
        base_cap: 40,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 8,
    },
];

#[inline]
pub fn def(id: SpeciesId) -> &'static SpeciesDef {
    &SPECIES[id as usize]
}

#[inline]
pub fn is_sapient(id: SpeciesId) -> bool {
    def(id).kind == Kind::Sapient
}
