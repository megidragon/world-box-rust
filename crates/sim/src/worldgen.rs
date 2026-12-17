//! Procedural world generation: landmasses, climate, vegetation and the first inhabitants.

use serde::{Deserialize, Serialize};

use crate::grid::Grid;
use crate::noise::{Noise, smoothstep};
use crate::rng::Rng;
use crate::species::{self, BEAR, CAMEL, CRAB, DEER, EAGLE, FISH, FOX, GOAT, Habitat, RABBIT, SHARK, SHEEP, SpeciesId, WHALE, WOLF};
use crate::terrain::*;
use crate::world::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MapShape {
    Continents,
    Pangea,
    Archipelago,
}

impl MapShape {
    pub const ALL: [MapShape; 3] = [MapShape::Continents, MapShape::Pangea, MapShape::Archipelago];

    pub fn name(self) -> &'static str {
        match self {
            MapShape::Continents => "Continentes",
            MapShape::Pangea => "Pangea",
            MapShape::Archipelago => "Archipiélago",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GenParams {
    pub width: i32,
    pub height: i32,
    pub seed: u64,
    pub shape: MapShape,
    pub animals: bool,
    pub civilizations: bool,
}

impl Default for GenParams {
    fn default() -> Self {
        GenParams { width: 256, height: 192, seed: 1, shape: MapShape::Continents, animals: true, civilizations: true }
    }
}

pub fn generate(p: &GenParams) -> World {
    let mut world = World::empty(p.width, p.height, p.seed);
    shape_land(&mut world.grid, p);
    climate(&mut world.grid, p.seed);
    vegetation(&mut world.grid, p.seed, &mut world.rng);
    world.grid.compute_regions();
    world.regions_dirty = false;
    if p.animals {
        seed_animals(&mut world);
        seed_sea_life(&mut world);
    }
    if p.civilizations {
        seed_civilizations(&mut world);
    }
    world.grid.mark_all_dirty();
    world
}

fn shape_land(g: &mut Grid, p: &GenParams) {
    let base = Noise::new(p.seed);
    let ridges = Noise::new(p.seed ^ 0xA5A5_A5A5);
    let warp = Noise::new(p.seed ^ 0x5151_5151);
    let (freq, land) = match p.shape {
        MapShape::Continents => (3.0, 0.42),
        MapShape::Pangea => (2.2, 0.46),
        MapShape::Archipelago => (6.0, 0.30),
    };
    let (wf, hf) = (g.w as f32, g.h as f32);
    let mut raw = vec![0f32; g.len()];
    for y in 0..g.h {
        for x in 0..g.w {
            let nx = x as f32 / wf;
            let ny = y as f32 / wf;
            let wx = warp.fbm(nx * 2.5, ny * 2.5, 3) * 0.15;
            let wy = warp.fbm(nx * 2.5 + 7.3, ny * 2.5 + 3.1, 3) * 0.15;
            let e = base.fbm((nx + wx) * freq, (ny + wy) * freq, 6);
            let r = ridges.ridged(nx * freq * 1.8 + 3.7, ny * freq * 1.8 + 1.9, 4);
            let mut v = e + r * 0.35 * smoothstep(-0.05, 0.25, e);
            let ex = (x as f32 / wf - 0.5).abs() * 2.0;
            let ey = (y as f32 / hf - 0.5).abs() * 2.0;
            match p.shape {
                MapShape::Pangea => {
                    let d = (ex * ex + ey * ey).sqrt();
                    v += 0.35 - smoothstep(0.15, 0.95, d) * 1.1;
                }
                _ => {
                    let d = ex.max(ey);
                    v -= smoothstep(0.7, 1.0, d) * 0.9;
                }
            }
            raw[g.idx(x, y)] = v;
        }
    }
    // Rank-based mapping keeps the land/water and lowland/mountain proportions
    // stable whatever the noise happens to produce.
    let mut sorted = raw.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let n = sorted.len() as f32;
    let water = 1.0 - land;
    for i in 0..g.len() {
        let rank = sorted.partition_point(|&v| v < raw[i]) as f32 / n;
        g.height[i] = if rank < water { water_height(rank / water) } else { land_height((rank - water) / land) };
    }
}

fn water_height(p: f32) -> u8 {
    if p < 0.62 { (8.0 + p / 0.62 * 61.0) as u8 } else { (70.0 + (p - 0.62) / 0.38 * 29.9) as u8 }
}

fn land_height(p: f32) -> u8 {
    const PTS: [(f32, f32); 6] = [(0.0, 100.0), (0.05, 108.0), (0.68, 169.0), (0.84, 199.0), (0.95, 229.0), (1.0, 250.0)];
    for win in PTS.windows(2) {
        let (a, b) = (win[0], win[1]);
        if p <= b.0 {
            let t = (p - a.0) / (b.0 - a.0);
            return (a.1 + (b.1 - a.1) * t) as u8;
        }
    }
    250
}

fn climate(g: &mut Grid, seed: u64) {
    let tn = Noise::new(seed ^ 0x7E3);
    let mn = Noise::new(seed ^ 0x3C1);
    // where the rarer woods grow: a few patches here and there
    let pn = Noise::new(seed ^ 0xB10);
    let (wf, hf) = (g.w as f32, g.h as f32);
    for y in 0..g.h {
        for x in 0..g.w {
            let i = g.idx(x, y);
            let nx = x as f32 / wf;
            let ny = y as f32 / wf;
            let lat = (y as f32 / hf - 0.5).abs() * 2.0;
            let elev = (g.height[i] as f32 - 100.0).max(0.0) / 155.0;
            let temp = (0.85 - lat * 0.6 + tn.fbm(nx * 3.0, ny * 3.0, 3) * 0.55 - elev * 0.5).clamp(0.0, 1.0);
            let moist = (0.5 + mn.fbm(nx * 3.5 + 11.0, ny * 3.5 - 4.0, 4) * 0.9).clamp(0.0, 1.0);
            g.moisture[i] = (moist * 255.0) as u8;
            let patch = pn.fbm(nx * 5.0 - 7.0, ny * 5.0 + 3.0, 2);
            let low = g.height[i] < H_LAND + 22;
            g.biome[i] = if temp < 0.3 {
                Biome::Cold
            } else if patch > 0.26 && moist > 0.42 {
                Biome::Blossom
            } else if patch < -0.31 && moist > 0.42 {
                Biome::Radiant
            } else if moist > 0.62 && low && temp > 0.38 {
                Biome::Marsh
            } else if temp > 0.55 && (0.45..0.53).contains(&moist) {
                Biome::Savanna
            } else if temp > 0.62 && moist < 0.45 {
                Biome::Arid
            } else if moist > 0.64 && temp > 0.45 {
                Biome::Lush
            } else {
                Biome::Temperate
            };
        }
    }
}

fn vegetation(g: &mut Grid, seed: u64, rng: &mut Rng) {
    let fnz = Noise::new(seed ^ 0xF0F0);
    let wf = g.w as f32;
    for y in 0..g.h {
        for x in 0..g.w {
            let i = g.idx(x, y);
            let t = g.terrain_i(i);
            if !matches!(t, Terrain::Land | Terrain::Hills) {
                continue;
            }
            let biome = g.biome[i];
            let moist = g.moisture[i] as f32 / 255.0;
            let fert = biome.fertility() * if t == Terrain::Hills { 0.7 } else { 1.0 };
            let forest = fnz.fbm(x as f32 / wf * 7.0, y as f32 / wf * 7.0, 3) + (moist - 0.5) * 0.9;
            let threshold = match biome {
                Biome::Arid => 0.55,
                Biome::Cold => 0.12,
                Biome::Lush => -0.02,
                Biome::Temperate => 0.1,
                Biome::Marsh => 0.2,
                Biome::Savanna => 0.5,
                Biome::Blossom => 0.02,
                Biome::Radiant => 0.08,
            };
            if forest > threshold && rng.chance(0.8) {
                g.flora[i] = Flora::Tree;
                g.flora_stage[i] = rng.range(0, 3) as u8;
            } else if rng.chance(0.9 * fert.min(1.0)) {
                if rng.chance(0.012 * biome.berries()) {
                    g.flora[i] = Flora::Bush;
                    g.flora_stage[i] = 3;
                } else {
                    g.flora[i] = Flora::Grass;
                    g.flora_stage[i] = rng.range(1, 4) as u8;
                }
            }
        }
    }
}

pub fn habitat_ok(g: &Grid, x: i32, y: i32, habitat: Habitat) -> bool {
    if !g.walkable(x, y) {
        return false;
    }
    let i = g.idx(x, y);
    let t = g.terrain_i(i);
    let b = g.biome[i];
    match habitat {
        Habitat::Lowland => {
            t == Terrain::Land && b != Biome::Arid && g.count_around(x, y, 3, |j| g.flora[j] == Flora::Grass) >= 15
        }
        Habitat::Forest => t == Terrain::Land && g.count_around(x, y, 3, |j| g.flora[j] == Flora::Tree) >= 10,
        Habitat::Highland => {
            matches!(t, Terrain::Land | Terrain::Hills)
                && g.count_around(x, y, 4, |j| matches!(g.terrain_i(j), Terrain::Hills | Terrain::Mountain)) >= 14
        }
        Habitat::Arid => {
            t == Terrain::Land && (b == Biome::Arid || g.count_around(x, y, 4, |j| g.biome[j] == Biome::Arid) >= 10)
        }
        Habitat::Sea => false,
        Habitat::Tundra => {
            matches!(t, Terrain::Land | Terrain::Hills) && b == Biome::Cold && g.count_around(x, y, 4, |j| g.biome[j] == Biome::Cold && g.flora[j] == Flora::Grass) >= 12
        }
        Habitat::Coast => t == Terrain::Sand && g.count_around(x, y, 1, |j| g.is_water_i(j)) > 0,
    }
}

/// Random tile suiting a species; falls back to any open land.
pub fn find_habitat(w: &mut World, sp: SpeciesId, tries: u32) -> Option<(i32, i32)> {
    let habitat = species::def(sp).habitat;
    for pass in 0..2 {
        for _ in 0..tries {
            let x = w.rng.range(0, w.grid.w);
            let y = w.rng.range(0, w.grid.h);
            let ok = if pass == 0 {
                habitat_ok(&w.grid, x, y, habitat)
            } else {
                w.grid.walkable(x, y) && w.grid.terrain(x, y) == Terrain::Land
            };
            if ok {
                return Some((x, y));
            }
        }
    }
    None
}

fn seed_animals(w: &mut World) {
    let area = (w.grid.w * w.grid.h) as f32;
    let plan: [(SpeciesId, f32); 9] = [
        (SHEEP, area / 500.0),
        (RABBIT, area / 650.0),
        (DEER, area / 1800.0),
        (GOAT, area / 2600.0),
        (CAMEL, area / 2600.0),
        (WOLF, area / 3200.0),
        (FOX, area / 3500.0),
        (BEAR, area / 7000.0),
        (EAGLE, area / 6000.0),
    ];
    for (sp, count) in plan {
        let def = species::def(sp);
        // desert and mountain dwellers are found only where they belong
        let strict = matches!(def.habitat, Habitat::Arid | Habitat::Highland);
        let mut placed = 0u32;
        let mut groups = 0;
        while placed < count as u32 && groups < 400 {
            groups += 1;
            let Some((x, y)) = find_habitat(w, sp, 60) else { break };
            if strict && !habitat_ok(&w.grid, x, y, def.habitat) {
                break;
            }
            for _ in 0..w.rng.range(2, 5) {
                let (dx, dy) = (w.rng.range(-2, 3), w.rng.range(-2, 3));
                let age = def.adult_age as f32 + w.rng.f32() * 3.0;
                if w.spawn_unit(sp, x + dx, y + dy, age).is_some() {
                    placed += 1;
                }
            }
        }
    }
}

/// Shoals along the coasts, whales and sharks out at sea, crabs on the
/// beaches.
fn seed_sea_life(w: &mut World) {
    let water = (w.grid.len() as u32).saturating_sub(w.grid.land) as f32;
    let plan: [(SpeciesId, f32); 4] = [(FISH, water / 140.0), (CRAB, water / 700.0), (SHARK, water / 2600.0), (WHALE, water / 3200.0)];
    for (sp, count) in plan {
        let def = species::def(sp);
        let mut placed = 0u32;
        for _ in 0..600 {
            if placed >= count as u32 {
                break;
            }
            let (x, y) = (w.rng.range(0, w.grid.w), w.rng.range(0, w.grid.h));
            let i = w.grid.idx(x, y);
            let fits = match sp {
                CRAB => habitat_ok(&w.grid, x, y, Habitat::Coast),
                // whales keep to deep open seas; fish and sharks to any sea
                WHALE => w.grid.terrain_i(i) == Terrain::Deep && w.grid.sea_size_at(i) >= 2000,
                _ => w.grid.is_water_i(i) && w.grid.sea_size_at(i) >= 120,
            };
            if !fits {
                continue;
            }
            let group = if sp == WHALE { 2 } else { w.rng.range(2, 5) };
            for _ in 0..group {
                let (dx, dy) = (w.rng.range(-2, 3), w.rng.range(-2, 3));
                let age = def.adult_age as f32 + w.rng.f32() * 3.0;
                if w.spawn_unit(sp, x + dx, y + dy, age).is_some() {
                    placed += 1;
                }
            }
        }
    }
}

fn seed_civilizations(w: &mut World) {
    for sp in species::SAPIENTS {
        let def = species::def(sp);
        for _ in 0..2 {
            let Some((x, y)) = find_habitat(w, sp, 400) else { continue };
            for _ in 0..4 {
                let (dx, dy) = (w.rng.range(-2, 3), w.rng.range(-2, 3));
                let age = def.adult_age as f32 + 2.0 + w.rng.f32() * 12.0;
                w.spawn_unit(sp, x + dx, y + dy, age);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_fraction_matches_shape() {
        for shape in MapShape::ALL {
            let p = GenParams { width: 128, height: 96, seed: 9, shape, animals: false, civilizations: false };
            let w = generate(&p);
            let land = (0..w.grid.len()).filter(|&i| !w.grid.terrain_i(i).is_water()).count() as f32 / w.grid.len() as f32;
            let expected = match shape {
                MapShape::Continents => 0.42,
                MapShape::Pangea => 0.46,
                MapShape::Archipelago => 0.30,
            };
            assert!((land - expected).abs() < 0.03, "{shape:?}: land {land}");
            // the map border is always sea
            assert!(w.grid.terrain(0, 0).is_water());
            assert!(w.grid.terrain(127, 95).is_water());
        }
    }

    #[test]
    fn generation_is_deterministic() {
        let p = GenParams { width: 96, height: 64, seed: 4, ..Default::default() };
        let a = generate(&p);
        let b = generate(&p);
        assert_eq!(a.grid.height, b.grid.height);
        assert_eq!(a.units.len(), b.units.len());
        assert!(a.units.len() > 10);
    }

    #[test]
    fn every_biome_turns_up_and_none_takes_over() {
        let mut share = [0.0f32; Biome::COUNT];
        const WORLDS: u64 = 24;
        for seed in 1..=WORLDS {
            let w = World::new(&GenParams { width: 256, height: 192, seed, civilizations: false, animals: false, ..Default::default() });
            let land: Vec<usize> = (0..w.grid.len()).filter(|&i| !w.grid.terrain_i(i).is_water()).collect();
            for &i in &land {
                share[w.grid.biome[i] as usize] += 1.0 / land.len() as f32 / WORLDS as f32;
            }
        }
        let shown: Vec<String> = Biome::ALL.iter().map(|b| format!("{} {:.1} %", b.name(), share[*b as usize] * 100.0)).collect();
        println!("{}", shown.join(", "));
        assert!(share.iter().all(|&s| s > 0.008), "{shown:?}");
        assert!(share.iter().all(|&s| s < 0.5), "{shown:?}");
        assert!(share[Biome::Radiant as usize] < 0.06, "the glowing woods stay rare: {shown:?}");
    }
}
