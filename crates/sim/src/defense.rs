//! Defences: watchtowers that shoot at whoever threatens the town, walls
//! that make it hard to take, and the arms its warriors carry.

use crate::civ::{self, BuildingKind};
use crate::events::{Event, LogKind};
use crate::laws::Law;
use crate::lore::{self, Lore};
use crate::society::{self, Custom};
use crate::species::{self, Kind};
use crate::unit::{Job, Task, Unit};
use crate::war;
use crate::world::World;

/// Weapons: name and extra damage per blow.
pub const WEAPONS: [(&str, i32); 4] = [("Sin arma", 0), ("Lanza de madera", 2), ("Hacha de piedra", 3), ("Espada de hierro", 5)];
/// Armour: name and share of each blow it stops.
pub const ARMOURS: [(&str, f32); 3] = [("Sin armadura", 0.0), ("Escudo de madera", 0.15), ("Cota de malla", 0.3)];
/// Town walls: name and share of each blow they spare defenders near the hall.
pub const WALLS: [(&str, f32); 3] = [("Sin murallas", 0.0), ("Empalizada", 0.2), ("Muralla de piedra", 0.35)];

const TOWER_RANGE: f32 = 7.5;
const TOWER_EVERY: u64 = 24;
const TOWER_DAMAGE: i32 = 5;
pub const TOWER_WOOD: i32 = 15;
pub const TOWER_STONE: i32 = 5;
const PALISADE_WOOD: i32 = 30;
const WALL_STONE: i32 = 40;
const WALL_WOOD: i32 = 10;
/// Defenders this close to the hall fight from behind the walls.
const SHELTER: f32 = 4.5;
/// Arms handed out per city review, so that building never stalls.
const ARMS_PER_REVIEW: usize = 3;

/// Watchtowers a town keeps at each tier.
pub fn towers_wanted(tier: u8) -> usize {
    [0, 1, 2, 4][tier.min(3) as usize]
}

/// Builds walls and towers and arms the warriors of a town.
pub fn city_think(w: &mut World, cid: u32) {
    build_walls(w, cid);
    build_towers(w, cid);
    if w.laws.get(Law::Smithing) {
        crate::smithy::equip(w, cid);
    } else {
        equip(w, cid);
    }
}

fn build_walls(w: &mut World, cid: u32) {
    let cheap = society::city_has(w, cid, Custom::Builders);
    let cost = |n: i32| if cheap { (n * 7 + 9) / 10 } else { n };
    let Some(c) = w.city(cid) else { return };
    // nobody lays stones under the eyes of the enemy
    if war::beleaguered(w, cid) {
        return;
    }
    let upgrade = match c.walls {
        0 if c.tier >= 2 && c.wood >= cost(PALISADE_WOOD) + 30 => Some((1, cost(PALISADE_WOOD), 0)),
        1 if c.tier >= 3 && c.stone >= cost(WALL_STONE) + 10 && c.wood >= cost(WALL_WOOD) + 30 => Some((2, cost(WALL_WOOD), cost(WALL_STONE))),
        _ => None,
    };
    let Some((level, wood, stone)) = upgrade else { return };
    let c = w.city_mut(cid).unwrap();
    c.walls = level;
    c.wood -= wood;
    c.stone -= stone;
    let (name, x, y) = (c.name.clone(), c.cx, c.cy);
    let text = if level == 1 { format!("{name} levanta una empalizada") } else { format!("{name} se rodea de una muralla de piedra") };
    w.log(LogKind::Civ, text, x, y);
}

fn build_towers(w: &mut World, cid: u32) {
    let Some(c) = w.city(cid) else { return };
    let have = c.buildings.iter().filter(|&&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::Tower)).count();
    if have >= towers_wanted(c.tier) || c.sites > 0 || c.wood < TOWER_WOOD + 20 || c.stone < TOWER_STONE {
        return;
    }
    let Some((x, y)) = tower_site(w, cid) else { return };
    let c = w.city_mut(cid).unwrap();
    c.wood -= TOWER_WOOD;
    c.stone -= TOWER_STONE;
    civ::place_tower(w, cid, x, y);
}

