//! Genes, inheritance and lineages.
//!
//! Every creature carries two copies of each hereditary gene, one from each
//! parent. A dominant trait shows with a single copy; a recessive one needs
//! both, so it can hide for generations in healthy carriers. Now and then a
//! birth flips a gene: a mutation.
//!
//! A lineage is a branch of a species whose members share some hereditary
//! traits. When most of a breeding population (a city, or the wild creatures
//! of one landmass) comes to show a trait its lineage lacks, or loses one it
//! had, that population branches off into a new lineage.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::events::LogKind;
use crate::laws::Law;
use crate::names;
use crate::rng::{Rng, hash2};
use crate::species::{self, SpeciesId};
use crate::traits::{self, CHARACTER, GENE_MASK, GENETIC, TRAITS};
use crate::unit::Unit;
use crate::world::{DAYS_PER_MONTH, DAYS_PER_YEAR, World};

/// Chance that a birth flips one gene copy.
pub const MUTATION_RATE: f32 = 0.06;
/// Character traits: extra chance per parent who shows the trait.
const LEARNT: f32 = 0.3;
/// Smallest population that can found a lineage.
const MIN_POOL: usize = 10;
/// Share of a population that must show a trait for it to become part of
/// the lineage, and the share under which a lineage trait is lost.
const GAIN: f32 = 0.7;
const LOSS: f32 = 0.3;
/// A lineage must be this old before it can branch again.
const MIN_AGE_YEARS: u64 = 10;
/// Cap on living lineages per species, to keep the family tree readable.
const MAX_LIVING: usize = 8;
/// Pool keys above this are landmasses; below it, cities.
const WILD_POOL: u64 = 1 << 32;

/// Dominant hereditary traits, as a gene bit mask.
pub const DOMINANT: u32 = {
    let mut m = 0u32;
    let mut i = 0;
    while i < GENETIC {
        if TRAITS[i].dominant {
            m |= 1 << i;
        }
        i += 1;
    }
    m
};

/// What a parent passes on to its children.
#[derive(Clone, Copy, Debug)]
pub struct Heritage {
    pub genes: [u32; 2],
    pub traits: u64,
    pub lineage: u32,
    pub generation: u16,
    pub clan: u32,
}

impl Heritage {
    pub fn fertility(&self) -> f32 {
        traits::mods_of(self.traits).fertility
    }
}

impl Unit {
    pub fn heritage(&self) -> Heritage {
        Heritage { genes: self.genes, traits: self.traits, lineage: self.lineage, generation: self.generation, clan: self.clan }
    }
}

/// Hereditary traits a pair of gene sets shows.
pub fn express(genes: [u32; 2]) -> u64 {
    let any = genes[0] | genes[1];
    let both = genes[0] & genes[1];
    let mut shown = (((any & DOMINANT) | (both & !DOMINANT)) & GENE_MASK) as u64;
    // opposite traits mask each other out: the creature looks average
    for info in &TRAITS[..GENETIC] {
        if let Some(o) = info.opposite {
            let pair = info.t.bit() | o.bit();
            if shown & pair == pair {
                shown &= !pair;
            }
        }
    }
    shown
}

/// Recessive traits carried in a single copy: hidden, but heritable.
pub fn carried(genes: [u32; 2]) -> u64 {
    ((genes[0] ^ genes[1]) & !DOMINANT & GENE_MASK) as u64
}

/// One gene set for a child: each gene comes from either copy of the parent's.
fn gamete(rng: &mut Rng, g: [u32; 2]) -> u32 {
    let r = rng.next_u32();
    ((g[0] & r) | (g[1] & !r)) & GENE_MASK
}

/// Genes of a creature with no known parents, drawn from its species' pool.
pub fn founder_genes(rng: &mut Rng, species: SpeciesId) -> [u32; 2] {
    let def = species::def(species);
    let mut g = [0u32; 2];
    for info in &TRAITS[..GENETIC] {
        let bias = def.genes.iter().find(|(t, _)| *t == info.t).map_or(1.0, |b| b.1);
        let p = (info.freq * bias).min(0.9);
        for copy in g.iter_mut() {
            if rng.chance(p) {
                *copy |= 1 << info.t as u32;
            }
        }
    }
    g
}

