//! The climate under the biomes, and the biomes that fight over the land.
//!
//! Every tile keeps how warm it is, worked out with the map; its damp is the
//! soil moisture. Each biome likes some weathers: where the one growing on a
//! tile does not like it there and a neighbour's does, the neighbour wins the
//! tile, one at a time. So deserts creep in with a drought and draw back
//! after it, the frost of a cold age pushes the pines south, the rain the gods
//! send turns the plain into marsh, and a biome painted where it does not
//! belong is slowly swallowed by the land around it.

use serde::{Deserialize, Serialize};

use crate::era::Era;
use crate::laws::Law;
use crate::terrain::{Biome, H_LAND, Terrain};
use crate::world::World;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Climate {
    /// How warm each tile is: 0 polar, 255 torrid. Empty until laid out.
    pub warmth: Vec<u8>,
    /// Tiles a biome took from another.
    pub turned: u32,
    /// Tiles each biome won, by [`Biome`].
    pub won: Vec<u32>,
}

/// Biome fronts are tried this many times a day per tile of the map.
const TRIES: f32 = 1.0 / 100.0;
/// Chance that a biome takes a tile it suits better than the one there.
const TAKE: f32 = 0.5;
/// Chance that a tile whose biome does not suit it at all turns by itself,
/// with no better neighbour about (seeds carried by the wind).
const DRIFT: f32 = 0.02;

/// Lays out the warmth of a world that has none, as near as the map tells:
/// from the latitude and the height, and nudged to fit the biomes there.
pub fn fill(w: &mut World) {
    let g = &w.grid;
    if w.climate.warmth.len() == g.len() {
        return;
    }
    let hf = g.h as f32;
    w.climate.warmth = (0..g.len())
        .map(|i| {
            let (_, y) = g.xy(i);
            let lat = (y as f32 / hf - 0.5).abs() * 2.0;
            let elev = (g.height[i] as f32 - 100.0).max(0.0) / 155.0;
            let t = 0.85 - lat * 0.6 - elev * 0.5;
            let t = match g.biome[i] {
                Biome::Cold => t.min(0.25),
                Biome::Arid => t.max(0.7),
                Biome::Savanna => t.max(0.6),
                Biome::Lush => t.max(0.5),
                Biome::Marsh => t.max(0.45),
                Biome::Temperate => t.clamp(0.33, 0.6),
                Biome::Blossom | Biome::Radiant => t.clamp(0.33, 0.7),
            };
            (t.clamp(0.0, 1.0) * 255.0).round() as u8
        })
        .collect();
}

/// The biome the weather alone would grow: the rule the map was drawn by,
/// without the scattered patches of blossoming and glowing woods.
pub fn native(warm: f32, moist: f32, low: bool) -> Biome {
    if warm < 0.3 {
        Biome::Cold
    } else if moist > 0.62 && low && warm > 0.38 {
        Biome::Marsh
    } else if warm > 0.55 && (0.45..0.53).contains(&moist) {
        Biome::Savanna
    } else if warm > 0.62 && moist < 0.45 {
        Biome::Arid
    } else if moist > 0.64 && warm > 0.45 {
        Biome::Lush
    } else {
        Biome::Temperate
    }
}

/// Whether a biome can hold its ground in this weather. The blossoming and
/// the glowing woods grow wherever it is damp and not frozen; the others
/// where the weather is theirs, give or take what the map rounded off.
pub fn suits(b: Biome, warm: f32, moist: f32, low: bool) -> bool {
    match b {
        Biome::Blossom | Biome::Radiant => warm >= 0.295 && moist > 0.415,
        _ => {
            const E: f32 = 0.006;
            [(0.0, 0.0), (E, 0.0), (-E, 0.0), (0.0, E), (0.0, -E)].iter().any(|&(dw, dm)| native(warm + dw, moist + dm, low) == b)
        }
    }
}

/// What the age does to the weather: (warmth, damp).
pub fn era_shift(era: Era) -> (f32, f32) {
    match era {
        Era::Frost => (-0.12, 0.0),
        Era::Fire => (0.08, -0.05),
        Era::Drought => (0.0, -0.1),
        Era::Storms => (0.0, 0.08),
        _ => (0.0, 0.0),
    }
}

/// The weather on a tile today: (warmth, damp, lowland).
pub fn weather(w: &World, i: usize) -> (f32, f32, bool) {
    let (dw, dm) = era_shift(w.era.era);
    let warm = w.climate.warmth.get(i).map_or(0.5, |&t| t as f32 / 255.0) + dw;
    let moist = w.grid.moisture[i] as f32 / 255.0 + dm;
    (warm, moist, w.grid.height[i] < H_LAND + 22)
}

/// The biome that best fits a tile now.
pub fn best(w: &World, i: usize) -> Biome {
    let (warm, moist, low) = weather(w, i);
    native(warm, moist, low)
}

/// Ground where biomes live (the sea floor keeps its own).
fn ground(t: Terrain) -> bool {
    matches!(t, Terrain::Sand | Terrain::Land | Terrain::Hills | Terrain::Mountain)
}

