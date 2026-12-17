//! Bakes the tile map into textures: detailed chunks (4 texels per tile)
//! for close views, a one-texel-per-tile overview for far ones, and
//! matching translucent overlays that paint realm territories.

use macroquad::prelude::*;
use orbis_sim::World;
use orbis_sim::grid::{CHUNK, Grid};
use orbis_sim::rng::hash2;
use orbis_sim::terrain::*;

use crate::camera::Camera;
use crate::palette::{KINGDOM, SPECIES};
use crate::sky::Look;

/// Texels per tile side in the detailed map.
pub const TILE_TEX: i32 = 4;

pub type Rgb = [f32; 3];

#[inline]
fn hex(h: u32) -> Rgb {
    [((h >> 16) & 255) as f32, ((h >> 8) & 255) as f32, (h & 255) as f32]
}

#[inline]
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

#[inline]
fn mul(a: Rgb, k: f32) -> Rgb {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[inline]
fn px(c: Rgb) -> [u8; 4] {
    [c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8, 255]
}

#[inline]
fn rgb(p: [u8; 4]) -> Rgb {
    [p[0] as f32, p[1] as f32, p[2] as f32]
}

const DEEP_DARK: u32 = 0x153060;
const DEEP_LIGHT: u32 = 0x285c96;
const SHALLOW_DARK: u32 = 0x3478b0;
const SHALLOW_LIGHT: u32 = 0x5cb2cc;
const FOAM: u32 = 0xc2eaf0;
/// Colours by biome, in the order of orbis_sim::terrain::Biome.
type PerBiome<T> = [T; Biome::COUNT];
const SAND: PerBiome<u32> = [0xe0cf8f, 0xe4c27c, 0xd8d6c0, 0xdccc8a, 0xb0a274, 0xe0c47e, 0xe6d3a6, 0xb8b8c8];
const SOIL: PerBiome<u32> = [0x8a6a42, 0xc49a5c, 0x8e8a7e, 0x6e5a38, 0x54482e, 0xa8783e, 0x8a6648, 0x4e4668];
const GRASS: PerBiome<[u32; 3]> = [
    [0x86b24e, 0x69a440, 0x519236],
    [0xc0b25c, 0xaca852, 0x969c48],
    [0xb0c6ae, 0x98b89c, 0x82a88c],
    [0x64ac44, 0x4e9e3c, 0x3c8e36],
    [0x7c8a48, 0x66783c, 0x546a36],
    [0xd2b858, 0xc6a846, 0xb8983a],
    [0x9cc45e, 0x86b650, 0x74a848],
    [0x5a9a8c, 0x46877e, 0x3a766f],
];
const HILL_TINT: PerBiome<u32> = [0x76844a, 0xa8865a, 0xc4ccc8, 0x4c7838, 0x5e6a3a, 0xa08040, 0x8a9a5a, 0x4a6a7a];
const ROCK: PerBiome<u32> = [0x8a8078, 0x9c806a, 0x9ca2aa, 0x7a786e, 0x6e7064, 0x9a7e5e, 0x948a84, 0x64648a];
/// Standing water between the reeds, fallen petals, and the sparks of the
/// glowing woods.
const PUDDLE: [u32; 2] = [0x3e5a50, 0x56786a];
const PETALS: [u32; 3] = [0xf6c0d4, 0xf0a0c0, 0xfbe4ec];
const SPARKS: [u32; 2] = [0x8af0f0, 0xb896f4];
const SNOW: u32 = 0xf0f4f7;
const SNOW_SHADE: u32 = 0xbac6d6;
const LAVA: [u32; 4] = [0xf05a1e, 0xff9a2e, 0xffd860, 0x7a2412];
const ASH: [u32; 3] = [0x4a4542, 0x36322f, 0xa83c1c];
const FARM_SOIL: u32 = 0x7d5433;
const FARM_FURROW: u32 = 0x5e3e28;
const CROP: [u32; 4] = [0x7dbb4a, 0x62a83c, 0xb0b84a, 0xe8c64a];
/// Beds of seaweed, by stage, and the floating ropes they hang from.
const KELP: [u32; 4] = [0x2c8a50, 0x1f7238, 0x3a6a1c, 0x8a7a18];
const KELP_ROPE: u32 = 0xd8c090;
const PLAZA: u32 = 0xa08058;
const TRACK: [u32; 4] = [0xcca66e, 0xc49c64, 0xb88e58, 0xd6b27c];
const PAVING: [u32; 4] = [0xd8d4cc, 0xc8c4bc, 0xaeaaa2, 0xe4e0d8];
const PLANKS: [u32; 4] = [0xb98a54, 0xa67846, 0xc49660, 0x986b3c];
const RAIL: u32 = 0x5e3f24;
const PARAPET: u32 = 0x77747c;
const FLOWERS: [u32; 4] = [0xf6f2e4, 0xf4d24a, 0xea82aa, 0xa884e4];
const TREE_TOP: PerBiome<u32> = [0x2f7430, 0x6a8a30, 0x2e6a4c, 0x2f8a3a, 0x4e6a34, 0x8a9a3a, 0xe89ab8, 0x58b8cc];
const ROOF: u32 = 0xa0502e;
const FIRE: u32 = 0xff7a28;
/// Lodes from afar, in the order of orbis_sim::geology::MINERALS.
const LODE: [u32; 4] = [0xb0502e, 0xffd030, 0xf4f6fc, 0xe850b8];
// the seasons: autumn grass by biome, winter's sleeping grass, ice
const AUTUMN_GRASS: PerBiome<u32> = [0xb89c44, 0xc0b25c, 0xa8a070, 0x8aa040, 0x8a8044, 0xc0a04a, 0xb8a04c, 0x4a8a84];
const AUTUMN_AMOUNT: PerBiome<f32> = [0.55, 0.0, 0.35, 0.15, 0.3, 0.2, 0.4, 0.0];
const DORMANT: u32 = 0x8c8a62;
const AUTUMN_TREES: u32 = 0xd0782c;
const ICE: u32 = 0xd4ecf4;
const ICE_SHADE: u32 = 0xa4c8dc;
const ICE_CRACK: u32 = 0x86b4cc;
/// Ice about to give way: grey and wet.
const ICE_THIN: u32 = 0x8fb4c4;
/// Walls drawn by the gods: stones, mortar and the shaded face.
const WALL: [u32; 4] = [0xb8b4ac, 0xa29e96, 0x86827a, 0x5e5a54];
/// Stakes of a palisade: lit side, shaded side, the gaps, the sharpened tips.
const STAKES: [u32; 4] = [0xa87a48, 0x845a32, 0x4a3420, 0xc8a06a];
/// A trench: the lips of dug earth, its sides and its dark bottom.
const DITCH: [u32; 3] = [0x7a5a3c, 0x54402c, 0x30241a];

/// Hills get a little mound per tile, lit from the top-left.
const MOUND: [f32; 16] = [1.05, 1.08, 1.05, 1.0, 1.05, 1.06, 1.02, 0.97, 1.0, 1.0, 0.97, 0.94, 0.95, 0.94, 0.93, 0.92];
/// Mountains get a sharper ridge.
const RIDGE: [f32; 16] = [1.08, 1.06, 1.0, 0.95, 1.06, 1.0, 0.96, 0.92, 1.0, 0.96, 0.92, 0.9, 0.95, 0.92, 0.9, 0.88];

/// Two tones that stand for a biome in the toolbar.
pub fn biome_swatch(b: Biome) -> (u32, u32) {
    (GRASS[b as usize][1], SOIL[b as usize])
}

fn hillshade(g: &Grid, x: i32, y: i32) -> f32 {
    let h = |dx: i32, dy: i32| {
        let (xx, yy) = ((x + dx).clamp(0, g.w - 1), (y + dy).clamp(0, g.h - 1));
        g.height[g.idx(xx, yy)] as f32
    };
    let s = (h(1, 0) - h(-1, 0) + h(0, 1) - h(0, -1)) * 0.006;
    1.0 + s.clamp(-0.2, 0.2)
}

/// Snow settles on the texels whose own noise falls under `cover`, so it
/// spreads in patches as the winter deepens.
fn snow_over(out: &mut [[u8; 4]; 16], cover: f32, shade: f32, noise: impl Fn(i32, i32) -> u32) {
    if cover <= 0.0 {
        return;
    }
    for k in 0..16 {
        let n = noise(k % 4, k / 4);
        if ((n >> 4) % 64) as f32 / 64.0 < cover {
            let c = if n % 5 == 0 { hex(SNOW_SHADE) } else { hex(SNOW) };
            out[k as usize] = px(mul(c, shade.clamp(0.9, 1.04)));
        }
    }
}

/// A road over the tile: a strip from the middle towards each neighbour it
/// goes on to, cutting the corner where it runs aslant.
fn road_over(g: &Grid, x: i32, y: i32, snow: f32, shade: f32, noise: impl Fn(i32, i32) -> u32, out: &mut [[u8; 4]; 16]) {
    let on = |dx: i32, dy: i32| {
        let (nx, ny) = (x + dx, y + dy);
        g.in_bounds(nx, ny) && {
            let j = g.idx(nx, ny);
            g.surface[j].is_road() || g.building[j] != 0
        }
    };
    let (n, e, s, w) = (on(0, -1), on(1, 0), on(0, 1), on(-1, 0));
    let (ne, se, sw, nw) = (!n && !e && on(1, -1), !s && !e && on(1, 1), !s && !w && on(-1, 1), !n && !w && on(-1, -1));
    let tones = if g.surface[g.idx(x, y)] == Surface::Paved { PAVING } else { TRACK };
    let laid = |tx: i32, ty: i32| {
        let (mid_x, mid_y) = ((1..=2).contains(&tx), (1..=2).contains(&ty));
        // (a corner and the two texels beside it carry the slanting stretch)
        let corner = |cx: i32, cy: i32| (tx - cx).abs() + (ty - cy).abs() <= 1;
        mid_x && mid_y
            || mid_x && (ty == 0 && n || ty == 3 && s)
            || mid_y && (tx == 0 && w || tx == 3 && e)
            || ne && corner(3, 0)
            || se && corner(3, 3)
            || sw && corner(0, 3)
            || nw && corner(0, 0)
    };
    for k in 0..16 {
        let (tx, ty) = (k % 4, k / 4);
        let r = noise(tx, ty);
        if laid(tx, ty) {
            // traffic keeps it clear of snow, more or less
            if !(snow > 0.4 && r % 5 == 0) {
                out[k as usize] = px(mul(hex(tones[(r >> 3) as usize % 4]), shade));
            }
        } else if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| (0..4).contains(&(tx + dx)) && (0..4).contains(&(ty + dy)) && laid(tx + dx, ty + dy)) {
            // a worn verge sets it off from the ground
            out[k as usize] = px(mul(rgb(out[k as usize]), 0.74));
        }
    }
}

