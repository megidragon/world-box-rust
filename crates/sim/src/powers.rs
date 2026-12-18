//! God powers: how the player's tools reshape the world.

use crate::books;
use crate::civ;
use crate::disasters::{self, Disaster};
use crate::ecology;
use crate::events::Event;
use crate::genetics;
use crate::geology::{self, Mineral};
use crate::health;
use crate::heart;
use crate::magic;
use crate::roads;
use crate::sea;
use crate::war;
use crate::relics;
use crate::ruins;
use crate::rng::hash2;
use crate::species::{self, Kind, SpeciesId};
use crate::terrain::*;
use crate::tongue;
use crate::traits::{GENE_MASK, GENETIC, Trait};
use crate::world::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Power {
    Raise,
    Lower,
    Paint(Terrain),
    /// Turns the land into another biome, whatever grows on it included.
    Biome(Biome),
    /// Draws a track, one tile wide; over the water, a bridge.
    Road,
    /// Throws a stone bridge over the water, from shore to shore.
    Bridge,
    Lava,
    Forest,
    Fertilize,
    Clear,
    Spawn(SpeciesId),
    Fire,
    Lightning,
    Meteor,
    Rain,
    Earthquake,
    /// Grants the Blessed trait and heals.
    Bless,
    /// Inflicts the Cursed trait.
    Curse,
    /// Rewrites one gene for good: the trait shows and is inherited.
    Mutate,
    /// Unleashes a new disease among the people touched.
    Plague,
    /// Cures and heals, leaving the cured immune.
    Heal,
    /// Calls down a disaster that unfolds over time.
    Unleash(Disaster),
    /// Leaves a barrel of black powder, which any spark sets off.
    Powder,
    /// The end of the world, within reach of it.
    Cataclysm,
    /// A copy of every creature touched, genes and traits included.
    Clone,
    /// Lifts the spirits of everyone touched.
    Joy,
    /// People touched fall in love two by two.
    Love,
    /// People touched come to hate each other.
    Spite,
    /// The town touched wakes up speaking a language nobody else knows.
    Babel,
    /// Someone touched writes a masterpiece.
    Muse,
    /// An age of wind and water, which rounds the land off.
    Weather,
    /// Lays a lode bare.
    Lode(Mineral),
    /// Gives someone the gift of magic or, to those who have it, another art.
    Gift,
    /// Puts out the magic of everyone touched.
    Silence,
    /// Puts a warrior at the head of their realm's army.
    Promote,
    /// Heals soldiers and stirs their armies.
    Rouse,
    /// The nearest town sends an expedition to the ruins.
    Delve,
    /// Gives a legendary weapon to the nearest soul.
    Bestow,
    /// The lineage of the beast touched wakes up as a people.
    Awaken,
    /// The moon's curse on everyone touched.
    Moon,
    /// The living ember in everyone touched.
    Ember,
    /// The monster touched becomes a lord with a name of its own.
    Legend,
    /// The creature touched does what the player says.
    Possess,
    /// A stone wall nobody gets past.
    Wall,
    /// A wall of stakes, which burns.
    Palisade,
    /// A trench that fills with water once it reaches the sea or a lake.
    Ditch,
    /// Takes away one kind of thing only.
    Erase(crate::shaping::Eraser),
    /// Paints the border of the town under the brush over the land around.
    Border,
    /// Cuts land away from the towns.
    Cede,
    /// Freezes the water and chills whoever is there.
    Freeze,
    /// Melts the ice.
    Thaw,
}

/// Radius of the crater a cataclysm opens.
pub const CATACLYSM: i32 = 13;
/// Creatures copied at most by one touch.
const MAX_CLONES: usize = 24;

impl Power {
    /// Brush powers are applied continuously while the mouse is held down;
    /// the others fire once per click (or at a slow repeat rate).
    pub fn is_brush(self) -> bool {
        matches!(
            self,
            Power::Raise
                | Power::Lower
                | Power::Paint(_)
                | Power::Biome(_)
                | Power::Road
                | Power::Lava
                | Power::Forest
                | Power::Fertilize
                | Power::Clear
                | Power::Fire
                | Power::Weather
                | Power::Wall
                | Power::Palisade
                | Power::Ditch
                | Power::Erase(_)
                | Power::Border
                | Power::Cede
                | Power::Freeze
                | Power::Thaw
        )
    }
}

