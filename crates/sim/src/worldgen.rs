//! Procedural world generation: landmasses, climate, vegetation and the first inhabitants.

use serde::{Deserialize, Serialize};

use crate::geology;
use crate::grid::Grid;
use crate::noise::{Noise, smoothstep};
use crate::rng::{Rng, hash2};
use crate::species::{self, BEAR, CAMEL, CRAB, DEER, EAGLE, FISH, FOX, GOAT, Habitat, RABBIT, SHARK, SHEEP, SpeciesId, WHALE, WOLF};
use crate::terrain::*;
use crate::world::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MapShape {
    Continents,
    Pangea,
    Archipelago,
    /// Two great lands with an ocean between them.
    Twins,
    /// A ring of land around a sea.
    InnerSea,
    /// One land riddled with lakes.
    Lakes,
    /// Nothing but water, for the player to draw the world.
    Blank,
}

impl MapShape {
    pub const ALL: [MapShape; 7] = [
        MapShape::Continents,
        MapShape::Pangea,
        MapShape::Archipelago,
        MapShape::Twins,
        MapShape::InnerSea,
        MapShape::Lakes,
        MapShape::Blank,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MapShape::Continents => "Continentes",
            MapShape::Pangea => "Pangea",
            MapShape::Archipelago => "Archipiélago",
            MapShape::Twins => "Dos mundos",
            MapShape::InnerSea => "Mar interior",
            MapShape::Lakes => "Lagos",
            MapShape::Blank => "Lienzo",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            MapShape::Continents => "Varias tierras grandes, separadas por el mar.",
            MapShape::Pangea => "Una sola tierra en el centro: todos son vecinos.",
            MapShape::Archipelago => "Muchas islas. Sin barcos no se llega lejos.",
            MapShape::Twins => "Dos grandes tierras con un océano de por medio.",
            MapShape::InnerSea => "Un anillo de tierra alrededor de un mar.",
            MapShape::Lakes => "Una tierra ancha salpicada de lagos.",
            MapShape::Blank => "Solo agua, para dibujar el mundo con tus poderes.",
        }
    }

    /// Detail of the coasts and how much of the map is land.
    fn lay(self) -> (f32, f32) {
        match self {
            MapShape::Continents => (3.0, 0.42),
            MapShape::Pangea => (2.2, 0.46),
            MapShape::Archipelago => (6.0, 0.30),
            MapShape::Twins => (2.6, 0.42),
            MapShape::InnerSea => (3.2, 0.42),
            MapShape::Lakes => (4.0, 0.6),
            MapShape::Blank => (3.0, 0.0),
        }
    }

    pub fn by_name(n: &str) -> Option<MapShape> {
        Some(match n {
            "continents" => MapShape::Continents,
            "pangea" => MapShape::Pangea,
            "archipelago" => MapShape::Archipelago,
            "twins" => MapShape::Twins,
            "innersea" => MapShape::InnerSea,
            "lakes" => MapShape::Lakes,
            "blank" => MapShape::Blank,
            _ => return None,
        })
    }
}

/// What can be turned up or down before making a world, in five steps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dial {
    Land,
    Relief,
    Warmth,
    Wetness,
    Woods,
    Beasts,
    /// Groups each people starts with.
    Groups,
}

pub const DIAL_COUNT: usize = 7;
pub const DIAL_STEPS: u8 = 5;
/// The middle step, the world as it was always made.
pub const NORMAL: u8 = 2;

pub struct DialInfo {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub steps: [&'static str; DIAL_STEPS as usize],
}

const fn dial(key: &'static str, name: &'static str, desc: &'static str, steps: [&'static str; DIAL_STEPS as usize]) -> DialInfo {
    DialInfo { key, name, desc, steps }
}

/// In the same order as [`Dial`].
pub const DIALS: [DialInfo; DIAL_COUNT] = [
    dial("land", "Tierra", "Cuánto del mapa es tierra firme.", ["Muy poca", "Poca", "Normal", "Mucha", "Casi toda"]),
    dial("relief", "Relieve", "Cuántas colinas, montañas y cumbres se alzan.", ["Llano", "Suave", "Normal", "Abrupto", "Escarpado"]),
    dial("warmth", "Clima", "Más frío trae nieve y pinos; más calor, desiertos y selvas.", ["Helado", "Frío", "Templado", "Cálido", "Tórrido"]),
    dial("wetness", "Humedad", "De los desiertos y las sabanas a las selvas y los pantanos.", ["Muy seca", "Seca", "Normal", "Húmeda", "Empapada"]),
    dial("woods", "Bosques", "Cuántos árboles hay al empezar.", ["Casi ninguno", "Pocos", "Normal", "Muchos", "Espesos"]),
    dial("beasts", "Fauna", "Cuántos animales hay al empezar, en tierra y en el mar.", ["Ninguna", "Poca", "Normal", "Mucha", "A rebosar"]),
    dial("groups", "Grupos", "Con cuántos grupos empieza cada pueblo, cada uno en un sitio.", ["Ninguno", "Uno", "Dos", "Tres", "Cuatro"]),
];

