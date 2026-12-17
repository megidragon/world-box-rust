//! World objects drawn over the terrain: plants, buildings, creatures and
//! flames, row by row so that nearer things overlap farther ones.

use macroquad::prelude::*;
use orbis_sim::bestiary;
use orbis_sim::body::{self, State};
use orbis_sim::geology::{self, Mineral};
use orbis_sim::smithy::{self, Material};
use orbis_sim::World;
use orbis_sim::civ::{Building, BuildingKind};
use orbis_sim::disasters::Disaster;
use orbis_sim::laws::Law;
use orbis_sim::magic::ARTS;
use orbis_sim::rng::hash2;
use orbis_sim::sea::{Boat, BoatKind};
use orbis_sim::species::{self, Kind};
use orbis_sim::terrain::{Biome, Flora, Terrain};
use orbis_sim::trade::Caravan;
use orbis_sim::traits::Trait;
use orbis_sim::unit::{Resource, Unit, UnitId};
use orbis_sim::relics;
use orbis_sim::ruins::{self, Ruin, Stone};
use orbis_sim::war::{self, Army, Engine};

use crate::art::Art;
use crate::camera::Camera;
use crate::palette::{self, NEUTRAL_TEAM, col, col_a, ui};
use crate::sky::Look;
use crate::terrain_view::bridge_deck;

pub struct SceneCtx<'a> {
    pub world: &'a World,
    pub art: &'a Art,
    pub cam: &'a Camera,
    /// Interpolation between the previous and the current tick.
    pub alpha: f32,
    pub time: f64,
    pub selected_unit: Option<UnitId>,
    pub selected_city: Option<u32>,
    pub selected_boat: Option<u32>,
    pub selected_caravan: Option<u32>,
    pub selected_ruin: Option<u32>,
    /// The season's look.
    pub look: Look,
}

#[derive(Default)]
pub struct Scene {
    unit_rows: Vec<Vec<u32>>,
    building_rows: Vec<Vec<u32>>,
    boat_rows: Vec<Vec<u32>>,
    caravan_rows: Vec<Vec<u32>>,
    /// Wall segments per row: (tile x, wall level).
    wall_rows: Vec<Vec<(i32, u8)>>,
    /// Where each tornado was last drawn, so that they glide.
    funnels: Vec<(f32, f32)>,
}

#[inline]
fn unit_pos(u: &Unit, alpha: f32) -> (f32, f32) {
    (u.px + (u.x - u.px) * alpha, u.py + (u.y - u.py) * alpha)
}

pub fn team_color(world: &World, kingdom: Option<u32>) -> Color {
    kingdom.and_then(|k| world.kingdom(k)).map(|k| palette::kingdom(k.color)).unwrap_or(col(NEUTRAL_TEAM))
}