/// A spot for a watchtower: towards the edge of town and away from the others.
fn tower_site(w: &World, cid: u32) -> Option<(i32, i32)> {
    let c = w.city(cid)?;
    let (cx, cy, me, r) = (c.cx, c.cy, cid + 1, c.radius());
    let towers: Vec<(i32, i32)> =
        c.buildings.iter().filter_map(|&b| w.building(b)).filter(|b| b.kind == BuildingKind::Tower).map(|b| (b.x, b.y)).collect();
    let mut best: Option<((i32, i32), i32)> = None;
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let d = (x - cx).pow(2) + (y - cy).pow(2);
            if d < 9 || d > r * r || !civ::footprint_ok(&w.grid, x, y, 1, 1, true, Some(me)) {
                continue;
            }
            let gap = towers.iter().map(|&(tx, ty)| (tx - x).pow(2) + (ty - y).pow(2)).min().unwrap_or(400);
            if gap < 36 {
                continue;
            }
            let score = d + gap.min(144);
            if best.is_none_or(|b| score > b.1) {
                best = Some(((x, y), score));
            }
        }
    }
    best.map(|b| b.0)
}

/// Hands out weapons and armour to the warriors (and the ruler) of a town,
/// the best its stores allow: iron, then stone, then wood.
fn equip(w: &mut World, cid: u32) {
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    let crafty = society::city_has(w, cid, Custom::Craftsmen);
    let per_review = ARMS_PER_REVIEW + if crafty { 2 } else { 0 };
    let mut handed = 0;
    for idx in members {
        if handed >= per_review {
            break;
        }
        let Some((wood, stone, ore, workshop)) = w.city(cid).map(|c| (c.wood, c.stone, c.ore, c.workshop)) else { return };
        let forge = workshop && (!w.laws.get(Law::Knowledge) || lore::city_knows(w, cid, Lore::Ironwork));
        let Some(u) = w.units.get_idx(idx) else { continue };
        if u.city != Some(cid) || !u.is_adult() || !(u.job == Job::Warrior || u.is_king()) {
            continue;
        }
        // (weapon, armour, wood, stone, ore)
        // iron needs a workshop's forge, and smiths who know the craft
        let upgrade = if forge && u.weapon < 3 && ore >= 3 {
            Some((3, u.armour, 0, 0, 3))
        } else if forge && u.armour < 2 && ore >= 4 {
            Some((u.weapon, 2, 0, 0, 4))
        } else if u.weapon < 2 && stone >= 25 && wood >= 10 {
            Some((2, u.armour, 1, 3, 0))
        } else if u.weapon < 1 && wood >= 30 {
            Some((1, u.armour, 3, 0, 0))
        } else if u.armour < 1 && wood >= 35 {
            Some((u.weapon, 1, 3, 0, 0))
        } else {
            None
        };
        let Some((weapon, armour, mut dw, mut ds, mut dore)) = upgrade else { continue };
        if crafty {
            (dw, ds, dore) = ((dw * 2 + 2) / 3, (ds * 2 + 2) / 3, (dore * 2 + 2) / 3);
        }
        let u = w.units.get_idx_mut(idx).unwrap();
        (u.weapon, u.armour) = (weapon, armour);
        let c = w.city_mut(cid).unwrap();
        c.wood -= dw;
        c.stone -= ds;
        c.ore -= dore;
        handed += 1;
        if dore > 0 {
            let at = w.city(cid).and_then(|c| {
                c.buildings.iter().filter_map(|&b| w.building(b)).find(|b| b.kind == BuildingKind::Workshop).map(|b| b.door())
            });
            if let Some((x, y)) = at {
                w.push_event(Event::Forge { x: x as f32 + 0.5, y: y as f32 - 0.5 });
            }
        }
    }
}

#[cfg(test)]
pub fn equip_for_tests(w: &mut World, cid: u32) {
    equip(w, cid);
}

/// What gets through a target's armour, and its town's walls when it
/// defends near the hall.
pub fn mitigate(w: &World, t: &Unit, dmg: i32) -> i32 {
    let mut keep = 1.0 - crate::smithy::guard(w, t);
    if let Some(c) = t.city.and_then(|c| w.city(c)) {
        if c.walls > 0 && Some(c.kingdom) == t.kingdom && t.dist2(c.cx as f32 + 0.5, c.cy as f32 + 0.5) <= SHELTER * SHELTER {
            keep *= 1.0 - WALLS[c.walls.min(2) as usize].1;
        }
    }
    if war::shielded(w, t) {
        keep *= 0.5;
    }
    ((dmg as f32 * keep).round() as i32).max(1)
}