impl Dial {
    pub const ALL: [Dial; DIAL_COUNT] = [Dial::Land, Dial::Relief, Dial::Warmth, Dial::Wetness, Dial::Woods, Dial::Beasts, Dial::Groups];

    pub fn info(self) -> &'static DialInfo {
        &DIALS[self as usize]
    }
}

/// All the peoples, as a mask by `species::people`.
pub const EVERYONE: u8 = (1 << species::SAPIENTS.len()) - 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenParams {
    pub width: i32,
    pub height: i32,
    pub seed: u64,
    pub shape: MapShape,
    /// The step of every [`Dial`].
    pub dials: [u8; DIAL_COUNT],
    /// The peoples that appear, a bit each in the order of `SAPIENTS`.
    pub peoples: u8,
}

impl Default for GenParams {
    fn default() -> Self {
        GenParams { width: 256, height: 192, seed: 1, shape: MapShape::Continents, dials: [NORMAL; DIAL_COUNT], peoples: EVERYONE }
    }
}

impl GenParams {
    /// A world with beasts but no peoples.
    pub fn wild(width: i32, height: i32, seed: u64) -> GenParams {
        GenParams { width, height, seed, peoples: 0, ..Default::default() }
    }

    /// A world with nobody in it.
    pub fn bare(width: i32, height: i32, seed: u64) -> GenParams {
        GenParams::wild(width, height, seed).with(Dial::Beasts, 0)
    }

    pub fn with(mut self, d: Dial, step: u8) -> GenParams {
        self.dials[d as usize] = step.min(DIAL_STEPS - 1);
        self
    }

    #[inline]
    pub fn dial(&self, d: Dial) -> usize {
        self.dials[d as usize].min(DIAL_STEPS - 1) as usize
    }

    /// Reads adjustments such as `land=3,warmth=0,peoples=humanos+mareños`:
    /// steps go from 0 to 4 and 2 is the usual.
    pub fn adjust(&mut self, spec: &str) -> Result<(), String> {
        for part in spec.split(',').filter(|p| !p.is_empty()) {
            let (k, v) = part.split_once('=').ok_or_else(|| format!("falta el valor de {part}"))?;
            if k == "peoples" {
                self.peoples = 0;
                for name in v.split('+') {
                    let of = |&s: &SpeciesId| species::def(s).plural.to_lowercase() == name.to_lowercase();
                    let k = species::SAPIENTS.iter().position(of).ok_or_else(|| format!("pueblo desconocido: {name}"))?;
                    self.peoples |= 1 << k;
                }
                continue;
            }
            let d = DIALS.iter().position(|d| d.key == k).ok_or_else(|| format!("ajuste desconocido: {k}"))?;
            self.dials[d] = v.parse().ok().filter(|&n: &u8| n < DIAL_STEPS).ok_or_else(|| format!("{k} va de 0 a 4"))?;
        }
        Ok(())
    }

    /// The share of the map that will be land.
    pub fn land_share(&self) -> f32 {
        (self.shape.lay().1 * [0.45, 0.7, 1.0, 1.3, 1.6][self.dial(Dial::Land)]).min(0.85)
    }
}

pub fn generate(p: &GenParams) -> World {
    let mut world = World::empty(p.width, p.height, p.seed);
    world.climate.warmth = landscape(&mut world.grid, p, &mut world.rng);
    world.regions_dirty = false;
    geology::survey(&mut world);
    seed_animals(&mut world, p);
    seed_sea_life(&mut world, p);
    seed_civilizations(&mut world, p);
    world.grid.mark_all_dirty();
    world
}

/// Land, climate and plants, with nobody on them yet; gives back how warm
/// each tile is.
fn landscape(g: &mut Grid, p: &GenParams, rng: &mut Rng) -> Vec<u8> {
    shape_land(g, p);
    let warmth = climate(g, p);
    vegetation(g, p, rng);
    g.compute_regions();
    warmth
}

