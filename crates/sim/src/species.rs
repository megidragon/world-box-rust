//! Species catalogue: every creature in the world is one of these.

use crate::traits::Trait;

pub type SpeciesId = u8;

pub const HUMAN: SpeciesId = 0;
pub const SYLVAN: SpeciesId = 1;
pub const STONEBORN: SpeciesId = 2;
pub const SAURIAN: SpeciesId = 3;
pub const SHEEP: SpeciesId = 4;
pub const RABBIT: SpeciesId = 5;
pub const WOLF: SpeciesId = 6;
pub const BEAR: SpeciesId = 7;
pub const GOLEM: SpeciesId = 8;
pub const SERPENT: SpeciesId = 9;
pub const DEER: SpeciesId = 10;
pub const GOAT: SpeciesId = 11;
pub const CAMEL: SpeciesId = 12;
pub const FOX: SpeciesId = 13;
pub const EAGLE: SpeciesId = 14;
pub const SKELETON: SpeciesId = 15;
pub const FISH: SpeciesId = 16;
pub const WHALE: SpeciesId = 17;
pub const SHARK: SpeciesId = 18;
pub const CRAB: SpeciesId = 19;
pub const GUARDIAN: SpeciesId = 20;
pub const EMBERBIRD: SpeciesId = 21;
pub const OGRE: SpeciesId = 22;
pub const NIVAL: SpeciesId = 23;
pub const TIDEFOLK: SpeciesId = 24;
/// Peoples woken from the beasts (see `awakening`).
pub const HOWLER: SpeciesId = 25;
pub const SHAGGY: SpeciesId = 26;
pub const BURROWER: SpeciesId = 27;
pub const VIXEN: SpeciesId = 28;
/// What rises from those the living ember burns out (see `blight`).
pub const CINDER: SpeciesId = 29;
/// The great beasts (see `bestiary`).
pub const WORM: SpeciesId = 30;
pub const HIVE: SpeciesId = 31;
pub const HORNET: SpeciesId = 32;
pub const THUNDERER: SpeciesId = 33;
pub const COUNT: usize = 34;

/// The peoples a world may begin with.
pub const SAPIENTS: [SpeciesId; 6] = [HUMAN, SYLVAN, STONEBORN, SAURIAN, NIVAL, TIDEFOLK];
/// The peoples that wake from the beasts, in the order of [`WOKEN_FROM`].
pub const AWAKENED: [SpeciesId; 4] = [HOWLER, SHAGGY, BURROWER, VIXEN];
/// The beasts each of them wakes from.
pub const WOKEN_FROM: [SpeciesId; 4] = [WOLF, BEAR, RABBIT, FOX];
pub const ANIMALS: [SpeciesId; 13] = [SHEEP, RABBIT, DEER, GOAT, CAMEL, CRAB, WOLF, FOX, BEAR, EAGLE, FISH, WHALE, SHARK];
pub const MONSTERS: [SpeciesId; 11] = [GOLEM, SERPENT, SKELETON, GUARDIAN, EMBERBIRD, OGRE, WORM, HIVE, HORNET, THUNDERER, CINDER];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sapient,
    Grazer,
    Predator,
    Monster,
}