pub fn apply(w: &mut World, power: Power, cx: i32, cy: i32, radius: i32) {
    match power {
        Power::Raise | Power::Lower => {
            let sign = if power == Power::Raise { 1 } else { -1 };
            let r = radius as f32 + 1.0;
            for_circle(w, cx, cy, radius, |w, x, y, d| {
                let delta = (2.0 + 5.0 * (1.0 - d / r)).round() as i32 * sign;
                let i = w.grid.idx(x, y);
                let h = (w.grid.height[i] as i32 + delta).clamp(0, 255) as u8;
                set_height(w, i, h);
            });
        }
        Power::Paint(t) => {
            let (lo, hi) = t.band();
            let span = (hi - lo) as u32;
            for_circle(w, cx, cy, radius, |w, x, y, _| {
                let i = w.grid.idx(x, y);
                if w.grid.terrain_i(i) != t {
                    let h = lo as u32 + span / 6 + hash2(x, y, 77) % (span * 2 / 3 + 1);
                    set_height(w, i, h.min(255) as u8);
                }
            });
        }
        Power::Biome(b) => for_circle(w, cx, cy, radius, |w, x, y, _| {
            let i = w.grid.idx(x, y);
            let g = &mut w.grid;
            if g.biome[i] != b {
                g.biome[i] = b;
                // the soil takes on its damp, so its own woods can grow
                g.moisture[i] = ((g.moisture[i] as f32 + b.moisture() * 255.0 * 2.0) / 3.0) as u8;
                g.mark_dirty(x, y);
            }
        }),
        Power::Road => {
            if w.grid.in_bounds(cx, cy) {
                let i = w.grid.idx(cx, cy);
                if roads::fits(&w.grid, i, false) {
                    roads::pave(&mut w.grid, i, Surface::Road);
                    if w.grid.is_water_i(i) {
                        roads::square_up(&mut w.grid, cx, cy);
                        w.regions_dirty = true;
                    }
                }
            }
        }
        Power::Bridge => {
            for i in roads::span_at(&w.grid, cx, cy) {
                roads::pave(&mut w.grid, i, Surface::Paved);
                w.regions_dirty = true;
            }
        }
        Power::Lava => for_circle(w, cx, cy, radius, |w, x, y, _| {
            let i = w.grid.idx(x, y);
            ecology::set_lava(w, i, 0);
        }),
        Power::Forest => for_circle(w, cx, cy, radius, |w, x, y, _| {
            let i = w.grid.idx(x, y);
            let g = &mut w.grid;
            if matches!(g.terrain_i(i), Terrain::Land | Terrain::Hills)
                && g.surface[i] == Surface::Natural
                && g.building[i] == 0
                && g.lode[i] == 0
                && g.flora[i] != Flora::Tree
                && w.rng.chance(0.55)
            {
                g.flora[i] = Flora::Tree;
                g.flora_stage[i] = w.rng.range(0, 2) as u8;
                g.mark_dirty(x, y);
            }
        }),
        Power::Fertilize => for_circle(w, cx, cy, radius, |w, x, y, _| fertilize(w, x, y)),
        Power::Clear => for_circle(w, cx, cy, radius, |w, x, y, _| {
            let i = w.grid.idx(x, y);
            let b = w.grid.building[i];
            if b != 0 {
                civ::destroy_building(w, b - 1);
            }
            let g = &mut w.grid;
            g.flora[i] = Flora::None;
            g.flora_stage[i] = 0;
            g.fire[i] = 0;
            if g.surface[i] != Surface::Natural {
                g.surface[i] = Surface::Natural;
                g.surface_timer[i] = 0;
                w.regions_dirty = true;
            }
            g.mark_dirty(x, y);
        }),
        Power::Spawn(sp) => {
            let def = species::def(sp);
            let age = def.adult_age as f32
                + if def.kind == Kind::Sapient { 2.0 + w.rng.f32() * 10.0 } else { w.rng.f32() * 2.0 };
            let id = w.spawn_unit(sp, cx, cy, age);
            // a monster sent by the gods comes awake and angry
            if let Some(u) = id.and_then(|id| w.units.get_mut(id)).filter(|_| def.kind == Kind::Monster) {
                u.flags |= crate::unit::FLAG_AWAKE;
            }
        }
        Power::Fire => for_circle(w, cx, cy, radius.min(3), |w, x, y, _| {
            let i = w.grid.idx(x, y);
            ecology::ignite(&mut w.grid, &mut w.fires, i);
        }),
        Power::Lightning => {
            lightning(w, cx, cy);
            crate::bestiary::thunder(w, cx, cy);
        }
        Power::Meteor => {
            blast(w, cx, cy, radius.clamp(3, 8), 45);
            // some stones fall whole: iron from the sky
            if w.grid.in_bounds(cx, cy) && w.rng.chance(0.4) {
                let i = w.grid.idx(cx, cy);
                geology::bury(w, i, Mineral::Iron);
                crate::smithy::star_fall(w, cx, cy);
            }
        }
        Power::Lode(m) => {
            if w.grid.in_bounds(cx, cy) {
                let i = w.grid.idx(cx, cy);
                geology::lose(w, i);
                geology::bury(w, i, m);
            }
        }
        Power::Gift => magic::bestow(w, cx, cy, radius),
        Power::Silence => magic::silence(w, cx, cy, radius),
        Power::Promote => {
            war::promote(w, cx, cy, radius);
        }
        Power::Rouse => war::rouse(w, cx, cy, radius),
        Power::Delve => {
            ruins::summon(w, cx, cy, radius);
        }
        Power::Bestow => {
            relics::bestow(w, cx, cy, radius);
        }
        Power::Weather => for_circle(w, cx, cy, radius, |w, x, y, _| {
            let i = w.grid.idx(x, y);
            geology::weather(w, i);
        }),
        Power::Rain => rain(w, cx, cy, radius.max(4)),
        Power::Earthquake => quake(w, cx, cy, radius.max(5)),
        Power::Bless => touch(w, cx, cy, radius, 0xffe070, |_, u| {
            u.add_trait(Trait::Blessed);
            u.hp = u.max_hp;
        }),
        Power::Curse => touch(w, cx, cy, radius, 0xa060e0, |_, u| {
            u.add_trait(Trait::Cursed);
        }),
        Power::Mutate => touch(w, cx, cy, radius, 0x60e0c0, |rng, u| mutate(rng, u)),
        Power::Plague => plague(w, cx, cy, radius),
        Power::Heal => {
            touch(w, cx, cy, radius, 0xf0f8e0, |_, u| {
                health::cure(u);
                u.hp = u.max_hp;
            });
            for id in within(w, cx, cy, radius) {
                crate::blight::cure(w, id);
                for s in crate::body::State::ALL.into_iter().filter(|s| !s.info().good && !matches!(s, crate::body::State::Asleep | crate::body::State::Exhausted)) {
                    crate::body::clear(w, id, s);
                }
            }
        }
        Power::Awaken => {
            let beast = within(w, cx, cy, radius).into_iter().filter_map(|id| w.units.get(id)).find(|u| species::awakens_as(u.species).is_some()).map(|u| u.lineage);
            if let Some(l) = beast {
                crate::awakening::nudge(w, l);
            }
        }
        Power::Moon => {
            crate::blight::smite(w, crate::blight::Blight::Moon, cx, cy, radius);
        }
        Power::Ember => {
            crate::blight::smite(w, crate::blight::Blight::Ember, cx, cy, radius);
        }
        Power::Legend => {
            let monster = within(w, cx, cy, radius.max(2)).into_iter().find(|&id| w.units.get(id).is_some_and(|u| species::def(u.species).kind == species::Kind::Monster) && crate::bestiary::lord_of(w, id).is_none());
            if let Some(id) = monster {
                crate::bestiary::crown(w, id);
            }
        }
        Power::Possess => {
            let near = within(w, cx, cy, radius.max(1)).into_iter().min_by(|a, b| {
                let d = |id: &crate::unit::UnitId| w.units.get(*id).map_or(f32::MAX, |u| u.dist2(cx as f32 + 0.5, cy as f32 + 0.5));
                d(a).total_cmp(&d(b))
            });
            if let Some(id) = near {
                crate::possess::seize(w, id);
            }
        }
        Power::Wall => crate::shaping::wall(w, cx, cy, radius, Surface::Wall),
        Power::Palisade => crate::shaping::wall(w, cx, cy, radius, Surface::Palisade),
        Power::Ditch => crate::shaping::dig(w, cx, cy, radius),
        Power::Erase(e) => crate::shaping::erase(w, e, cx, cy, radius),
        Power::Border => {
            crate::shaping::claim(w, cx, cy, radius);
        }
        Power::Cede => crate::shaping::cede(w, cx, cy, radius),
        Power::Freeze => crate::frost::freeze(w, cx, cy, radius),
        Power::Thaw => crate::frost::thaw(w, cx, cy, radius),
        Power::Unleash(kind) => disasters::unleash(w, kind, cx, cy),
        Power::Powder => disasters::place_powder(w, cx, cy),
        Power::Cataclysm => cataclysm(w, cx, cy),
        Power::Clone => clone_near(w, cx, cy, radius),
        Power::Joy => heart::gladden(w, cx, cy, radius),
        Power::Love => heart::enamour(w, cx, cy, radius),
        Power::Spite => heart::embitter(w, cx, cy, radius),
        Power::Babel => {
            if w.city_at(cx, cy).is_some_and(|c| tongue::confuse(w, c)) {
                w.push_event(Event::Magic { x: cx as f32 + 0.5, y: cy as f32 + 0.5, color: 0x80d0f0 });
            }
        }
        Power::Muse => {
            if books::inspire(w, cx, cy, radius.max(3)).is_some() {
                w.push_event(Event::Magic { x: cx as f32 + 0.5, y: cy as f32 + 0.5, color: 0xf0d8a0 });
            }
        }
    }
    w.remove_dead();
}

