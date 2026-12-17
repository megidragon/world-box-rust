//! Politics between and within realms: alliances that drag friends into
//! wars, vassals that pay tribute to their overlords, and plots against
//! the throne.

use serde::{Deserialize, Serialize};

use crate::civ;
use crate::events::LogKind;
use crate::heart;
use crate::laws::Law;
use crate::religion::{self, Tenet};
use crate::society;
use crate::traits::Trait;
use crate::unit::FLAG_KING;
use crate::world::{DAYS_PER_YEAR, World};

/// Most alliances a realm keeps at once.
const MAX_ALLIES: usize = 2;
/// Opinion needed to ally, and under which an alliance breaks.
const BEFRIEND: f32 = 0.45;
const ESTRANGE: f32 = 0.0;
/// Share of a vassal's stores sent to its overlord at every review.
const TRIBUTE: f32 = 0.06;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alliance {
    pub a: u32,
    pub b: u32,
    pub since: u64,
}

pub fn allied(w: &World, a: u32, b: u32) -> bool {
    w.alliances.iter().any(|x| (x.a == a && x.b == b) || (x.a == b && x.b == a))
}

pub fn allies_of(w: &World, k: u32) -> impl Iterator<Item = u32> + '_ {
    w.alliances.iter().filter_map(move |x| if x.a == k { Some(x.b) } else if x.b == k { Some(x.a) } else { None })
}

pub fn vassals_of(w: &World, k: u32) -> impl Iterator<Item = u32> + '_ {
    w.living_kingdoms().filter(move |v| v.overlord == Some(k)).map(|v| v.id)
}

fn enemies_of(w: &World, k: u32) -> Vec<u32> {
    w.wars.iter().filter_map(|x| if x.a == k { Some(x.b) } else if x.b == k { Some(x.a) } else { None }).collect()
}

/// How one realm regards another, from -1 (loathing) to 1 (kinship).
pub fn opinion(w: &World, a: u32, b: u32) -> f32 {
    let (Some(ka), Some(kb)) = (w.kingdom(a), w.kingdom(b)) else { return 0.0 };
    let mut o: f32 = if ka.species == kb.species { 0.25 } else { -0.1 };
    let (ca, cb) = (society::realm_culture(w, a), society::realm_culture(w, b));
    if ca.is_some() && ca == cb {
        o += 0.3;
    }
    let (fa, fb) = (religion::of_realm(w, a), religion::of_realm(w, b));
    if fa.is_some() && fa == fb {
        o += 0.3;
    } else if fa.and_then(|f| w.religions.get(f as usize)).is_some_and(|r| r.tenets & Tenet::HolyWar.bit() != 0) {
        o -= 0.4;
    }
    let (ea, eb) = (enemies_of(w, a), enemies_of(w, b));
    if ea.iter().any(|e| eb.contains(e)) {
        o += 0.3;
    }
    let now = w.day();
    if w.truces.iter().any(|&(x, y, t)| ((x == a && y == b) || (x == b && y == a)) && now - t < 10 * DAYS_PER_YEAR) {
        o -= 0.3;
    }
    for k in [a, b] {
        let ruler = civ::ruler_traits(w, k);
        if ruler & Trait::Peaceful.bit() != 0 {
            o += 0.1;
        }
        if ruler & Trait::Warlike.bit() != 0 {
            o -= 0.15;
        }
    }
    if civ::closest_cities(w, a, b) < 30.0 {
        o -= 0.15;
    }
    if allied(w, a, b) {
        o += 0.2;
    }
    // envoys who know their trade
    for k in [a, b] {
        if crate::lore::knows(w, k, crate::lore::Lore::Diplomacy) {
            o += 0.12;
        }
    }
    // a common language, and what they have read of each other
    o += crate::tongue::regard(w, a, b) + crate::books::regard(w, a, b);
    // rulers' marriages and feuds are matters of state
    o += heart::royal_tie(w, a, b);
    // those who shelter magic and those who hunt it do not mix
    o += crate::magic::regard(w, a, b);
    // nor is a lost standard soon forgotten
    o += crate::war::regard(w, a, b);
    // nor a crown kept by the enemy
    o += crate::relics::regard(w, a, b);
    // trading partners value the peace
    if crate::trade::partners(w, a, b) {
        o += 0.25;
    }
    o.clamp(-1.0, 1.0)
}

/// Starts a war without calling anyone else to arms.
fn join_war(w: &mut World, joiner: u32, enemy: u32) -> bool {
    if joiner == enemy || w.at_war(joiner, enemy) || w.kingdom(joiner).is_none() || w.kingdom(enemy).is_none() {
        return false;
    }
    w.wars.push(civ::War { a: joiner, b: enemy, since: w.day(), gains: [0, 0], losses: [0, 0] });
    true
}

