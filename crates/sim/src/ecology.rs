//! Living landscape: plant growth (random tile ticks), lava flows and fire.

use crate::civ;
use crate::era;
use crate::geology::{self, Mineral};
use crate::laws::Law;
use crate::grid::Grid;
use crate::noise::smoothstep;
use crate::season;
use crate::terrain::*;
use crate::world::World;

pub const NEIGHBORS8: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// Every step: lava flows and fire spreads.
pub fn update(w: &mut World) {
    update_lava(w);
    update_fire(w);
}

/// Every day: plants grow and scars heal.
pub fn update_day(w: &mut World) {
    random_ticks(w);
}

/// Like a slow heartbeat: a few random tiles a day get to grow or decay.
fn random_ticks(w: &mut World) {
    let n = (w.grid.len() / 256).max(8);
    let len = w.grid.len() as u32;
    for _ in 0..n {
        let i = w.rng.below(len) as usize;
        tick_tile(w, i);
    }
}

fn tick_tile(w: &mut World, i: usize) {
    let era_growth = era::def(w.era.era).growth;
    let season = season::of(w);
    let plants = w.laws.get(Law::PlantGrowth);
    let forests = w.laws.get(Law::ForestSpread);
    let g = &mut w.grid;
    let growth = era_growth * season::growth(season, g.biome[i]);
    let rng = &mut w.rng;
    match g.surface[i] {
        Surface::Lava => return,
        Surface::Ash => {
            g.surface_timer[i] = g.surface_timer[i].saturating_add(1);
            if g.surface_timer[i] >= 3 {
                g.surface[i] = Surface::Natural;
                g.surface_timer[i] = 0;
                g.mark_dirty_i(i);
            }
            return;
        }
        Surface::Farmland => {
            if g.owner[i] == 0 {
                // abandoned fields slowly return to the wild
                g.surface_timer[i] = g.surface_timer[i].saturating_add(1);
                if g.surface_timer[i] >= 4 {
                    g.surface[i] = Surface::Natural;
                    g.surface_timer[i] = 0;
                    g.flora[i] = Flora::None;
                    g.mark_dirty_i(i);
                }
            } else {
                g.surface_timer[i] = 0;
                if g.flora[i] == Flora::Crop && g.flora_stage[i] < 3 && plants && rng.chance(0.25 * growth) {
                    g.flora_stage[i] += 1;
                    g.mark_dirty_i(i);
                }
            }
            return;
        }
        Surface::Road | Surface::Paved | Surface::Bridge | Surface::StoneBridge => {
            if crate::roads::weather(g, i) && g.is_water_i(i) {
                w.regions_dirty = true;
            }
            return;
        }
        // nothing grows on walls or in trenches
        Surface::Wall | Surface::Palisade | Surface::Ditch => return,
        Surface::Natural => {}
    }

    let t = g.terrain_i(i);
    if !plants || !matches!(t, Terrain::Land | Terrain::Hills) || g.building[i] != 0 || g.lode[i] != 0 || g.fire[i] > 0 {
        return;
    }
    let (x, y) = g.xy(i);
    let fert = g.biome[i].fertility() * if t == Terrain::Hills { 0.7 } else { 1.0 } * growth;
    let moist = g.moisture[i] as f32 / 255.0;
    match g.flora[i] {
        Flora::None => {
            if rng.chance(0.5 * fert) {
                g.flora[i] = Flora::Grass;
                g.flora_stage[i] = 1;
                g.mark_dirty_i(i);
            }
        }
        Flora::Grass => {
            if g.flora_stage[i] < 3 && rng.chance(0.6 * fert) {
                g.flora_stage[i] += 1;
                g.mark_dirty_i(i);
            } else {
                let trees = g.count_around(x, y, 2, |j| g.flora[j] == Flora::Tree);
                let mut p = if trees > 0 { 0.12 } else { 0.0015 } * fert * smoothstep(0.3, 0.6, moist) * g.biome[i].woods();
                if trees >= 9 {
                    p *= 0.25;
                }
                if forests && rng.chance(p) {
                    g.flora[i] = Flora::Sapling;
                    g.flora_stage[i] = 0;
                    g.mark_dirty_i(i);
                } else if rng.chance(0.003 * fert * g.biome[i].berries()) {
                    g.flora[i] = Flora::Bush;
                    g.flora_stage[i] = 0;
                    g.mark_dirty_i(i);
                }
            }
        }
        Flora::Bush => {
            // tended orchards inside a settlement ripen faster
            let tended = g.owner[i] != 0;
            if g.flora_stage[i] < 3 && rng.chance(if tended { 1.0 } else { 0.7 } * growth) {
                g.flora_stage[i] = (g.flora_stage[i] + if tended { 2 } else { 1 }).min(3);
                g.mark_dirty_i(i);
            }
        }
        Flora::Sapling => {
            if rng.chance(0.6 * growth) {
                g.flora_stage[i] += 1;
                if g.flora_stage[i] >= 3 {
                    g.flora[i] = Flora::Tree;
                    g.flora_stage[i] = 0;
                }
                g.mark_dirty_i(i);
            }
        }
        Flora::Tree => {
            if g.flora_stage[i] < 2 {
                if rng.chance(0.3 * growth) {
                    g.flora_stage[i] += 1;
                    g.mark_dirty_i(i);
                }
            } else if rng.chance(0.025) {
                g.flora[i] = Flora::Grass;
                g.flora_stage[i] = 1;
                g.mark_dirty_i(i);
            }
        }
        Flora::Crop => {
            // stray crop outside farmland
            g.flora[i] = Flora::Grass;
            g.flora_stage[i] = 1;
            g.mark_dirty_i(i);
        }
    }
}