/// Applies `f` to every creature within the brush.
fn touch(w: &mut World, cx: i32, cy: i32, r: i32, color: u32, mut f: impl FnMut(&mut crate::rng::Rng, &mut crate::unit::Unit)) {
    let (x, y) = (cx as f32 + 0.5, cy as f32 + 0.5);
    let reach = r as f32 + 0.5;
    let hit: Vec<u32> = w.units.iter().filter(|u| u.dist2(x, y) <= reach * reach).map(|u| u.id.idx).collect();
    for idx in hit {
        let World { units, rng, events, .. } = w;
        let Some(u) = units.get_idx_mut(idx) else { continue };
        f(rng, u);
        if events.len() < 6_000 {
            events.push(Event::Magic { x: u.x, y: u.y, color });
        }
    }
}

/// A disease sent by the gods: it starts among the people in the brush.
fn plague(w: &mut World, cx: i32, cy: i32, r: i32) {
    let (x, y) = (cx as f32 + 0.5, cy as f32 + 0.5);
    let reach = r as f32 + 0.5;
    let hit: Vec<(u32, SpeciesId, f32, f32)> = w
        .units
        .iter()
        .filter(|u| species::is_sapient(u.species) && u.dist2(x, y) <= reach * reach)
        .map(|u| (u.id.idx, u.species, u.x, u.y))
        .collect();
    let Some(&(_, sp, _, _)) = hit.first() else { return };
    let place = w.city_at(cx, cy).and_then(|c| w.city(c)).map_or("tierras salvajes".to_string(), |c| c.name.clone());
    let d = health::new_disease(w, sp, &place);
    let mut sick = 0;
    for (idx, _, ux, uy) in hit {
        if health::infect(w, idx, d) {
            sick += 1;
            w.push_event(Event::Magic { x: ux, y: uy, color: 0x80c060 });
        }
    }
    if sick > 0 {
        let called = w.diseases[d as usize].called();
        w.log(crate::events::LogKind::Disaster, format!("Los dioses desatan {called} en {place}"), cx, cy);
    }
}

