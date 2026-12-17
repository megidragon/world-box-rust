//! The gods' pen: rewriting what a people is. Customs of a culture and
//! tenets of a faith are added or struck out, a town is made to take up
//! another culture, faith or tongue, a realm gets a new ruling house, a
//! lineage another nature, and anything with a name can be renamed.

use crate::events::LogKind;
use crate::nature::{self, Nature};
use crate::religion::{self, Tenet};
use crate::society::{self, Custom};
use crate::tongue;
use crate::unit::FLAG_KING;
use crate::world::World;

/// Adds or strikes out a custom of a culture. A custom drives out its
/// opposite. False if nothing changed.
pub fn set_custom(w: &mut World, culture: u32, c: Custom, on: bool) -> bool {
    let Some(cu) = w.cultures.get_mut(culture as usize) else { return false };
    let before = cu.customs;
    if on {
        if let Some(o) = c.info().opposite {
            cu.customs &= !o.bit();
        }
        cu.customs |= c.bit();
    } else {
        cu.customs &= !c.bit();
    }
    cu.customs != before
}

/// Adds or strikes out a tenet of a faith.
pub fn set_tenet(w: &mut World, faith: u32, t: Tenet, on: bool) -> bool {
    let Some(r) = w.religions.get_mut(faith as usize) else { return false };
    let before = r.tenets;
    if on {
        if let Some(o) = t.info().opposite {
            r.tenets &= !o.bit();
        }
        r.tenets |= t.bit();
    } else {
        r.tenets &= !t.bit();
    }
    r.tenets != before
}

/// A town takes up another culture.
pub fn adopt_culture(w: &mut World, cid: u32, culture: u32) -> bool {
    if w.cultures.get(culture as usize).is_none() {
        return false;
    }
    let Some(c) = w.city_mut(cid) else { return false };
    if c.culture == culture {
        return false;
    }
    c.culture = culture;
    if let Some(cu) = w.cultures.get_mut(culture as usize) {
        cu.extinct = None;
    }
    true
}

/// A town of its own: a new culture is born there, with the customs of the
/// old one.
pub fn new_culture(w: &mut World, cid: u32) -> Option<u32> {
    let (sp, name, old) = w.city(cid).map(|c| (c.species, c.name.clone(), c.culture))?;
    let id = society::new_culture(w, sp, &name, Some(old));
    if let (Some(old), Some(new)) = (w.cultures.get(old as usize).map(|c| c.customs), w.cultures.get_mut(id as usize)) {
        new.customs = old;
    }
    adopt_culture(w, cid, id);
    Some(id)
}

/// A town takes up another faith, or none.
pub fn convert(w: &mut World, cid: u32, faith: Option<u32>) -> bool {
    if faith.is_some_and(|f| w.religions.get(f as usize).is_none()) {
        return false;
    }
    let Some(c) = w.city_mut(cid) else { return false };
    if c.religion == faith {
        return false;
    }
    c.religion = faith;
    if let Some(r) = faith.and_then(|f| w.religions.get_mut(f as usize)) {
        r.extinct = None;
    }
    true
}

/// A town starts speaking another tongue.
pub fn speak(w: &mut World, cid: u32, t: u32) -> bool {
    if w.tongues.list.get(t as usize).is_none() || w.city(cid).is_none() || tongue::of_city(w, cid).is_some_and(|x| x.id == t) {
        return false;
    }
    tongue::settle(w, cid, t, None);
    if let Some(x) = w.tongues.list.get_mut(t as usize) {
        x.extinct = None;
    }
    true
}

/// A house takes the throne of a realm: its eldest grown member there is
/// crowned. False if the house has nobody in the realm.
pub fn enthrone(w: &mut World, kid: u32, clan: u32) -> bool {
    let heir = w
        .units
        .iter()
        .filter(|u| u.kingdom == Some(kid) && u.clan == clan && u.is_adult() && !u.aboard())
        .max_by_key(|u| u.age)
        .map(|u| (u.id, u.name.clone()));
    let Some((heir, name)) = heir else { return false };
    let old = w.kingdom(kid).and_then(|k| k.king);
    if old == Some(heir) {
        return false;
    }
    if let Some(o) = old.and_then(|o| w.units.get_mut(o)) {
        o.flags &= !FLAG_KING;
    }
    if let Some(u) = w.units.get_mut(heir) {
        u.flags |= FLAG_KING;
    }
    let Some(k) = w.kingdom_mut(kid) else { return false };
    k.king = Some(heir);
    let realm = k.name.clone();
    let (x, y) = w.units.get(heir).map_or((0, 0), |u| u.tile());
    w.log(LogKind::Civ, format!("Por voluntad de los dioses, {name} reina en {realm}"), x, y);
    society::crowned(w, kid, clan, &name);
    true
}