/// The deck of a bridge, its rails and the piles on its near side; None where
/// the water shows. Ships pass under it, so the scene draws it over them.
pub fn bridge_deck(g: &Grid, x: i32, y: i32) -> [Option<Rgb>; 16] {
    let stone = g.surface[g.idx(x, y)] == Surface::StoneBridge;
    let span = |dx: i32, dy: i32| g.in_bounds(x + dx, y + dy) && g.surface[g.idx(x + dx, y + dy)].is_bridge();
    let shore = |dx: i32, dy: i32| g.walkable(x + dx, y + dy) && !span(dx, dy);
    let (mut n, mut e, mut s, mut w) = (span(0, -1), span(1, 0), span(0, 1), span(-1, 0));
    // where nothing says which way it runs, it reaches for the shores
    let along = e || w || !(n || s) && (shore(1, 0) || shore(-1, 0));
    if along {
        (e, w) = (e || shore(1, 0), w || shore(-1, 0));
    }
    if n || s || !along {
        (n, s) = (n || shore(0, -1), s || shore(0, 1));
    }
    let laid = |tx: i32, ty: i32| {
        let (mid_x, mid_y) = ((1..=2).contains(&tx), (1..=2).contains(&ty));
        mid_x && mid_y || mid_x && (ty == 0 && n || ty == 3 && s) || mid_y && (tx == 0 && w || tx == 3 && e)
    };
    let inside = |tx: i32, ty: i32| (0..4).contains(&tx) && (0..4).contains(&ty) && laid(tx, ty);
    let mut out = [None; 16];
    for k in 0..16 {
        let (tx, ty) = (k % 4, k / 4);
        let (px, py) = (x * TILE_TEX + tx, y * TILE_TEX + ty);
        out[k as usize] = if laid(tx, ty) {
            // planks lie across the way
            Some(hex(if stone { PAVING[hash2(px, py, 5) as usize % 4] } else { PLANKS[hash2(if along { px } else { py }, 3, 11) as usize % 4] }))
        } else if inside(tx, ty - 1) {
            // seen from the south: piles, or arches, with the water between
            let pile = if stone { px.rem_euclid(4) < 2 } else { px.rem_euclid(2) == 0 };
            pile.then(|| mul(hex(if stone { PARAPET } else { RAIL }), 0.85))
        } else if inside(tx, ty + 1) || inside(tx - 1, ty) || inside(tx + 1, ty) {
            Some(hex(if stone { PARAPET } else { RAIL }))
        } else {
            None
        };
    }
    out
}