impl Scene {
    pub fn draw(&mut self, ctx: &SceneCtx) {
        if !ctx.cam.detailed() {
            draw_far(ctx);
            return;
        }
        let g = &ctx.world.grid;
        let (x0, y0, x1, y1) = ctx.cam.view_tiles(2);
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(g.w - 1), (y1 + 3).min(g.h - 1));
        if x1 < x0 || y1 < y0 {
            return;
        }
        let rows = (y1 - y0 + 1) as usize;
        for v in [&mut self.unit_rows, &mut self.building_rows, &mut self.boat_rows, &mut self.caravan_rows] {
            if v.len() < rows {
                v.resize_with(rows, Vec::new);
            }
            v.iter_mut().for_each(Vec::clear);
        }
        if self.wall_rows.len() < rows {
            self.wall_rows.resize_with(rows, Vec::new);
        }
        self.wall_rows.iter_mut().for_each(Vec::clear);
        // walls ring the town hall three tiles out, with a gate on every side
        const R: i32 = 3;
        for c in ctx.world.living_cities().filter(|c| c.walls > 0) {
            if c.cx + R < x0 || c.cx - R > x1 || c.cy + R < y0 || c.cy - R > y1 {
                continue;
            }
            for dy in -R..=R {
                for dx in -R..=R {
                    let (x, y) = (c.cx + dx, c.cy + dy);
                    let ring = dx.abs() == R || dy.abs() == R;
                    let gate = dx == 0 || dy == 0;
                    if !ring || gate || y < y0 || y > y1 || !g.walkable(x, y) || g.building[g.idx(x, y)] != 0 {
                        continue;
                    }
                    self.wall_rows[(y - y0) as usize].push((x, c.walls));
                }
            }
        }
        for u in ctx.world.units.iter().filter(|u| !u.aboard()) {
            let (ux, uy) = unit_pos(u, ctx.alpha);
            let (tx, ty) = (ux.floor() as i32, uy.floor() as i32);
            if tx >= x0 - 1 && tx <= x1 + 1 && ty >= y0 && ty <= y1 {
                self.unit_rows[(ty - y0) as usize].push(u.id.idx);
            }
        }
        for b in ctx.world.buildings.iter().flatten() {
            let by = b.y + b.h - 1;
            if by >= y0 && by <= y1 && b.x + b.w >= x0 && b.x <= x1 {
                self.building_rows[(by - y0) as usize].push(b.id);
            }
        }
        for b in ctx.world.boats.iter().flatten() {
            let (bx, by) = boat_pos(b, ctx.alpha);
            let (tx, ty) = (bx.floor() as i32, by.floor() as i32);
            if tx >= x0 - 2 && tx <= x1 + 2 && ty >= y0 && ty <= y1 {
                self.boat_rows[(ty - y0) as usize].push(b.id);
            }
        }
        for c in ctx.world.caravans.iter().flatten() {
            let (cx, cy) = caravan_pos(c, ctx.alpha);
            let (tx, ty) = (cx.floor() as i32, cy.floor() as i32);
            if tx >= x0 - 2 && tx <= x1 + 2 && ty >= y0 && ty <= y1 {
                self.caravan_rows[(ty - y0) as usize].push(c.id);
            }
        }
        // what armies leave standing on the ground
        let tents: Vec<(i32, i32, u32)> =
            ctx.world.warfare.armies.iter().flat_map(|a| war::tents(ctx.world, a).into_iter().map(|(x, y)| (x, y, a.realm))).collect();
        // and what fallen towns left behind
        let rubble: Vec<(&Ruin, &Stone)> = ctx
            .world
            .ruins
            .iter()
            .flat_map(|r| r.stones.iter().map(move |st| (r, st)))
            .filter(|(_, st)| (st.x as i32) <= x1 + 1 && (st.x + st.w as i16) as i32 >= x0 - 1)
            .collect();
        let s = ctx.cam.tile_px / 4.0;
        let mut row_units: Vec<&Unit> = Vec::new();
        let mut row_convoys: Vec<&Caravan> = Vec::new();
        for row in 0..rows {
            let y = y0 + row as i32;
            for x in x0..=x1 {
                let i = g.idx(x, y);
                match g.flora[i] {
                    Flora::Tree | Flora::Sapling | Flora::Bush => draw_plant(ctx, x, y, s),
                    _ => {}
                }
                if g.lode[i] != 0 {
                    draw_lode(ctx, x, y, s);
                }
                if g.fire[i] > 0 {
                    draw_flame(ctx, x, y, s, g.flora[i] == Flora::Tree || g.building[i] != 0);
                }
            }
            for &(x, level) in &self.wall_rows[row] {
                let spr = ctx.art.walls[(level as usize - 1).min(1)];
                let (_, h) = ctx.art.size(spr);
                let (bx, by) = ctx.cam.world_to_screen(x as f32, (y + 1) as f32);
                ctx.art.draw(spr, bx, by - h * s, s, false, WHITE);
            }
            for &(x, _, realm) in tents.iter().filter(|t| t.1 == y && t.0 >= x0 - 1 && t.0 <= x1 + 1) {
                let (w, h) = ctx.art.size(ctx.art.tent);
                let (bx, by) = ctx.cam.world_to_screen(x as f32 + 0.5, (y + 1) as f32);
                let (sx, sy) = ((bx - w * s / 2.0).round(), (by - h * s).round());
                ctx.art.draw(ctx.art.tent, sx, sy, s, false, WHITE);
                if let Some(m) = ctx.art.tent_mask {
                    ctx.art.draw(m, sx, sy, s, false, team_color(ctx.world, Some(realm)));
                }
            }
            for &(r, st) in rubble.iter().filter(|(_, st)| (st.y + st.h as i16 - 1) as i32 == y) {
                draw_rubble(ctx, r, st, s);
            }
            for &bid in &self.building_rows[row] {
                if let Some(b) = ctx.world.building(bid) {
                    draw_building(ctx, b, s);
                }
            }
            for &id in &self.boat_rows[row] {
                if let Some(b) = ctx.world.boats.get(id as usize).and_then(|b| b.as_ref()) {
                    draw_boat(ctx, b, s);
                }
            }
            row_convoys.clear();
            row_convoys.extend(self.caravan_rows[row].iter().filter_map(|&id| ctx.world.caravans.get(id as usize).and_then(|c| c.as_ref())));
            for c in row_convoys.iter().filter(|c| c.sea) {
                draw_caravan(ctx, c, s);
            }
            row_units.clear();
            row_units.extend(self.unit_rows[row].iter().filter_map(|&idx| ctx.world.units.get_idx(idx)));
            row_units.sort_by(|a, b| unit_pos(a, ctx.alpha).1.total_cmp(&unit_pos(b, ctx.alpha).1));
            // what swims under the ice is not seen
            let under_ice = |u: &Unit| {
                let (tx, ty) = u.tile();
                let g = &ctx.world.grid;
                g.in_bounds(tx, ty) && g.iced(g.idx(tx, ty))
            };
            for u in row_units.iter().filter(|u| species::swims(u.species) && !under_ice(u)) {
                draw_unit(ctx, u, s);
            }
            // ships and fish go under the bridges, the rest over them
            let afloat = !self.boat_rows[row].is_empty() || row_convoys.iter().any(|c| c.sea) || row_units.iter().any(|u| species::swims(u.species));
            if afloat {
                for x in (x0..=x1).filter(|&x| g.surface[g.idx(x, y)].is_bridge()) {
                    draw_deck(ctx, x, y, s);
                }
            }
            for o in ctx.world.ongoing.iter().filter(|o| o.kind == Disaster::Powder && o.y == y && o.x >= x0 && o.x <= x1) {
                let (w, h) = ctx.art.size(ctx.art.barrel);
                let (bx, by) = ctx.cam.world_to_screen(o.x as f32 + 0.5, (y + 1) as f32);
                ctx.art.draw(ctx.art.barrel, (bx - w * s / 2.0).round(), (by - h * s).round(), s, false, WHITE);
            }
            for c in row_convoys.iter().filter(|c| !c.sea) {
                draw_caravan(ctx, c, s);
            }
            for u in row_units.iter().filter(|u| !species::swims(u.species)) {
                draw_unit(ctx, u, s);
            }
            // over its crew, who would hide it otherwise
            for (a, e) in war::engines(ctx.world).filter(|(_, e)| e.y == y && e.x >= x0 - 2 && e.x <= x1 + 2) {
                draw_engine(ctx, a, e, s);
            }
        }
        self.draw_tornadoes(ctx, s);
    }

    /// Funnels of cloud reaching down to the ground, over everything else.
    /// The world moves them a tile at a time; here they glide.
    fn draw_tornadoes(&mut self, ctx: &SceneCtx, s: f32) {
        let now = ctx.time as f32;
        let mut seen = Vec::new();
        for o in ctx.world.ongoing.iter().filter(|o| o.kind == Disaster::Tornado) {
            let goal = (o.x as f32 + 0.5, o.y as f32 + 0.5);
            let was = self.funnels.iter().map(|&(x, y)| (x, y, (x - goal.0).powi(2) + (y - goal.1).powi(2)));
            let (x, y) = match was.min_by(|a, b| a.2.total_cmp(&b.2)).filter(|p| p.2 < 36.0) {
                Some((x, y, _)) => (x + (goal.0 - x) * 0.12, y + (goal.1 - y) * 0.12),
                None => goal,
            };
            seen.push((x, y));
            // it thins out as it is born and as it dies
            let body = (o.left.min(100 - o.left.min(99)) as f32 / 8.0).clamp(0.25, 1.0);
            let (bx, by) = ctx.cam.world_to_screen(x, y + 0.3);
            // rows of cloud, from the ground up, ragged and swaying
            for k in 0..46 {
                let up = k as f32;
                let half = (2.0 + up * 0.26 + (up * 0.5 - now * 5.0).sin() * 0.8) * body;
                let sway = (now * 3.0 + up * 0.13).sin() * (0.8 + up * 0.08);
                let (px, py) = ((bx + (sway - half) * s).round(), (by - (up + 1.0) * s).round());
                let width = (half * 2.0 * s).round().max(s);
                let shade = if (up * 0.9 - now * 14.0).sin() > 0.35 { 0xc2c8d4 } else { 0x8a93a4 };
                let fade = if k < 34 { 0.92 } else { 0.92 - (up - 34.0) * 0.065 };
                draw_rectangle(px, py, width, s, col_a(shade, fade));
                draw_rectangle(px - s, py, s, s, col_a(0x474e5e, fade));
                draw_rectangle(px + width, py, s, s, col_a(0x474e5e, fade));
                // streaks turning round it: bright in front, dark behind
                for (turn, c) in [(0.0, 0xf2f5fa), (2.1, 0x687084), (4.2, 0xe2e6ee)] {
                    let spin = (now * 9.0 + up * 0.7 + turn).sin();
                    draw_rectangle((bx + (sway + spin * half * 0.8) * s).round(), py, s * 2.0, s, col_a(c, fade));
                }
            }
        }
        self.funnels = seen;
    }
}

