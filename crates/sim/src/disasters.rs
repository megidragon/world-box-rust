//! Spontaneous disasters: now and then the world strikes on its own,
//! more often and in different ways depending on the era.

use serde::{Deserialize, Serialize};

use crate::ecology;
use crate::era;
use crate::events::{Event, LogKind};
use crate::laws::Law;
use crate::powers::{self, Power};
use crate::terrain::{Flora, Terrain};
use crate::world::{TICKS_PER_YEAR, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Disaster {
    Storm,
    Meteors,
    Quake,
    Wildfire,
    Eruption,
    Locusts,
}

/// In the order of `EraDef::weights`.
pub const ALL: [Disaster; 6] = [Disaster::Storm, Disaster::Meteors, Disaster::Quake, Disaster::Wildfire, Disaster::Eruption, Disaster::Locusts];

impl Disaster {
    pub fn law(self) -> Law {
        match self {
            Disaster::Storm => Law::Storms,
            Disaster::Meteors => Law::Meteors,
            Disaster::Quake => Law::Quakes,
            Disaster::Wildfire => Law::Wildfires,
            Disaster::Eruption => Law::Eruptions,
            Disaster::Locusts => Law::Locusts,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Disaster::Storm => "Tormenta eléctrica",
            Disaster::Meteors => "Lluvia de meteoritos",
            Disaster::Quake => "Terremoto",
            Disaster::Wildfire => "Incendio forestal",
            Disaster::Eruption => "Erupción volcánica",
            Disaster::Locusts => "Plaga de langosta",
        }
    }
}

/// A disaster that unfolds over several ticks.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ongoing {
    pub kind: Disaster,
    pub x: i32,
    pub y: i32,
    pub radius: i32,
    pub left: u32,
    pub next: u64,
    pub every: u32,
}

/// How often the world considers a new disaster, and the base odds.
const CHECK_EVERY: u64 = 120;
const BASE_CHANCE: f32 = 0.05;
/// Young worlds get some years of peace before nature turns on them.
const GRACE_YEARS: u64 = 10;

pub fn update(w: &mut World) {
    run_ongoing(w);
    if w.tick % CHECK_EVERY != 0 || w.tick < GRACE_YEARS * TICKS_PER_YEAR || !w.laws.get(Law::Disasters) {
        return;
    }
    let def = era::def(w.era.era);
    if !w.rng.chance(BASE_CHANCE * def.disasters) {
        return;
    }
    let allowed = |w: &World, i: usize| if w.laws.get(ALL[i].law()) { def.weights[i] } else { 0.0 };
    let total: f32 = (0..ALL.len()).map(|i| allowed(w, i)).sum();
    if total <= 0.0 {
        return;
    }
    let mut r = w.rng.f32() * total;
    for i in 0..ALL.len() {
        let weight = allowed(w, i);
        if weight <= 0.0 {
            continue;
        }
        r -= weight;
        if r <= 0.0 {
            start(w, ALL[i]);
            return;
        }
    }
}