fn bridge_over(g: &Grid, x: i32, y: i32, out: &mut [[u8; 4]; 16]) {
    let deck = bridge_deck(g, x, y);
    for k in 0..16 {
        match deck[k] {
            Some(c) => out[k] = px(c),
            // the bridge's own shade on the water
            None if k >= 4 && deck[k - 4].is_some() => out[k] = px(mul(rgb(out[k]), 0.62)),
            None => {}
        }
    }
}

/// Walls, palisades and trenches, which join up with their neighbours of
/// the same kind.
fn works(g: &Grid, x: i32, y: i32, snow: f32, noise: impl Fn(i32, i32) -> u32, out: &mut [[u8; 4]; 16]) {
    let s = g.surface[g.idx(x, y)];
    let same = |dx: i32, dy: i32| g.in_bounds(x + dx, y + dy) && g.surface[g.idx(x + dx, y + dy)] == s;
    // a wall seen from the south shows its face where nothing of it stands in front
    let face = !same(0, 1);
    for k in 0..16i32 {
        let (tx, ty) = (k % 4, k / 4);
        let n = noise(tx, ty);
        let c = match s {
            Surface::Wall => {
                if face && ty >= 2 {
                    // the face seen from the south: two courses, joints staggered
                    let joint = tx == if ty == 2 { 1 } else { 3 };
                    mul(hex(if joint { WALL[3] } else { WALL[2] }), if ty == 3 { 0.82 } else { 1.0 })
                } else if face && ty == 0 && tx % 2 == 1 {
                    // the battlements along the top
                    hex(WALL[1])
                } else if n.is_multiple_of(5) {
                    hex(WALL[1])
                } else {
                    hex(WALL[0])
                }
            }
            Surface::Palisade => {
                if ty == 0 && face {
                    // sharpened tips against the sky
                    if tx % 2 == 0 { hex(STAKES[3]) } else { hex(STAKES[2]) }
                } else {
                    let c = if tx % 2 == 0 { hex(STAKES[0]) } else { hex(STAKES[1]) };
                    mul(c, if face && ty == 3 { 0.72 } else { 1.0 })
                }
            }
            _ => {
                // the bottom is darker the further it is from either lip
                let edge_x = (tx == 0 && !same(-1, 0)) || (tx == 3 && !same(1, 0));
                let edge_y = (ty == 0 && !same(0, -1)) || (ty == 3 && !same(0, 1));
                if edge_x || edge_y {
                    hex(DITCH[0])
                } else if ty == 1 && !same(0, -1) {
                    hex(DITCH[1])
                } else {
                    mul(hex(DITCH[2]), if n.is_multiple_of(6) { 1.2 } else { 1.0 })
                }
            }
        };
        out[k as usize] = px(c);
    }
    // snow settles on the tops, and at the bottom of the trenches
    if snow > 0.0 {
        for k in 0..16i32 {
            let n = noise(k % 4, k / 4);
            let top = match s {
                Surface::Wall => k / 4 < 3 && k / 4 != 1,
                Surface::Palisade => k / 4 == 0,
                _ => true,
            };
            if top && ((n >> 4) % 64) as f32 / 64.0 < snow * 0.7 {
                out[k as usize] = px(hex(if n.is_multiple_of(5) { SNOW_SHADE } else { SNOW }));
            }
        }
    }
}