fn draw_plant(ctx: &SceneCtx, x: i32, y: i32, s: f32) {
    let g = &ctx.world.grid;
    let i = g.idx(x, y);
    let art = ctx.art;
    let stage = g.flora_stage[i];
    let b = g.biome[i] as usize;
    let hsh = hash2(x, y, 0x77);
    // each plant turns at its own moment as the season advances
    let share = |shift: u32| ((hsh >> shift) % 64) as f32 / 64.0;
    let look = &ctx.look;
    let set = if look.snow[b] > 0.0 && share(5) < look.snow[b] * 1.3 {
        Some(&art.winter)
    } else if look.autumn > 0.0 && b == Biome::Temperate as usize && share(11) < look.autumn * 1.2 {
        Some(&art.autumn[(hsh >> 17) as usize & 1])
    } else {
        None
    };
    let spr = match (g.flora[i], set) {
        (Flora::Tree, Some(s)) => s.trees[b][stage.min(2) as usize],
        (Flora::Tree, None) => art.trees[b][stage.min(2) as usize],
        (Flora::Sapling, Some(s)) => s.sapling,
        (Flora::Sapling, None) => art.sapling,
        (_, Some(s)) => s.bush[(stage >= 2) as usize],
        _ => art.bush[(stage >= 2) as usize],
    };
    let (w, h) = art.size(spr);
    let jitter = (hsh % 3) as f32 - 1.0;
    let (bx, by) = ctx.cam.world_to_screen(x as f32 + 0.5, y as f32 + 1.0);
    let sx = bx - (w / 2.0).floor() * s + jitter * s;
    let tint = if g.fire[i] > 0 { col(0x6a4a3a) } else { WHITE };
    art.draw(spr, sx, by - h * s, s, hsh & 8 == 0, tint);
}

/// A lode cropping out, with a glint now and then.
fn draw_lode(ctx: &SceneCtx, x: i32, y: i32, s: f32) {
    let Some(l) = geology::lode_at(ctx.world, ctx.world.grid.idx(x, y)) else { return };
    let spr = ctx.art.lodes[l.mineral as usize][(l.left > 8) as usize];
    let (w, h) = ctx.art.size(spr);
    let hsh = hash2(x, y, 0x10DE);
    let (bx, by) = ctx.cam.world_to_screen(x as f32 + 0.5, y as f32 + 1.0);
    let (sx, sy) = (bx - (w / 2.0).floor() * s, by - h * s + s);
    ctx.art.draw(spr, sx, sy, s, hsh & 8 == 0, WHITE);
    let beat = (ctx.time * 5.0) as u32 + hsh % 40;
    if l.mineral != Mineral::Iron && beat % 24 < 2 {
        let spot = hash2(x, y, beat / 24);
        let (gx, gy) = (1 + spot % (w as u32 - 2), 1 + (spot >> 8) % (h as u32 - 2));
        draw_rectangle(sx + gx as f32 * s, sy + gy as f32 * s, s, s, WHITE);
    }
}

/// A tile of bridge again, over whatever sails under it.
fn draw_deck(ctx: &SceneCtx, x: i32, y: i32, s: f32) {
    let g = &ctx.world.grid;
    let (left, top) = ctx.cam.world_to_screen(x as f32, y as f32);
    for (k, c) in bridge_deck(g, x, y).into_iter().enumerate() {
        if let Some([r, g, b]) = c {
            let (tx, ty) = ((k % 4) as f32, (k / 4) as f32);
            draw_rectangle(left + tx * s, top + ty * s, s, s, Color::new(r / 255.0, g / 255.0, b / 255.0, 1.0));
        }
    }
    let i = g.idx(x, y);
    if g.fire[i] > 0 {
        draw_flame(ctx, x, y, s, false);
    }
}

fn draw_flame(ctx: &SceneCtx, x: i32, y: i32, s: f32, big: bool) {
    let art = ctx.art;
    let seed = hash2(x, y, 0x51);
    let (bx, by) = ctx.cam.world_to_screen(x as f32 + 0.5, y as f32 + 1.0);
    let n = if big { 2 } else { 1 };
    for k in 0..n {
        let f = (((ctx.time * 9.0) as u32).wrapping_add(seed).wrapping_add(k * 2) % 3) as usize;
        let ox = if big { (k as f32 * 3.0 - 2.0) * s } else { -s };
        let oy = if big && k == 0 { -3.0 * s } else { 0.0 };
        art.draw(art.flame[f], bx + ox, by - 4.0 * s + oy, s, (seed >> 4) & 1 == 0, WHITE);
    }
}

/// A great work: its picture, faint until the masons are done.
fn draw_wonder(ctx: &SceneCtx, b: &Building, s: f32) {
    let art = ctx.art;
    let w = ctx.world;
    let Some(wd) = orbis_sim::wonders::of_building(w, b.id) else { return };
    let spr = art.wonders[wd as usize];
    let (sw, sh) = art.size(spr);
    let (fx, fy) = ctx.cam.world_to_screen(b.x as f32, (b.y + b.h) as f32);
    let sx = fx + ((b.w as f32 * 4.0 - sw) / 2.0).floor() * s;
    let sy = fy - (sh - 1.0) * s;
    let ghost = if b.done() { WHITE } else { Color::new(1.0, 1.0, 1.0, 0.4) };
    art.draw(spr, sx, sy, s, false, ghost);
    if wd == orbis_sim::wonders::Wonder::Sanctuary {
        if let Some(m) = art.sanctuary_mask {
            let faith = w.city(b.city).and_then(|c| c.religion).and_then(|r| w.religions.get(r as usize));
            let mut c = faith.map_or_else(|| team_color(w, w.city(b.city).map(|c| c.kingdom)), |r| col(r.color));
            c.a = ghost.a;
            art.draw(m, sx, sy, s, false, c);
        }
    }
    if !b.done() {
        let p = b.progress as f32 / b.needed.max(1) as f32;
        draw_rectangle(sx, fy + s, sw * s, 2.0 * s, col(ui::SHADOW));
        draw_rectangle(sx, fy + s, sw * s * p, 2.0 * s, col(ui::ACCENT));
    }
}