/// Gives a lineage a nature, or takes it away.
pub fn set_nature(w: &mut World, lineage: u32, n: Nature, on: bool) -> bool {
    let Some(e) = nature::entry_mut(w, lineage) else { return false };
    let before = e.bits;
    e.bits = if on { nature::with(e.bits, n) } else { e.bits & !n.bit() };
    e.bits != before
}

/// What can be renamed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Named {
    City(u32),
    Realm(u32),
    Culture(u32),
    Faith(u32),
    Tongue(u32),
    House(u32),
    Lineage(u32),
    Creature(crate::unit::UnitId),
}

/// Gives something a new name. False if it does not exist or the name is
/// blank.
pub fn rename(w: &mut World, what: Named, name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return false;
    }
    let slot: Option<&mut String> = match what {
        Named::City(id) => w.city_mut(id).map(|c| &mut c.name),
        Named::Realm(id) => w.kingdom_mut(id).map(|k| &mut k.name),
        Named::Culture(id) => w.cultures.get_mut(id as usize).map(|c| &mut c.name),
        Named::Faith(id) => w.religions.get_mut(id as usize).map(|r| &mut r.name),
        Named::Tongue(id) => w.tongues.list.get_mut(id as usize).map(|t| &mut t.name),
        Named::House(id) => w.clans.get_mut(id as usize).map(|c| &mut c.name),
        Named::Lineage(id) => w.lineages.get_mut(id as usize).map(|l| &mut l.name),
        Named::Creature(id) => w.units.get_mut(id).map(|u| &mut u.name),
    };
    match slot {
        Some(s) => {
            *s = name.to_string();
            true
        }
        None => false,
    }
}

/// A preacher of the town breaks away and founds a faith (see `religion`).
pub fn new_faith(w: &mut World, cid: u32) -> Option<u32> {
    religion::schism(w, cid, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ;
    use crate::species;
    use crate::terrain::H_LAND;

    #[test]
    fn the_gods_rewrite_a_people() {
        let mut w = World::empty(64, 40, 8);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let id = w.spawn_unit(species::HUMAN, 30, 20, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 30, 20, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        for k in 0..4 {
            let id = w.spawn_unit(species::HUMAN, 28 + k, 23, 25.0).unwrap();
            let mut u = w.units.take(id.idx as usize).unwrap();
            civ::join_city(&w, &mut u, cid);
            w.units.put_back(id.idx as usize, u);
        }
        civ::census(&mut w);
        let culture = w.city(cid).unwrap().culture;
        assert!(set_custom(&mut w, culture, Custom::Warlike, true));
        assert!(set_custom(&mut w, culture, Custom::Peaceful, true));
        assert!(society::city_has(&w, cid, Custom::Peaceful) && !society::city_has(&w, cid, Custom::Warlike), "opposites drive each other out");
        let new = new_culture(&mut w, cid).unwrap();
        assert_eq!(w.city(cid).unwrap().culture, new);
        assert!(society::city_has(&w, cid, Custom::Peaceful));
        let faith = new_faith(&mut w, cid).unwrap();
        assert_eq!(w.city(cid).unwrap().religion, Some(faith));
        assert!(set_tenet(&mut w, faith, Tenet::HolyWar, true));
        assert!(religion::city_holds(&w, cid, Tenet::HolyWar));
        assert!(convert(&mut w, cid, None) && w.city(cid).unwrap().religion.is_none());
        let kid = w.city(cid).unwrap().kingdom;
        let other = w.units.iter().find(|u| u.city == Some(cid) && !u.is_king()).map(|u| (u.id, u.clan)).unwrap();
        assert!(enthrone(&mut w, kid, other.1));
        assert!(w.units.iter().filter(|u| u.is_king() && u.kingdom == Some(kid)).count() == 1);
        assert!(rename(&mut w, Named::City(cid), "Nuevaluz"));
        assert_eq!(w.city(cid).unwrap().name, "Nuevaluz");
        assert!(!rename(&mut w, Named::City(cid), "   "));
        let wolves = crate::genetics::root(&w.lineages, species::WOLF);
        assert!(set_nature(&mut w, wolves, Nature::Venomous, true));
        assert!(nature::has(&w, wolves, Nature::Venomous));
    }
}
