//! Plots: schemes that ripen in secret. Someone with a grudge or an ambition
//! starts one, others of like mind join it, and month after month it comes
//! closer to its end, or to being found out. The more who are in it the
//! faster it goes, and the likelier a loose tongue gives it away.
//!
//! Nobles of another house plot to seize the throne; a discontented town
//! plots to break away; the war party pushes its realm into a war, and the
//! peace party out of one; whoever swore to kill the ruler plots to do it; a
//! preacher plots a schism; and the cursed and the gloomy gather for a rite
//! nobody should hold.

use serde::{Deserialize, Serialize};

use crate::civ;
use crate::events::LogKind;
use crate::heart;
use crate::laws::Law;
use crate::politics;
use crate::religion;
use crate::society::{self, Custom};
use crate::traits::Trait;
use crate::unit::{Unit, UnitId};
use crate::world::{DAYS_PER_MONTH, DAYS_PER_YEAR, World};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Scheme {
    Usurp,
    Secede,
    War,
    Peace,
    Murder,
    Schism,
    Rite,
}

impl Scheme {
    pub const ALL: [Scheme; 7] = [Scheme::Usurp, Scheme::Secede, Scheme::War, Scheme::Peace, Scheme::Murder, Scheme::Schism, Scheme::Rite];

    pub fn name(self) -> &'static str {
        match self {
            Scheme::Usurp => "Usurpación",
            Scheme::Secede => "Secesión",
            Scheme::War => "Partido de la guerra",
            Scheme::Peace => "Partido de la paz",
            Scheme::Murder => "Magnicidio",
            Scheme::Schism => "Cisma",
            Scheme::Rite => "Rito prohibido",
        }
    }

    /// The trait that draws people into it.
    fn calling(self) -> Trait {
        match self {
            Scheme::Usurp => Trait::Ambitious,
            Scheme::Secede => Trait::Charismatic,
            Scheme::War => Trait::Warlike,
            Scheme::Peace => Trait::Peaceful,
            Scheme::Murder => Trait::Vengeful,
            Scheme::Schism => Trait::Prophet,
            Scheme::Rite => Trait::Cursed,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Outcome {
    Done,
    Uncovered,
    Failed,
    Abandoned,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Done => "Logrado",
            Outcome::Uncovered => "Descubierto",
            Outcome::Failed => "Fracasado",
            Outcome::Abandoned => "Abandonado",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plot {
    pub id: u32,
    pub scheme: Scheme,
    pub realm: u32,
    pub realm_name: String,
    /// The town it is hatched in.
    pub city: u32,
    pub leader: UnitId,
    pub leader_name: String,
    pub members: Vec<UnitId>,
    /// The other realm, for war and peace.
    pub target: Option<u32>,
    pub started: u64,
    pub progress: f32,
    pub suspicion: f32,
    pub end: Option<(u64, Outcome)>,
}

impl Plot {
    pub fn active(&self) -> bool {
        self.end.is_none()
    }

    /// "Usurpación en Valdor, encabezada por Ardel".
    pub fn title(&self, w: &World) -> String {
        let town = w.city(self.city).map_or(self.realm_name.as_str(), |c| c.name.as_str());
        format!("{} en {town}, de {}", self.scheme.name(), self.leader_name)
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Plots {
    pub list: Vec<Plot>,
    pub hatched: u32,
    pub done: u32,
    pub uncovered: u32,
}

/// Plots a realm can hold at once.
const MAX_PER_REALM: usize = 2;
/// Old plots kept in the record.
const KEPT: usize = 200;

pub fn of_unit(w: &World, id: UnitId) -> Option<&Plot> {
    w.plots.list.iter().rev().find(|p| p.active() && (p.leader == id || p.members.contains(&id)))
}

pub fn active_in(w: &World, realm: u32) -> impl Iterator<Item = &Plot> {
    w.plots.list.iter().filter(move |p| p.active() && p.realm == realm)
}

/// Once a day: on the seventh of each month plots are hatched, grow and are
/// found out.
pub fn update(w: &mut World) {
    if !w.laws.get(Law::Plots) || w.day() % DAYS_PER_MONTH != 7 {
        return;
    }
    let realms: Vec<u32> = w.living_kingdoms().map(|k| k.id).collect();
    for kid in realms {
        hatch(w, kid);
    }
    for i in 0..w.plots.list.len() {
        if w.plots.list[i].active() {
            ripen(w, i);
        }
    }
    let over = w.plots.list.iter().filter(|p| !p.active()).count();
    if over > KEPT {
        let mut drop = over - KEPT;
        w.plots.list.retain(|p| {
            let keep = p.active() || drop == 0;
            if !keep {
                drop -= 1;
            }
            keep
        });
    }
}

/// Adults of a town who might join a plot of this kind.
fn kindred(w: &World, cid: u32, scheme: Scheme, exclude: &[UnitId]) -> Vec<UnitId> {
    let calling = scheme.calling();
    let king_clan = w.city(cid).and_then(|c| w.kingdom(c.kingdom)).and_then(|k| k.king).and_then(|k| w.units.get(k)).map(|k| k.clan);
    let members = w.census.city_members.get(cid as usize).cloned().unwrap_or_default();
    members
        .iter()
        .filter_map(|&i| w.units.get_idx(i))
        .filter(|u| u.city == Some(cid) && u.is_adult() && !u.is_king() && !u.aboard() && !exclude.contains(&u.id))
        .filter(|u| u.has(calling) || (scheme == Scheme::Rite && u.has(Trait::Gloomy)) || (scheme == Scheme::Usurp && Some(u.clan) != king_clan && u.has(Trait::Charismatic)))
        .map(|u| u.id)
        .collect()
}

/// A realm may hatch a new plot.
fn hatch(w: &mut World, kid: u32) {
    if active_in(w, kid).count() >= MAX_PER_REALM {
        return;
    }
    let Some(k) = w.kingdom(kid) else { return };
    let (Some(capital), king) = (k.capital, k.king) else { return };
    let king_traits = civ::ruler_traits(w, kid);
    let pick = w.rng.below(Scheme::ALL.len() as u32) as usize;
    let scheme = Scheme::ALL[pick];
    if active_in(w, kid).any(|p| p.scheme == scheme) {
        return;
    }
    // where, against whom, and how likely this month
    let (city, target, odds) = match scheme {
        Scheme::Usurp => {
            let mut risk = 0.06;
            for (t, f) in [(Trait::Coward, 2.0), (Trait::Lazy, 1.5), (Trait::Cursed, 2.5), (Trait::Charismatic, 0.3), (Trait::Brave, 0.7), (Trait::Blessed, 0.4)] {
                if king_traits & t.bit() != 0 {
                    risk *= f;
                }
            }
            (capital, None, risk * crate::relics::plots(w, kid))
        }
        Scheme::Secede => {
            let towns: Vec<u32> = w.living_cities().filter(|c| c.kingdom == kid && c.id != capital && c.pop >= 8).map(|c| c.id).collect();
            let Some(&cid) = (!towns.is_empty()).then(|| w.rng.pick(&towns)) else { return };
            let loyal = if society::city_has(w, cid, Custom::Loyal) { 0.3 } else { 1.0 };
            let alien = society::realm_culture(w, kid).is_some_and(|rc| w.city(cid).is_some_and(|c| c.culture != rc));
            (cid, None, 0.04 * heart::unrest(w, cid) * loyal * if alien { 2.0 } else { 1.0 } * if w.laws.get(Law::Rebellions) { 1.0 } else { 0.0 })
        }
        Scheme::War => {
            if !w.laws.get(Law::Wars) || w.wars.iter().any(|x| x.a == kid || x.b == kid) {
                return;
            }
            let foe = w.living_kingdoms().filter(|o| o.id != kid && civ::closest_cities(w, kid, o.id) < 60.0).map(|o| (o.id, politics::opinion(w, kid, o.id))).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((foe, opinion)) = foe.filter(|f| f.1 < -0.15) else { return };
            (capital, Some(foe), 0.05 * (1.0 - opinion))
        }
        Scheme::Peace => {
            let today = w.day();
            let war = w.wars.iter().find(|x| (x.a == kid || x.b == kid) && today.saturating_sub(x.since) > 2 * DAYS_PER_YEAR);
            let Some(x) = war else { return };
            let foe = if x.a == kid { x.b } else { x.a };
            (capital, Some(foe), 0.08)
        }
        Scheme::Murder => {
            let Some(king) = king else { return };
            let avenger = w.units.iter().find(|u| u.kingdom == Some(kid) && w.hearts.sworn(u.id, king) && u.city.is_some()).map(|u| (u.id, u.city.unwrap()));
            let Some((who, cid)) = avenger else { return };
            if w.rng.chance(0.5) {
                start(w, Scheme::Murder, kid, cid, who, None);
            }
            return;
        }
        Scheme::Schism => {
            let towns: Vec<u32> = w.living_cities().filter(|c| c.kingdom == kid && c.religion.is_some() && c.pop >= 10).map(|c| c.id).collect();
            let Some(&cid) = (!towns.is_empty()).then(|| w.rng.pick(&towns)) else { return };
            (cid, None, if w.laws.get(Law::Faith) { 0.012 } else { 0.0 })
        }
        Scheme::Rite => {
            let towns: Vec<u32> = w.living_cities().filter(|c| c.kingdom == kid && c.pop >= 10).map(|c| c.id).collect();
            let Some(&cid) = (!towns.is_empty()).then(|| w.rng.pick(&towns)) else { return };
            (cid, None, 0.015)
        }
    };
    if !w.rng.chance(odds) {
        return;
    }
    let mut who = kindred(w, city, scheme, &[]);
    if scheme == Scheme::Schism && who.is_empty() {
        // anyone with a gift for words will do
        who = kindred(w, city, Scheme::Secede, &[]);
    }
    if scheme == Scheme::Rite && who.len() < 2 {
        return;
    }
    let Some(&leader) = (!who.is_empty()).then(|| w.rng.pick(&who)) else { return };
    start(w, scheme, kid, city, leader, target);
}

pub fn start(w: &mut World, scheme: Scheme, kid: u32, city: u32, leader: UnitId, target: Option<u32>) -> Option<u32> {
    let leader_name = w.units.get(leader)?.name.clone();
    let realm_name = w.kingdom(kid)?.name.clone();
    let id = w.plots.list.last().map_or(0, |p| p.id + 1);
    w.plots.list.push(Plot {
        id,
        scheme,
        realm: kid,
        realm_name,
        city,
        leader,
        leader_name,
        members: Vec::new(),
        target,
        started: w.day(),
        progress: 0.0,
        suspicion: 0.0,
        end: None,
    });
    w.plots.hatched += 1;
    Some(id)
}

fn close(w: &mut World, i: usize, outcome: Outcome) {
    let today = w.day();
    w.plots.list[i].end = Some((today, outcome));
    match outcome {
        Outcome::Done => w.plots.done += 1,
        Outcome::Uncovered => w.plots.uncovered += 1,
        _ => {}
    }
}

/// A month of a plot's life.
fn ripen(w: &mut World, i: usize) {
    let p = w.plots.list[i].clone();
    let alive = |w: &World, id: UnitId| w.units.get(id).is_some_and(|u| u.kingdom == Some(p.realm));
    if !alive(w, p.leader) || w.kingdom(p.realm).is_none() || w.city(p.city).is_none_or(|c| c.kingdom != p.realm) {
        close(w, i, Outcome::Abandoned);
        return;
    }
    // whoever plotted against the throne and came to it some other way has
    // nothing left to plot
    let crowned = w.kingdom(p.realm).and_then(|k| k.king) == Some(p.leader);
    if crowned && matches!(p.scheme, Scheme::Usurp | Scheme::Murder) {
        close(w, i, Outcome::Abandoned);
        return;
    }
    let mut members: Vec<UnitId> = p.members.iter().copied().filter(|&m| alive(w, m)).collect();
    // up to two more join each month
    let mut taken = members.clone();
    taken.push(p.leader);
    let mut pool = kindred(w, p.city, p.scheme, &taken);
    for _ in 0..2 {
        if pool.is_empty() || members.len() >= 8 {
            break;
        }
        let k = w.rng.below(pool.len() as u32) as usize;
        let id = pool.swap_remove(k);
        if w.rng.chance(0.5) {
            members.push(id);
        }
    }
    let (charm, drive) = w.units.get(p.leader).map_or((false, false), |u| (u.has(Trait::Charismatic), u.has(Trait::Ambitious) || u.has(Trait::Diligent)));
    let n = members.len() as f32;
    let progress = p.progress + 0.07 + 0.025 * n.min(6.0) + if charm { 0.04 } else { 0.0 } + if drive { 0.02 } else { 0.0 };
    // a sharp-eyed ruler, written laws and a loyal town find plots out sooner
    let king_traits = civ::ruler_traits(w, p.realm);
    let watch = if king_traits & Trait::KeenEyed.bit() != 0 { 1.5 } else { 1.0 }
        * if crate::lore::knows(w, p.realm, crate::lore::Lore::Law) { 1.3 } else { 1.0 }
        * if society::city_has(w, p.city, Custom::Loyal) { 1.4 } else { 1.0 };
    let suspicion = p.suspicion + (0.015 + 0.012 * n) * watch;
    {
        let pl = &mut w.plots.list[i];
        pl.members = members.clone();
        pl.progress = progress.min(1.0);
        pl.suspicion = suspicion;
    }
    if w.rng.chance(suspicion * 0.35) {
        uncover(w, i);
        return;
    }
    if progress >= 1.0 {
        strike(w, i);
    }
}

fn place(w: &World, cid: u32) -> (i32, i32) {
    w.city(cid).map_or((0, 0), |c| (c.cx, c.cy))
}

/// The plot is found out: its leader pays for it, and some of the others.
fn uncover(w: &mut World, i: usize) {
    let p = w.plots.list[i].clone();
    close(w, i, Outcome::Uncovered);
    if let Some(u) = w.units.get_mut(p.leader) {
        u.dead = true;
    }
    let mut punished = 0;
    for &m in &p.members {
        if w.rng.chance(0.4)
            && let Some(u) = w.units.get_mut(m)
        {
            u.dead = true;
            punished += 1;
        }
    }
    let others = match punished {
        0 => String::new(),
        1 => " y a uno de sus cómplices".to_string(),
        n => format!(" y a {n} de sus cómplices"),
    };
    let (x, y) = place(w, p.city);
    let text = format!("Descubren en {} la conspiración de {} ({}): ajustician a su cabecilla{others}", p.realm_name, p.leader_name, p.scheme.name().to_lowercase());
    w.log(LogKind::War, text, x, y);
}

/// The plot comes to a head.
fn strike(w: &mut World, i: usize) {
    let p = w.plots.list[i].clone();
    let (x, y) = place(w, p.city);
    let n = p.members.len() as f32;
    let town = w.city(p.city).map(|c| c.name.clone()).unwrap_or_default();
    let ok = match p.scheme {
        Scheme::Usurp => {
            let odds = (0.4 + 0.08 * n).min(0.85);
            let won = w.rng.chance(odds) && w.units.get(p.leader).is_some();
            if won {
                politics::coup(w, p.realm, p.leader.idx, true);
            } else {
                politics::coup(w, p.realm, p.leader.idx, false);
            }
            won
        }
        Scheme::Secede => {
            let ok = civ::secede(w, p.city, p.realm);
            if ok {
                let text = format!("Triunfa la conspiración de {} en {town}", p.leader_name);
                w.log(LogKind::War, text, x, y);
            }
            ok
        }
        Scheme::War => match p.target.filter(|&t| w.kingdom(t).is_some() && !w.at_war(p.realm, t)) {
            Some(t) => {
                let foe = w.kingdom(t).map(|k| k.name.clone()).unwrap_or_default();
                w.log(LogKind::War, format!("El partido de la guerra de {} arrastra al reino a luchar contra {foe}", p.realm_name), x, y);
                civ::declare_war(w, p.realm, t);
                true
            }
            None => false,
        },
        Scheme::Peace => match p.target.filter(|&t| w.at_war(p.realm, t)) {
            Some(t) => {
                w.log(LogKind::Peace, format!("El partido de la paz de {} convence a la corte de deponer las armas", p.realm_name), x, y);
                civ::make_peace(w, p.realm, t);
                true
            }
            None => false,
        },
        Scheme::Murder => {
            let king = w.kingdom(p.realm).and_then(|k| k.king);
            let victim = king.and_then(|k| w.units.get(k)).map(|k| k.name.clone());
            match (king, victim) {
                (Some(k), Some(victim)) if w.rng.chance(0.6) => {
                    if let Some(u) = w.units.get_mut(k) {
                        u.dead = true;
                    }
                    w.log(LogKind::War, format!("{} asesina a {victim}, soberano de {}", p.leader_name, p.realm_name), x, y);
                    true
                }
                (Some(_), Some(victim)) => {
                    if let Some(u) = w.units.get_mut(p.leader) {
                        u.dead = true;
                    }
                    w.log(LogKind::War, format!("{victim} sobrevive al atentado de {}, que muere en el intento", p.leader_name), x, y);
                    false
                }
                _ => false,
            }
        }
        Scheme::Schism => religion::schism(w, p.city, Some(p.leader)).is_some(),
        Scheme::Rite => {
            let called = crate::bestiary::summon(w, x, y);
            if let Some(u) = w.units.get_mut(p.leader) {
                u.add_trait(Trait::Cursed);
            }
            match called {
                Some(what) => {
                    w.log(LogKind::Disaster, format!("En {town}, {} y los suyos celebran un rito prohibido: llaman a {what}", p.leader_name), x, y);
                    true
                }
                None => {
                    crate::blight::catch(w, p.leader, crate::blight::Blight::Moon);
                    w.log(LogKind::Disaster, format!("En {town} sale mal un rito prohibido: {} queda maldito por la luna", p.leader_name), x, y);
                    false
                }
            }
        }
    };
    close(w, i, if ok { Outcome::Done } else { Outcome::Failed });
}

/// The god's whisper: a plot of the kind given is hatched in the realm now,
/// if anyone there is of a mind for it.
pub fn incite(w: &mut World, kid: u32, scheme: Scheme) -> bool {
    let Some(capital) = w.kingdom(kid).and_then(|k| k.capital) else { return false };
    let mut who = kindred(w, capital, scheme, &[]);
    if who.is_empty() {
        let members = w.census.city_members.get(capital as usize).cloned().unwrap_or_default();
        who = members.iter().filter_map(|&i| w.units.get_idx(i)).filter(|u| u.is_adult() && !u.is_king()).map(|u| u.id).collect();
    }
    let Some(&leader) = (!who.is_empty()).then(|| w.rng.pick(&who)) else { return false };
    let target = match scheme {
        Scheme::War => w.living_kingdoms().filter(|o| o.id != kid).map(|o| (o.id, politics::opinion(w, kid, o.id))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|o| o.0),
        Scheme::Peace => w.wars.iter().find(|x| x.a == kid || x.b == kid).map(|x| if x.a == kid { x.b } else { x.a }),
        _ => None,
    };
    let Some(id) = start(w, scheme, kid, capital, leader, target) else { return false };
    // a god's push: well under way already
    if let Some(p) = w.plots.list.iter_mut().find(|p| p.id == id) {
        p.progress = 0.6;
    }
    true
}

/// A line about the plot someone is in, for the interface.
pub fn about(w: &World, u: &Unit) -> Option<String> {
    let p = of_unit(w, u.id)?;
    let role = if p.leader == u.id { "Encabeza" } else { "Conspira en" };
    Some(format!("{role}: {} ({:.0} %)", p.scheme.name().to_lowercase(), p.progress * 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::terrain::H_LAND;
    use crate::unit::Job;

    fn realm() -> (World, u32, u32) {
        let mut w = World::empty(80, 48, 21);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let id = w.spawn_unit(species::HUMAN, 30, 24, 30.0).unwrap();
        let mut founder = w.units.take(id.idx as usize).unwrap();
        let cid = civ::found_city(&mut w, &mut founder, 30, 24, None).unwrap();
        w.units.put_back(id.idx as usize, founder);
        for k in 0..10 {
            let id = w.spawn_unit(species::HUMAN, 26 + k, 27, 25.0).unwrap();
            let mut u = w.units.take(id.idx as usize).unwrap();
            civ::join_city(&w, &mut u, cid);
            u.job = Job::Farmer;
            u.add_trait(Trait::Ambitious);
            w.units.put_back(id.idx as usize, u);
        }
        civ::census(&mut w);
        let kid = w.city(cid).unwrap().kingdom;
        (w, kid, cid)
    }

    #[test]
    fn a_plot_grows_and_comes_to_a_head() {
        let (mut w, kid, _) = realm();
        let king = w.kingdom(kid).unwrap().king.unwrap();
        assert!(incite(&mut w, kid, Scheme::Usurp));
        let mut over = None;
        for _ in 0..40 {
            w.tick += crate::world::TICKS_PER_DAY * DAYS_PER_MONTH;
            for i in 0..w.plots.list.len() {
                if w.plots.list[i].active() {
                    ripen(&mut w, i);
                }
            }
            w.remove_dead();
            if let Some((_, o)) = w.plots.list[0].end {
                over = Some(o);
                break;
            }
        }
        let over = over.expect("the plot ended");
        assert!(matches!(over, Outcome::Done | Outcome::Failed | Outcome::Uncovered), "{over:?}");
        assert!(w.chronicle.iter().any(|e| e.text.contains("omplot") || e.text.contains("onspiración")));
        if over == Outcome::Done {
            assert_ne!(w.kingdom(kid).unwrap().king, Some(king));
        }
    }

    #[test]
    fn plots_are_hatched_by_the_ambitious() {
        let (mut w, kid, cid) = realm();
        let who = kindred(&w, cid, Scheme::Usurp, &[]);
        assert!(who.len() >= 9);
        w.laws.set(Law::Plots, true);
        for m in 0..600 {
            w.tick = (m * DAYS_PER_MONTH + 7) * crate::world::TICKS_PER_DAY;
            update(&mut w);
            if w.plots.hatched > 0 {
                break;
            }
        }
        assert!(w.plots.hatched > 0);
        assert!(active_in(&w, kid).count() <= MAX_PER_REALM);
    }
}