/// Preferred surroundings, used when picking spawn and settlement sites.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Habitat {
    Lowland,
    Forest,
    Highland,
    Arid,
    /// Open water: swimmers only.
    Sea,
    /// Beaches by the water.
    Coast,
    /// The cold lands.
    Tundra,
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
    /// Population cap per 20k walkable tiles (animals only).
    pub base_cap: u32,
    pub farms: bool,
    /// Grows berry orchards instead of fields.
    pub orchards: bool,
    pub plants_trees: bool,
    pub house_wood: i32,
    pub house_stone: i32,
    /// Food obtained when hunted.
    pub food_value: i32,
    /// The plural name is grammatically feminine ("las Ovejas").
    pub fem: bool,
    /// Hereditary traits more (or less) common in this species than in the
    /// rest: multiplier of the gene's frequency among the first creatures.
    pub genes: &'static [(Trait, f32)],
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
        fem: false,
        genes: &[],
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
        fem: false,
        genes: &[(Trait::LongLived, 1.8), (Trait::KeenEyed, 2.0), (Trait::Frail, 1.3)],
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
        fem: false,
        genes: &[(Trait::Robust, 2.0), (Trait::Sluggish, 1.6), (Trait::Fireproof, 1.5)],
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
        fem: false,
        genes: &[(Trait::Fecund, 1.6), (Trait::Fireproof, 2.0), (Trait::Voracious, 1.4), (Trait::ShortLived, 1.5)],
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
        fem: true,
        genes: &[(Trait::Sluggish, 1.5), (Trait::Melanic, 2.5)],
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
        fem: false,
        genes: &[(Trait::Swift, 2.0), (Trait::Fecund, 1.5), (Trait::Albino, 2.0)],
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
        fem: false,
        genes: &[(Trait::KeenEyed, 2.0), (Trait::Swift, 1.5), (Trait::Melanic, 3.0)],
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
        fem: false,
        genes: &[(Trait::Giant, 2.0), (Trait::Robust, 1.5), (Trait::Albino, 1.5)],
    },
    SpeciesDef {
        name: "Gólem",
        plural: "Gólems",
        description: "Coloso de roca que dormita en las montañas. Cuando despierta, baja a arrasar la ciudad más cercana.",
        kind: Kind::Monster,
        hp: 260,
        damage: 16,
        attack_cooldown: 30,
        speed: 0.05,
        lifespan: (400, 600),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 1.0,
        sight: 7,
        habitat: Habitat::Highland,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
    },
    SpeciesDef {
        name: "Sierpe marina",
        plural: "Sierpes marinas",
        description: "Bestia de los mares profundos que acecha y hunde barcas y naves.",
        kind: Kind::Monster,
        hp: 180,
        damage: 14,
        attack_cooldown: 24,
        speed: 0.1,
        lifespan: (200, 300),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 1.0,
        sight: 9,
        habitat: Habitat::Sea,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: true,
        genes: &[],
    },
    SpeciesDef {
        name: "Ciervo",
        plural: "Ciervos",
        description: "Esbeltos y huidizos, pacen en los claros del bosque. Los cazadores los aprecian.",
        kind: Kind::Grazer,
        hp: 16,
        damage: 2,
        attack_cooldown: 30,
        speed: 0.14,
        lifespan: (12, 18),
        adult_age: 1,
        eat_every: 150,
        breed: 0.07,
        aggression: 0.0,
        sight: 8,
        habitat: Habitat::Forest,
        base_cap: 100,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 7,
        fem: false,
        genes: &[(Trait::Swift, 1.8), (Trait::Albino, 1.5)],
    },
    SpeciesDef {
        name: "Cabra montés",
        plural: "Cabras monteses",
        description: "Trepan por laderas y riscos como si fueran llano, y ramonean los arbustos.",
        kind: Kind::Grazer,
        hp: 14,
        damage: 3,
        attack_cooldown: 26,
        speed: 0.1,
        lifespan: (10, 16),
        adult_age: 1,
        eat_every: 130,
        breed: 0.08,
        aggression: 0.0,
        sight: 7,
        habitat: Habitat::Highland,
        base_cap: 90,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 5,
        fem: true,
        genes: &[(Trait::Robust, 1.5), (Trait::Melanic, 1.5)],
    },
    SpeciesDef {
        name: "Dromedario",
        plural: "Dromedarios",
        description: "Señores del desierto: aguantan semanas sin comer y caminan por la arena sin hundirse.",
        kind: Kind::Grazer,
        hp: 30,
        damage: 3,
        attack_cooldown: 30,
        speed: 0.08,
        lifespan: (25, 40),
        adult_age: 3,
        eat_every: 420,
        breed: 0.04,
        aggression: 0.0,
        sight: 7,
        habitat: Habitat::Arid,
        base_cap: 60,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 10,
        fem: false,
        genes: &[(Trait::Frugal, 2.0), (Trait::Robust, 1.3)],
    },
    SpeciesDef {
        name: "Zorro",
        plural: "Zorros",
        description: "Pequeños cazadores astutos. Persiguen conejos y ratones de campo, y no se atreven con nada mayor.",
        kind: Kind::Predator,
        hp: 9,
        damage: 3,
        attack_cooldown: 14,
        speed: 0.14,
        lifespan: (6, 10),
        adult_age: 1,
        eat_every: 320,
        breed: 0.05,
        aggression: 0.3,
        sight: 9,
        habitat: Habitat::Lowland,
        base_cap: 36,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 2,
        fem: false,
        genes: &[(Trait::Swift, 1.5), (Trait::KeenEyed, 1.5), (Trait::Melanic, 1.5)],
    },
    SpeciesDef {
        name: "Águila",
        plural: "Águilas",
        description: "Anidan en las alturas y cruzan el cielo sobre ríos y montañas. Caen en picado sobre los conejos.",
        kind: Kind::Predator,
        hp: 8,
        damage: 4,
        attack_cooldown: 20,
        speed: 0.17,
        lifespan: (15, 25),
        adult_age: 2,
        eat_every: 360,
        breed: 0.05,
        aggression: 0.2,
        sight: 14,
        habitat: Habitat::Highland,
        base_cap: 50,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 1,
        fem: true,
        genes: &[(Trait::KeenEyed, 2.5)],
    },
    SpeciesDef {
        name: "Esqueleto",
        plural: "Esqueletos",
        description: "Huesos que la muerte no quiso. Se alzan donde cayeron muchos, atacan a los vivos y acaban deshaciéndose.",
        kind: Kind::Monster,
        hp: 22,
        damage: 4,
        attack_cooldown: 22,
        speed: 0.075,
        lifespan: (2, 4),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 1.0,
        sight: 8,
        habitat: Habitat::Lowland,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
    },
    SpeciesDef {
        name: "Pez",
        plural: "Peces",
        description: "Bancos plateados que pueblan costas y mares. Dan de comer a pescadores, águilas y tiburones; si se pesca de más, escasean.",
        kind: Kind::Grazer,
        hp: 4,
        damage: 0,
        attack_cooldown: 30,
        speed: 0.08,
        lifespan: (3, 6),
        adult_age: 1,
        eat_every: 3000,
        breed: 0.1,
        aggression: 0.0,
        sight: 5,
        habitat: Habitat::Sea,
        base_cap: 260,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 3,
        fem: false,
        genes: &[(Trait::Swift, 1.5), (Trait::Fecund, 1.5), (Trait::Albino, 1.0)],
    },
    SpeciesDef {
        name: "Ballena",
        plural: "Ballenas",
        description: "Gigantes mansos de alta mar. Viajan despacio, viven mucho y de vez en cuando salen a resoplar.",
        kind: Kind::Grazer,
        hp: 120,
        damage: 6,
        attack_cooldown: 40,
        speed: 0.07,
        lifespan: (60, 90),
        adult_age: 8,
        eat_every: 3000,
        breed: 0.02,
        aggression: 0.0,
        sight: 8,
        habitat: Habitat::Sea,
        base_cap: 30,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 40,
        fem: true,
        genes: &[(Trait::Giant, 2.0), (Trait::LongLived, 1.5)],
    },
    SpeciesDef {
        name: "Tiburón",
        plural: "Tiburones",
        description: "Cazadores del mar. Persiguen los bancos de peces y muerden a quien se mete en el agua.",
        kind: Kind::Predator,
        hp: 30,
        damage: 7,
        attack_cooldown: 18,
        speed: 0.13,
        lifespan: (20, 35),
        adult_age: 3,
        eat_every: 360,
        breed: 0.03,
        aggression: 0.7,
        sight: 9,
        habitat: Habitat::Sea,
        base_cap: 30,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 6,
        fem: false,
        genes: &[(Trait::KeenEyed, 1.5), (Trait::Swift, 1.3)],
    },
    SpeciesDef {
        name: "Cangrejo",
        plural: "Cangrejos",
        description: "Corretean de lado por las playas comiendo lo que deja la marea.",
        kind: Kind::Grazer,
        hp: 3,
        damage: 1,
        attack_cooldown: 30,
        speed: 0.05,
        lifespan: (3, 6),
        adult_age: 1,
        eat_every: 3000,
        breed: 0.16,
        aggression: 0.0,
        sight: 4,
        habitat: Habitat::Coast,
        base_cap: 120,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 1,
        fem: false,
        genes: &[(Trait::Melanic, 1.5)],
    },
    SpeciesDef {
        name: "Guardián del bosque",
        plural: "Guardianes del bosque",
        description: "Un gigante de madera y musgo que duerme en lo hondo del bosque. Si una ciudad tala demasiado, despierta, persigue a sus leñadores y replanta lo talado.",
        kind: Kind::Monster,
        hp: 220,
        damage: 12,
        attack_cooldown: 26,
        speed: 0.05,
        lifespan: (300, 500),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.6,
        sight: 8,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: true,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
    },
    SpeciesDef {
        name: "Ave de brasa",
        plural: "Aves de brasa",
        description: "Pájaros de fuego que nacen en las eras ardientes. Donde se posan prenden árboles y pastos, y se consumen en pocos años.",
        kind: Kind::Monster,
        hp: 26,
        damage: 6,
        attack_cooldown: 24,
        speed: 0.15,
        lifespan: (1, 2),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.3,
        sight: 10,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: true,
        genes: &[],
    },
    SpeciesDef {
        name: "Ogro",
        plural: "Ogros",
        description: "Brutos solitarios de las colinas. Devoran ovejas y cabras y, cuando les apetece, asaltan las despensas de los pueblos pequeños.",
        kind: Kind::Monster,
        hp: 90,
        damage: 10,
        attack_cooldown: 26,
        speed: 0.08,
        lifespan: (60, 90),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.7,
        sight: 8,
        habitat: Habitat::Highland,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
    },
    SpeciesDef {
        name: "Nívalo",
        plural: "Nívalos",
        description: "Gente grande y velluda de las tierras frías. Viven de ordeñar sus rebaños, y el invierno no los frena.",
        kind: Kind::Sapient,
        hp: 40,
        damage: 6,
        attack_cooldown: 22,
        speed: 0.1,
        lifespan: (70, 100),
        adult_age: 16,
        eat_every: 210,
        breed: 0.33,
        aggression: 0.2,
        sight: 8,
        habitat: Habitat::Tundra,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 7,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[(Trait::Giant, 1.8), (Trait::Robust, 1.5), (Trait::Albino, 1.6), (Trait::Sluggish, 1.3)],
    },
    SpeciesDef {
        name: "Mareño",
        plural: "Mareños",
        description: "Gente anfibia de las costas. Nadan por las aguas bajas, cultivan algas en ellas y levantan casas sobre pilotes.",
        kind: Kind::Sapient,
        hp: 28,
        damage: 5,
        attack_cooldown: 17,
        speed: 0.1,
        lifespan: (55, 80),
        adult_age: 14,
        eat_every: 200,
        breed: 0.35,
        aggression: 0.15,
        sight: 9,
        habitat: Habitat::Coast,
        base_cap: 0,
        farms: true,
        orchards: false,
        plants_trees: false,
        house_wood: 8,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[(Trait::Small, 1.5), (Trait::KeenEyed, 1.4), (Trait::Fecund, 1.2), (Trait::Melanic, 1.5)],
    },
    SpeciesDef {
        name: "Aullante",
        plural: "Aullantes",
        description: "Lobos que despertaron. Cazan en partidas, se defienden en manada y aúllan sus leyes a coro.",
        kind: Kind::Sapient,
        hp: 28,
        damage: 6,
        attack_cooldown: 17,
        speed: 0.12,
        lifespan: (40, 60),
        adult_age: 12,
        eat_every: 210,
        breed: 0.34,
        aggression: 0.6,
        sight: 10,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: true,
        orchards: false,
        plants_trees: false,
        house_wood: 8,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[(Trait::KeenEyed, 1.8), (Trait::Swift, 1.4), (Trait::Melanic, 2.0)],
    },
    SpeciesDef {
        name: "Hirsuto",
        plural: "Hirsutos",
        description: "Osos que despertaron. Lentos y enormes, cuidan huertos de bayas y duermen mucho, sobre todo en invierno.",
        kind: Kind::Sapient,
        hp: 44,
        damage: 8,
        attack_cooldown: 22,
        speed: 0.09,
        lifespan: (50, 75),
        adult_age: 14,
        eat_every: 230,
        breed: 0.3,
        aggression: 0.35,
        sight: 8,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: false,
        orchards: true,
        plants_trees: false,
        house_wood: 9,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[(Trait::Giant, 1.8), (Trait::Robust, 1.5), (Trait::Sluggish, 1.3)],
    },
    SpeciesDef {
        name: "Madriguero",
        plural: "Madrigueros",
        description: "Conejos que despertaron. Pequeños, prolíficos y asustadizos, viven en casas medio enterradas entre sus huertas.",
        kind: Kind::Sapient,
        hp: 20,
        damage: 3,
        attack_cooldown: 15,
        speed: 0.12,
        lifespan: (35, 55),
        adult_age: 12,
        eat_every: 180,
        breed: 0.4,
        aggression: 0.1,
        sight: 9,
        habitat: Habitat::Lowland,
        base_cap: 0,
        farms: true,
        orchards: false,
        plants_trees: false,
        house_wood: 4,
        house_stone: 2,
        food_value: 0,
        fem: false,
        genes: &[(Trait::Small, 2.0), (Trait::Fecund, 1.6), (Trait::Swift, 1.3)],
    },
    SpeciesDef {
        name: "Raposo",
        plural: "Raposos",
        description: "Zorros que despertaron. Astutos y comerciantes, prefieren el trato a la pelea.",
        kind: Kind::Sapient,
        hp: 24,
        damage: 5,
        attack_cooldown: 16,
        speed: 0.12,
        lifespan: (45, 65),
        adult_age: 13,
        eat_every: 200,
        breed: 0.35,
        aggression: 0.3,
        sight: 10,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: true,
        orchards: false,
        plants_trees: false,
        house_wood: 8,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[(Trait::KeenEyed, 1.6), (Trait::Swift, 1.3), (Trait::Small, 1.3)],
    },
    SpeciesDef {
        name: "Ascua",
        plural: "Ascuas",
        description: "Lo que queda de quien se consume por la brasa viva: un cuerpo de rescoldo que prende lo que pisa y contagia su fuego. El agua las apaga.",
        kind: Kind::Monster,
        hp: 26,
        damage: 6,
        attack_cooldown: 20,
        speed: 0.1,
        lifespan: (2, 4),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.8,
        sight: 8,
        habitat: Habitat::Lowland,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: true,
        genes: &[],
    },
    SpeciesDef {
        name: "Tragatierras",
        plural: "Tragatierras",
        description: "Un gusano colosal que despiertan los terremotos. Avanza bajo el suelo, abre simas a su paso y sale a tragarse pueblos enteros.",
        kind: Kind::Monster,
        hp: 240,
        damage: 15,
        attack_cooldown: 30,
        speed: 0.07,
        lifespan: (6, 12),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.9,
        sight: 10,
        habitat: Habitat::Lowland,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
    },
    SpeciesDef {
        name: "Avispero",
        plural: "Avisperos",
        description: "Un nido del tamaño de una casa, colgado en lo hondo del bosque. Mientras siga en pie no dejará de soltar avispones.",
        kind: Kind::Monster,
        hp: 140,
        damage: 0,
        attack_cooldown: 999,
        speed: 0.0,
        lifespan: (8, 14),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.0,
        sight: 9,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
    },
    SpeciesDef {
        name: "Avispón gigante",
        plural: "Avispones gigantes",
        description: "Insectos del tamaño de un perro. Defienden su avispero y su picadura envenena.",
        kind: Kind::Monster,
        hp: 9,
        damage: 3,
        attack_cooldown: 14,
        speed: 0.16,
        lifespan: (1, 2),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.7,
        sight: 8,
        habitat: Habitat::Forest,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
    },
    SpeciesDef {
        name: "Tronador",
        plural: "Tronadores",
        description: "Un espíritu de tormenta que nace cuando un rayo cae dos veces en el mismo sitio. Vaga entre nubes negras y descarga rayos sobre lo que ve.",
        kind: Kind::Monster,
        hp: 60,
        damage: 8,
        attack_cooldown: 34,
        speed: 0.12,
        lifespan: (1, 2),
        adult_age: 0,
        eat_every: 3000,
        breed: 0.0,
        aggression: 0.8,
        sight: 10,
        habitat: Habitat::Highland,
        base_cap: 0,
        farms: false,
        orchards: false,
        plants_trees: false,
        house_wood: 0,
        house_stone: 0,
        food_value: 0,
        fem: false,
        genes: &[],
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

/// Place of a people among the peoples, for tables that list only them.
pub fn people(id: SpeciesId) -> Option<usize> {
    SAPIENTS.iter().position(|&s| s == id)
}

/// Every people, the founding ones first and then the awakened.
pub fn all_peoples() -> impl Iterator<Item = SpeciesId> {
    SAPIENTS.into_iter().chain(AWAKENED)
}

/// The people a beast wakes up as, if it can.
pub fn awakens_as(beast: SpeciesId) -> Option<SpeciesId> {
    WOKEN_FROM.iter().position(|&s| s == beast).map(|k| AWAKENED[k])
}

/// The beast an awakened people comes from.
pub fn woken_from(people: SpeciesId) -> Option<SpeciesId> {
    AWAKENED.iter().position(|&s| s == people).map(|k| WOKEN_FROM[k])
}

/// The founding people whose ways of building (houses, halls) a people
/// follows: its own, or for the awakened the closest in spirit.
pub fn builds_like(id: SpeciesId) -> usize {
    match id {
        HOWLER | VIXEN => 1,
        SHAGGY => 4,
        BURROWER => 3,
        _ => people(id).unwrap_or(0),
    }
}

/// Walks on land and swims through shallow water just the same.
#[inline]
pub fn wades(id: SpeciesId) -> bool {
    id == TIDEFOLK
}

/// Lives off its herds rather than off fields or orchards.
#[inline]
pub fn herds(id: SpeciesId) -> bool {
    id == NIVAL
}

/// Winter is their season: it neither slows their births nor whets their
/// hunger.
#[inline]
pub fn winters_well(id: SpeciesId) -> bool {
    id == NIVAL
}

/// Beasts that let people milk them.
#[inline]
pub fn tame(id: SpeciesId) -> bool {
    matches!(id, SHEEP | GOAT | CAMEL | DEER)
}

/// Flies over land and water alike, paying no heed to the ground.
#[inline]
pub fn flies(id: SpeciesId) -> bool {
    matches!(id, EAGLE | EMBERBIRD | HORNET | THUNDERER)
}

/// Creatures a disaster calls up that burn out within weeks: their span is
/// counted in short "years" of eighteen days, so they wreak as much havoc as
/// they ever did, not twenty times more.
pub fn fleeting(sp: SpeciesId) -> bool {
    matches!(sp, SKELETON | EMBERBIRD | CINDER | HORNET | THUNDERER)
}

/// Never moves from where it is.
#[inline]
pub fn rooted(id: SpeciesId) -> bool {
    id == HIVE
}

/// Risen from the dead: crumbles with time whatever the laws say.
#[inline]
pub fn undead(id: SpeciesId) -> bool {
    id == SKELETON
}

/// The big hunters ashore, wolves and bears: dangerous to people, and wary of
/// them.
#[inline]
pub fn fierce(id: SpeciesId) -> bool {
    let d = def(id);
    d.kind == Kind::Predator && d.hp >= 20 && !swims(id)
}

/// Can `hunter` take `prey` down? Predators go for grazers no bigger than
/// themselves (with a little daring), where both can get: fish only fall
/// to swimmers and birds, and swimmers hunt nothing on land.
pub fn can_hunt(hunter: SpeciesId, prey: SpeciesId) -> bool {
    let p = def(prey);
    let reach = if swims(prey) { swims(hunter) || flies(hunter) } else { !swims(hunter) };
    reach && p.kind == Kind::Grazer && p.hp as f32 <= def(hunter).hp as f32 * 1.25
}

/// Lives off the sea or the tide and never goes hungry.
#[inline]
pub fn self_feeding(id: SpeciesId) -> bool {
    matches!(id, FISH | WHALE | CRAB)
}

/// Lives in the water and moves only through it.
#[inline]
pub fn swims(id: SpeciesId) -> bool {
    def(id).habitat == Habitat::Sea
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::{self, BuildingKind};
    use crate::genetics;
    use crate::season;
    use crate::terrain::{Biome, Flora, H_LAND, Surface, Terrain};
    use crate::world::World;

    /// A meadow to the west and a shallow bay to the east, from x = 34 on.
    fn shore() -> World {
        let mut w = World::empty(64, 48, 4);
        for y in 0..48 {
            for x in 0..64 {
                let i = w.grid.idx(x, y);
                w.grid.height[i] = if x < 34 { H_LAND + 20 } else { H_LAND - 25 };
                if x < 34 {
                    (w.grid.flora[i], w.grid.flora_stage[i]) = (Flora::Grass, 3);
                }
            }
        }
        assert_eq!(w.grid.terrain(40, 24), Terrain::Shallow);
        w.grid.compute_regions();
        w.regions_dirty = false;
        w
    }

    /// A town of eight grown people at (x, 24).
    fn town(w: &mut World, sp: SpeciesId, x: i32) -> u32 {
        let id = w.spawn_unit(sp, x, 24, 25.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(w, &mut founder, x, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        for k in 0..7 {
            let id = w.spawn_unit(sp, x - 3 + k, 27, 20.0).unwrap();
            let mut u = w.units.take(id.idx as usize).unwrap();
            civ::join_city(w, &mut u, cid);
            w.units.put_back(id.idx as usize, u);
        }
        civ::census(w);
        cid
    }

    #[test]
    fn every_people_has_its_place() {
        assert_eq!(SPECIES.len(), COUNT);
        for (k, sp) in SAPIENTS.into_iter().enumerate() {
            assert_eq!(people(sp), Some(k));
            assert!(is_sapient(sp));
        }
        assert_eq!((0..COUNT as u8).filter(|&s| is_sapient(s)).count(), SAPIENTS.len() + AWAKENED.len());
        assert_eq!(people(SHEEP), None);
        for (k, &sp) in AWAKENED.iter().enumerate() {
            assert!(is_sapient(sp) && people(sp).is_none());
            assert_eq!((awakens_as(WOKEN_FROM[k]), woken_from(sp)), (Some(sp), Some(WOKEN_FROM[k])));
            assert!(builds_like(sp) < SAPIENTS.len());
        }
        assert_eq!(all_peoples().count(), SAPIENTS.len() + AWAKENED.len());
    }

    #[test]
    fn the_tidefolk_farm_and_live_on_the_shallows() {
        let mut w = shore();
        let cid = town(&mut w, TIDEFOLK, 30);
        w.city_mut(cid).unwrap().wood = 200;
        let (mut swam, mut beds) = (false, 0);
        for _ in 0..500 {
            w.step_days(1);
            let wet = |x: f32, y: f32| w.grid.terrain(x as i32, y as i32) == Terrain::Shallow;
            swam |= w.units.iter().any(|u| u.species == TIDEFOLK && wet(u.x, u.y));
            beds = beds.max((0..w.grid.len()).filter(|&i| w.grid.surface[i] == Surface::Farmland && w.grid.is_water_i(i)).count());
        }
        assert!(swam, "they go into the water");
        assert!(beds >= 3, "and tend seaweed there: {beds} beds");
        let c = w.city(cid).unwrap();
        assert!(c.pop >= 8, "nobody drowns or starves: {}", c.pop);
        let stilts = w.buildings.iter().flatten().filter(|b| b.kind == BuildingKind::House && b.done() && w.grid.terrain(b.x, b.y) == Terrain::Shallow).count();
        assert!(stilts >= 1, "some houses stand on stilts");
    }

    #[test]
    fn warriors_of_the_tides_march_from_the_water_too() {
        let mut w = shore();
        let (ours, theirs) = (town(&mut w, TIDEFOLK, 30), town(&mut w, HUMAN, 8));
        let realm = |w: &World, c: u32| w.city(c).unwrap().kingdom;
        let (a, b) = (realm(&w, ours), realm(&w, theirs));
        civ::declare_war(&mut w, a, b);
        w.kingdoms[a as usize].as_mut().unwrap().target = Some(theirs);
        let swimmers: Vec<_> = (0..8).map(|k| w.spawn_unit(TIDEFOLK, 36, 20 + k, 20.0).unwrap()).collect();
        for &id in &swimmers {
            let mut u = w.units.take(id.idx as usize).unwrap();
            civ::join_city(&mut w, &mut u, ours);
            u.job = crate::unit::Job::Warrior;
            w.units.put_back(id.idx as usize, u);
        }
        w.step();
        let off = |u: &&crate::unit::Unit| matches!(u.task, crate::unit::Task::March { .. });
        let mut marching = 0;
        // they gather first, and then set out
        for _ in 0..60 * crate::world::TICKS_PER_DAY {
            w.step();
            if marching >= 3 {
                break;
            }
            marching = marching.max(swimmers.iter().filter_map(|&id| w.units.get(id)).filter(off).count());
        }
        assert!(marching >= 3, "only {marching} set out");
    }

    #[test]
    fn others_still_stay_out_of_the_water() {
        let mut w = shore();
        town(&mut w, HUMAN, 30);
        for _ in 0..200 {
            w.step_days(1);
            assert!(w.units.iter().filter(|u| u.species == HUMAN && !u.aboard()).all(|u| w.grid.walkable(u.tile().0, u.tile().1)));
        }
        assert!((0..w.grid.len()).all(|i| w.grid.surface[i] != Surface::Farmland || !w.grid.is_water_i(i)));
    }

    #[test]
    fn the_nivals_live_off_their_herds_through_the_winter() {
        let mut w = shore();
        w.grid.biome.fill(Biome::Cold);
        let cid = town(&mut w, NIVAL, 18);
        assert!(w.units.iter().filter(|u| tame(u.species)).count() >= 4, "they bring their first beasts");
        // past the winter, with neither fields nor bushes
        w.tick = season::LENGTH * 2;
        w.step_days(420);
        let c = w.city(cid).unwrap();
        assert!(c.pop >= 8 && c.food > 0, "{} people, {} food", c.pop, c.food);
        assert_eq!(c.farms, 0);
        assert!(crate::crafts::herd(&w, cid) >= 4, "the herd is kept");
    }

    #[test]
    fn new_peoples_find_their_roots_in_old_worlds() {
        let mut w = shore();
        // a world from before them, where a branch has taken their index
        w.lineages.truncate(23);
        let mut branch = w.lineages[SHEEP as usize].clone();
        (branch.id, branch.parent) = (23, Some(SHEEP as u32));
        w.lineages.push(branch);
        w.rebuild_runtime();
        assert_eq!(w.lineages.len(), COUNT + 1);
        for sp in 0..COUNT as u8 {
            let root = &w.lineages[genetics::root(&w.lineages, sp) as usize];
            assert!(root.species == sp && root.is_root());
        }
        let id = w.spawn_unit(NIVAL, 10, 10, 20.0).unwrap();
        assert_eq!(w.lineages[w.units.get(id).unwrap().lineage as usize].species, NIVAL);
    }
}