/// Character of a newborn of a thinking people: mostly learnt from its parents.
pub fn character(rng: &mut Rng, parents: &[u64]) -> u64 {
    let mut c = 0u64;
    for t in CHARACTER {
        let examples = parents.iter().filter(|&&p| p & t.bit() != 0).count();
        if rng.chance(t.info().freq + LEARNT * examples as f32) {
            c |= t.bit();
        }
    }
    traits::resolve_opposites(c, || rng.chance(0.5))
}

pub struct Newborn {
    pub genes: [u32; 2],
    pub traits: u64,
    pub lineage: u32,
    pub generation: u16,
    /// Children are born into their first parent's house.
    pub clan: u32,
}

/// Genes and traits of a child. Without a second parent, the first one
/// provides both gene sets. Children belong to their first parent's lineage.
pub fn conceive(w: &mut World, species: SpeciesId, a: &Heritage, b: Option<&Heritage>) -> Newborn {
    let other = b.unwrap_or(a);
    let mut genes = [gamete(&mut w.rng, a.genes), gamete(&mut w.rng, other.genes)];
    if w.laws.get(Law::Mutations) && w.rng.chance(MUTATION_RATE) {
        let bit = w.rng.below(GENETIC as u32);
        let copy = w.rng.below(2) as usize;
        genes[copy] ^= 1 << bit;
    }
    let mut shown = express(genes);
    if species::is_sapient(species) {
        let parents: &[u64] = match b {
            Some(b) => &[a.traits, b.traits],
            None => &[a.traits],
        };
        shown |= character(&mut w.rng, parents);
    }
    Newborn { genes, traits: shown, lineage: a.lineage, generation: a.generation.max(other.generation).saturating_add(1), clan: a.clan }
}

// ---------------------------------------------------------------- lineages

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lineage {
    pub id: u32,
    pub species: SpeciesId,
    pub name: String,
    pub parent: Option<u32>,
    /// Hereditary traits that (nearly) every member shows.
    pub signature: u64,
    pub founded: u64,
    pub extinct: Option<u64>,
    pub alive: u32,
    pub peak: u32,
    /// Where it arose.
    pub x: i32,
    pub y: i32,
    pub place: String,
}

impl Lineage {
    pub fn is_root(&self) -> bool {
        self.parent.is_none()
    }

    /// Generations of branching from the species' root.
    pub fn depth(&self, all: &[Lineage]) -> usize {
        let mut d = 0;
        let mut p = self.parent;
        while let Some(id) = p {
            d += 1;
            p = all.get(id as usize).and_then(|l| l.parent);
        }
        d
    }
}

/// One root lineage per species, with the same index as the species.
pub fn roots() -> Vec<Lineage> {
    let mut all = Vec::new();
    graft(&mut all);
    all
}

/// Gives a root to the species that lack one: in a world older than them it
/// goes after whatever branches there are.
pub fn graft(all: &mut Vec<Lineage>) {
    for s in 0..species::COUNT {
        if all.iter().any(|l| l.is_root() && l.species as usize == s) {
            continue;
        }
        all.push(Lineage {
            id: all.len() as u32,
            species: s as SpeciesId,
            name: species::def(s as SpeciesId).plural.to_string(),
            parent: None,
            signature: 0,
            founded: 0,
            extinct: None,
            alive: 0,
            peak: 0,
            x: 0,
            y: 0,
            place: String::new(),
        });
    }
}

/// The root of a species' family tree.
pub fn root(all: &[Lineage], species: SpeciesId) -> u32 {
    let is = |l: &&Lineage| l.is_root() && l.species == species;
    all.get(species as usize).filter(is).or_else(|| all.iter().find(is)).map_or(species as u32, |l| l.id)
}