/// When `attacker` declares war on `defender`, the defender's allies and
/// vassals rally to it, and the attacker's vassals follow their lord.
pub fn call_to_arms(w: &mut World, attacker: u32, defender: u32) {
    if !w.laws.get(Law::Alliances) {
        return;
    }
    enum Why {
        Ally,
        DefendLord,
        FollowLord,
    }
    let mut calls: Vec<(u32, u32, Why)> = Vec::new();
    for ally in allies_of(w, defender).collect::<Vec<_>>() {
        if !allied(w, ally, attacker) {
            calls.push((ally, attacker, Why::Ally));
        }
    }
    for v in vassals_of(w, defender).collect::<Vec<_>>() {
        calls.push((v, attacker, Why::DefendLord));
    }
    for v in vassals_of(w, attacker).collect::<Vec<_>>() {
        calls.push((v, defender, Why::FollowLord));
    }
    let name = |w: &World, k: u32| w.kingdom(k).map(|k| k.name.clone()).unwrap_or_default();
    for (joiner, enemy, why) in calls {
        if join_war(w, joiner, enemy) {
            let jn = name(w, joiner);
            let text = match why {
                Why::Ally => format!("{jn} acude en ayuda de su aliado {}", name(w, defender)),
                Why::DefendLord => format!("{jn} acude en defensa de su señor, {}", name(w, defender)),
                Why::FollowLord => format!("{jn} sigue a {} a la guerra como vasallo", name(w, attacker)),
            };
            let (x, y) = w.kingdom(joiner).and_then(|k| k.capital).and_then(|c| w.city(c)).map_or((0, 0), |c| (c.cx, c.cy));
            w.log(LogKind::War, text, x, y);
        }
    }
}

/// The yearly round of a realm's foreign affairs and court intrigue.
pub fn kingdom_think(w: &mut World, kid: u32) {
    if w.kingdom(kid).is_none() {
        return;
    }
    if w.laws.get(Law::Alliances) {
        alliances(w, kid);
        vassalage(w, kid);
    }
    if w.laws.get(Law::Plots) {
        plot(w, kid);
    }
    heart::court(w, kid);
}

fn alliances(w: &mut World, kid: u32) {
    // friendships that soured, or rivals that came to blows
    let mut broken = Vec::new();
    for ally in allies_of(w, kid).collect::<Vec<_>>() {
        if w.kingdom(ally).is_none() || w.at_war(kid, ally) || (opinion(w, kid, ally) < ESTRANGE && w.rng.chance(0.15)) {
            broken.push(ally);
        }
    }
    for ally in broken {
        w.alliances.retain(|x| !((x.a == kid && x.b == ally) || (x.a == ally && x.b == kid)));
        if let (Some(a), Some(b)) = (w.kingdom(kid).map(|k| k.name.clone()), w.kingdom(ally).map(|k| k.name.clone())) {
            w.log(LogKind::War, format!("Se rompe la alianza entre {a} y {b}"), 0, 0);
        }
    }
    let Some(k) = w.kingdom(kid) else { return };
    if k.overlord.is_some() || allies_of(w, kid).count() >= MAX_ALLIES {
        return;
    }
    let candidates: Vec<u32> = w
        .living_kingdoms()
        .filter(|o| o.id != kid && o.overlord.is_none() && !w.at_war(kid, o.id) && !allied(w, kid, o.id))
        .filter(|o| allies_of(w, o.id).count() < MAX_ALLIES && civ::closest_cities(w, kid, o.id) < 80.0)
        .map(|o| o.id)
        .collect();
    let best = candidates.into_iter().map(|o| (o, opinion(w, kid, o))).max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((other, o)) = best {
        if o > BEFRIEND && w.rng.chance(0.05) {
            w.alliances.push(Alliance { a: kid, b: other, since: w.day() });
            let a = w.kingdom(kid).map(|k| k.name.clone()).unwrap_or_default();
            let b = w.kingdom(other).map(|k| k.name.clone()).unwrap_or_default();
            w.log(LogKind::Peace, format!("{a} y {b} sellan una alianza"), 0, 0);
        }
    }
}