/// Unleashes a disaster somewhere suitable. Returns false when the world
/// offers no place for it (no forests, no mountains...).
pub fn start(w: &mut World, kind: Disaster) -> bool {
    let tick = w.tick;
    match kind {
        Disaster::Storm => {
            let Some((x, y)) = target(w, |_, _| true) else { return false };
            let left = w.rng.range(4, 9) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 10, left, next: tick, every: 12 });
            announce(w, kind, x, y);
        }
        Disaster::Meteors => {
            let Some((x, y)) = target(w, |_, _| true) else { return false };
            let left = w.rng.range(1, 4) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 14, left, next: tick, every: 30 });
            announce(w, kind, x, y);
        }
        Disaster::Quake => {
            let Some((x, y)) = target(w, |_, _| true) else { return false };
            let r = w.rng.range(6, 11);
            announce(w, kind, x, y);
            powers::apply(w, Power::Earthquake, x, y, r);
        }
        Disaster::Wildfire => {
            let Some((x, y)) = target(w, |w, i| w.grid.flora[i] == Flora::Tree && w.grid.fire[i] == 0) else { return false };
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
                if w.grid.in_bounds(x + dx, y + dy) {
                    let i = w.grid.idx(x + dx, y + dy);
                    ecology::ignite(&mut w.grid, &mut w.fires, i);
                }
            }
            announce(w, kind, x, y);
        }
        Disaster::Locusts => {
            // swarms come down where the fields are
            let fields = |w: &World, i: usize| w.grid.flora[i] == Flora::Crop || (w.grid.flora[i] == Flora::Grass && w.grid.flora_stage[i] >= 2);
            let Some((x, y)) = target(w, fields) else { return false };
            let left = w.rng.range(20, 34) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 3, left, next: tick, every: 10 });
            announce(w, kind, x, y);
        }
        Disaster::Eruption => {
            let vent = |w: &World, i: usize| {
                matches!(w.grid.terrain_i(i), Terrain::Mountain | Terrain::Peak) && {
                    let (x, y) = w.grid.xy(i);
                    w.grid.count_around(x, y, 1, |j| w.grid.walkable_i(j)) > 0
                }
            };
            let Some((x, y)) = target(w, vent) else { return false };
            let left = w.rng.range(5, 10) as u32;
            w.ongoing.push(Ongoing { kind, x, y, radius: 2, left, next: tick, every: 14 });
            announce(w, kind, x, y);
        }
    }
    true
}

fn run_ongoing(w: &mut World) {
    let mut k = 0;
    while k < w.ongoing.len() {
        let o = w.ongoing[k].clone();
        if w.tick < o.next {
            k += 1;
            continue;
        }
        let x = (o.x + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.w - 1);
        let y = (o.y + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.h - 1);
        match o.kind {
            Disaster::Storm => {
                powers::strike(w, x, y, 1.5, 25);
                let i = w.grid.idx(x, y);
                ecology::ignite(&mut w.grid, &mut w.fires, i);
                w.remove_dead();
                // thunderstorms bring real rain, which keeps their fires in check
                if w.rng.chance(0.45) {
                    let rx = (o.x + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.w - 1);
                    let ry = (o.y + w.rng.range(-o.radius, o.radius + 1)).clamp(0, w.grid.h - 1);
                    powers::apply(w, Power::Rain, rx, ry, 5);
                }
            }
            Disaster::Meteors => {
                let r = w.rng.range(2, 5);
                powers::apply(w, Power::Meteor, x, y, r);
            }
            Disaster::Eruption => erupt(w, o.x, o.y),
            Disaster::Locusts => {
                let (nx, ny) = swarm(w, o.x, o.y, o.radius);
                (w.ongoing[k].x, w.ongoing[k].y) = (nx, ny);
            }
            Disaster::Quake | Disaster::Wildfire => {}
        }
        let o = &mut w.ongoing[k];
        o.left = o.left.saturating_sub(1);
        o.next = w.tick + o.every as u64;
        if o.left == 0 {
            w.ongoing.swap_remove(k);
        } else {
            k += 1;
        }
    }
}

/// One pulse of a locust swarm: it strips the plants under it and drifts
/// on, drawn to the nearest crops. Returns where it is now.
fn swarm(w: &mut World, x: i32, y: i32, r: i32) -> (i32, i32) {
    for yy in y - r..=y + r {
        for xx in x - r..=x + r {
            if !w.grid.in_bounds(xx, yy) || (xx - x).pow(2) + (yy - y).pow(2) > r * r {
                continue;
            }
            let i = w.grid.idx(xx, yy);
            let g = &mut w.grid;
            match g.flora[i] {
                Flora::Crop => {
                    g.flora[i] = Flora::None;
                    g.flora_stage[i] = 0;
                }
                Flora::Grass | Flora::Bush => g.flora_stage[i] = 0,
                _ => continue,
            }
            g.mark_dirty(xx, yy);
        }
    }
    w.push_event(Event::Swarm { x: x as f32 + 0.5, y: y as f32 + 0.5 });
    // drift: towards fields in sight, or with the wind
    let mut best: Option<((i32, i32), i32)> = None;
    for _ in 0..12 {
        let (dx, dy) = (w.rng.range(-8, 9), w.rng.range(-8, 9));
        let (tx, ty) = (x + dx, y + dy);
        if w.grid.in_bounds(tx, ty) && w.grid.flora[w.grid.idx(tx, ty)] == Flora::Crop {
            let d = dx * dx + dy * dy;
            if best.is_none_or(|b| d < b.1) {
                best = Some(((tx, ty), d));
            }
        }
    }
    let (tx, ty) = best.map_or((x + w.rng.range(-3, 4), y + w.rng.range(-3, 4)), |b| b.0);
    let step = |a: i32, b: i32| a + (b - a).clamp(-2, 2);
    ((step(x, tx)).clamp(0, w.grid.w - 1), (step(y, ty)).clamp(0, w.grid.h - 1))
}