/// The rubble of a building that stood, unless something new stands there.
fn draw_rubble(ctx: &SceneCtx, r: &Ruin, st: &Stone, s: f32) {
    if ruins::built_over(ctx.world, st) {
        return;
    }
    let (x, y, w, h) = (st.x as i32, st.y as i32, st.w as i32, st.h as i32);
    let art = ctx.art;
    let spr = art.rubble[if st.big { 0 } else { 1 + (hash2(x, y, 0x2B1) & 1) as usize }];
    let (sw, sh) = art.size(spr);
    let flip = hash2(x, y, 0x2B2) & 1 == 1;
    let (fx, fy) = ctx.cam.world_to_screen(x as f32, (y + h) as f32);
    let sx = fx + ((w as f32 * 4.0 - sw) / 2.0).floor() * s;
    if st.big && ctx.selected_ruin == Some(r.id) && r.stones.first().is_some_and(|f| f.x == st.x && f.y == st.y) {
        let pulse = 0.5 + 0.5 * (ctx.time * 5.0).sin() as f32;
        let (cx, cy) = ctx.cam.world_to_screen(x as f32 + w as f32 / 2.0, (y + h) as f32);
        draw_ellipse_lines(cx, cy, (sw * 0.5 + 2.0) * s, 2.5 * s, 0.0, s.max(1.0), col_a(ui::ACCENT, 0.5 + 0.5 * pulse));
    }
    art.draw(spr, sx, fy - sh * s, s, flip, WHITE);
}

fn draw_building(ctx: &SceneCtx, b: &Building, s: f32) {
    if b.kind == BuildingKind::Wonder {
        draw_wonder(ctx, b, s);
        return;
    }
    let art = ctx.art;
    let w = ctx.world;
    let city = w.city(b.city);
    let sp = species::builds_like(b.species);
    let (spr, mask) = match b.kind {
        BuildingKind::Hall => {
            let lvl = match city.map_or(0, |c| c.tier) {
                0 => 0,
                1 | 2 => 1,
                _ => 2,
            };
            (art.halls[sp][lvl], art.hall_masks[sp][lvl])
        }
        BuildingKind::House if b.done() => (art.houses[sp], None),
        BuildingKind::Port if b.done() => (art.port, art.port_mask),
        BuildingKind::Tower if b.done() => (art.tower, art.tower_mask),
        BuildingKind::Temple if b.done() => (art.temple, art.temple_mask),
        BuildingKind::Market if b.done() => (art.market, art.market_mask),
        BuildingKind::Granary if b.done() => (art.granary, None),
        BuildingKind::Workshop if b.done() => (art.workshop, None),
        BuildingKind::Library if b.done() => (art.shelves, None),
        BuildingKind::School if b.done() => (art.school, None),
        BuildingKind::House
        | BuildingKind::Port
        | BuildingKind::Tower
        | BuildingKind::Temple
        | BuildingKind::Market
        | BuildingKind::Granary
        | BuildingKind::Workshop
        | BuildingKind::Library
        | BuildingKind::School
        | BuildingKind::Wonder => (art.scaffold, None),
    };
    let (sw, sh) = art.size(spr);
    let (fx, fy) = ctx.cam.world_to_screen(b.x as f32, (b.y + b.h) as f32);
    let sx = fx + ((b.w as f32 * 4.0 - sw) / 2.0).floor() * s;
    let sy = fy - (sh - 1.0) * s;
    let ruined = b.hp * 3 < b.max_hp;
    let tint = if ruined { col(0x8a7a7a) } else { WHITE };
    art.draw(spr, sx, sy, s, false, tint);
    if let Some(m) = mask {
        // temples fly their faith's colour; everything else, the realm's
        let faith = (b.kind == BuildingKind::Temple).then(|| city.and_then(|c| c.religion).and_then(|r| w.religions.get(r as usize))).flatten();
        let c = faith.map_or_else(|| team_color(w, city.map(|c| c.kingdom)), |r| col(r.color));
        art.draw(m, sx, sy, s, false, c);
    }
    if b.kind == BuildingKind::Workshop && b.done() && !ruined {
        // smoke curling up from the chimney
        let chimney = (sx + (sw - 1.5) * s, sy);
        for k in 0..3u32 {
            let t = ((ctx.time * 0.6 + k as f64 / 3.0 + b.id as f64 * 0.31) % 1.0) as f32;
            let drift = (t * 3.0 + k as f32).sin() * 1.5 * s;
            let size = (1.0 + t * 2.0).round() * s;
            draw_rectangle(chimney.0 + drift, chimney.1 - t * 9.0 * s - size, size, size, col_a(0xb8b4b0, 0.55 * (1.0 - t)));
        }
    }
    if b.kind == BuildingKind::School && b.done() && !ruined {
        // motes of every art drift out of the dome
        for k in 0..4u32 {
            let t = ((ctx.time * 0.35 + k as f64 / 4.0 + b.id as f64 * 0.17) % 1.0) as f32;
            let c = ARTS[((ctx.time * 0.35 + k as f64 / 4.0 + b.id as f64 * 0.17) as usize + k as usize) % ARTS.len()].color;
            let drift = (t * 5.0 + k as f32 * 1.9).sin() * 2.5 * s;
            draw_rectangle((sx + sw / 2.0 * s + drift).round(), (sy - t * 8.0 * s).round(), s, s, col_a(c, 0.9 * (1.0 - t)));
        }
    }
    if !b.done() {
        let p = b.progress as f32 / b.needed.max(1) as f32;
        draw_rectangle(sx, fy + s, sw * s, s.max(1.0), col(ui::SHADOW));
        draw_rectangle(sx, fy + s, sw * s * p, s.max(1.0), col(ui::ACCENT));
    }
    if Some(b.city) == ctx.selected_city && b.kind == BuildingKind::Hall {
        let pulse = 0.5 + 0.5 * (ctx.time * 4.0).sin() as f32;
        draw_rectangle_lines(sx - s, sy - s, (sw + 2.0) * s, (sh + 2.0) * s, s.max(1.0), col_a(ui::ACCENT, 0.4 + 0.6 * pulse));
    }
}

#[inline]
fn boat_pos(b: &Boat, alpha: f32) -> (f32, f32) {
    (b.px + (b.x - b.px) * alpha, b.py + (b.y - b.py) * alpha)
}