/// Every day: biome fronts advance where the weather favours them.
pub fn update_day(w: &mut World) {
    if !w.laws.get(Law::Spread) {
        return;
    }
    fill(w);
    let len = w.grid.len();
    let tries = ((len as f32 * TRIES) as u32).max(4);
    for _ in 0..tries {
        let i = w.rng.below(len as u32) as usize;
        if !ground(w.grid.terrain_i(i)) {
            continue;
        }
        let here = w.grid.biome[i];
        let (warm, moist, low) = weather(w, i);
        if suits(here, warm, moist, low) {
            continue;
        }
        let (x, y) = w.grid.xy(i);
        let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][w.rng.below(4) as usize];
        let (nx, ny) = (x + dx, y + dy);
        let neighbour = w.grid.in_bounds(nx, ny).then(|| w.grid.idx(nx, ny)).filter(|&j| ground(w.grid.terrain_i(j))).map(|j| w.grid.biome[j]);
        match neighbour {
            Some(b) if b != here && suits(b, warm, moist, low) => {
                if w.rng.chance(TAKE) {
                    turn(w, i, b);
                }
            }
            _ => {
                if w.rng.chance(DRIFT) {
                    let b = native(warm, moist, low);
                    turn(w, i, b);
                }
            }
        }
    }
}

/// A tile changes biome.
pub fn turn(w: &mut World, i: usize, b: Biome) {
    if w.grid.biome[i] == b {
        return;
    }
    w.grid.biome[i] = b;
    let (x, y) = w.grid.xy(i);
    w.grid.mark_dirty(x, y);
    w.climate.turned += 1;
    if w.climate.won.len() < Biome::COUNT {
        w.climate.won.resize(Biome::COUNT, 0);
    }
    w.climate.won[b as usize] += 1;
}

/// Share of the land each biome holds, by [`Biome`].
pub fn shares(w: &World) -> [f32; Biome::COUNT] {
    let mut n = [0u32; Biome::COUNT];
    let mut all = 0u32;
    for i in 0..w.grid.len() {
        if ground(w.grid.terrain_i(i)) {
            n[w.grid.biome[i] as usize] += 1;
            all += 1;
        }
    }
    n.map(|k| k as f32 / all.max(1) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    fn world() -> World {
        let mut w = World::new(&GenParams::bare(128, 96, 21));
        // nobody about: only the land
        w.units = Default::default();
        w.cities.clear();
        w.era.era = Era::Calm;
        w
    }

    #[test]
    fn the_map_as_drawn_is_at_peace() {
        let mut w = world();
        let before = w.grid.biome.clone();
        for _ in 0..365 {
            update_day(&mut w);
        }
        let changed = before.iter().zip(&w.grid.biome).filter(|(a, b)| a != b).count();
        let land = (0..w.grid.len()).filter(|&i| ground(w.grid.terrain_i(i))).count();
        assert!(changed * 200 < land, "{changed} of {land} land tiles changed in a calm year");
    }

    #[test]
    fn a_biome_painted_where_it_does_not_belong_is_swallowed() {
        let mut w = world();
        // a patch of desert where the weather is not a desert's
        let spot = (0..w.grid.len()).find(|&i| {
            let (x, y) = w.grid.xy(i);
            x > 10 && y > 10 && x < 118 && y < 86 && (-4..=4).all(|d| (-4..=4).all(|e| {
                let j = w.grid.idx(x + d, y + e);
                w.grid.terrain_i(j) == Terrain::Land && best(&w, j) == Biome::Temperate && w.grid.biome[j] == Biome::Temperate
            }))
        });
        let Some(spot) = spot else { return };
        let (x, y) = w.grid.xy(spot);
        let patch: Vec<usize> = (-2..=2).flat_map(|d| (-2..=2).map(move |e| (d, e))).map(|(d, e)| w.grid.idx(x + d, y + e)).collect();
        for &j in &patch {
            w.grid.biome[j] = Biome::Arid;
        }
        for _ in 0..(365 * 12) {
            update_day(&mut w);
        }
        let left = patch.iter().filter(|&&j| w.grid.biome[j] == Biome::Arid).count();
        assert!(left <= 5, "{left} of 25 desert tiles still there after twelve years");
    }

    #[test]
    fn a_cold_age_lets_the_pines_advance_and_they_draw_back_after() {
        let mut w = world();
        let cold = |w: &World| (0..w.grid.len()).filter(|&i| ground(w.grid.terrain_i(i)) && w.grid.biome[i] == Biome::Cold).count();
        let start = cold(&w);
        w.era.era = Era::Frost;
        for _ in 0..(365 * 8) {
            update_day(&mut w);
        }
        let frozen = cold(&w);
        assert!(frozen > start + start / 10 + 20, "the cold spreads in a cold age: {start} -> {frozen}");
        w.era.era = Era::Calm;
        for _ in 0..(365 * 12) {
            update_day(&mut w);
        }
        let after = cold(&w);
        assert!(after < frozen, "and recedes when it ends: {frozen} -> {after}");
    }

    #[test]
    fn nothing_moves_with_the_law_off() {
        let mut w = world();
        w.laws.set(Law::Spread, false);
        w.era.era = Era::Drought;
        let before = w.grid.biome.clone();
        for _ in 0..400 {
            update_day(&mut w);
        }
        assert!(before == w.grid.biome);
    }

    #[test]
    fn old_worlds_get_a_warmth_that_fits_their_biomes() {
        let mut w = world();
        w.climate.warmth.clear();
        fill(&mut w);
        assert_eq!(w.climate.warmth.len(), w.grid.len());
        let wrong = (0..w.grid.len()).filter(|&i| ground(w.grid.terrain_i(i)) && w.grid.biome[i] == Biome::Cold && w.climate.warmth[i] as f32 / 255.0 >= 0.3).count();
        assert_eq!(wrong, 0);
    }
}