/// Siege progress per besieger visit: walls slow the capture down, and so
/// does a realm that knows how to fortify; gunpowder speeds it up.
pub fn siege_step(w: &World, cid: u32, attacker: u32) -> u32 {
    let Some(c) = w.city(cid) else { return 0 };
    let mut step = [10.0, 6.0, 4.0][c.walls.min(2) as usize];
    if lore::knows(w, c.kingdom, Lore::Fortification) {
        step *= 0.55;
    }
    if lore::knows(w, attacker, Lore::Gunpowder) {
        step *= 2.0;
    }
    (step as f32).round() as u32
}

/// Watchtowers loose arrows at the nearest enemy soldier, or at a beast on
/// the attack, within range.
pub fn update(w: &mut World) {
    let now = w.tick;
    for bid in 0..w.buildings.len() {
        let Some(b) = w.buildings[bid].as_ref() else { continue };
        if b.kind != BuildingKind::Tower || !b.done() {
            continue;
        }
        // good archers shoot farther and faster
        let archers = lore::city_knows(w, b.city, Lore::Archery);
        let (range, every) = if archers { (TOWER_RANGE + 2.0, TOWER_EVERY * 2 / 3) } else { (TOWER_RANGE, TOWER_EVERY) };
        if (now + bid as u64) % every != 0 {
            continue;
        }
        let (x, y) = (b.x as f32 + 0.5, b.y as f32 + 0.5);
        let Some(realm) = w.city(b.city).map(|c| c.kingdom) else { continue };
        let mut best: Option<(u32, f32)> = None;
        w.spatial.for_each_near(x, y, range, |idx| {
            let Some(u) = w.units.get_idx(idx) else { return };
            if u.aboard() {
                return;
            }
            let hostile = match species::def(u.species).kind {
                Kind::Sapient => u.kingdom.is_some_and(|k| w.at_war(k, realm)),
                Kind::Predator => matches!(u.task, Task::Attack { .. }),
                Kind::Monster => true,
                Kind::Grazer => false,
            };
            let d = u.dist2(x, y);
            if hostile && d <= range * range && best.is_none_or(|b| d < b.1) {
                best = Some((idx, d));
            }
        });
        let Some((idx, _)) = best else { continue };
        let roll = TOWER_DAMAGE + w.rng.range(0, 3);
        let Some(dmg) = w.units.get_idx(idx).map(|t| mitigate(w, t, roll)) else { continue };
        let t = w.units.get_idx_mut(idx).unwrap();
        t.hp -= dmg;
        t.last_hit = now;
        t.think = 0;
        if t.hp <= 0 {
            t.dead = true;
        }
        let (tx, ty, foe) = (t.x, t.y, t.kingdom);
        war::blow(w, Some(realm), foe, tx, ty);
        w.push_event(Event::Arrow { x0: x, y0: y - 1.5, x1: tx, y1: ty });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::terrain::H_LAND;

    /// Two towns of realms at war on an open plain.
    fn frontier() -> (World, u32, u32) {
        let mut w = World::empty(96, 64, 3);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let found = |w: &mut World, x: i32, y: i32| {
            let id = w.spawn_unit(species::HUMAN, x, y, 30.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(w, &mut founder, x, y, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            cid
        };
        let a = found(&mut w, 24, 32);
        let b = found(&mut w, 70, 32);
        // plain cultures: no custom changes what arms or walls cost
        for k in w.cultures.iter_mut() {
            k.customs = 0;
        }
        let (ka, kb) = (w.city(a).unwrap().kingdom, w.city(b).unwrap().kingdom);
        civ::declare_war(&mut w, ka, kb);
        (w, a, b)
    }

    #[test]
    fn towers_shoot_enemies_in_range() {
        let (mut w, a, b) = frontier();
        let c = w.city_mut(a).unwrap();
        (c.tier, c.wood, c.stone) = (1, 100, 20);
        // give the town some land to raise a tower on
        for y in 24..41 {
            for x in 16..33 {
                let i = w.grid.idx(x, y);
                w.grid.owner[i] = a + 1;
            }
        }
        city_think(&mut w, a);
        let tower = w.buildings.iter().flatten().find(|b| b.kind == BuildingKind::Tower).expect("a tower is planned").id;
        let t = w.buildings[tower as usize].as_mut().unwrap();
        t.progress = t.needed;
        let (tx, ty) = (t.x, t.y);
        let foe = w.spawn_unit(species::HUMAN, tx + 3, ty, 30.0).unwrap();
        let kb = w.city(b).unwrap().kingdom;
        w.units.get_mut(foe).unwrap().kingdom = Some(kb);
        let hp = w.units.get(foe).unwrap().hp;
        for _ in 0..TOWER_EVERY {
            w.spatial.rebuild(&w.units);
            update(&mut w);
            w.tick += 1;
        }
        assert!(w.units.get(foe).is_none_or(|u| u.hp < hp), "the enemy was shot");
    }

    #[test]
    fn walls_and_armour_soak_up_blows() {
        let (mut w, a, _) = frontier();
        let c = w.city_mut(a).unwrap();
        (c.tier, c.wood, c.stone) = (3, 200, 100);
        build_walls(&mut w, a);
        assert_eq!(w.city(a).unwrap().walls, 1, "a palisade first");
        build_walls(&mut w, a);
        assert_eq!(w.city(a).unwrap().walls, 2, "then stone");
        let id = w.spawn_unit(species::HUMAN, 24, 33, 30.0).unwrap();
        let ka = w.city(a).unwrap().kingdom;
        let u = w.units.get_mut(id).unwrap();
        (u.city, u.kingdom, u.armour) = (Some(a), Some(ka), 2);
        let u = w.units.get(id).unwrap();
        assert_eq!(mitigate(&w, u, 20), 9, "mail and stone walls");
    }

    #[test]
    fn walls_and_lore_decide_how_long_a_siege_takes() {
        let (mut w, a, b) = frontier();
        let (ka, kb) = (w.city(a).unwrap().kingdom, w.city(b).unwrap().kingdom);
        let open = siege_step(&w, a, kb);
        w.city_mut(a).unwrap().walls = 2;
        let walled = siege_step(&w, a, kb);
        assert!(walled < open);
        w.kingdom_mut(ka).unwrap().known |= Lore::Fortification.bit();
        let fortified = siege_step(&w, a, kb);
        assert!(fortified < walled && fortified > 0);
        w.kingdom_mut(kb).unwrap().known |= Lore::Gunpowder.bit();
        assert_eq!(siege_step(&w, a, kb), walled, "gunpowder answers stone");
    }

    #[test]
    fn arming_never_overdraws_the_stores() {
        let (mut w, a, _) = frontier();
        let ka = w.city(a).unwrap().kingdom;
        for _ in 0..6 {
            let id = w.spawn_unit(species::HUMAN, 25, 33, 30.0).unwrap();
            let u = w.units.get_mut(id).unwrap();
            (u.city, u.kingdom, u.job) = (Some(a), Some(ka), Job::Warrior);
        }
        civ::census(&mut w);
        let c = w.city_mut(a).unwrap();
        (c.wood, c.stone, c.ore) = (0, 100, 0);
        for _ in 0..5 {
            equip(&mut w, a);
        }
        let c = w.city(a).unwrap();
        assert!(c.wood >= 0 && c.stone >= 0 && c.ore >= 0, "{} {} {}", c.wood, c.stone, c.ore);
    }

    #[test]
    fn warriors_get_the_best_arms_the_town_affords() {
        let (mut w, a, _) = frontier();
        let ka = w.city(a).unwrap().kingdom;
        let id = w.spawn_unit(species::HUMAN, 25, 33, 30.0).unwrap();
        let u = w.units.get_mut(id).unwrap();
        (u.city, u.kingdom, u.job) = (Some(a), Some(ka), Job::Warrior);
        // the founder (a ruler, also armed) moves out so the test sees one warrior
        for u in w.units.iter_mut().filter(|u| u.is_king()) {
            u.city = None;
        }
        civ::census(&mut w);
        let c = w.city_mut(a).unwrap();
        (c.wood, c.stone, c.ore) = (100, 0, 0);
        equip(&mut w, a);
        assert_eq!(w.units.get(id).unwrap().weapon, 1, "a wooden spear");
        // iron wants a forge
        let c = w.city_mut(a).unwrap();
        (c.ore, c.workshop) = (10, true);
        w.kingdom_mut(ka).unwrap().known |= crate::lore::Lore::Ironwork.bit();
        equip(&mut w, a);
        equip(&mut w, a);
        let u = w.units.get(id).unwrap();
        assert_eq!((u.weapon, u.armour), (3, 2), "iron sword and mail");
        assert_eq!(w.city(a).unwrap().ore, 3);
    }
}