/// Makes a random hereditary trait the creature lacks show for good: both
/// copies of the gene are rewritten, so its children inherit it too.
pub fn mutate(rng: &mut crate::rng::Rng, u: &mut crate::unit::Unit) {
    for _ in 0..20 {
        let t = Trait::ALL[rng.below(GENETIC as u32) as usize];
        if !u.has(t) {
            give_trait(u, t, true);
            return;
        }
    }
}

/// Gives a creature a trait, or takes it away, for good: hereditary ones are
/// written into both copies of its genes, so its children follow.
pub fn give_trait(u: &mut crate::unit::Unit, t: Trait, on: bool) {
    let drop = t.info().opposite.map_or(0, |o| o.bit());
    if t.bit() & GENE_MASK as u64 == 0 {
        let traits = if on { (u.traits | t.bit()) & !drop } else { u.traits & !t.bit() };
        u.set_traits(traits);
        return;
    }
    let bit = t.bit() as u32;
    for copy in u.genes.iter_mut() {
        *copy = if on { (*copy | bit) & !(drop as u32) } else { *copy & !bit };
    }
    let rest = u.traits & !(GENE_MASK as u64);
    u.set_traits(rest | genetics::express(u.genes));
}

/// Writes or wipes one of the two copies of a hereditary trait, and lets the
/// creature show whatever its genes now say. Anything else is left alone.
pub fn set_gene(u: &mut crate::unit::Unit, t: Trait, copy: usize, on: bool) {
    let bit = t.bit() as u32;
    if bit & GENE_MASK == 0 || copy > 1 {
        return;
    }
    u.genes[copy] = if on { u.genes[copy] | bit } else { u.genes[copy] & !bit };
    let rest = u.traits & !(GENE_MASK as u64);
    u.set_traits(rest | genetics::express(u.genes));
}

/// Copies every creature in the brush, beside the original.
fn clone_near(w: &mut World, cx: i32, cy: i32, r: i32) {
    let (x, y) = (cx as f32 + 0.5, cy as f32 + 0.5);
    let reach = r as f32 + 0.5;
    let hit: Vec<_> = w.units.iter().filter(|u| !u.aboard() && u.dist2(x, y) <= reach * reach).map(|u| u.id).take(MAX_CLONES).collect();
    for id in hit {
        if let Some(u) = w.spawn_copy(id).and_then(|id| w.units.get(id)) {
            let (x, y) = (u.x, u.y);
            w.push_event(Event::Magic { x, y, color: 0x90c8f0 });
        }
    }
}

/// Holds a creature in the air at (x, y): whatever it was doing is forgotten.
pub fn carry(w: &mut World, id: crate::unit::UnitId, x: f32, y: f32, hp: i32) {
    if !w.grid.in_bounds(x.floor() as i32, y.floor() as i32) {
        return;
    }
    let Some(u) = w.units.get_mut(id).filter(|u| !u.aboard()) else { return };
    (u.x, u.y, u.px, u.py) = (x, y, x, y);
    (u.hp, u.think) = (hp, 10);
    u.path.clear();
    u.task = crate::unit::Task::Idle;
}