fn draw_boat(ctx: &SceneCtx, b: &Boat, s: f32) {
    let art = ctx.art;
    let (spr, mask) = match b.kind {
        BoatKind::Fishing => (art.boat, None),
        BoatKind::Transport => (art.ship, art.ship_mask),
    };
    let (x, y) = boat_pos(b, ctx.alpha);
    let (bx, by) = ctx.cam.world_to_screen(x, y);
    let (w, h) = art.size(spr);
    // boats ride the swell
    let bob = if (ctx.time * 2.0 + b.id as f64 * 0.7).sin() > 0.3 { s } else { 0.0 };
    let sx = (bx - (w / 2.0).floor() * s).round();
    let sy = (by - (h - 3.0) * s + bob).round();
    let flip = b.facing_left;
    if Some(b.id) == ctx.selected_boat {
        let pulse = 0.5 + 0.5 * (ctx.time * 5.0).sin() as f32;
        draw_ellipse_lines(bx, by + 2.0 * s, (w * 0.5 + 1.5) * s, 2.0 * s, 0.0, s.max(1.0), col_a(ui::ACCENT, 0.5 + 0.5 * pulse));
    }
    art.draw(spr, sx, sy, s, flip, WHITE);
    if let Some(m) = mask {
        art.draw(m, sx, sy, s, flip, team_color(ctx.world, Some(b.kingdom)));
    }
    let water = sy + (h - 2.0) * s;
    if b.moving {
        // a wake of foam behind the stern
        let back = if flip { sx + w * s } else { sx - s };
        let dir = if flip { 1.0 } else { -1.0 };
        let phase = ((ctx.time * 8.0) as u32).wrapping_add(b.id) % 2;
        draw_rectangle(back, water - phase as f32 * s, s, s, col_a(0xffffff, 0.75));
        draw_rectangle(back + dir * 2.0 * s, water + s, s, s, col_a(0xffffff, 0.45));
    } else if b.fishing() {
        // the net's floats bobbing beside the hull
        let side = if flip { sx - 2.0 * s } else { sx + (w + 1.0) * s };
        let dir = if flip { -1.0 } else { 1.0 };
        let phase = ((ctx.time * 3.0) as u32).wrapping_add(b.id) % 3;
        for k in 0..3u32 {
            if (k + phase) % 3 != 0 {
                draw_rectangle(side + dir * k as f32 * 2.0 * s, water + s, s, s, col(0xf0d070));
            }
        }
    }
}

#[inline]
fn caravan_pos(c: &Caravan, alpha: f32) -> (f32, f32) {
    (c.px + (c.x - c.px) * alpha, c.py + (c.y - c.py) * alpha)
}

/// A caravan trundling along, or a merchant ship riding the swell.
fn draw_caravan(ctx: &SceneCtx, c: &Caravan, s: f32) {
    let art = ctx.art;
    let (x, y) = caravan_pos(c, ctx.alpha);
    let (bx, by) = ctx.cam.world_to_screen(x, y);
    let step = c.moving && ((ctx.time * 5.0) as u32).wrapping_add(c.id) % 2 == 1;
    let (spr, mask) = if c.sea { (art.merchant, art.merchant_mask) } else { (art.caravan[step as usize], art.caravan_mask) };
    let (w, h) = art.size(spr);
    let bob = if c.sea && (ctx.time * 2.0 + c.id as f64 * 0.9).sin() > 0.3 { s } else { 0.0 };
    let sx = (bx - (w / 2.0).floor() * s).round();
    let sy = if c.sea { (by - (h - 3.0) * s + bob).round() } else { (by - (h - 1.0) * s).round() };
    // the drawings face right
    let flip = c.facing_left;
    if Some(c.id) == ctx.selected_caravan {
        let pulse = 0.5 + 0.5 * (ctx.time * 5.0).sin() as f32;
        draw_ellipse_lines(bx, by + s, (w * 0.5 + 1.5) * s, 2.0 * s, 0.0, s.max(1.0), col_a(ui::ACCENT, 0.5 + 0.5 * pulse));
    }
    art.draw(spr, sx, sy, s, flip, WHITE);
    if let Some(m) = mask {
        art.draw(m, sx, sy, s, flip, team_color(ctx.world, Some(c.kingdom)));
    }
    if c.sea && c.moving {
        let water = sy + (h - 2.0) * s;
        let back = if flip { sx + w * s } else { sx - s };
        let phase = ((ctx.time * 8.0) as u32).wrapping_add(c.id) % 2;
        draw_rectangle(back, water - phase as f32 * s, s, s, col_a(0xffffff, 0.75));
    }
}