/// Recounts the lineages every month and looks for new ones once a year.
pub fn update(w: &mut World) {
    if w.day() % DAYS_PER_MONTH == 7 {
        census(w);
    }
    if w.day_of_year() == 180 {
        speciation(w);
    }
}

/// Counts the members of every lineage and records extinctions.
pub fn census(w: &mut World) {
    let mut alive = vec![0u32; w.lineages.len()];
    for u in w.units.iter() {
        if let Some(n) = alive.get_mut(u.lineage as usize) {
            *n += 1;
        }
    }
    let now = w.day();
    let mut gone = Vec::new();
    for (l, &n) in w.lineages.iter_mut().zip(&alive) {
        l.alive = n;
        l.peak = l.peak.max(n);
        if n == 0 && l.extinct.is_none() && l.peak > 0 {
            l.extinct = Some(now);
            gone.push(l.id);
        }
    }
    let mut species_done = [false; species::COUNT];
    for id in gone {
        let (sp, name, peak, root, x, y) = {
            let l = &w.lineages[id as usize];
            (l.species, l.name.clone(), l.peak, l.is_root(), l.x, l.y)
        };
        let species_alive = w.lineages.iter().any(|l| l.species == sp && l.alive > 0);
        // a slain monster is news of its own, not an extinction
        if species::def(sp).kind == species::Kind::Monster {
            continue;
        }
        if !species_alive {
            if !species_done[sp as usize] {
                species_done[sp as usize] = true;
                let def = species::def(sp);
                let text = format!("{} {} se han extinguido", if def.fem { "Las" } else { "Los" }, def.plural);
                w.log(LogKind::Life, text, x, y);
            }
        } else if !root && peak >= 6 {
            w.log(LogKind::Life, format!("Se extingue el linaje de {}", with_article(sp, &name)), x, y);
        }
    }
}

fn with_article(species: SpeciesId, name: &str) -> String {
    format!("{} {name}", if species::def(species).fem { "las" } else { "los" })
}

/// Looks for breeding populations whose shared traits drifted away from
/// their lineage's, and turns them into new lineages.
fn speciation(w: &mut World) {
    if !w.laws.get(Law::Evolution) {
        return;
    }
    let mut pools: BTreeMap<(u32, u64), Vec<u32>> = BTreeMap::new();
    let mut members_of = vec![0usize; w.lineages.len()];
    for u in w.units.iter() {
        let pool = match u.city {
            Some(c) => c as u64,
            None => {
                let (x, y) = u.tile();
                let i = w.grid.idx(x.clamp(0, w.grid.w - 1), y.clamp(0, w.grid.h - 1));
                WILD_POOL | w.grid.region[i] as u64
            }
        };
        pools.entry((u.lineage, pool)).or_default().push(u.id.idx);
        if let Some(n) = members_of.get_mut(u.lineage as usize) {
            *n += 1;
        }
    }
    let now = w.day();
    for ((lid, pool), members) in pools {
        if members.len() < MIN_POOL {
            continue;
        }
        let Some(lin) = w.lineages.get(lid as usize) else { continue };
        if now < lin.founded + MIN_AGE_YEARS * DAYS_PER_YEAR {
            continue;
        }
        let (species, old) = (lin.species, lin.signature);
        let mut counts = [0u32; GENETIC];
        for &idx in &members {
            if let Some(u) = w.units.get_idx(idx) {
                for (b, c) in counts.iter_mut().enumerate() {
                    if u.traits & (1 << b) != 0 {
                        *c += 1;
                    }
                }
            }
        }
        let n = members.len() as f32;
        let mut sig = old;
        for (b, &c) in counts.iter().enumerate() {
            let share = c as f32 / n;
            let bit = 1u64 << b;
            if old & bit != 0 {
                if share <= LOSS {
                    sig &= !bit;
                }
            } else if share >= GAIN {
                sig |= bit;
            }
        }
        if sig == old {
            continue;
        }
        // a population that drifted the same way as a sister lineage joins it
        let sister = w.lineages.iter().find(|l| l.parent == Some(lid) && l.signature == sig && l.extinct.is_none()).map(|l| l.id);
        if let Some(sid) = sister {
            for &idx in &members {
                if let Some(u) = w.units.get_idx_mut(idx) {
                    u.lineage = sid;
                }
            }
            if let Some(m) = members_of.get_mut(lid as usize) {
                *m -= members.len();
            }
            continue;
        }
        let living = w.lineages.iter().filter(|l| l.species == species && l.extinct.is_none()).count();
        if living >= MAX_LIVING || !w.rng.chance(0.5) {
            continue;
        }
        let whole = members_of.get(lid as usize).is_some_and(|&m| m == members.len());
        branch(w, lid, sig, &members, pool, whole);
        if let Some(m) = members_of.get_mut(lid as usize) {
            *m -= members.len();
        }
    }
}