/// Throws the creatures within `r` tiles through the air, round and out.
pub fn fling(w: &mut World, x: f32, y: f32, r: f32, dmg: i32) {
    let now = w.tick;
    let hit: Vec<u32> = w.units.iter().filter(|u| !u.aboard() && u.dist2(x, y) <= r * r).map(|u| u.id.idx).collect();
    for idx in hit {
        let Some((ux, uy, sp)) = w.units.get_idx(idx).map(|u| (u.x, u.y, u.species)) else { continue };
        let angle = (uy - y).atan2(ux - x) + w.rng.range_f32(0.4, 1.6);
        let throw = w.rng.range_f32(1.5, 4.0);
        let (nx, ny) = (ux + angle.cos() * throw, uy + angle.sin() * throw);
        let (tx, ty) = (nx.floor() as i32, ny.floor() as i32);
        // they land where they can stand (or swim): never in a wall of rock
        let lands = w.grid.in_bounds(tx, ty) && if species::swims(sp) { w.grid.terrain(tx, ty).is_water() } else { w.grid.walkable(tx, ty) };
        let Some(u) = w.units.get_idx_mut(idx) else { continue };
        if lands {
            (u.x, u.y) = (nx, ny);
            u.path.clear();
            u.task = crate::unit::Task::Idle;
        }
        u.hp -= dmg;
        (u.last_hit, u.think) = (now, 0);
        if u.hp <= 0 {
            u.dead = true;
        }
    }
}

/// Raises a cone of rock out of the sea or the plain.
pub fn raise_cone(w: &mut World, cx: i32, cy: i32, r: i32) {
    for_circle(w, cx, cy, r, |w, x, y, d| {
        let i = w.grid.idx(x, y);
        let h = Terrain::Mountain.band().0 as f32 + 6.0 - d / (r as f32 + 0.5) * (Terrain::Mountain.band().0 as f32 - H_SAND as f32);
        set_height(w, i, w.grid.height[i].max(h as u8));
    });
}

/// A blast that levels everything, with a shock wave well beyond the crater.
fn cataclysm(w: &mut World, cx: i32, cy: i32) {
    let place = w.city_at(cx, cy).and_then(|c| w.city(c)).map_or("tierras salvajes".to_string(), |c| c.name.clone());
    w.log(crate::events::LogKind::Disaster, format!("Los dioses desatan un cataclismo en {place}"), cx, cy);
    let (fx, fy) = (cx as f32 + 0.5, cy as f32 + 0.5);
    fling(w, fx, fy, CATACLYSM as f32 * 2.0, 12);
    for_circle(w, cx, cy, CATACLYSM * 2 - 4, |w, x, y, d| {
        let i = w.grid.idx(x, y);
        let near = 1.0 - d / (CATACLYSM as f32 * 2.0);
        let b = w.grid.building[i];
        if b != 0 {
            civ::damage_building(w, b - 1, (near * 60.0) as i32);
        }
        let g = &mut w.grid;
        if g.flora[i] == Flora::Tree && w.rng.chance(near) {
            g.flora[i] = Flora::Grass;
            g.flora_stage[i] = 0;
            g.mark_dirty(x, y);
        }
    });
    blast(w, cx, cy, CATACLYSM, 60);
}

fn for_circle(w: &mut World, cx: i32, cy: i32, r: i32, mut f: impl FnMut(&mut World, i32, i32, f32)) {
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            if !w.grid.in_bounds(x, y) {
                continue;
            }
            let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt();
            if d <= r as f32 + 0.5 {
                f(w, x, y, d);
            }
        }
    }
}

/// Changes a tile's height and cleans up whatever no longer fits the new terrain.
pub fn set_height(w: &mut World, i: usize, h: u8) {
    let old = w.grid.terrain_i(i);
    w.grid.height[i] = h;
    let new = w.grid.terrain_i(i);
    w.grid.mark_dirty_i(i);
    if old == new {
        return;
    }
    // what can be walked or sailed only changes at the shore and the peaks
    if old.is_water() != new.is_water() || old == Terrain::Peak || new == Terrain::Peak {
        w.regions_dirty = true;
    }
    if new.is_water() || new == Terrain::Peak {
        geology::lose(w, i);
    }
    {
        let g = &mut w.grid;
        if new.is_water() || matches!(new, Terrain::Mountain | Terrain::Peak) {
            g.flora[i] = Flora::None;
            g.flora_stage[i] = 0;
        }
        if new == Terrain::Peak || new.is_water() && !(old.is_water() && g.surface[i].is_bridge()) {
            g.fire[i] = 0;
            g.surface[i] = Surface::Natural;
            g.surface_timer[i] = 0;
        } else if !new.is_water() {
            // the land rises under a bridge, which goes on as a road
            match g.surface[i] {
                Surface::Bridge => g.surface[i] = Surface::Road,
                Surface::StoneBridge => g.surface[i] = Surface::Paved,
                _ => {}
            }
        }
        if new == Terrain::Deep {
            g.owner[i] = 0;
        }
        if old.is_water() && !new.is_water() {
            g.flora[i] = Flora::None;
        }
    }
    let b = w.grid.building[i];
    if b != 0 && !matches!(new, Terrain::Land | Terrain::Sand | Terrain::Hills) {
        civ::destroy_building(w, b - 1);
    }
}