fn draw_unit(ctx: &SceneCtx, u: &Unit, s: f32) {
    let art = ctx.art;
    let states = body::active(ctx.world, u.id);
    let feral = states.contains(&State::Feral);
    // under the full moon the cursed are beasts, clothes and all torn away
    let ua = if feral { &art.feral } else { art.unit(u.species) };
    let sapient = species::def(u.species).kind == Kind::Sapient;
    let flies = species::flies(u.species);
    // birds beat their wings all the time, slower than legs walk
    let frame = if flies {
        (((ctx.time * 4.0) as u32).wrapping_add(u.id.idx) % 2) as usize
    } else if u.moving {
        (((ctx.time * 7.0) as u32).wrapping_add(u.id.idx) % 2) as usize
    } else {
        0
    };
    let army = if sapient && u.is_adult() { u.kingdom.and_then(|k| ctx.world.warfare.army(k)) } else { None };
    let pale = u.has(Trait::Albino);
    let (spr, mask) = match (u.is_adult() || !sapient, pale) {
        (true, false) => (ua.frames[frame], ua.masks[frame]),
        (true, true) => (ua.pale[frame], ua.masks[frame]),
        (false, false) => (ua.child[frame], ua.child_masks[frame]),
        (false, true) => (ua.pale_child[frame], ua.child_masks[frame]),
    };
    // melanic creatures are drawn darker (their clothes keep the realm colour);
    // the sick look pale green
    let mut tint = if u.has(Trait::Melanic) { Color::new(0.45, 0.42, 0.5, 1.0) } else { WHITE };
    // fish and whales are seen through the water
    if matches!(u.species, species::FISH | species::WHALE) {
        (tint.r, tint.g, tint.a) = (tint.r * 0.8, tint.g * 0.92, 0.75);
    }
    if u.illness > 0 {
        (tint.r, tint.b) = (tint.r * 0.72, tint.b * 0.65);
    }
    for st in &states {
        match st {
            State::Chilled => (tint.r, tint.g) = (tint.r * 0.78, tint.g * 0.9),
            State::Poisoned => (tint.r, tint.b) = (tint.r * 0.8, tint.b * 0.7),
            State::Burning => (tint.g, tint.b) = (tint.g * 0.75, tint.b * 0.55),
            _ => {}
        }
    }
    let (ux, uy) = unit_pos(u, ctx.alpha);
    let (bx, by) = ctx.cam.world_to_screen(ux, uy);
    let (w, h) = art.size(spr);
    let sx = (bx - (w / 2.0).floor() * s).round();
    let mut sy = (by - (h - 2.0) * s).round();
    let flip = u.facing_left;
    if flies {
        // high above, with its shadow on the ground
        draw_ellipse(bx, by + s * 0.5, w * 0.35 * s, 0.8 * s, 0.0, col_a(ui::SHADOW, 0.35));
        let glide = ((ctx.time * 1.7 + u.id.idx as f64 * 0.37).sin() * 1.5) as f32;
        sy = (sy - (7.0 + glide) * s).round();
    }

    if army.is_some_and(|a| a.bearer == Some(u.id)) {
        // behind the bearer, held high over everybody
        let px = if flip { sx + (w - 1.0) * s } else { sx };
        draw_standard(px, sy + (h - 2.0) * s, h + 7.0, s, team_color(ctx.world, u.kingdom), ctx.time + u.id.idx as f64);
    }
    if Some(u.id) == ctx.selected_unit {
        let pulse = 0.5 + 0.5 * (ctx.time * 5.0).sin() as f32;
        draw_ellipse_lines(bx, by + s * 0.5, (w * 0.5 + 1.5) * s, 1.5 * s, 0.0, s.max(1.0), col_a(ui::ACCENT, 0.5 + 0.5 * pulse));
    }
    let lord = bestiary::lord_of(ctx.world, u.id).is_some();
    if lord {
        // a beast of legend walks in a ring of its own glow
        let pulse = 0.5 + 0.5 * (ctx.time * 2.0 + u.id.idx as f64).sin() as f32;
        draw_ellipse(bx, by + s * 0.5, (w * 0.5 + 2.0) * s, 2.0 * s, 0.0, col_a(0xffb040, 0.18 + 0.12 * pulse));
    }
    if states.contains(&State::Possessed) {
        let pulse = 0.5 + 0.5 * (ctx.time * 4.0).sin() as f32;
        draw_ellipse_lines(bx, by + s * 0.5, (w * 0.5 + 2.5) * s, 2.0 * s, 0.0, s.max(1.0), col_a(0xd070ff, 0.55 + 0.45 * pulse));
    }
    let g = &ctx.world.grid;
    let (tx, ty) = u.tile();
    let swims = species::wades(u.species) && g.in_bounds(tx, ty) && g.terrain(tx, ty) == Terrain::Shallow && g.wet_i(g.idx(tx, ty));
    if u.species == species::WORM && u.moving {
        // under the ground: only its mouth breaks the earth, in a spray of dirt
        let out = 3.0;
        sy = (by - (out - 1.0) * s).round();
        let k = ((ctx.time * 8.0) as u32).wrapping_add(u.id.idx);
        draw_ellipse(bx, by + s, (w * 0.5 + 1.0) * s, 1.5 * s, 0.0, col(0x6a4a2a));
        for j in 0..3u32 {
            let dx = ((k + j * 5) % 9) as f32 - 4.0;
            draw_rectangle(bx + dx * s, by - ((k + j) % 3) as f32 * s, s, s, col(0x8a6a42));
        }
        art.draw_top(spr, out, sx, sy, s, flip, tint);
    } else if swims {
        // only head and shoulders out of the water, among ripples
        let out = (h * 0.6).floor();
        sy = (by - (out - 1.0) * s).round();
        let wave = 0.5 + 0.5 * (ctx.time * 3.0 + u.id.idx as f64).sin() as f32;
        draw_ellipse_lines(bx, by + s, (w * 0.5 + wave) * s, (1.0 + wave * 0.5) * s, 0.0, s.max(1.0), Color::new(0.92, 0.98, 1.0, 0.65 - 0.35 * wave));
        art.draw_top(spr, out, sx, sy, s, flip, tint);
        if let Some(m) = mask {
            art.draw_top(m, out, sx, sy, s, flip, team_color(ctx.world, u.kingdom));
        }
    } else {
        art.draw(spr, sx, sy, s, flip, tint);
        if let Some(m) = mask {
            art.draw(m, sx, sy, s, flip, team_color(ctx.world, u.kingdom));
        }
    }
    if u.species == species::EMBERBIRD {
        // a trail of sparks behind it
        let back = if flip { sx + w * s } else { sx - s };
        for k in 0..3u32 {
            let t = ((ctx.time * 6.0) as u32).wrapping_add(u.id.idx + k);
            let dx = if flip { k as f32 * 2.0 } else { -(k as f32) * 2.0 };
            draw_rectangle(back + dx * s, sy + (2.0 + (t % 3) as f32) * s, s, s, col_a(if t % 2 == 0 { 0xffc040 } else { 0xff5a1a }, 0.8 - k as f32 * 0.2));
        }
    }
    let glint = if u.has(Trait::Blessed) {
        Some(0xffe070)
    } else if u.has(Trait::Cursed) {
        Some(0xa060e0)
    } else {
        None
    };
    if u.illness > 0 && ((ctx.time * 2.0) as u32).wrapping_add(u.id.idx) % 3 == 0 {
        draw_rectangle(sx + (w / 2.0).floor() * s + s, sy - 2.0 * s, s, s, col(0x9ad060));
    }
    if let Some(c) = glint {
        let phase = ((ctx.time * 3.0) as u32).wrapping_add(u.id.idx) % 4;
        if phase != 3 {
            let gx = sx + ((w / 2.0).floor() + [-1.0, 0.0, 1.0][phase as usize]) * s;
            draw_rectangle(gx, sy - if u.is_king() { 5.0 } else { 2.0 } * s, s, s, col(c));
        }
    }
    if u.has(Trait::Mage) && ctx.world.laws.get(Law::Magic) {
        // motes in the colour of their art circle round them: the more they
        // know, the more of them, and the brighter the stronger they are
        if let Some(m) = ctx.world.magic.mage(u.id) {
            let n = m.rank() + 1;
            for k in 0..n {
                let a = ctx.time as f32 * 2.4 + u.id.idx as f32 + k as f32 * std::f32::consts::TAU / n as f32;
                let (mx, my) = (sx + (w / 2.0 + a.cos() * (w / 2.0 + 1.5)) * s, sy + (h * 0.35 + a.sin() * 1.6) * s);
                draw_rectangle((mx - s / 2.0).round(), my.round(), s, s, col_a(m.art.info().color, 0.45 + 0.55 * m.power as f32 / 100.0));
            }
        }
    }
    if army.is_some_and(|a| a.general == Some(u.id)) {
        // a tall plume in the realm's colour, beside the crown if they wear one
        let c = team_color(ctx.world, u.kingdom);
        let (mid, back) = (sx + (w / 2.0).floor() * s, if flip { s } else { -s });
        let off = if u.is_king() { back * 4.0 } else { 0.0 };
        draw_rectangle(mid + off - s, sy - 4.0 * s, 3.0 * s, 5.0 * s, col(0x241a14));
        draw_rectangle(mid + off + back - s, sy - 5.0 * s, 3.0 * s, 4.0 * s, col(0x241a14));
        draw_rectangle(mid + off, sy - 3.0 * s, s, 3.0 * s, c);
        draw_rectangle(mid + off + back, sy - 4.0 * s, s, 2.0 * s, c);
        draw_rectangle(mid + off, sy - 4.0 * s, s, s, Color::new((c.r + 0.35).min(1.0), (c.g + 0.35).min(1.0), (c.b + 0.35).min(1.0), 1.0));
        draw_rectangle(mid + off - s, sy, 3.0 * s, s, col(0xffd040));
    }
    if u.is_king() {
        art.draw(art.crown, sx + ((w - 5.0) / 2.0).floor() * s, sy - 3.0 * s, s, false, WHITE);
    } else if lord {
        // the crown of the beasts, the colour of embers
        art.draw(art.crown, sx + ((w - 5.0) / 2.0).floor() * s, sy - 3.0 * s, s, false, Color::new(1.0, 0.5, 0.4, 1.0));
    }
    draw_states(ctx, u, &states, sx, sy, w, s);
    let legend = ctx.world.relics.list.iter().any(|r| r.kind == relics::Kind::Blade && r.place == relics::Place::Held(u.id));
    if legend && u.carry.is_none() {
        // a weapon of legend: longer than any other, golden at the hilt, and
        // a glint running up the blade
        let fx = if flip { sx - s } else { sx + w * s };
        draw_rectangle(fx, sy - s, s, 4.0 * s, col(0xf4f0d8));
        draw_rectangle(fx, sy + 3.0 * s, s, s, col(0xd8a030));
        let k = ((ctx.time * 5.0) as u32).wrapping_add(u.id.idx) % 7;
        if k < 4 {
            draw_rectangle(fx, sy + (2.0 - k as f32) * s, s, s, WHITE);
        }
    } else if u.weapon > 0 && u.carry.is_none() && !feral {
        // the blade (or spear tip) its town gave it, held in front, in the
        // colour of what it is made of
        let made = smithy::weapon_of(ctx.world, u.id).map(|i| i.material);
        let c = match made {
            Some(Material::Wood) => 0x9a6a3a,
            Some(Material::Stone) => 0x8a8a90,
            Some(Material::Iron) => 0xb0b4bc,
            Some(Material::Steel) => 0xe0e6ee,
            Some(Material::Star) => 0x9ab0ff,
            None => [0x9a6a3a, 0x9a9aa6, 0xe0e6ee][(u.weapon as usize - 1).min(2)],
        };
        let fx = if flip { sx - s } else { sx + w * s };
        draw_rectangle(fx, sy + s, s, 3.0 * s, col(c));
        if made == Some(Material::Star) && ((ctx.time * 4.0) as u32).wrapping_add(u.id.idx).is_multiple_of(5) {
            draw_rectangle(fx, sy, s, s, WHITE);
        }
    }
    if let Some((res, _)) = u.carry {
        let c = art.carry[match res {
            Resource::Food => 0,
            Resource::Wood => 1,
            Resource::Stone => 2,
            Resource::Ore => 3,
            Resource::Gold => 4,
            Resource::Salt => 5,
            Resource::Gems => 6,
        }];
        let cx = if flip { sx - 2.0 * s } else { sx + w * s };
        art.draw(c, cx, sy + 2.0 * s, s, false, WHITE);
    }
    if u.acting && ((ctx.time * 6.0) as u32).wrapping_add(u.id.idx) % 2 == 0 {
        let fx = if flip { sx - s } else { sx + w * s };
        draw_rectangle(fx, sy + s, s, s, col(0xf4f4f4));
    }
    if u.hp < u.max_hp && ctx.world.tick.saturating_sub(u.last_hit) < 90 {
        let frac = (u.hp.max(0) as f32 / u.max_hp as f32).clamp(0.0, 1.0);
        let (bw, bh) = (w.max(4.0) * s, s.max(1.0));
        let top = sy - if u.is_king() { 5.0 } else { 2.0 } * s;
        draw_rectangle(sx, top, bw, bh, col(ui::SHADOW));
        draw_rectangle(sx, top, bw * frac, bh, if frac > 0.5 { col(ui::GREEN) } else { col(ui::RED) });
    }
}