/// The 4x4 texels of one tile, as it looks at this point of the year.
pub fn tile_texels(g: &Grid, x: i32, y: i32, seed: u32, look: &Look, out: &mut [[u8; 4]; 16]) {
    let i = g.idx(x, y);
    let t = g.terrain_i(i);
    let b = g.biome[i] as usize;
    let h = g.height[i] as f32;
    let noise = |tx: i32, ty: i32| hash2(x * TILE_TEX + tx, y * TILE_TEX + ty, seed);
    let snow = look.snow[b];

    // the ice the world has laid over the water (see orbis_sim::frost)
    if t.is_water() && g.iced(i) {
        // thin ice, at the end of the winter, is grey and cracked
        let thin = g.ice[i] < 6;
        for k in 0..16 {
            let n = noise(k % 4, k / 4);
            let c = if n % if thin { 4 } else { 13 } == 0 {
                ICE_CRACK
            } else if thin && n % 3 == 0 {
                ICE_THIN
            } else if n % 4 == 0 {
                ICE_SHADE
            } else {
                ICE
            };
            out[k as usize] = px(hex(c));
        }
        snow_over(out, (snow - 0.6) * 1.5, 1.0, noise);
        if g.surface[i].is_bridge() {
            bridge_over(g, x, y, out);
        }
        return;
    }

    if t.is_water() {
        let base = if t == Terrain::Deep {
            mix(hex(DEEP_DARK), hex(DEEP_LIGHT), (h / 70.0).powf(1.5))
        } else {
            mix(hex(SHALLOW_DARK), hex(SHALLOW_LIGHT), (h - 70.0) / 30.0)
        };
        for k in 0..16 {
            let n = noise(k % 4, k / 4);
            let c = if n % 41 == 0 {
                mix(base, hex(FOAM), 0.25)
            } else if n % 5 == 0 {
                mul(base, 0.97)
            } else {
                base
            };
            out[k as usize] = px(c);
        }
        // foam where the water meets the land
        for (edge, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            if !g.in_bounds(nx, ny) || g.terrain(nx, ny).is_water() {
                continue;
            }
            for k in 0..4 {
                let ((ex, ey), (ix, iy)) = match edge {
                    0 => ((k, 0), (k, 1)),
                    1 => ((3, k), (2, k)),
                    2 => ((k, 3), (k, 2)),
                    _ => ((0, k), (1, k)),
                };
                let o = (ey * 4 + ex) as usize;
                if noise(ex, ey) % 4 != 0 {
                    out[o] = px(mix(rgb(out[o]), hex(FOAM), 0.75));
                }
                let o = (iy * 4 + ix) as usize;
                out[o] = px(mix(rgb(out[o]), hex(SHALLOW_LIGHT), 0.35));
            }
        }
        if g.surface[i] == Surface::Farmland {
            // a bed of seaweed: fronds seen through the water, taller as they
            // grow, between the ropes that hold them
            let stage = if g.flora[i] == Flora::Crop { g.flora_stage[i].min(3) as usize } else { 0 };
            for k in 0..16usize {
                let (tx, ty) = (k % 4, k / 4);
                if ty == 0 && tx % 2 == 0 {
                    out[k] = px(hex(KELP_ROPE));
                } else if ty <= stage + 1 {
                    let c = mul(hex(KELP[stage]), if (x + y + ty as i32) % 2 == 0 { 0.85 } else { 1.0 });
                    let dense = if tx % 2 == 0 { 0.95 } else { 0.2 + 0.12 * stage as f32 };
                    out[k] = px(mix(rgb(out[k]), c, dense));
                }
            }
        } else if g.building[i] != 0 {
            // the shade under a house on stilts
            for t in out.iter_mut() {
                *t = px(mul(rgb(*t), 0.72));
            }
        }
        if g.surface[i].is_bridge() {
            bridge_over(g, x, y, out);
        }
        return;
    }

    let shade = hillshade(g, x, y);
    match g.surface[i] {
        Surface::Lava => {
            for k in 0..16 {
                let n = noise(k % 4, k / 4);
                let c = if n % 7 == 0 { LAVA[3] } else { LAVA[(n % 3) as usize] };
                out[k as usize] = px(hex(c));
            }
            return;
        }
        Surface::Ash => {
            for k in 0..16 {
                let n = noise(k % 4, k / 4);
                let c = if n % 29 == 0 && g.surface_timer[i] < 2 { ASH[2] } else { ASH[(n % 2) as usize] };
                out[k as usize] = px(mul(hex(c), shade));
            }
            return;
        }
        Surface::Farmland => {
            let crop = (g.flora[i] == Flora::Crop).then(|| g.flora_stage[i].min(3) as usize);
            for k in 0..16 {
                let (tx, ty) = (k % 4, k / 4);
                let furrow = ty % 2 == 1;
                let mut c = if furrow { hex(FARM_FURROW) } else { hex(FARM_SOIL) };
                if let (Some(s), false) = (crop, furrow) {
                    if s > 0 || tx % 2 == 0 {
                        c = hex(CROP[s]);
                        if noise(tx, ty) % 5 == 0 {
                            c = mul(c, 0.88);
                        }
                    }
                }
                out[k as usize] = px(mul(c, shade));
            }
            snow_over(out, snow, shade, noise);
            return;
        }
        Surface::Wall | Surface::Palisade | Surface::Ditch => {
            works(g, x, y, snow, noise, out);
            if g.fire[i] > 0 {
                for p in out.iter_mut() {
                    *p = px(mix(mul(rgb(*p), 0.55), hex(0x502010), 0.3));
                }
            }
            return;
        }
        _ => {}
    }
    if g.building[i] != 0 {
        for k in 0..16 {
            let n = noise(k % 4, k / 4);
            out[k as usize] = px(mul(hex(PLAZA), if n % 4 == 0 { 0.93 } else { 1.0 }));
        }
        return;
    }

    match t {
        Terrain::Sand => {
            let base = mul(hex(SAND[b]), shade);
            for k in 0..16 {
                let n = noise(k % 4, k / 4);
                let c = if n % 7 == 0 {
                    mul(base, 0.92)
                } else if n % 11 == 0 {
                    mul(base, 1.05)
                } else {
                    base
                };
                out[k as usize] = px(c);
            }
        }
        Terrain::Land | Terrain::Hills => {
            let stage = match g.flora[i] {
                Flora::Grass => g.flora_stage[i].clamp(1, 3) as usize,
                Flora::Tree | Flora::Sapling | Flora::Bush => 2,
                // grass grows along the verges
                _ if g.surface[i].is_road() => 2,
                _ => 0,
            };
            let mut base = if stage == 0 { hex(SOIL[b]) } else { hex(GRASS[b][stage - 1]) };
            if stage > 0 {
                // grass yellows in autumn and sleeps under the winter
                base = mix(base, hex(AUTUMN_GRASS[b]), look.autumn * AUTUMN_AMOUNT[b]);
                base = mix(base, hex(DORMANT), snow.min(1.0) * 0.35);
            }
            if t == Terrain::Hills {
                base = mix(base, hex(HILL_TINT[b]), 0.4);
            }
            let base = mul(base, shade);
            // a marsh tile in four is mostly water
            let pool = if hash2(x, y, seed ^ 0x9001) % 4 == 0 { 2 } else { 9 };
            let flowery = matches!(g.biome[i], Biome::Temperate | Biome::Lush) && (stage == 3 || stage == 2 && look.bloom > 0.0);
            // spring brings many more flowers
            let rarity = if look.bloom > 0.0 { 97 - (look.bloom * 70.0) as u32 } else { 97 };
            for k in 0..16 {
                let n = noise(k % 4, k / 4);
                let mut c = if n % 9 == 0 {
                    mul(base, 1.1)
                } else if n % 13 == 0 {
                    mul(base, 0.88)
                } else if n % 3 == 0 {
                    mul(base, 0.97)
                } else {
                    base
                };
                if t == Terrain::Hills {
                    c = mul(c, MOUND[k as usize]);
                }
                match g.biome[i] {
                    Biome::Marsh if t == Terrain::Land && n % pool == 0 => c = mul(hex(PUDDLE[(n >> 6) as usize & 1]), shade),
                    Biome::Blossom if stage > 0 && n % 19 == 0 => c = hex(PETALS[(n >> 6) as usize % 3]),
                    Biome::Radiant if stage > 0 && n % 31 == 0 => c = hex(SPARKS[(n >> 6) as usize & 1]),
                    _ => {}
                }
                if flowery && n % rarity == 0 {
                    c = hex(FLOWERS[(n / rarity % 4) as usize]);
                }
                if g.biome[i] == Biome::Cold && n % 7 == 0 {
                    c = mix(c, hex(SNOW), 0.6);
                }
                out[k as usize] = px(c);
            }
        }
        Terrain::Mountain => {
            let base = mul(hex(ROCK[b]), shade.powf(2.2));
            for k in 0..16 {
                let n = noise(k % 4, k / 4);
                let mut c = mul(base, RIDGE[k as usize]);
                c = match n % 9 {
                    0 => mul(c, 1.12),
                    1 | 2 => mul(c, 0.9),
                    _ => c,
                };
                if g.biome[i] == Biome::Cold && k < 6 && n % 3 != 0 {
                    c = mix(c, hex(SNOW), 0.75);
                }
                out[k as usize] = px(c);
            }
        }
        Terrain::Peak => {
            for k in 0..16 {
                let n = noise(k % 4, k / 4);
                let lit = mul(hex(SNOW), shade.powf(1.2));
                let c = mix(lit, hex(SNOW_SHADE), (1.0 - RIDGE[k as usize]) * 3.0 + if n % 5 == 0 { 0.3 } else { 0.0 });
                out[k as usize] = px(c);
            }
        }
        _ => {}
    }
    // winter: snow by biome, deeper on high ground, light on beaches
    let cover = match t {
        Terrain::Sand => snow * 0.6,
        Terrain::Hills => snow + 0.15 * snow.min(0.5) * 2.0,
        Terrain::Mountain => (snow + 0.35) * (snow > 0.0) as u8 as f32,
        _ => snow,
    };
    snow_over(out, cover, shade, noise);
    if g.surface[i].is_road() {
        road_over(g, x, y, snow, shade, noise, out);
    }

    // shadow along drops: cliffs and river banks
    if y + 1 < g.h {
        let below = g.terrain(x, y + 1);
        let cliff = (t as i32 - below as i32) >= 1 && matches!(t, Terrain::Hills | Terrain::Mountain | Terrain::Peak);
        if cliff || below.is_water() {
            for k in 12..16 {
                out[k] = px(mul(rgb(out[k]), 0.8));
            }
        }
    }
    // the shade a wall or a palisade casts on the ground below it and to its right
    let tall = |dx: i32, dy: i32| g.in_bounds(x + dx, y + dy) && matches!(g.surface[g.idx(x + dx, y + dy)], Surface::Wall | Surface::Palisade);
    if tall(0, -1) {
        for p in out.iter_mut().take(4) {
            *p = px(mul(rgb(*p), 0.62));
        }
    }
    if tall(-1, 0) {
        for k in (0..16).step_by(4) {
            out[k] = px(mul(rgb(out[k]), 0.78));
        }
    }
    if g.fire[i] > 0 {
        for p in out.iter_mut() {
            *p = px(mix(mul(rgb(*p), 0.55), hex(0x502010), 0.3));
        }
    }
}