/// Splits `members` off `parent` into a new lineage with `signature`.
/// `whole`: the parent lineage had no other members, so it evolves rather than splits.
fn branch(w: &mut World, parent: u32, signature: u64, members: &[u32], pool: u64, whole: bool) {
    let (species, parent_sig, parent_name) = {
        let p = &w.lineages[parent as usize];
        (p.species, p.signature, p.name.clone())
    };
    let (mut sx, mut sy) = (0.0f32, 0.0f32);
    for &idx in members {
        if let Some(u) = w.units.get_idx(idx) {
            sx += u.x;
            sy += u.y;
        }
    }
    let n = members.len().max(1) as f32;
    let (cx, cy) = ((sx / n) as i32, (sy / n) as i32);
    let place = match (pool < WILD_POOL).then(|| w.city(pool as u32)).flatten() {
        Some(c) => c.name.clone(),
        None => {
            // the same stretch of land always gets the same name
            let mut rng = Rng::new(hash2(cx / 24, cy / 24, w.seed as u32 ^ 0x11AE) as u64);
            names::place_name(&mut rng)
        }
    };
    let name = lineage_name(w, species, signature & !parent_sig, &place);
    let id = w.lineages.len() as u32;
    w.lineages.push(Lineage {
        id,
        species,
        name: name.clone(),
        parent: Some(parent),
        signature,
        founded: w.day(),
        extinct: None,
        alive: members.len() as u32,
        peak: members.len() as u32,
        x: cx,
        y: cy,
        place: place.clone(),
    });
    for &idx in members {
        if let Some(u) = w.units.get_idx_mut(idx) {
            u.lineage = id;
        }
    }
    crate::nature::inherit(w, id, parent);
    let now = w.day();
    let p = &mut w.lineages[parent as usize];
    p.alive = p.alive.saturating_sub(members.len() as u32);
    if whole {
        // evolved, not died out: no extinction notice
        p.alive = 0;
        p.extinct = Some(now);
    }
    let text = if whole {
        let article = if species::def(species).fem { "Las" } else { "Los" };
        format!("{article} {parent_name} de {place} evolucionan: surgen {}", with_article(species, &name))
    } else {
        format!("En {place} surge un nuevo linaje: {name}")
    };
    w.log(LogKind::Life, text, cx, cy);
}