/// The map these settings give, drawn at most `width` tiles wide: the same
/// coasts and climates as the real one, at a fraction of the work.
pub fn preview(p: &GenParams, width: i32) -> Grid {
    let w = p.width.min(width).max(8);
    let mut g = Grid::new(w, (p.height * w / p.width).max(6));
    landscape(&mut g, p, &mut Rng::new(p.seed));
    g
}

fn shape_land(g: &mut Grid, p: &GenParams) {
    let base = Noise::new(p.seed);
    let ridges = Noise::new(p.seed ^ 0xA5A5_A5A5);
    let warp = Noise::new(p.seed ^ 0x5151_5151);
    let (freq, land) = (p.shape.lay().0, p.land_share());
    let (wf, hf) = (g.w as f32, g.h as f32);
    if p.shape == MapShape::Blank {
        // open sea, not too deep for the land to be raised from it
        for y in 0..g.h {
            for x in 0..g.w {
                let i = g.idx(x, y);
                g.height[i] = (46.0 + base.fbm(x as f32 / wf * freq, y as f32 / wf * freq, 3) * 24.0).clamp(20.0, H_SHALLOW as f32 - 2.0) as u8;
            }
        }
        return;
    }
    // with much land about, the edge of the map needs help to stay sea
    let crowded = p.dial(Dial::Land) > NORMAL as usize || matches!(p.shape, MapShape::Twins | MapShape::InnerSea | MapShape::Lakes);
    let tilt = hash2(p.seed as i32, (p.seed >> 32) as i32, 0x71) as f32 / u32::MAX as f32 * 1.2 - 0.6;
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
            let shore = smoothstep(0.7, 1.0, ex.max(ey)) * 0.9;
            // the same from the centre, bent so that no outline is a plain figure
            let (bx, by) = ((x as f32 / wf - 0.5) * 2.0 + wx * 3.2, (y as f32 / hf - 0.5) * 2.0 + wy * 3.2);
            match p.shape {
                MapShape::Pangea => {
                    let d = (ex * ex + ey * ey).sqrt();
                    v += 0.35 - smoothstep(0.15, 0.95, d) * 1.1;
                }
                MapShape::Twins => {
                    // the ocean runs aslant, a different way in every world
                    let side = (bx + by * tilt).abs();
                    let d = (((side - 0.56) / 0.46).powi(2) + (by / 1.05).powi(2)).sqrt();
                    v = v * 1.25 + 0.25 - smoothstep(0.3, 1.15, d) * 0.8 - (1.0 - smoothstep(0.08, 0.3, side)) * 1.5 - shore;
                }
                MapShape::InnerSea => {
                    let d = (bx * bx + by * by).sqrt();
                    let sea = 1.0 - smoothstep(0.22, 0.55, d);
                    v = v * 1.2 + 0.3 - sea * 1.5 - smoothstep(0.72, 1.15, d) * 0.9 - shore;
                }
                // lakes are hollows of their own, finer than the coasts
                MapShape::Lakes => {
                    let d = (bx * bx * 0.75 + by * by * 0.75).sqrt();
                    let hollow = ridges.fbm(nx * 7.0 + 21.0, ny * 7.0 + 13.0, 3);
                    v = v * 0.6 + 0.2 - smoothstep(0.1, 0.26, hollow) * 2.6 - smoothstep(0.85, 1.15, d) * 1.6 - shore;
                }
                _ => v -= shore,
            }
            if crowded {
                v -= smoothstep(0.95, 1.0, ex.max(ey)) * 4.0;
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
    let relief = p.dial(Dial::Relief);
    for i in 0..g.len() {
        let rank = sorted.partition_point(|&v| v < raw[i]) as f32 / n;
        g.height[i] = if rank < water { water_height(rank / water) } else { land_height(rise((rank - water) / land, relief)) };
    }
}

/// Share of the land that is beach, whatever the relief.
const BEACH: f32 = 0.05;

/// Bends the ranking of heights so that more or less of the land is high.
fn rise(p: f32, relief: usize) -> f32 {
    if p <= BEACH || relief == NORMAL as usize {
        return p;
    }
    let t = (p - BEACH) / (1.0 - BEACH);
    BEACH + (1.0 - BEACH) * [t * 0.62, t.powf(1.7), t, t.powf(0.72), t.powf(0.5)][relief]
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

fn climate(g: &mut Grid, p: &GenParams) -> Vec<u8> {
    let mut heat = vec![0u8; g.len()];
    let seed = p.seed;
    let warmth = [-0.38, -0.18, 0.0, 0.16, 0.32][p.dial(Dial::Warmth)];
    let wetness = [-0.3, -0.14, 0.0, 0.13, 0.27][p.dial(Dial::Wetness)];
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
            let temp = (0.85 - lat * 0.6 + tn.fbm(nx * 3.0, ny * 3.0, 3) * 0.55 - elev * 0.5 + warmth).clamp(0.0, 1.0);
            let moist = (0.5 + mn.fbm(nx * 3.5 + 11.0, ny * 3.5 - 4.0, 4) * 0.9 + wetness).clamp(0.0, 1.0);
            g.moisture[i] = (moist * 255.0) as u8;
            heat[i] = (temp * 255.0).round() as u8;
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
    heat
}

fn vegetation(g: &mut Grid, p: &GenParams, rng: &mut Rng) {
    let fnz = Noise::new(p.seed ^ 0xF0F0);
    let sparse = [0.5, 0.18, 0.0, -0.16, -0.36][p.dial(Dial::Woods)];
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
            if forest > threshold + sparse && rng.chance(0.8) {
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

/// How many beasts there are to begin with, against the usual.
fn plenty(p: &GenParams) -> f32 {
    [0.0, 0.4, 1.0, 1.6, 2.2][p.dial(Dial::Beasts)]
}

fn seed_animals(w: &mut World, p: &GenParams) {
    let area = (w.grid.w * w.grid.h) as f32 * plenty(p);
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
fn seed_sea_life(w: &mut World, p: &GenParams) {
    let water = (w.grid.len() as u32).saturating_sub(w.grid.land) as f32 * plenty(p);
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

fn seed_civilizations(w: &mut World, p: &GenParams) {
    for (k, sp) in species::SAPIENTS.into_iter().enumerate() {
        if p.peoples & 1 << k == 0 {
            continue;
        }
        let def = species::def(sp);
        for _ in 0..p.dial(Dial::Groups) {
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
            for step in 0..DIAL_STEPS {
                let p = GenParams { shape, ..GenParams::bare(128, 96, 9) }.with(Dial::Land, step);
                let g = generate(&p).grid;
                let land = (0..g.len()).filter(|&i| !g.terrain_i(i).is_water()).count() as f32 / g.len() as f32;
                assert!((land - p.land_share()).abs() < 0.03, "{shape:?} at {step}: land {land}");
                // the map border is always sea
                assert!([(0, 0), (127, 0), (0, 95), (127, 95)].iter().all(|&(x, y)| g.terrain(x, y).is_water()));
            }
        }
        assert_eq!(GenParams { shape: MapShape::Blank, ..Default::default() }.land_share(), 0.0);
        assert_eq!(GenParams::default().land_share(), 0.42);
    }

    /// Sizes of the lands one can walk across, the largest first.
    fn lands(g: &Grid) -> Vec<usize> {
        let mut n = std::collections::HashMap::new();
        for i in (0..g.len()).filter(|&i| g.region[i] != 0) {
            *n.entry(g.region[i]).or_insert(0) += 1;
        }
        let mut sizes: Vec<usize> = n.into_values().collect();
        sizes.sort_by(|a, b| b.cmp(a));
        sizes
    }

    #[test]
    fn every_shape_lives_up_to_its_name() {
        const WORLDS: u64 = 12;
        let (mut twins, mut seas, mut lakes) = (0, 0, 0);
        for seed in 1..=WORLDS {
            let of = |shape| generate(&GenParams { shape, ..GenParams::bare(128, 96, seed) }).grid;
            // two lands with no way on foot between them, and little else
            let l = lands(&of(MapShape::Twins));
            twins += (l.len() > 1 && l[1] * 3 > l[0] && (l[0] + l[1]) * 10 > l.iter().sum::<usize>() * 9) as u64;
            // water in the middle, and land all around it
            let g = of(MapShape::InnerSea);
            let land = |x: i32, y: i32| g.count_around(x, y, 10, |i| !g.is_water_i(i)) > 60;
            let ring = [(24, 48), (104, 48), (64, 17), (64, 79)].iter().filter(|p| land(p.0, p.1)).count();
            seas += (g.terrain(64, 48).is_water() && ring >= 3) as u64;
            // waters that do not touch the edge of the map
            let g = of(MapShape::Lakes);
            let ocean = g.sea[0];
            let ponds: std::collections::HashSet<u32> = (0..g.len()).filter(|&i| g.is_water_i(i) && g.sea[i] != ocean && g.sea_size_at(i) >= 12).map(|i| g.sea[i]).collect();
            lakes += (ponds.len() >= 4) as u64;
        }
        assert!(twins >= WORLDS - 1 && seas >= WORLDS - 1 && lakes >= WORLDS - 1, "twins {twins}, inner seas {seas}, lakes {lakes} of {WORLDS}");
    }

    #[test]
    fn dials_turn_the_world_their_way() {
        let share = |d: Dial, step: u8, f: &dyn Fn(&Grid, usize) -> bool| {
            let mut n = 0.0;
            for seed in 1..=6 {
                let g = generate(&GenParams::bare(128, 96, seed).with(d, step)).grid;
                let land: Vec<usize> = (0..g.len()).filter(|&i| !g.is_water_i(i)).collect();
                n += land.iter().filter(|&&i| f(&g, i)).count() as f32 / land.len() as f32 / 6.0;
            }
            n
        };
        let rises = |d: Dial, what: &str, f: &dyn Fn(&Grid, usize) -> bool| {
            let s: Vec<f32> = (0..DIAL_STEPS).map(|k| share(d, k, f)).collect();
            assert!(s.windows(2).all(|p| p[0] < p[1]), "{what}: {s:?}");
        };
        rises(Dial::Relief, "heights", &|g, i| matches!(g.terrain_i(i), Terrain::Hills | Terrain::Mountain | Terrain::Peak));
        rises(Dial::Warmth, "lands without frost", &|g, i| g.biome[i] != Biome::Cold);
        rises(Dial::Wetness, "jungles and marshes", &|g, i| matches!(g.biome[i], Biome::Lush | Biome::Marsh));
        rises(Dial::Woods, "trees", &|g, i| g.flora[i] == Flora::Tree);
        // even flat worlds keep their beaches
        assert!(share(Dial::Relief, 4, &|g, i| g.terrain_i(i) == Terrain::Sand) > 0.03);
    }

    #[test]
    fn only_the_chosen_come() {
        let base = GenParams { width: 128, height: 96, seed: 5, ..Default::default() };
        let count = |p: &GenParams| {
            let w = generate(p);
            let n = |sp: SpeciesId| w.units.iter().filter(|u| u.species == sp).count();
            let beasts = w.units.iter().filter(|u| !species::is_sapient(u.species)).count();
            (species::SAPIENTS.map(n), beasts)
        };
        let (usual, beasts) = count(&base);
        assert!(usual.iter().all(|&n| n > 4) && beasts > 50);
        let mut p = base.clone();
        p.adjust("peoples=nívalos+humanos,groups=4,beasts=0").unwrap();
        let (some, none) = count(&p);
        assert!(some[0] >= 12 && some[4] >= 12 && some.iter().filter(|&&n| n == 0).count() == 4, "{some:?}");
        assert_eq!(none, 0);
        assert!(count(&base.clone().with(Dial::Beasts, 4)).1 > beasts * 3 / 2);
        assert_eq!(count(&base.clone().with(Dial::Groups, 0)).0, [0; 6]);
        for bad in ["land", "land=5", "land=x", "moon=1", "peoples=gnomos"] {
            assert!(p.adjust(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_blank_world_is_only_sea_and_still_turns() {
        let mut w = generate(&GenParams { width: 96, height: 64, shape: MapShape::Blank, ..Default::default() });
        assert!((0..w.grid.len()).all(|i| w.grid.is_water_i(i)));
        assert!(w.units.iter().all(|u| species::swims(u.species)), "only the creatures of the sea");
        w.step_days(200);
        // land raised from it can be lived on
        crate::powers::apply(&mut w, crate::powers::Power::Paint(Terrain::Land), 48, 32, 12);
        w.step_days(5);
        assert!(w.spawn_unit(species::HUMAN, 48, 32, 20.0).is_some());
    }

    #[test]
    fn the_preview_shows_the_map_to_come() {
        for shape in MapShape::ALL {
            let p = GenParams { shape, ..GenParams::bare(256, 192, 3) };
            let (small, full) = (preview(&p, 128), generate(&p).grid);
            assert_eq!((small.w, small.h), (128, 96));
            let same = (0..small.h).flat_map(|y| (0..small.w).map(move |x| (x, y))).filter(|&(x, y)| small.terrain(x, y).is_water() == full.terrain(x * 2, y * 2).is_water()).count();
            assert!(same as f32 > 0.96 * small.len() as f32, "{shape:?}: {same}");
        }
        assert_eq!(preview(&GenParams::bare(96, 72, 3), 144).w, 96, "small worlds are shown as they are");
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
            let w = World::new(&GenParams::bare(256, 192, seed));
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