/// Average colour of a tile plus whatever stands on it, for the far view.
fn overview_texel(g: &Grid, x: i32, y: i32, look: &Look, texels: &[[u8; 4]; 16]) -> [u8; 4] {
    let mut c = [0.0; 3];
    for p in texels {
        for k in 0..3 {
            c[k] += p[k] as f32 / 16.0;
        }
    }
    let i = g.idx(x, y);
    let b = g.biome[i] as usize;
    if g.fire[i] > 0 {
        c = mix(c, hex(FIRE), 0.75);
    } else if g.building[i] != 0 {
        c = mix(c, hex(ROOF), 0.75);
    } else if g.lode[i] != 0 {
        c = mix(c, hex(LODE[(g.lode[i] as usize - 1) % LODE.len()]), 0.7);
    } else {
        let mut top = hex(TREE_TOP[b]);
        if b == Biome::Temperate as usize {
            top = mix(top, hex(AUTUMN_TREES), look.autumn * 0.8);
        }
        top = mix(top, hex(SNOW), look.snow[b] * 0.55);
        match g.flora[i] {
            Flora::Tree => c = mix(c, top, 0.7),
            Flora::Bush | Flora::Sapling => c = mix(c, top, 0.3),
            _ => {}
        }
    }
    px(c)
}