/// One pulse of a volcano: lava wells up on the slopes next to the vent.
fn erupt(w: &mut World, vx: i32, vy: i32) {
    for _ in 0..w.rng.range(1, 3) {
        let (x, y) = (vx + w.rng.range(-2, 3), vy + w.rng.range(-2, 3));
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if w.grid.walkable_i(i) {
            ecology::set_lava(w, i, 0);
        }
    }
    w.push_event(Event::Eruption { x: vx as f32 + 0.5, y: vy as f32 + 0.5 });
}

/// A random spot matching `ok`. One time in four it lands on the outskirts
/// of a settlement, so that disasters are seen and felt without razing
/// young villages outright.
fn target(w: &mut World, ok: impl Fn(&World, usize) -> bool) -> Option<(i32, i32)> {
    let centres: Vec<(i32, i32)> = w.living_cities().map(|c| (c.cx, c.cy)).collect();
    for attempt in 0..600 {
        let (x, y) = if attempt % 4 == 0 && !centres.is_empty() {
            let (cx, cy) = centres[w.rng.below(centres.len() as u32) as usize];
            let ang = w.rng.f32() * std::f32::consts::TAU;
            let dist = w.rng.range_f32(10.0, 20.0);
            (cx + (ang.cos() * dist) as i32, cy + (ang.sin() * dist) as i32)
        } else {
            (w.rng.range(0, w.grid.w), w.rng.range(0, w.grid.h))
        };
        if !w.grid.in_bounds(x, y) {
            continue;
        }
        let i = w.grid.idx(x, y);
        if !w.grid.terrain_i(i).is_water() && ok(w, i) {
            return Some((x, y));
        }
    }
    None
}

fn announce(w: &mut World, kind: Disaster, x: i32, y: i32) {
    let near = w
        .living_cities()
        .map(|c| ((c.cx - x).pow(2) + (c.cy - y).pow(2), c.name.clone()))
        .filter(|(d, _)| *d <= 30 * 30)
        .min_by_key(|(d, _)| *d)
        .map(|(_, n)| n);
    let place = match near {
        Some(city) => format!("cerca de {city}"),
        None => "en tierras salvajes".to_string(),
    };
    w.log(LogKind::Disaster, format!("{} {place}", kind.name()), x, y);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    #[test]
    fn every_disaster_runs_its_course() {
        let mut w = World::new(&GenParams { width: 128, height: 96, seed: 21, ..Default::default() });
        for _ in 0..200 {
            w.step();
        }
        for kind in ALL {
            // some maps lack forests or mountains; the common ones must always work
            let started = start(&mut w, kind);
            if matches!(kind, Disaster::Storm | Disaster::Meteors | Disaster::Quake) {
                assert!(started, "{kind:?} found no place");
            }
        }
        assert!(w.chronicle.iter().filter(|e| e.kind == LogKind::Disaster).count() >= 3);
        for _ in 0..400 {
            w.step();
        }
        assert!(w.ongoing.is_empty(), "ongoing disasters must end");
    }

    #[test]
    fn laws_silence_disasters() {
        let mut w = World::new(&GenParams { width: 96, height: 64, seed: 2, civilizations: false, ..Default::default() });
        w.laws.set(Law::Disasters, false);
        for _ in 0..(CHECK_EVERY * 40) {
            w.step();
        }
        assert!(!w.chronicle.iter().any(|e| e.kind == LogKind::Disaster));
    }
}