/// Turns a tile into molten lava.
pub fn set_lava(w: &mut World, i: usize, timer: u8) {
    let t = w.grid.terrain_i(i);
    if t.is_water() || w.grid.surface[i] == Surface::Lava {
        return;
    }
    let b = w.grid.building[i];
    if b != 0 {
        civ::destroy_building(w, b - 1);
    }
    let g = &mut w.grid;
    g.surface[i] = Surface::Lava;
    g.surface_timer[i] = timer;
    g.flora[i] = Flora::None;
    g.flora_stage[i] = 0;
    g.fire[i] = 0;
    g.mark_dirty_i(i);
    w.lava.push(i as u32);
    w.regions_dirty = true;
}

fn update_lava(w: &mut World) {
    if w.tick % 6 != 0 || w.lava.is_empty() {
        return;
    }
    let mut spawned: Vec<(usize, u8)> = Vec::new();
    let mut k = 0;
    while k < w.lava.len() {
        let i = w.lava[k] as usize;
        if w.grid.surface[i] != Surface::Lava {
            w.lava.swap_remove(k);
            continue;
        }
        let timer = w.grid.surface_timer[i].saturating_add(1);
        w.grid.surface_timer[i] = timer;
        let (x, y) = w.grid.xy(i);
        let mut near_water = false;
        for (dx, dy) in NEIGHBORS8 {
            let (nx, ny) = (x + dx, y + dy);
            if !w.grid.in_bounds(nx, ny) {
                continue;
            }
            let n = w.grid.idx(nx, ny);
            let t = w.grid.terrain_i(n);
            if t.is_water() {
                near_water = true;
                continue;
            }
            // stone walls and lava itself hold the flow
            if matches!(w.grid.surface[n], Surface::Lava | Surface::Wall) {
                continue;
            }
            if w.rng.chance(0.3) {
                ignite(&mut w.grid, &mut w.fires, n);
            }
            // young lava runs downhill
            if timer < 6 && t != Terrain::Peak && w.grid.height[n] <= w.grid.height[i].saturating_add(3) && w.rng.chance(0.12) {
                spawned.push((n, timer + 2));
            }
        }
        if near_water || timer >= 40 {
            // cooled into dark rock that slowly weathers back into soil
            let g = &mut w.grid;
            g.surface[i] = Surface::Ash;
            g.surface_timer[i] = 0;
            g.mark_dirty_i(i);
            w.regions_dirty = true;
            w.lava.swap_remove(k);
            // now and then the fire leaves riches behind
            if w.rng.chance(0.012) {
                let m = if w.rng.chance(0.5) { Mineral::Gems } else { Mineral::Iron };
                geology::bury(w, i, m);
            }
            continue;
        }
        k += 1;
    }
    for (n, t) in spawned {
        set_lava(w, n, t);
    }
}

pub fn burn_time(g: &Grid, i: usize) -> u8 {
    match g.surface[i] {
        Surface::Bridge => return 45,
        Surface::Palisade => return 50,
        Surface::Wall | Surface::Ditch => return 0,
        _ => {}
    }
    if g.surface[i] == Surface::Lava || g.terrain_i(i).is_water() {
        return 0;
    }
    if g.building[i] != 0 {
        return 90;
    }
    match g.flora[i] {
        Flora::Tree => 40,
        Flora::Sapling | Flora::Bush => 18,
        Flora::Grass => 4 + 3 * g.flora_stage[i],
        Flora::Crop => 12,
        Flora::None => 0,
    }
}