fn fertilize(w: &mut World, x: i32, y: i32) {
    let i = w.grid.idx(x, y);
    let g = &mut w.grid;
    if g.surface[i] == Surface::Ash {
        g.surface[i] = Surface::Natural;
        g.surface_timer[i] = 0;
    }
    if !matches!(g.terrain_i(i), Terrain::Land | Terrain::Hills) || g.building[i] != 0 || g.lode[i] != 0 {
        return;
    }
    match g.flora[i] {
        Flora::None if g.surface[i] == Surface::Natural => {
            g.flora[i] = Flora::Grass;
            g.flora_stage[i] = 2;
        }
        Flora::Grass => g.flora_stage[i] = 3,
        Flora::Bush => g.flora_stage[i] = 3,
        Flora::Crop | Flora::Sapling => g.flora_stage[i] = (g.flora_stage[i] + 1).min(3),
        _ => {}
    }
    g.mark_dirty(x, y);
}

fn damage_units(w: &mut World, x: f32, y: f32, r: f32, dmg: i32) {
    let now = w.tick;
    for u in w.units.iter_mut() {
        if u.dist2(x, y) <= r * r {
            u.hp -= dmg;
            u.last_hit = now;
            u.think = 0;
            if u.hp <= 0 {
                u.dead = true;
            } else if dmg >= 10 {
                // whoever lives through a catastrophe comes out tougher
                u.add_trait(Trait::Survivor);
            }
        }
    }
}

fn lightning(w: &mut World, x: i32, y: i32) {
    strike(w, x, y, 2.2, 60);
}

/// A lightning bolt; storms use weaker ones than the player's.
pub fn strike(w: &mut World, x: i32, y: i32, reach: f32, damage: i32) {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    w.push_event(Event::Lightning { x: fx, y: fy });
    damage_units(w, fx, fy, reach, damage);
    sea::sink_near(w, fx, fy, reach.min(1.5));
    for_circle(w, x, y, 1, |w, xx, yy, _| {
        let i = w.grid.idx(xx, yy);
        ecology::ignite(&mut w.grid, &mut w.fires, i);
        let b = w.grid.building[i];
        if b != 0 {
            civ::damage_building(w, b - 1, 40);
        }
    });
}

/// An explosion: a crater `depth` deep at the middle, everything in it
/// destroyed and fires around it. Powder nearby goes off in turn.
pub fn blast(w: &mut World, cx: i32, cy: i32, r: i32, depth: i32) {
    let (fx, fy) = (cx as f32 + 0.5, cy as f32 + 0.5);
    w.push_event(Event::Explosion { x: fx, y: fy, radius: r as f32 });
    let rf = r as f32 + 0.5;
    for_circle(w, cx, cy, r + 2, |w, x, y, d| {
        let i = w.grid.idx(x, y);
        if d <= rf {
            let b = w.grid.building[i];
            if b != 0 {
                civ::destroy_building(w, b - 1);
            }
            // walls and trenches go with the blast
            w.regions_dirty |= w.grid.surface[i].blocks();
            let dig = ((1.0 - d / rf) * depth as f32) as i32 + depth / 6 + 1;
            let h = (w.grid.height[i] as i32 - dig).clamp(5, 255) as u8;
            set_height(w, i, h);
            let g = &mut w.grid;
            if !g.terrain_i(i).is_water() {
                g.flora[i] = Flora::None;
                g.flora_stage[i] = 0;
                g.surface[i] = Surface::Ash;
                g.surface_timer[i] = 0;
            } else if g.surface[i].is_bridge() {
                roads::collapse(g, i);
                w.regions_dirty = true;
            }
        } else if w.rng.chance(0.5) {
            ecology::ignite(&mut w.grid, &mut w.fires, i);
        }
    });
    damage_units(w, fx, fy, r as f32 + 1.5, 150);
    sea::sink_near(w, fx, fy, r as f32 + 1.0);
    disasters::light_powder(w, cx, cy, r + 3);
}