/// A map drawn a pixel to the tile, for the dialog that makes new worlds.
pub fn picture(g: &Grid, seed: u64) -> Image {
    let (look, seed) = (Look::default(), seed as u32 ^ 0x7A11);
    let mut img = Image::gen_image_color(g.w as u16, g.h as u16, BLACK);
    let mut tex = [[0u8; 4]; 16];
    for y in 0..g.h {
        for x in 0..g.w {
            tile_texels(g, x, y, seed, &look, &mut tex);
            let o = ((y * g.w + x) * 4) as usize;
            img.bytes[o..o + 4].copy_from_slice(&overview_texel(g, x, y, &look, &tex));
        }
    }
    img
}

/// What the land is painted by when the map shows who holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MapLayer {
    #[default]
    Realms,
    Cultures,
    Faiths,
    Tongues,
    Houses,
    Peoples,
}

impl MapLayer {
    pub const ALL: [MapLayer; 6] = [MapLayer::Realms, MapLayer::Cultures, MapLayer::Faiths, MapLayer::Tongues, MapLayer::Houses, MapLayer::Peoples];

    pub fn name(self) -> &'static str {
        match self {
            MapLayer::Realms => "Reinos",
            MapLayer::Cultures => "Culturas",
            MapLayer::Faiths => "Fes",
            MapLayer::Tongues => "Lenguas",
            MapLayer::Houses => "Casas",
            MapLayer::Peoples => "Pueblos",
        }
    }
}

/// A colour for a group with no colour of its own (cultures, languages,
/// houses), the same every time.
pub fn group_color(layer: MapLayer, id: u32) -> u32 {
    KINGDOM[(id as usize * 7 + layer as usize * 3 + 1) % KINGDOM.len()]
}

/// The group each town belongs to on a layer of the map, and its colour.
pub fn town_group(w: &World, layer: MapLayer, c: &orbis_sim::civ::City) -> Option<(u32, u32)> {
    match layer {
        MapLayer::Realms => w.kingdom(c.kingdom).map(|k| (k.id, KINGDOM[k.color as usize % KINGDOM.len()])),
        MapLayer::Cultures => w.cultures.get(c.culture as usize).map(|k| (k.id, group_color(layer, k.id))),
        MapLayer::Faiths => c.religion.and_then(|r| w.religions.get(r as usize)).map(|r| (r.id, r.color)),
        MapLayer::Tongues => orbis_sim::tongue::of_city(w, c.id).map(|t| (t.id, group_color(layer, t.id))),
        MapLayer::Houses => w.kingdom(c.kingdom).and_then(|k| k.dynasty).map(|d| (d, group_color(layer, d))),
        MapLayer::Peoples => Some((c.species as u32, SPECIES[c.species as usize])),
    }
}

/// City index -> (group, colour) on the layer shown, for one bake pass.
#[derive(PartialEq)]
struct Realms {
    city: Vec<(i32, u32)>,
}

impl Realms {
    fn new(w: &World, layer: MapLayer) -> Self {
        Realms {
            city: w
                .cities
                .iter()
                .map(|c| c.as_ref().and_then(|c| town_group(w, layer, c)).map_or((-1, 0), |(g, c)| (g as i32, c)))
                .collect(),
        }
    }

    #[inline]
    fn of(&self, owner: u32) -> (i32, u32) {
        if owner == 0 { (-1, 0) } else { self.city.get(owner as usize - 1).copied().unwrap_or((-1, 0)) }
    }
}