/// Little signs over a creature for the states it is in: the z of sleep,
/// stars round a stunned head, flames, drips, bubbles.
fn draw_states(ctx: &SceneCtx, u: &Unit, states: &[State], sx: f32, sy: f32, w: f32, s: f32) {
    let t = ctx.time;
    let k = ((t * 3.0) as u32).wrapping_add(u.id.idx);
    let mid = sx + (w / 2.0).floor() * s;
    for &st in states {
        match st {
            State::Asleep => {
                // a small z drifting up and away
                let rise = (k % 4) as f32;
                let (zx, zy) = (sx + (w + 0.5 + rise * 0.5) * s, sy - (1.0 + rise) * s);
                let c = col_a(0xd8e4ff, 1.0 - rise * 0.2);
                draw_rectangle(zx, zy, 3.0 * s, s, c);
                draw_rectangle(zx + s, zy + s, s, s, c);
                draw_rectangle(zx, zy + 2.0 * s, 3.0 * s, s, c);
            }
            State::Stunned => {
                for j in 0..2 {
                    let a = t as f32 * 6.0 + j as f32 * std::f32::consts::PI;
                    draw_rectangle((mid + a.cos() * 2.5 * s).round(), (sy - 2.0 * s + a.sin() * 0.8 * s).round(), s, s, col(0xf0e060));
                }
            }
            State::Burning => {
                for j in 0..3u32 {
                    let f = ((t * 9.0) as u32).wrapping_add(u.id.idx + j * 3);
                    let c = if f.is_multiple_of(2) { 0xffc040 } else { 0xff5a1a };
                    draw_rectangle(sx + ((f + j * 2) % (w as u32).max(1)) as f32 * s, sy - (f % 3) as f32 * s, s, s, col(c));
                }
            }
            State::Soaked if k.is_multiple_of(3) => draw_rectangle(sx + w * s, sy + (2.0 + (k % 2) as f32) * s, s, s, col_a(0x5aa8f0, 0.9)),
            State::Poisoned if k.is_multiple_of(2) => draw_rectangle(mid - s, sy - (1.0 + (k % 3) as f32) * s, s, s, col(0x7ad040)),
            State::Tipsy if k % 4 == 1 => draw_rectangle(mid + s, sy - 2.0 * s, s, s, col(0xf080c0)),
            State::Inspired if k % 3 != 2 => draw_rectangle(mid + ((k % 3) as f32 - 1.0) * s, sy - 2.0 * s, s, s, col(0xffd040)),
            State::Enraged if k.is_multiple_of(2) => {
                draw_rectangle(mid - s, sy - 2.0 * s, s, s, col(0xe03a3a));
                draw_rectangle(mid + s, sy - 2.0 * s, s, s, col(0xe03a3a));
            }
            State::Frightened if k.is_multiple_of(2) => {
                draw_rectangle(mid, sy - 4.0 * s, s, 2.0 * s, col(0xf4f4f4));
                draw_rectangle(mid, sy - 1.5 * s, s, s, col(0xf4f4f4));
            }
            _ => {}
        }
    }
}

