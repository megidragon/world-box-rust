//! Terrain classification and the small per-tile enums.
//!
//! Every tile stores a height (0..=255). The terrain class is derived from the
//! height band, so "raise"/"lower" and "paint X" tools stay consistent.

use serde::{Deserialize, Serialize};

pub const H_SHALLOW: u8 = 70;
pub const H_SAND: u8 = 100;
pub const H_LAND: u8 = 108;
pub const H_HILLS: u8 = 170;
pub const H_MOUNTAIN: u8 = 200;
pub const H_PEAK: u8 = 230;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Terrain {
    Deep,
    Shallow,
    Sand,
    Land,
    Hills,
    Mountain,
    Peak,
}

impl Terrain {
    pub const ALL: [Terrain; 7] = [
        Terrain::Deep,
        Terrain::Shallow,
        Terrain::Sand,
        Terrain::Land,
        Terrain::Hills,
        Terrain::Mountain,
        Terrain::Peak,
    ];

    #[inline]
    pub fn from_height(h: u8) -> Terrain {
        if h < H_SHALLOW {
            Terrain::Deep
        } else if h < H_SAND {
            Terrain::Shallow
        } else if h < H_LAND {
            Terrain::Sand
        } else if h < H_HILLS {
            Terrain::Land
        } else if h < H_MOUNTAIN {
            Terrain::Hills
        } else if h < H_PEAK {
            Terrain::Mountain
        } else {
            Terrain::Peak
        }
    }

    #[inline]
    pub fn is_water(self) -> bool {
        matches!(self, Terrain::Deep | Terrain::Shallow)
    }

    /// Inclusive height range covered by this class.
    pub fn band(self) -> (u8, u8) {
        match self {
            Terrain::Deep => (0, H_SHALLOW - 1),
            Terrain::Shallow => (H_SHALLOW, H_SAND - 1),
            Terrain::Sand => (H_SAND, H_LAND - 1),
            Terrain::Land => (H_LAND, H_HILLS - 1),
            Terrain::Hills => (H_HILLS, H_MOUNTAIN - 1),
            Terrain::Mountain => (H_MOUNTAIN, H_PEAK - 1),
            Terrain::Peak => (H_PEAK, 255),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Terrain::Deep => "Océano",
            Terrain::Shallow => "Aguas someras",
            Terrain::Sand => "Arena",
            Terrain::Land => "Tierra",
            Terrain::Hills => "Colinas",
            Terrain::Mountain => "Montaña",
            Terrain::Peak => "Cumbre",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Biome {
    Temperate,
    Arid,
    Cold,
    Lush,
    /// Waterlogged lowlands: slow going, and nothing there burns well.
    Marsh,
    /// Open golden grassland with few trees, quick to cross and to burn.
    Savanna,
    /// Blossoming woods, rich in berries.
    Blossom,
    /// Rare woods that glow at night, know no winter and heal.
    Radiant,
}

impl Biome {
    pub const COUNT: usize = 8;
    pub const ALL: [Biome; Biome::COUNT] =
        [Biome::Temperate, Biome::Arid, Biome::Cold, Biome::Lush, Biome::Marsh, Biome::Savanna, Biome::Blossom, Biome::Radiant];

    pub fn name(self) -> &'static str {
        match self {
            Biome::Temperate => "Templado",
            Biome::Arid => "Árido",
            Biome::Cold => "Frío",
            Biome::Lush => "Frondoso",
            Biome::Marsh => "Pantano",
            Biome::Savanna => "Sabana",
            Biome::Blossom => "Florido",
            Biome::Radiant => "Luminoso",
        }
    }

    /// How easily plants grow here (1.0 = normal).
    pub fn fertility(self) -> f32 {
        match self {
            Biome::Temperate => 1.0,
            Biome::Arid => 0.3,
            Biome::Cold => 0.55,
            Biome::Lush => 1.25,
            Biome::Marsh => 1.0,
            Biome::Savanna => 0.9,
            Biome::Blossom => 1.15,
            Biome::Radiant => 1.0,
        }
    }

    /// How wet its soil is, 0 to 1: forests follow the damp.
    pub fn moisture(self) -> f32 {
        match self {
            Biome::Temperate | Biome::Cold => 0.5,
            Biome::Arid => 0.2,
            Biome::Lush => 0.8,
            Biome::Marsh => 0.85,
            Biome::Savanna => 0.4,
            Biome::Blossom => 0.6,
            Biome::Radiant => 0.7,
        }
    }

    /// How readily its plants burn (1.0 = normal).
    pub fn tinder(self) -> f32 {
        match self {
            Biome::Temperate => 1.0,
            Biome::Arid => 1.3,
            Biome::Cold => 0.8,
            Biome::Lush => 0.6,
            Biome::Marsh => 0.25,
            Biome::Savanna => 1.5,
            Biome::Blossom => 0.9,
            Biome::Radiant => 0.35,
        }
    }

    /// How readily trees spread over its grass, and berries sprout.
    pub fn woods(self) -> f32 {
        match self {
            Biome::Savanna => 0.25,
            Biome::Radiant => 0.6,
            _ => 1.0,
        }
    }

    pub fn berries(self) -> f32 {
        match self {
            Biome::Blossom => 3.0,
            Biome::Radiant => 1.5,
            _ => 1.0,
        }
    }
}

/// Man-made or catastrophic overlays on top of the natural ground.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Surface {
    Natural,
    Farmland,
    Ash,
    Lava,
    /// A track opened by builders.
    Road,
    /// A road paved with stone.
    Paved,
    /// A road over the water, on timber piles.
    Bridge,
    /// The same on stone arches.
    StoneBridge,
    /// A stone wall drawn by the gods: nobody gets past it.
    Wall,
    /// A wall of stakes, as tall as the stone one but it burns.
    Palisade,
    /// A dry trench, which fills with water once it reaches the sea or a lake.
    Ditch,
}

impl Surface {
    #[inline]
    pub fn is_road(self) -> bool {
        matches!(self, Surface::Road | Surface::Paved) || self.is_bridge()
    }

    /// Walkers go over it and ships under it.
    #[inline]
    pub fn is_bridge(self) -> bool {
        matches!(self, Surface::Bridge | Surface::StoneBridge)
    }

    #[inline]
    pub fn is_paved(self) -> bool {
        matches!(self, Surface::Paved | Surface::StoneBridge)
    }

    /// Walls and trenches: nobody walks over them.
    #[inline]
    pub fn blocks(self) -> bool {
        matches!(self, Surface::Wall | Surface::Palisade | Surface::Ditch)
    }
}

/// Vegetation layer. The meaning of `flora_stage` depends on the kind:
/// grass density 1..=3, berries 0..=3, sapling growth 0..=2,
/// tree age 0 (young) ..= 2 (old), crop growth 0..=3 (3 = ripe).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Flora {
    None,
    Grass,
    Bush,
    Sapling,
    Tree,
    Crop,
}

impl Flora {
    pub fn name(self) -> &'static str {
        match self {
            Flora::None => "Suelo desnudo",
            Flora::Grass => "Hierba",
            Flora::Bush => "Arbusto de bayas",
            Flora::Sapling => "Brote",
            Flora::Tree => "Árbol",
            Flora::Crop => "Cultivo",
        }
    }
}