/// Makes `vassal` swear fealty to `lord` (ending their war).
pub fn vassalize(w: &mut World, lord: u32, vassal: u32) {
    w.wars.retain(|x| !((x.a == lord && x.b == vassal) || (x.a == vassal && x.b == lord)));
    w.alliances.retain(|x| x.a != vassal && x.b != vassal);
    let now = w.day();
    let Some(v) = w.kingdom_mut(vassal) else { return };
    v.overlord = Some(lord);
    v.vassal_since = now;
    v.target = None;
    let vn = v.name.clone();
    let ln = w.kingdom(lord).map(|k| k.name.clone()).unwrap_or_default();
    let (x, y) = w.kingdom(vassal).and_then(|k| k.capital).and_then(|c| w.city(c)).map_or((0, 0), |c| (c.cx, c.cy));
    w.log(LogKind::Peace, format!("{vn} se somete a {ln} y le rinde vasallaje"), x, y);
    // the vassal's wars are now its lord's business
    let wars: Vec<u32> = enemies_of(w, vassal);
    for e in wars {
        w.wars.retain(|x| !((x.a == vassal && x.b == e) || (x.a == e && x.b == vassal)));
    }
}

/// Tribute flows to the overlord; a vassal grown strong may break free.
fn vassalage(w: &mut World, kid: u32) {
    let Some(lord) = w.kingdom(kid).and_then(|k| k.overlord) else { return };
    let Some((lord_pop, lord_wars)) = w.kingdom(lord).map(|l| (l.pop, w.wars_of(lord))) else {
        // the overlord is gone: free again
        if let Some(k) = w.kingdom_mut(kid) {
            k.overlord = None;
        }
        return;
    };
    let (Some(from), Some(to)) = (w.kingdom(kid).and_then(|k| k.capital), w.kingdom(lord).and_then(|k| k.capital)) else { return };
    let (food, wood) = w.city(from).map_or((0, 0), |c| (((c.food as f32 * TRIBUTE) as i32).max(0), ((c.wood as f32 * TRIBUTE) as i32).max(0)));
    if let Some(c) = w.city_mut(from) {
        c.food -= food;
        c.wood -= wood;
    }
    if let Some(c) = w.city_mut(to) {
        c.food += food;
        c.wood += wood;
    }
    let my_pop = w.kingdom(kid).map_or(0, |k| k.pop);
    let restless = my_pop as f32 >= lord_pop as f32 * 0.9 || lord_wars >= 2;
    let years = w.kingdom(kid).map_or(0, |k| (w.day() - k.vassal_since) / DAYS_PER_YEAR);
    if restless && years >= 5 && w.rng.chance(0.04) {
        w.kingdom_mut(kid).unwrap().overlord = None;
        let vn = w.kingdom(kid).map(|k| k.name.clone()).unwrap_or_default();
        let ln = w.kingdom(lord).map(|k| k.name.clone()).unwrap_or_default();
        let (x, y) = w.city(from).map_or((0, 0), |c| (c.cx, c.cy));
        w.log(LogKind::War, format!("{vn} se alza contra {ln} y recobra su independencia"), x, y);
        join_war(w, kid, lord);
    }
}

/// Seals an alliance between two realms at the gods' prompting.
pub fn force_alliance(w: &mut World, a: u32, b: u32) -> bool {
    if a == b || allied(w, a, b) || w.at_war(a, b) || w.kingdom(a).is_none() || w.kingdom(b).is_none() {
        return false;
    }
    w.alliances.push(Alliance { a, b, since: w.day() });
    let na = w.kingdom(a).map(|k| k.name.clone()).unwrap_or_default();
    let nb = w.kingdom(b).map(|k| k.name.clone()).unwrap_or_default();
    w.log(LogKind::Peace, format!("{na} y {nb} sellan una alianza"), 0, 0);
    true
}

/// Whispers treason in a realm's court: a plot is hatched for certain.
pub fn incite_plot(w: &mut World, kid: u32) {
    plot_with(w, kid, true);
}

fn plot(w: &mut World, kid: u32) {
    plot_with(w, kid, false);
}

