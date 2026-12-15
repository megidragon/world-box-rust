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
}

impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Biome::Temperate => "Templado",
            Biome::Arid => "Árido",
            Biome::Cold => "Frío",
            Biome::Lush => "Frondoso",
        }
    }

    /// How easily plants grow here (1.0 = normal).
    pub fn fertility(self) -> f32 {
        match self {
            Biome::Temperate => 1.0,
            Biome::Arid => 0.3,
            Biome::Cold => 0.55,
            Biome::Lush => 1.25,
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