fn spread_chance(g: &Grid, i: usize) -> f32 {
    if g.fire[i] > 0 || g.surface[i] == Surface::Lava {
        return 0.0;
    }
    let base = if g.building[i] != 0 {
        // a burnt-out shell has nothing left to feed the flames
        if g.surface[i] == Surface::Ash { 0.0 } else { 0.035 }
    } else if g.surface[i] == Surface::Bridge {
        0.035
    } else if g.surface[i] == Surface::Palisade {
        0.04
    } else if matches!(g.surface[i], Surface::Wall | Surface::Ditch) {
        0.0
    } else {
        match g.flora[i] {
            Flora::Tree => 0.045,
            Flora::Sapling | Flora::Bush => 0.035,
            // sparse grass barely carries a fire; lush meadows do
            Flora::Grass => 0.003 * (1 + g.flora_stage[i]) as f32,
            Flora::Crop => 0.04,
            Flora::None => 0.0,
        }
    };
    base * g.biome[i].tinder()
}

/// Sets a tile on fire if it has anything to burn.
pub fn ignite(g: &mut Grid, fires: &mut Vec<u32>, i: usize) -> bool {
    if g.fire[i] > 0 {
        return false;
    }
    let t = burn_time(g, i);
    if t == 0 {
        return false;
    }
    g.fire[i] = t;
    fires.push(i as u32);
    g.mark_dirty_i(i);
    true
}

fn burn_out(g: &mut Grid, i: usize) {
    g.fire[i] = 0;
    g.flora[i] = Flora::None;
    g.flora_stage[i] = 0;
    if matches!(g.terrain_i(i), Terrain::Land | Terrain::Hills | Terrain::Sand) || g.surface[i] == Surface::Palisade {
        g.surface[i] = Surface::Ash;
        g.surface_timer[i] = 0;
    } else if g.surface[i] == Surface::Bridge {
        crate::roads::collapse(g, i);
    }
    g.mark_dirty_i(i);
}

fn update_fire(w: &mut World) {
    if w.fires.is_empty() {
        return;
    }
    let spreading = w.laws.get(Law::FireSpread);
    let heat = era::def(w.era.era).fire * season::fire(season::of(w));
    let mut lit: Vec<u32> = Vec::new();
    let mut k = 0;
    while k < w.fires.len() {
        let i = w.fires[k] as usize;
        let f = w.grid.fire[i];
        if f == 0 {
            // put out by rain or water
            w.fires.swap_remove(k);
            continue;
        }
        let f = f - 1;
        w.grid.fire[i] = f;
        let b = w.grid.building[i];
        if b != 0 && w.tick % 2 == 0 {
            civ::damage_building(w, b - 1, 1);
        }
        if f == 0 {
            let bridge = w.grid.surface[i].is_bridge() || w.grid.surface[i].blocks();
            burn_out(&mut w.grid, i);
            w.regions_dirty |= bridge;
            w.fires.swap_remove(k);
            continue;
        }
        let (x, y) = w.grid.xy(i);
        for (dx, dy) in NEIGHBORS8 {
            let (nx, ny) = (x + dx, y + dy);
            if !spreading || !w.grid.in_bounds(nx, ny) {
                continue;
            }
            let n = w.grid.idx(nx, ny);
            let diagonal = dx != 0 && dy != 0;
            let p = spread_chance(&w.grid, n) * if diagonal { 0.5 } else { 1.0 } * heat;
            if p > 0.0 && w.rng.chance(p) {
                ignite(&mut w.grid, &mut lit, n);
            }
        }
        k += 1;
    }
    w.fires.extend(lit);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn forest_fire_spreads_and_burns_out() {
        let mut w = World::empty(40, 40, 1);
        w.grid.height.fill(H_LAND + 20);
        w.grid.flora.fill(Flora::Tree);
        w.grid.compute_regions();
        let i = w.grid.idx(20, 20);
        assert!(ignite(&mut w.grid, &mut w.fires, i));
        for _ in 0..30 {
            w.step();
        }
        let burning = w.grid.fire.iter().filter(|&&f| f > 0).count();
        assert!(burning > 3, "fire should spread through a forest, got {burning}");
        for _ in 0..3000 {
            w.step();
        }
        assert!(w.fires.is_empty(), "fire must eventually burn out");
        let ash = w.grid.surface.iter().filter(|&&s| s == Surface::Ash).count();
        let trees = w.grid.flora.iter().filter(|&&f| f == Flora::Tree).count();
        assert!(ash + trees < w.grid.len(), "burnt ground recovers over time");
    }
}