/// Creatures within reach of (cx, cy).
fn within(w: &World, cx: i32, cy: i32, r: i32) -> Vec<crate::unit::UnitId> {
    let (x, y) = (cx as f32 + 0.5, cy as f32 + 0.5);
    let reach = r as f32 + 0.5;
    w.units.iter().filter(|u| u.dist2(x, y) <= reach * reach).map(|u| u.id).collect()
}

fn rain(w: &mut World, cx: i32, cy: i32, r: i32) {
    w.push_event(Event::Rain { x: cx as f32 + 0.5, y: cy as f32 + 0.5, radius: r as f32 });
    for id in within(w, cx, cy, r) {
        crate::body::soak(w, id);
    }
    for_circle(w, cx, cy, r, |w, x, y, _| {
        let i = w.grid.idx(x, y);
        w.grid.fire[i] = 0;
        if w.grid.surface[i] == Surface::Lava {
            w.grid.surface[i] = Surface::Ash;
            w.grid.surface_timer[i] = 0;
            w.regions_dirty = true;
        }
        geology::wash(w, i);
        if w.rng.chance(0.6) {
            fertilize(w, x, y);
        }
        w.grid.mark_dirty(x, y);
    });
}

pub(crate) fn quake(w: &mut World, cx: i32, cy: i32, r: i32) {
    w.push_event(Event::Explosion { x: cx as f32 + 0.5, y: cy as f32 + 0.5, radius: 0.0 });
    for_circle(w, cx, cy, r, |w, x, y, _| {
        let i = w.grid.idx(x, y);
        // the ground buckles, but the shoreline stays where it was
        if w.rng.chance(0.45) && !w.grid.terrain_i(i).is_water() {
            let delta = w.rng.range(-9, 10);
            let h = (w.grid.height[i] as i32 + delta).clamp(H_SAND as i32, 255) as u8;
            set_height(w, i, h);
        }
        let b = w.grid.building[i];
        if b != 0 && w.rng.chance(0.3) {
            civ::damage_building(w, b - 1, 25);
        }
        let falls = match w.grid.surface[i] {
            Surface::Wall => 0.12,
            Surface::Palisade => 0.2,
            _ => 0.0,
        };
        if falls > 0.0 && w.rng.chance(falls) {
            crate::shaping::knock(w, i);
            return;
        }
        let sways = match w.grid.surface[i] {
            Surface::Bridge => 0.2,
            Surface::StoneBridge => 0.1,
            _ => return,
        };
        if w.rng.chance(sways) {
            roads::collapse(&mut w.grid, i);
            w.regions_dirty = true;
        }
    });
    damage_units(w, cx as f32 + 0.5, cy as f32 + 0.5, r as f32, 4);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    #[test]
    fn painting_ocean_drowns_buildings_and_land() {
        let mut w = World::new(&GenParams { width: 96, height: 64, seed: 5, ..Default::default() });
        for _ in 0..400 {
            w.step();
        }
        let city = w.living_cities().next().map(|c| (c.cx, c.cy));
        if let Some((cx, cy)) = city {
            apply(&mut w, Power::Paint(Terrain::Deep), cx, cy, 4);
            for _ in 0..20 {
                w.step();
            }
            assert!(w.grid.terrain(cx, cy).is_water());
            assert!(w.living_cities().all(|c| (c.cx, c.cy) != (cx, cy)), "hall under the sea is gone");
        }
    }

    #[test]
    fn blessings_curses_and_mutations_touch_creatures() {
        let mut w = World::new(&GenParams::wild(96, 64, 6));
        let (id, x, y) = w.units.iter().map(|u| (u.id, u.tile().0, u.tile().1)).next().unwrap();
        let before = w.units.get(id).unwrap().max_hp;
        apply(&mut w, Power::Bless, x, y, 0);
        let u = w.units.get(id).unwrap();
        assert!(u.has(Trait::Blessed) && u.max_hp > before && u.hp == u.max_hp);
        apply(&mut w, Power::Curse, x, y, 0);
        let u = w.units.get(id).unwrap();
        assert!(u.has(Trait::Cursed) && !u.has(Trait::Blessed), "a curse replaces a blessing");
        let before = w.units.get(id).unwrap().traits;
        apply(&mut w, Power::Mutate, x, y, 0);
        let u = w.units.get(id).unwrap();
        assert_ne!(u.traits & !before & GENE_MASK as u64, 0, "a new hereditary trait shows");
        assert_eq!(genetics::express(u.genes), u.traits & GENE_MASK as u64, "mutations live in the genes");
    }

    #[test]
    fn meteor_leaves_a_crater() {
        let mut w = World::new(&GenParams::wild(96, 64, 6));
        let (x, y) = (48, 32);
        let before = w.grid.height[w.grid.idx(x, y)];
        apply(&mut w, Power::Meteor, x, y, 4);
        assert!(w.grid.height[w.grid.idx(x, y)] < before);
    }

    #[test]
    fn one_copy_of_a_gene_shows_only_when_it_is_dominant() {
        let mut w = World::new(&GenParams::wild(96, 64, 6));
        let id = w.units.iter().map(|u| u.id).next().unwrap();
        let u = w.units.get_mut(id).unwrap();
        for t in [Trait::Giant, Trait::Small, Trait::Robust, Trait::Frail] {
            give_trait(u, t, false);
        }
        set_gene(u, Trait::Giant, 0, true);
        assert!(!u.has(Trait::Giant), "one copy of a recessive gene stays hidden");
        assert!(genetics::carried(u.genes) & Trait::Giant.bit() != 0, "but it is carried");
        set_gene(u, Trait::Giant, 1, true);
        assert!(u.has(Trait::Giant), "two copies show");
        set_gene(u, Trait::Giant, 0, false);
        assert!(!u.has(Trait::Giant));
        set_gene(u, Trait::Robust, 1, true);
        assert!(u.has(Trait::Robust), "one copy of a dominant gene is enough");
        let before = (u.genes, u.traits);
        set_gene(u, Trait::Blessed, 0, true);
        assert_eq!((u.genes, u.traits), before, "what is not in the blood has no copies");
    }

    #[test]
    fn traits_are_given_and_taken_for_good() {
        let mut w = World::new(&GenParams::wild(96, 64, 6));
        let id = w.units.iter().map(|u| u.id).next().unwrap();
        let u = w.units.get_mut(id).unwrap();
        give_trait(u, Trait::Giant, true);
        assert!(u.has(Trait::Giant));
        assert_eq!(genetics::express(u.genes), u.traits & GENE_MASK as u64, "it is in the blood");
        give_trait(u, Trait::Small, true);
        assert!(u.has(Trait::Small) && !u.has(Trait::Giant), "opposites give way");
        give_trait(u, Trait::Small, false);
        assert!(!u.has(Trait::Small) && u.genes.iter().all(|g| g & Trait::Small.bit() as u32 == 0));
        give_trait(u, Trait::Blessed, true);
        give_trait(u, Trait::Blessed, false);
        assert!(!u.has(Trait::Blessed));
    }

    #[test]
    fn clones_are_the_same_creature_without_the_crown() {
        let mut w = World::new(&GenParams { width: 96, height: 64, seed: 6, ..Default::default() });
        w.step_days(3);
        let king = w.units.iter().find(|u| u.is_king()).map(|u| u.id).expect("someone rules");
        let (x, y) = w.units.get(king).unwrap().tile();
        let before: Vec<_> = w.units.iter().map(|u| u.id).collect();
        apply(&mut w, Power::Clone, x, y, 0);
        let o = w.units.get(king).unwrap().clone();
        let copy = w.units.iter().find(|u| !before.contains(&u.id) && u.species == o.species).expect("a double");
        assert_eq!((copy.genes, copy.traits, copy.lineage, copy.city), (o.genes, o.traits, o.lineage, o.city));
        assert!(!copy.is_king());
        assert!(copy.age.abs_diff(o.age) < 10);
    }

    #[test]
    fn a_cataclysm_reaches_beyond_its_crater() {
        let mut w = World::empty(96, 96, 4);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let near = w.spawn_unit(species::SHEEP, 50, 48, 3.0).unwrap();
        let far = w.spawn_unit(species::BEAR, 48 + CATACLYSM * 2 - 4, 48, 5.0).unwrap();
        let hp = w.units.get(far).unwrap().hp;
        apply(&mut w, Power::Cataclysm, 48, 48, 0);
        assert!(w.units.get(near).is_none());
        assert!(w.units.get(far).is_some_and(|u| u.hp < hp), "the shock wave hurts from afar");
        assert!(w.grid.terrain(48, 48).is_water(), "a crater deep enough to flood");
    }

    #[test]
    fn volcanoes_rise_from_the_sea() {
        let mut w = World::empty(64, 64, 4);
        w.grid.height.fill(20);
        apply(&mut w, Power::Unleash(Disaster::Eruption), 32, 32, 0);
        assert!(!w.grid.terrain(32, 32).is_water());
        w.step_days(6);
        assert!(w.grid.surface.iter().any(|&s| s != Surface::Natural), "it spews lava on its slopes");
    }

    #[test]
    fn painted_biomes_take_hold() {
        let mut w = World::empty(48, 48, 4);
        w.grid.height.fill(H_LAND + 20);
        apply(&mut w, Power::Biome(Biome::Marsh), 24, 24, 5);
        let (inside, outside) = (w.grid.idx(24, 24), w.grid.idx(40, 40));
        assert_eq!((w.grid.biome[inside], w.grid.biome[outside]), (Biome::Marsh, Biome::Temperate));
        assert!(w.grid.moisture[inside] > w.grid.moisture[outside], "and the soil gets wetter");
    }
}