/// Territory texels of a tile; returns the overview overlay texel.
fn overlay_texels(g: &Grid, realms: &Realms, x: i32, y: i32, out: &mut [[u8; 4]; 16]) -> [u8; 4] {
    *out = [[0; 4]; 16];
    let i = g.idx(x, y);
    let (k, c) = realms.of(g.owner[i]);
    if k < 0 {
        return [0; 4];
    }
    let rgbc = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
    let with_a = |a: u8| [rgbc[0], rgbc[1], rgbc[2], a];
    for p in out.iter_mut() {
        *p = with_a(40);
    }
    let mut border = false;
    for (edge, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
        let (nx, ny) = (x + dx, y + dy);
        let n_owner = if g.in_bounds(nx, ny) { g.owner[g.idx(nx, ny)] } else { 0 };
        let nk = realms.of(n_owner).0;
        let (outer, inner): (u8, u8) = if nk != k {
            border = true;
            (235, 110)
        } else if n_owner != g.owner[i] {
            (120, 0)
        } else {
            continue;
        };
        for m in 0..4 {
            let ((ex, ey), (ix, iy)) = match edge {
                0 => ((m, 0), (m, 1)),
                1 => ((3, m), (2, m)),
                2 => ((m, 3), (m, 2)),
                _ => ((0, m), (1, m)),
            };
            if inner == 0 && m % 2 == 1 {
                continue; // dotted line between cities of one realm
            }
            out[(ey * 4 + ex) as usize] = with_a(outer);
            if inner > 0 {
                let o = (iy * 4 + ix) as usize;
                out[o] = with_a(out[o][3].max(inner));
            }
        }
    }
    with_a(if border { 230 } else { 80 })
}

pub struct TerrainView {
    chunks_x: i32,
    chunks_y: i32,
    chunks: Vec<Texture2D>,
    overlays: Vec<Texture2D>,
    overview: Texture2D,
    overview_img: Image,
    overview_ov: Texture2D,
    overview_ov_img: Image,
    scratch: Image,
    scratch_ov: Image,
    seed: u32,
    /// The season's look the chunks are baked with.
    look: Look,
    /// When each chunk was last baked, in seconds since `clock`.
    baked: Vec<f32>,
    clock: std::time::Instant,
    /// Bake every dirty chunk on the next update, however fresh.
    rush: bool,
    /// The layer the overlays show, and the towns' groups they were baked with.
    layer: MapLayer,
    painted: Realms,
}

/// How often a chunk in view may be baked again. Plants grow somewhere in
/// nearly every chunk every day, so baking each change at once would keep
/// redrawing the whole map; nobody notices grass that is a moment late.
const FRESH_IN_VIEW: f32 = 0.4;
/// The same for chunks out of view, which only feed the minimap.
const FRESH_AWAY: f32 = 2.0;