/// Court intrigue: an ambitious noble of another house may try to seize the
/// throne, likelier under a weak or cursed ruler.
fn plot_with(w: &mut World, kid: u32, forced: bool) {
    let Some(k) = w.kingdom(kid) else { return };
    let (Some(king_id), capital) = (k.king, k.capital) else { return };
    let Some(king) = w.units.get(king_id) else { return };
    let (king_clan, king_traits, king_name) = (king.clan, king.traits, king.name.clone());
    let mut risk = 0.002;
    for (t, f) in [(Trait::Coward, 2.0), (Trait::Lazy, 1.5), (Trait::Cursed, 2.5), (Trait::Charismatic, 0.3), (Trait::Brave, 0.7), (Trait::Blessed, 0.4)] {
        if king_traits & t.bit() != 0 {
            risk *= f;
        }
    }
    risk *= crate::relics::plots(w, kid);
    if !forced && !w.rng.chance(risk) {
        return;
    }
    let mut plotters: Vec<(u32, bool)> = w
        .units
        .iter()
        .filter(|u| u.kingdom == Some(kid) && u.is_adult() && !u.is_king() && u.city == capital && u.clan != king_clan && !u.aboard())
        .map(|u| (u.id.idx, u.has(Trait::Ambitious)))
        .collect();
    if plotters.is_empty() {
        return;
    }
    // the ambitious come first
    plotters.sort_by_key(|p| !p.1);
    let ambitious = plotters.iter().filter(|p| p.1).count();
    let pool = if ambitious > 0 { ambitious } else { plotters.len() };
    let idx = plotters[w.rng.below(pool as u32) as usize].0;
    let realm = w.kingdom(kid).map(|k| k.name.clone()).unwrap_or_default();
    let (name, clan, (x, y)) = {
        let u = w.units.get_idx(idx).unwrap();
        (u.name.clone(), u.clan, u.tile())
    };
    if w.rng.chance(0.55) {
        if let Some(old) = w.units.get_mut(king_id) {
            old.flags &= !FLAG_KING;
            old.dead = true;
        }
        let u = w.units.get_idx_mut(idx).unwrap();
        u.flags |= FLAG_KING;
        let id = u.id;
        w.kingdom_mut(kid).unwrap().king = Some(id);
        w.log(LogKind::War, format!("Complot en {realm}: {name} derroca a {king_name} y se ciñe la corona"), x, y);
        society::crowned(w, kid, clan, &name);
    } else {
        if let Some(u) = w.units.get_idx_mut(idx) {
            u.dead = true;
        }
        w.log(LogKind::War, format!("Fracasa un complot contra {king_name} en {realm}: {name} es ajusticiado"), x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;
    use crate::terrain::H_LAND;
    use crate::unit::Job;

    /// Three realms of humans on a plain, each with a town.
    fn three_realms() -> (World, [u32; 3]) {
        let mut w = World::empty(160, 48, 7);
        w.grid.height.fill(H_LAND + 20);
        w.grid.compute_regions();
        w.regions_dirty = false;
        let mut ks = [0; 3];
        for (n, x) in [24, 80, 136].into_iter().enumerate() {
            let id = w.spawn_unit(species::HUMAN, x, 24, 30.0).unwrap();
            let mut founder = w.units.take(id.idx as usize).unwrap();
            let cid = civ::found_city(&mut w, &mut founder, x, 24, None).unwrap();
            w.units.put_back(id.idx as usize, founder);
            ks[n] = w.city(cid).unwrap().kingdom;
            for _ in 0..6 {
                let id = w.spawn_unit(species::HUMAN, x + 1, 25, 25.0).unwrap();
                let u = w.units.get_mut(id).unwrap();
                (u.city, u.kingdom, u.job) = (Some(cid), Some(ks[n]), Job::Warrior);
            }
        }
        civ::census(&mut w);
        (w, ks)
    }

    #[test]
    fn allies_answer_the_call() {
        let (mut w, [a, b, c]) = three_realms();
        w.alliances.push(Alliance { a, b, since: 0 });
        civ::declare_war(&mut w, c, b);
        assert!(w.at_war(c, b));
        assert!(w.at_war(a, c), "the ally joins the defender");
        assert!(w.chronicle.iter().any(|e| e.text.contains("acude en ayuda")));
    }

    #[test]
    fn vassals_pay_tribute_and_follow_their_lord() {
        let (mut w, [a, b, c]) = three_realms();
        vassalize(&mut w, a, b);
        assert_eq!(w.kingdom(b).unwrap().overlord, Some(a));
        let lord_cap = w.kingdom(a).unwrap().capital.unwrap();
        let vassal_cap = w.kingdom(b).unwrap().capital.unwrap();
        w.city_mut(vassal_cap).unwrap().food = 100;
        let before = w.city(lord_cap).unwrap().food;
        vassalage(&mut w, b);
        assert!(w.city(lord_cap).unwrap().food > before, "tribute arrived");
        civ::declare_war(&mut w, a, c);
        assert!(w.at_war(b, c), "the vassal follows its lord to war");
    }

    #[test]
    fn plots_change_the_ruler_or_cost_the_plotter() {
        let (mut w, [a, _, _]) = three_realms();
        let king = w.kingdom(a).unwrap().king.unwrap();
        w.units.get_mut(king).unwrap().add_trait(Trait::Cursed);
        let alive_before = w.units.len();
        // no luck involved: keep trying until a plot happens
        for _ in 0..4000 {
            plot(&mut w, a);
            w.remove_dead();
            if w.units.len() < alive_before {
                break;
            }
        }
        assert!(w.units.len() < alive_before, "a plot was hatched");
        let now_king = w.kingdom(a).unwrap().king;
        assert!(w.chronicle.iter().any(|e| e.text.contains("omplot")), "and recorded");
        if now_king != Some(king) {
            assert!(w.units.get(now_king.unwrap()).unwrap().is_king());
        }
    }
}