/// "Conejos veloces", "Osos gigantes de Cerro Alto", "Humanos de Valdemar II"...
/// A beasts' lineage wakes up as a people: a lineage of that people
/// branches from it, members and all, and the old one is gone. Returns the
/// new lineage.
pub fn awaken_branch(w: &mut World, parent: u32, people: SpeciesId, members: &[u32]) -> u32 {
    let (beast, signature, parent_name) = {
        let p = &w.lineages[parent as usize];
        (p.species, p.signature, p.name.clone())
    };
    let (mut sx, mut sy, mut n) = (0.0f32, 0.0f32, 0.0f32);
    for &idx in members {
        if let Some(u) = w.units.get_idx(idx) {
            (sx, sy, n) = (sx + u.x, sy + u.y, n + 1.0);
        }
    }
    let (cx, cy) = ((sx / n.max(1.0)) as i32, (sy / n.max(1.0)) as i32);
    let mut rng = Rng::new(hash2(cx / 24, cy / 24, w.seed as u32 ^ 0x11AE) as u64);
    let place = w.city_at(cx, cy).and_then(|c| w.city(c)).map_or_else(|| names::place_name(&mut rng), |c| c.name.clone());
    let name = lineage_name(w, people, 0, &place);
    let id = w.lineages.len() as u32;
    let now = w.day();
    w.lineages.push(Lineage {
        id,
        species: people,
        name: name.clone(),
        parent: Some(parent),
        signature,
        founded: now,
        extinct: None,
        alive: members.len() as u32,
        peak: members.len() as u32,
        x: cx,
        y: cy,
        place,
    });
    for &idx in members {
        if let Some(u) = w.units.get_idx_mut(idx) {
            u.lineage = id;
        }
    }
    crate::nature::inherit(w, id, parent);
    // the head count of a lineage lags behind: count who was left behind
    let left = w.units.iter().filter(|u| u.lineage == parent).count() as u32;
    let p = &mut w.lineages[parent as usize];
    p.alive = left;
    let whole = left == 0;
    if whole {
        p.extinct = Some(now);
    }
    let article = if species::def(beast).fem { "Las" } else { "Los" };
    let text = if whole {
        format!("{article} {parent_name} despiertan: ya no son bestias, sino {}", with_article(people, &name))
    } else {
        format!("Una partida de {} despierta: ya no son bestias, sino {}", parent_name.to_lowercase(), with_article(people, &name))
    };
    w.log(LogKind::Life, text, cx, cy);
    id
}