impl TerrainView {
    /// Bakes the whole map, dressed for the world's point of the year.
    pub fn new(world: &mut World) -> Self {
        let look = Look::of(world).quantized();
        let g = &world.grid;
        let size = (CHUNK * TILE_TEX) as u16;
        let blank = Image::gen_image_color(size, size, Color::new(0.0, 0.0, 0.0, 0.0));
        let make = |img: &Image| {
            let t = Texture2D::from_image(img);
            t.set_filter(FilterMode::Nearest);
            t
        };
        let n = (g.chunks_x * g.chunks_y) as usize;
        let overview_img = Image::gen_image_color(g.w as u16, g.h as u16, Color::new(0.0, 0.0, 0.0, 1.0));
        let overview_ov_img = Image::gen_image_color(g.w as u16, g.h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
        let mut view = TerrainView {
            chunks_x: g.chunks_x,
            chunks_y: g.chunks_y,
            chunks: (0..n).map(|_| make(&blank)).collect(),
            overlays: (0..n).map(|_| make(&blank)).collect(),
            overview: make(&overview_img),
            overview_ov: make(&overview_ov_img),
            overview_img,
            overview_ov_img,
            scratch: blank.clone(),
            scratch_ov: blank,
            seed: world.seed as u32 ^ 0x7A11,
            look,
            baked: vec![f32::NEG_INFINITY; n],
            clock: std::time::Instant::now(),
            rush: true,
            layer: MapLayer::Realms,
            painted: Realms { city: Vec::new() },
        };
        world.grid.mark_all_dirty();
        view.update(world, usize::MAX, None, MapLayer::Realms);
        view
    }

    /// A new look for the season: every chunk is baked again, the visible
    /// ones first.
    pub fn set_look(&mut self, look: Look, world: &mut World) {
        if look != self.look {
            self.look = look;
            world.grid.mark_all_dirty();
        }
    }

    /// Shows the player's own changes on the next frame instead of waiting
    /// for their chunks' turn.
    pub fn rush(&mut self) {
        self.rush = true;
    }

    /// Re-bakes dirty chunks, nearest to the camera first, at most `budget`
    /// per call; a chunk baked moments ago waits a little (see FRESH_IN_VIEW).
    pub fn update(&mut self, world: &mut World, budget: usize, cam: Option<&Camera>, layer: MapLayer) {
        let realms = Realms::new(world, layer);
        if layer != self.layer {
            // another layer: everything is painted again at once
            self.layer = layer;
            self.rush = true;
            world.grid.mark_all_dirty();
        } else if realms != self.painted {
            // towns that changed hands, faith, language...: their land again
            let n = realms.city.len().max(self.painted.city.len());
            let changed: Vec<bool> = (0..n).map(|i| realms.city.get(i) != self.painted.city.get(i)).collect();
            let g = &mut world.grid;
            for y in 0..g.h {
                for x in 0..g.w {
                    let o = g.owner[g.idx(x, y)];
                    if o > 0 && changed.get(o as usize - 1).copied().unwrap_or(false) {
                        g.mark_dirty(x, y);
                    }
                }
            }
        }
        self.painted = realms;
        let now = self.clock.elapsed().as_secs_f32();
        let rush = std::mem::take(&mut self.rush) || cam.is_none();
        // chunks on screen; zoomed out, the whole map is
        let view = cam.filter(|c| c.detailed()).map(|c| {
            let (x0, y0, x1, y1) = c.view_tiles(0);
            (x0.div_euclid(CHUNK), y0.div_euclid(CHUNK), x1.div_euclid(CHUNK), y1.div_euclid(CHUNK))
        });
        let cw = self.chunks_x;
        let ripe = |c: usize| {
            let (x, y) = (c as i32 % cw, c as i32 / cw);
            let seen = view.is_none_or(|(x0, y0, x1, y1)| (x0..=x1).contains(&x) && (y0..=y1).contains(&y));
            now - self.baked[c] >= if seen { FRESH_IN_VIEW } else { FRESH_AWAY }
        };
        let mut dirty: Vec<usize> = (0..world.grid.dirty.len()).filter(|&c| world.grid.dirty[c] && (rush || ripe(c))).collect();
        if dirty.is_empty() {
            return;
        }
        if let Some(cam) = cam {
            let (cx, cy) = (cam.x / CHUNK as f32, cam.y / CHUNK as f32);
            let cw = self.chunks_x;
            dirty.sort_by_key(|&c| {
                let (x, y) = ((c as i32 % cw) as f32 + 0.5, (c as i32 / cw) as f32 + 0.5);
                ((x - cx).powi(2) + (y - cy).powi(2)) as i32
            });
        }
        let realms = std::mem::replace(&mut self.painted, Realms { city: Vec::new() });
        for &c in dirty.iter().take(budget) {
            world.grid.dirty[c] = false;
            self.baked[c] = now;
            self.bake(&world.grid, &realms, c);
        }
        self.painted = realms;
        self.overview.update(&self.overview_img);
        self.overview_ov.update(&self.overview_ov_img);
    }

    fn bake(&mut self, g: &Grid, realms: &Realms, c: usize) {
        let (ccx, ccy) = (c as i32 % self.chunks_x, c as i32 / self.chunks_x);
        let size = (CHUNK * TILE_TEX) as usize;
        self.scratch.bytes.fill(0);
        self.scratch_ov.bytes.fill(0);
        let mut tex = [[0u8; 4]; 16];
        let mut ov = [[0u8; 4]; 16];
        for ty in 0..CHUNK {
            for tx in 0..CHUNK {
                let (x, y) = (ccx * CHUNK + tx, ccy * CHUNK + ty);
                if !g.in_bounds(x, y) {
                    continue;
                }
                tile_texels(g, x, y, self.seed, &self.look, &mut tex);
                let ov_px = overlay_texels(g, realms, x, y, &mut ov);
                for k in 0..16 {
                    let (kx, ky) = ((k % 4) as usize, (k / 4) as usize);
                    let o = ((ty as usize * 4 + ky) * size + tx as usize * 4 + kx) * 4;
                    self.scratch.bytes[o..o + 4].copy_from_slice(&tex[k]);
                    self.scratch_ov.bytes[o..o + 4].copy_from_slice(&ov[k]);
                }
                let o = ((y * g.w + x) * 4) as usize;
                self.overview_img.bytes[o..o + 4].copy_from_slice(&overview_texel(g, x, y, &self.look, &tex));
                self.overview_ov_img.bytes[o..o + 4].copy_from_slice(&ov_px);
            }
        }
        self.chunks[c].update(&self.scratch);
        self.overlays[c].update(&self.scratch_ov);
    }

    /// The whole map squeezed into `r`, for the minimap.
    pub fn draw_mini(&self, r: Rect, territory: bool) {
        let params = || DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() };
        draw_texture_ex(&self.overview, r.x, r.y, WHITE, params());
        if territory {
            draw_texture_ex(&self.overview_ov, r.x, r.y, WHITE, params());
        }
    }

    pub fn draw(&self, cam: &Camera, w: i32, h: i32, territory: bool) {
        let tp = cam.tile_px;
        if !cam.detailed() {
            let (sx, sy) = cam.world_to_screen(0.0, 0.0);
            let params = || DrawTextureParams { dest_size: Some(vec2(w as f32 * tp, h as f32 * tp)), ..Default::default() };
            draw_texture_ex(&self.overview, sx, sy, WHITE, params());
            if territory {
                draw_texture_ex(&self.overview_ov, sx, sy, WHITE, params());
            }
            return;
        }
        let (x0, y0, x1, y1) = cam.view_tiles(0);
        let c0x = (x0.max(0) / CHUNK).min(self.chunks_x - 1);
        let c0y = (y0.max(0) / CHUNK).min(self.chunks_y - 1);
        let c1x = (x1.max(0) / CHUNK).min(self.chunks_x - 1);
        let c1y = (y1.max(0) / CHUNK).min(self.chunks_y - 1);
        let size = CHUNK as f32 * tp;
        for layer in 0..if territory { 2 } else { 1 } {
            let textures = if layer == 0 { &self.chunks } else { &self.overlays };
            for cy in c0y..=c1y {
                for cx in c0x..=c1x {
                    let (sx, sy) = cam.world_to_screen((cx * CHUNK) as f32, (cy * CHUNK) as f32);
                    let tex = &textures[(cy * self.chunks_x + cx) as usize];
                    draw_texture_ex(tex, sx, sy, WHITE, DrawTextureParams { dest_size: Some(vec2(size, size)), ..Default::default() });
                }
            }
        }
    }
}