/// A siege engine facing the town, with its frame going up while it is built.
fn draw_engine(ctx: &SceneCtx, a: &Army, e: &Engine, s: f32) {
    let art = ctx.art;
    let spr = art.engines[e.kind as usize][e.recoils() as usize];
    let (w, h) = art.size(spr);
    let (bx, by) = ctx.cam.world_to_screen(e.x as f32 + 0.5, (e.y + 1) as f32);
    let (sx, sy) = ((bx - w * s / 2.0).round(), (by - h * s).round());
    let aim = a.goal.and_then(|c| ctx.world.city(c)).map_or(e.aim.0, |c| c.cx);
    let flip = aim < e.x;
    if e.done() {
        art.draw(spr, sx, sy, s, flip, WHITE);
        return;
    }
    let part = e.work as f32 / e.kind.info().work as f32;
    art.draw(spr, sx, sy, s, flip, Color::new(0.75, 0.7, 0.6, 0.35 + 0.4 * part));
    draw_rectangle(sx, by + s, w * s, 2.0 * s, col(ui::SHADOW));
    draw_rectangle(sx, by + s, (w * s * part).round(), 2.0 * s, col(ui::ACCENT));
}

/// A standard on its pole, the cloth waving; (x, y) is the foot of the pole.
pub fn draw_standard(x: f32, y: f32, tall: f32, s: f32, c: Color, time: f64) {
    draw_rectangle(x - s, y - tall * s, 3.0 * s, tall * s, col(0x241a14));
    draw_rectangle(x, y - tall * s, s, tall * s, col(0xb08040));
    draw_rectangle(x - s, y - (tall + 1.0) * s, 3.0 * s, s, col(0xffd040));
    for k in 0..6 {
        let wave = ((time * 6.0 - k as f64 * 0.9).sin() * 0.8 * (k as f64 / 5.0)).round() as f32;
        let len = if k == 5 { 3.0 } else { 5.0 };
        let (cx, cy) = (x + (k as f32 + 1.0) * s, y + (wave - tall) * s);
        draw_rectangle(cx, cy - s, s, (len + 2.0) * s, col(0x241a14));
        draw_rectangle(cx, cy, s, len * s, c);
        draw_rectangle(cx, cy + 2.0 * s, s, s, Color::new((c.r * 1.3 + 0.2).min(1.0), (c.g * 1.3 + 0.2).min(1.0), (c.b * 1.3 + 0.2).min(1.0), 1.0));
    }
}

/// Far zoom: the terrain comes from the overview texture; creatures are dots.
fn draw_far(ctx: &SceneCtx) {
    let cam = ctx.cam;
    let tp = cam.tile_px;
    let (x0, y0, x1, y1) = cam.view_tiles(1);
    for b in ctx.world.buildings.iter().flatten() {
        if b.kind != BuildingKind::Hall || b.x > x1 || b.y > y1 || b.x + b.w < x0 || b.y + b.h < y0 {
            continue;
        }
        let (sx, sy) = cam.world_to_screen(b.x as f32, b.y as f32);
        let kc = team_color(ctx.world, ctx.world.city(b.city).map(|c| c.kingdom));
        draw_rectangle(sx - 1.0, sy - 1.0, b.w as f32 * tp + 2.0, b.h as f32 * tp + 2.0, col(ui::SHADOW));
        draw_rectangle(sx, sy, b.w as f32 * tp, b.h as f32 * tp, kc);
    }
    let dot = (tp * 0.75).max(1.0);
    for b in ctx.world.boats.iter().flatten() {
        let (bx, by) = boat_pos(b, ctx.alpha);
        if (bx as i32) < x0 || (bx as i32) > x1 || (by as i32) < y0 || (by as i32) > y1 {
            continue;
        }
        let (sx, sy) = cam.world_to_screen(bx, by);
        let d = dot + 1.0;
        draw_rectangle((sx - d / 2.0).round() - 1.0, (sy - d / 2.0).round() - 1.0, d + 2.0, d + 2.0, col(0xeee8da));
        draw_rectangle((sx - d / 2.0).round(), (sy - d / 2.0).round(), d, d, team_color(ctx.world, Some(b.kingdom)));
    }
    for c in ctx.world.caravans.iter().flatten() {
        let (cx, cy) = caravan_pos(c, ctx.alpha);
        if (cx as i32) < x0 || (cx as i32) > x1 || (cy as i32) < y0 || (cy as i32) > y1 {
            continue;
        }
        let (sx, sy) = cam.world_to_screen(cx, cy);
        let d = dot + 1.0;
        draw_rectangle((sx - d / 2.0).round() - 1.0, (sy - d / 2.0).round() - 1.0, d + 2.0, d + 2.0, col(0xf0c040));
        draw_rectangle((sx - d / 2.0).round(), (sy - d / 2.0).round(), d, d, team_color(ctx.world, Some(c.kingdom)));
    }
    for u in ctx.world.units.iter().filter(|u| !u.aboard()) {
        let (ux, uy) = unit_pos(u, ctx.alpha);
        if (ux as i32) < x0 || (ux as i32) > x1 || (uy as i32) < y0 || (uy as i32) > y1 {
            continue;
        }
        // shoals and crabs are too small to see from up here
        if matches!(u.species, species::FISH | species::CRAB) {
            continue;
        }
        let c = match u.species {
            species::DEER => col(0xa86a3a),
            species::GOAT => col(0xd8d4c8),
            species::CAMEL => col(0xd0a868),
            species::FOX => col(0xe07830),
            species::EAGLE => col(0x5a4030),
            species::SKELETON => col(0xe8e4d8),
            species::WHALE => col(0x4a5a78),
            species::SHARK => col(0x7a8494),
            species::GUARDIAN => col(0x2f6a30),
            species::EMBERBIRD => col(0xff7a28),
            species::OGRE => col(0x7a8a4a),
            species::SHEEP => col(0xf4f2ea),
            species::RABBIT => col(0xc0a888),
            species::WOLF => col(0x8a8a96),
            species::BEAR => col(0x6a4426),
            species::GOLEM => col(0x8a8478),
            species::SERPENT => col(0x3aa08e),
            _ => team_color(ctx.world, u.kingdom),
        };
        let (sx, sy) = cam.world_to_screen(ux, uy);
        draw_rectangle((sx - dot / 2.0).round(), (sy - dot / 2.0).round(), dot, dot, c);
    }
}