fn lineage_name(w: &World, species: SpeciesId, gained: u64, place: &str) -> String {
    let def = species::def(species);
    // the rarest new trait names the lineage
    let notable = traits::iter(gained).min_by(|a, b| a.info().freq.total_cmp(&b.info().freq));
    let base = match notable {
        Some(t) => format!("{} {}", def.plural, if def.fem { t.info().adj_f } else { t.info().adj_m }),
        None => format!("{} de {place}", def.plural),
    };
    let taken = |n: &str| w.lineages.iter().any(|l| l.name == n);
    if !taken(&base) {
        return base;
    }
    if notable.is_some() {
        let local = format!("{base} de {place}");
        if !taken(&local) {
            return local;
        }
    }
    const NUMERALS: [&str; 8] = ["II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    for r in NUMERALS {
        let n = format!("{base} {r}");
        if !taken(&n) {
            return n;
        }
    }
    format!("{base} {}", w.lineages.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::Trait;
    use crate::worldgen::GenParams;

    fn bits(ts: &[Trait]) -> u32 {
        ts.iter().fold(0, |a, t| a | 1 << *t as u32)
    }

    #[test]
    fn dominance_decides_what_shows() {
        let robust = bits(&[Trait::Robust]);
        let albino = bits(&[Trait::Albino]);
        // dominant: one copy is enough
        assert!(express([robust, 0]) & Trait::Robust.bit() != 0);
        // recessive: hidden in carriers, shown with two copies
        assert_eq!(express([albino, 0]) & Trait::Albino.bit(), 0);
        assert!(carried([albino, 0]) & Trait::Albino.bit() != 0);
        assert!(express([albino, albino]) & Trait::Albino.bit() != 0);
        assert_eq!(carried([albino, albino]), 0);
        // opposites cancel out
        let mixed = bits(&[Trait::Robust, Trait::Frail]);
        assert_eq!(express([mixed, mixed]) & (Trait::Robust.bit() | Trait::Frail.bit()), 0);
    }

    #[test]
    fn carriers_have_recessive_children_a_quarter_of_the_time() {
        let mut w = World::empty(32, 32, 4);
        w.laws.set(Law::Mutations, false);
        let albino = bits(&[Trait::Albino]);
        let carrier = Heritage { genes: [albino, 0], traits: 0, lineage: species::RABBIT as u32, generation: 3, clan: crate::society::NO_CLAN };
        let mut shown = 0;
        let n = 4000;
        for _ in 0..n {
            let child = conceive(&mut w, species::RABBIT, &carrier, Some(&carrier));
            assert_eq!(child.generation, 4);
            if child.traits & Trait::Albino.bit() != 0 {
                shown += 1;
            }
        }
        let share = shown as f32 / n as f32;
        assert!((0.21..0.29).contains(&share), "{share}");
    }

    #[test]
    fn character_is_learnt_at_home() {
        let mut rng = Rng::new(9);
        let brave = Trait::Brave.bit();
        let n = 4000;
        let with = (0..n).filter(|_| character(&mut rng, &[brave, brave]) & brave != 0).count();
        let without = (0..n).filter(|_| character(&mut rng, &[0, 0]) & brave != 0).count();
        assert!(with > without * 4, "{with} vs {without}");
        for _ in 0..500 {
            let c = character(&mut rng, &[brave, Trait::Coward.bit()]);
            assert_ne!(c & (brave | Trait::Coward.bit()), brave | Trait::Coward.bit(), "opposites never together");
        }
    }

    /// A world twenty years old with a flock of giant sheep: a population
    /// that no longer matches its lineage.
    fn giant_flock() -> World {
        let mut w = World::new(&GenParams::bare(96, 64, 3));
        w.tick = 20 * crate::world::TICKS_PER_YEAR;
        let (x, y) = (0..w.grid.len())
            .map(|i| w.grid.xy(i))
            .find(|&(x, y)| w.grid.walkable(x, y) && w.grid.count_around(x, y, 2, |j| w.grid.walkable_i(j)) >= 25)
            .expect("some open land");
        let g = 1 << Trait::Giant as u32;
        for _ in 0..14 {
            let id = w.spawn_unit(species::SHEEP, x, y, 2.0).unwrap();
            let u = w.units.get_mut(id).unwrap();
            u.genes = [g, g];
            u.set_traits(express(u.genes));
        }
        w
    }

    #[test]
    fn isolated_populations_branch_off() {
        let mut w = giant_flock();
        for _ in 0..12 {
            speciation(&mut w);
        }
        let new: Vec<_> = w.lineages.iter().filter(|l| l.species == species::SHEEP && !l.is_root()).collect();
        assert_eq!(new.len(), 1, "the giant flock becomes a lineage");
        assert!(new[0].signature & Trait::Giant.bit() != 0);
        assert_eq!(new[0].name, "Ovejas gigantes");
        assert_eq!(new[0].parent, Some(species::SHEEP as u32));
        assert!(w.units.iter().all(|u| u.lineage == new[0].id));
        // the whole species evolved: the root is gone without an extinction notice
        assert!(w.lineages[species::SHEEP as usize].extinct.is_some());
        census(&mut w);
        let notes: Vec<_> = w.chronicle.iter().filter(|e| e.kind == LogKind::Life).collect();
        assert_eq!(notes.len(), 1);
        assert!(notes[0].text.contains("las Ovejas gigantes"), "{}", notes[0].text);
    }

    #[test]
    fn evolution_law_freezes_the_tree() {
        let mut w = giant_flock();
        w.laws.set(Law::Evolution, false);
        for _ in 0..12 {
            speciation(&mut w);
        }
        assert_eq!(w.lineages.len(), species::COUNT);
    }

    #[test]
    fn extinctions_are_recorded() {
        let mut w = giant_flock();
        census(&mut w);
        assert_eq!(w.lineages[species::SHEEP as usize].alive, 14);
        for u in w.units.iter_mut() {
            u.dead = true;
        }
        w.remove_dead();
        census(&mut w);
        assert!(w.lineages[species::SHEEP as usize].extinct.is_some());
        assert!(w.chronicle.iter().any(|e| e.text == "Las Ovejas se han extinguido"));
    }
}
