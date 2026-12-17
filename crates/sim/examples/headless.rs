//! Runs a world without graphics and prints a yearly summary.
//!
//! cargo run --release -p orbis-sim --example headless -- [years] [seed]

use std::time::Instant;

use orbis_sim::species::{self, Kind};
use orbis_sim::traits::{self, Trait};
use orbis_sim::civ::BuildingKind;
use orbis_sim::sea::BoatKind;
use orbis_sim::religion;
use orbis_sim::laws::Law;
use orbis_sim::magic;
use orbis_sim::society;
use orbis_sim::terrain::Terrain;
use orbis_sim::{DAYS_PER_YEAR, GenParams, MapShape, TICKS_PER_YEAR, World};

fn main() {
    let mut args = std::env::args().skip(1);
    let years: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(7);
    let t0 = Instant::now();
    let shape = std::env::var("SHAPE").ok().map_or(MapShape::Continents, |s| MapShape::by_name(&s).expect("SHAPE desconocida"));
    let mut params = GenParams { seed, shape, ..Default::default() };
    if std::env::var("NOCIV").is_ok() {
        params.peoples = 0;
    }
    if let Some((x, y)) = std::env::var("SIZE").ok().as_deref().and_then(|s| s.split_once('x')) {
        (params.width, params.height) = (x.parse().expect("ancho"), y.parse().expect("alto"));
    }
    if let Err(e) = params.adjust(&std::env::var("MAP").unwrap_or_default()) {
        panic!("MAP: {e}");
    }
    let mut w = World::new(&params);
    if std::env::var("NODISASTERS").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Disasters, false);
    }
    if std::env::var("NOFEUDS").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Feuds, false);
    }
    if std::env::var("NOFEEL").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Feelings, false);
    }
    if std::env::var("NOMAGIC").is_ok() {
        w.laws.set(Law::Magic, false);
    }
    if std::env::var("NOARMIES").is_ok() {
        w.laws.set(Law::Armies, false);
    }
    if std::env::var("NORUINS").is_ok() {
        w.laws.set(Law::Ruins, false);
    }
    if std::env::var("NORELICS").is_ok() {
        w.laws.set(Law::Relics, false);
    }
    for (flag, law) in [
        ("NONEEDS", Law::Needs),
        ("NOSTATES", Law::States),
        ("NONATURES", Law::Natures),
        ("NOAWAKENING", Law::Awakening),
        ("NOSMITHING", Law::Smithing),
        ("NOBLIGHTS", Law::Blights),
        ("NOLEGENDS", Law::Legends),
        ("NOFROST", Law::Frost),
        ("NOSPREAD", Law::Spread),
        ("NOPLOTS", Law::Plots),
    ] {
        if std::env::var(flag).is_ok() {
            w.laws.set(law, false);
        }
    }
    if std::env::var("NONEW").is_ok() {
        // everything this round of work added, off at once
        for law in [Law::Needs, Law::States, Law::Natures, Law::Awakening, Law::Smithing, Law::Blights, Law::Legends] {
            w.laws.set(law, false);
        }
    }
    if std::env::var("NOECO").is_ok() {
        // the ice and the biome fronts, off at once
        w.laws.set(Law::Frost, false);
        w.laws.set(Law::Spread, false);
    }
    if std::env::var("NOEROSION").is_ok() {
        w.laws.set(Law::Erosion, false);
    }
    if std::env::var("NOMINERALS").is_ok() {
        w.laws.set(Law::Minerals, false);
        w.earth.lodes.clear();
        w.grid.lode.fill(0);
    }
    if std::env::var("NOBRIDGES").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Bridges, false);
    }
    if std::env::var("NOTONGUES").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Tongues, false);
    }
    if std::env::var("NOBOOKS").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Books, false);
    }
    if std::env::var("NOSEA").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Seafaring, false);
    }
    println!("generated {}x{} world in {:?}, {} creatures", w.grid.w, w.grid.h, t0.elapsed(), w.units.len());
    let mut last_log = 0;
    let t0 = Instant::now();
    for year in 1..=years {
        let ty = Instant::now();
        for _ in 0..TICKS_PER_YEAR {
            w.step();
            w.events.clear();
        }
        let ms_per_tick = ty.elapsed().as_secs_f64() * 1000.0 / TICKS_PER_YEAR as f64;
        for e in w.chronicle.iter().filter(|e| e.seq > last_log) {
            println!("    [{}] {}", e.tick / TICKS_PER_YEAR, e.text);
        }
        last_log = w.log_seq;
        if year % 5 == 0 || year == years {
            let per_species: Vec<String> = (0..species::COUNT)
                .map(|s| format!("{}={}", species::SPECIES[s].plural, w.census.species[s]))
                .collect();
            let sapient_cities = w.living_cities().count();
            let kingdoms = w.living_kingdoms().count();
            let biggest = w.living_cities().map(|c| c.pop).max().unwrap_or(0);
            let food: i32 = w.living_cities().map(|c| c.food).sum();
            if std::env::var("CITIES").is_ok() && year % 10 == 0 {
                print_cities(&w);
            }
            if std::env::var("PEOPLES").is_ok() {
                peoples(&w);
            }
            if std::env::var("EARTH").is_ok() {
                use orbis_sim::geology::MINERALS;
                let (g, e) = (&w.grid, &w.earth);
                let of = |t| (0..g.len()).filter(|&i| g.terrain_i(i) == t).count();
                let lodes: Vec<String> = MINERALS.iter().map(|&m| format!("{} {}", m.name(), e.lodes.iter().filter(|l| l.mineral == m).count())).collect();
                let steep = (0..g.len()).filter(|&i| !g.is_water_i(i)).map(|i| {
                    let (x, y) = g.xy(i);
                    let mut drop = 0;
                    g.count_around(x, y, 1, |j| {
                        drop = drop.max(if g.is_water_i(j) { 0 } else { g.height[i] as i32 - g.height[j] as i32 });
                        false
                    });
                    drop
                });
                let mut steep: Vec<i32> = steep.collect();
                steep.sort();
                let at = |p: usize| steep.get(steep.len() * p / 100).copied().unwrap_or(0);
                println!(
                    "earth: year {year}: lodes {} {} | mined {:?} | sea took {} gave {} | terrain {:?} land {} | drops {} {} {} {}",
                    e.lodes.len(),
                    lodes.join(" "),
                    e.mined,
                    e.lost,
                    e.won,
                    Terrain::ALL.map(of),
                    g.land,
                    at(50),
                    at(80),
                    at(95),
                    at(99)
                );
            }
            if std::env::var("ROADS").is_ok() {
                use orbis_sim::terrain::Surface;
                let of = |s: Surface| w.grid.surface.iter().filter(|&&x| x == s).count();
                let sites: Vec<String> = w
                    .roadworks
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| !r.tiles.is_empty())
                    .map(|(c, r)| format!("{c}->{}{} ({})", r.to, if r.paving { " paving" } else { "" }, r.tiles.len()))
                    .collect();
                // bridges, as stretches of tiles in touch with each other
                let g = &w.grid;
                let mut seen = vec![false; g.len()];
                let mut spans: Vec<usize> = Vec::new();
                for start in (0..g.len()).filter(|&i| g.surface[i].is_bridge()) {
                    let (mut stack, mut n) = (vec![start], 0);
                    while let Some(i) = stack.pop() {
                        if std::mem::replace(&mut seen[i], true) {
                            continue;
                        }
                        n += 1;
                        let (x, y) = g.xy(i);
                        let near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
                        stack.extend(near.iter().filter(|p| g.in_bounds(p.0, p.1)).map(|p| g.idx(p.0, p.1)).filter(|&j| g.surface[j].is_bridge()));
                    }
                    if n > 0 {
                        spans.push(n);
                    }
                }
                println!(
                    "roads: year {year}: tracks {} paved {} | bridges {} timber {} stone {} spans {spans:?} | works {}",
                    of(Surface::Road),
                    of(Surface::Paved),
                    spans.len(),
                    of(Surface::Bridge),
                    of(Surface::StoneBridge),
                    sites.join(", ")
                );
            }
            let ports = w.buildings.iter().flatten().filter(|b| b.kind == BuildingKind::Port && b.done()).count();
            let boats = w.boats.iter().flatten().filter(|b| b.kind == BoatKind::Fishing).count();
            let ships = w.boats.iter().flatten().filter(|b| b.kind == BoatKind::Transport).count();
            let towers = w.buildings.iter().flatten().filter(|b| b.kind == BuildingKind::Tower && b.done()).count();
            let walls: Vec<usize> = (1..=2).map(|l| w.living_cities().filter(|c| c.walls == l).count()).collect();
            let fighters: Vec<_> = w.units.iter().filter(|u| u.job == orbis_sim::unit::Job::Warrior).collect();
            let armed = fighters.iter().filter(|u| u.weapon > 0).count();
            let iron = fighters.iter().filter(|u| u.weapon == 3).count();
            let ore: i32 = w.living_cities().map(|c| c.ore).sum();
            let sick = w.units.iter().filter(|u| u.illness > 0).count();
            println!(
                "year {year:>4}: units {:>5} | {} | cities {sapient_cities} (max pop {biggest}, food {food}) | realms {kingdoms} | wars {} | ports {ports} boats {boats} ships {ships} | towers {towers} walls {}/{} armed {armed}/{} iron {iron} ore {ore} | sick {sick} | fires {} | {:.3} ms/tick",
                w.units.len(),
                per_species.join(" "),
                w.wars.len(),
                walls[0],
                walls[1],
                fighters.len(),
                w.fires.len(),
                ms_per_tick
            );
        }
    }
    if std::env::var("CITIES").is_ok() {
        print_cities(&w);
    }
    let sapients = w.units.iter().filter(|u| species::def(u.species).kind == Kind::Sapient).count();
    println!("done in {:?}; {sapients} sapients alive", t0.elapsed());
    if std::env::var("GENES").is_ok() {
        print_genetics(&w);
    }
    if std::env::var("TRADE").is_ok() {
        trade_report(&w);
    }
    if let Ok(words) = std::env::var("GREP") {
        // chronicle lines mentioning any of the |-separated words
        for e in w.chronicle.iter().filter(|e| words.split('|').any(|k| e.text.contains(k))) {
            println!("chronicle: year {:>4}: {}", e.tick / TICKS_PER_YEAR, e.text);
        }
    }
    if std::env::var("WONDERS").is_ok() {
        use orbis_sim::wonders;
        for wd in wonders::ALL {
            let site = &w.wonders[wd as usize];
            let state = match site.building.and_then(|b| w.building(b)) {
                Some(b) => {
                    let town = w.city(b.city).map(|c| c.name.as_str()).unwrap_or("?");
                    let realm = w.city(b.city).and_then(|c| w.kingdom(c.kingdom)).map(|k| k.name.as_str()).unwrap_or("?");
                    if b.done() { format!("en pie en {town} ({realm})") } else { format!("en obras en {town} ({realm}), {}/{}", b.progress, b.needed) }
                }
                None => "sin empezar".to_string(),
            };
            println!("wonder: {:<16} {state}", wd.info().name);
        }
    }
    if std::env::var("LORE").is_ok() {
        use orbis_sim::lore;
        for k in w.living_kingdoms() {
            let names: Vec<&str> = lore::ALL.iter().filter(|l| k.known & l.bit() != 0).map(|l| l.info().name).collect();
            println!("lore: {:<28} pop {:>4}  {:<24} {}", k.name, k.pop, lore::AGES[lore::age(k.known)], names.join(", "));
        }
    }
    if std::env::var("FEEL").is_ok() {
        feelings(&w);
    }
    if std::env::var("LETTERS").is_ok() {
        letters(&w);
    }
    if std::env::var("WARS").is_ok() {
        wars(&w);
    }
    if std::env::var("RUINS").is_ok() {
        ruins(&w);
    }
    if std::env::var("RELICS").is_ok() {
        relics(&w);
    }
    if std::env::var("MAGIC").is_ok() {
        arcane(&w);
    }
    if std::env::var("TALES").is_ok() {
        tales(&w);
    }
    if std::env::var("CRAFTS").is_ok() {
        let cities: Vec<_> = w.living_cities().collect();
        let granaries: u32 = cities.iter().map(|c| c.granaries as u32).sum();
        let workshops = cities.iter().filter(|c| c.workshop).count();
        let food: i32 = cities.iter().map(|c| c.food).sum();
        let iron = w.units.iter().filter(|u| u.weapon >= 3).count();
        println!("crafts: {granaries} granaries, {workshops}/{} workshops, {food} food stored, {iron} iron swords", cities.len());
    }
    if std::env::var("SOCIETY").is_ok() {
        print_society(&w);
    }
}

/// Moods, couples, friends, grudges and oaths of everyone alive.
fn feelings(w: &World) {
    use orbis_sim::heart::{self, FRIEND, RIVAL};
    let people: Vec<_> = w.units.iter().filter(|u| species::is_sapient(u.species)).collect();
    let n = people.len().max(1) as f32;
    let minds: Vec<_> = people.iter().filter_map(|u| w.hearts.mind(u.id)).collect();
    let mean = minds.iter().map(|m| m.mood as f32).sum::<f32>() / n;
    let share = |f: &dyn Fn(&heart::Mind) -> bool| minds.iter().filter(|m| f(m)).count() as f32 / n * 100.0;
    let each = |f: &dyn Fn(i8) -> bool| minds.iter().map(|m| m.bonds.iter().filter(|b| f(b.feeling)).count()).sum::<usize>() as f32 / n;
    let adults = people.iter().filter(|u| u.is_adult()).count().max(1) as f32;
    println!(
        "feel: {} people, mood {mean:.0} | low {:.0}% high {:.0}% | adults married {:.0}% | friends {:.1} rivals {:.1} | oaths {:.1}% | feasts {}",
        people.len(),
        share(&|m| m.mood <= -15),
        share(&|m| m.mood >= 50),
        minds.iter().filter(|m| m.mate.is_some()).count() as f32 / adults * 100.0,
        each(&|f| f >= FRIEND),
        each(&|f| f <= RIVAL),
        share(&|m| m.feud.is_some()),
        w.hearts.feasts.len(),
    );
    let mut towns: Vec<_> = w.living_cities().filter(|c| c.pop > 0).map(|c| heart::city_mood(w, c.id)).collect();
    towns.sort();
    println!("feel: towns {towns:?}");
    let count = |t: &str| w.chronicle.iter().filter(|e| e.text.contains(t)).count();
    println!("feel: chronicle: {} duels, {} vengeances, {} royal weddings, {} rulers wed, {} lines", count("Duelo a muerte"), count("Venganza:"), count("Boda real"), count("al frente de"), w.chronicle.len());
}

/// Languages, who speaks them and the books written in them.
fn letters(w: &World) {
    use orbis_sim::{books, tongue};
    for t in &w.tongues.list {
        let from = t.parent.map_or("-".to_string(), |p| w.tongues.list[p as usize].name.clone());
        let words: Vec<String> = tongue::CONCEPTS.iter().zip(&t.words).take(14).map(|(c, s)| format!("{}={s}", c.name)).collect();
        println!(
            "tongue: {:<12} ({}) from {from:<10} y{:<4} of {:<12} {} towns, {} speakers, peak {}, loans {} | {}",
            t.name,
            species::def(t.species).plural,
            t.founded / DAYS_PER_YEAR,
            t.origin,
            t.cities,
            t.speakers,
            t.peak,
            t.borrowed.count_ones(),
            words.join(" ")
        );
    }
    for c in w.living_cities() {
        let t = tongue::of_city(w, c.id).map_or("-", |t| t.name.as_str());
        println!(
            "town: {:<14} {:<10} {:<10} {:<34} books {}/{} readable {} library {}",
            c.name,
            species::def(c.species).plural,
            t,
            tongue::meaning(w, c.id).unwrap_or_default(),
            books::shelf(w, c.id).len(),
            books::room(w, c.id),
            books::readable(w, c.id).count(),
            books::library_of(w, c.id).is_some()
        );
    }
    let all = &w.books.list;
    let lost = all.iter().filter(|b| b.copies == 0).count();
    let genres: Vec<String> = books::GENRES.iter().map(|g| format!("{} {}", g.name(), all.iter().filter(|b| b.genre == *g).count())).collect();
    let copies: u32 = all.iter().map(|b| b.copies).sum();
    let libraries = w.living_cities().filter(|c| books::library_of(w, c.id).is_some()).count();
    let living = w.tongues.list.iter().filter(|t| t.cities > 0).count();
    println!(
        "letters: {living} living tongues of {}, {} books ({lost} lost), {copies} copies, {libraries} libraries | {}",
        w.tongues.list.len(),
        all.len(),
        genres.join(", ")
    );
    for b in all {
        println!("book: y{:<4} {:<8} {}«{}» de {} ({}), x{}/{} | {}", b.written / DAYS_PER_YEAR, b.genre.name(), if b.great { "*" } else { "" }, b.title, b.author, b.town, b.copies, b.peak, b.summary);
    }
}

/// Ruling houses, the largest houses and every living culture.
fn print_society(w: &World) {
    println!("realms:");
    for k in w.living_kingdoms() {
        let house = k.dynasty.and_then(|d| w.clans.get(d as usize)).map_or("-", |c| c.name.as_str());
        let culture = k.capital.and_then(|c| w.city(c)).and_then(|c| w.cultures.get(c.culture as usize));
        let ways: Vec<&str> = culture.map(|c| society::customs_of(c.customs).map(|x| x.info().name).collect()).unwrap_or_default();
        println!(
            "  {:<28} house {:<12} since y{:<4} culture {:<14} {:?}",
            k.name,
            house,
            k.dynasty_since / DAYS_PER_YEAR,
            culture.map_or("-", |c| c.name.as_str()),
            ways
        );
    }
    let mut houses: Vec<_> = w.clans.iter().filter(|c| c.alive > 0).collect();
    houses.sort_by(|a, b| b.alive.cmp(&a.alive));
    let alive = houses.len();
    let top: Vec<String> = houses.iter().take(8).map(|c| format!("{} {} ({} reyes)", c.name, c.alive, c.rulers)).collect();
    println!("houses: {alive} alive of {} | {}", w.clans.len(), top.join(", "));
    let living: Vec<String> = w
        .cultures
        .iter()
        .filter(|c| c.cities > 0)
        .map(|c| {
            let ways: Vec<&str> = society::customs_of(c.customs).map(|x| x.info().name).collect();
            format!("{} [{}] {} ciudades{}", c.name, ways.join("+"), c.cities, if c.parent.is_some() { " (hija)" } else { "" })
        })
        .collect();
    println!("cultures: {} | {}", living.len(), living.join("; "));
    let faiths: Vec<String> = w
        .religions
        .iter()
        .filter(|r| r.cities > 0)
        .map(|r| {
            let dogmas: Vec<&str> = religion::tenets_of(r.tenets).map(|t| t.info().name).collect();
            format!("{} [{}] {} ciudades (de {})", r.name, dogmas.join("+"), r.cities, r.origin)
        })
        .collect();
    let faithless = w.living_cities().filter(|c| c.religion.is_none()).count();
    println!("faiths: {} ({} towns without one) | {}", faiths.len(), faithless, faiths.join("; "));
}

/// Lineage tree and how common each trait is in every species.
fn print_genetics(w: &World) {
    println!("lineages:");
    for l in &w.lineages {
        if l.peak == 0 {
            continue;
        }
        let state = match l.extinct {
            Some(t) => format!("extinct y{}", t / DAYS_PER_YEAR),
            None => format!("alive {}", l.alive),
        };
        let sig: Vec<&str> = traits::iter(l.signature).map(|t| t.info().name).collect();
        println!(
            "  {}{} [{}] born y{} peak {} {state} {:?}",
            "  ".repeat(l.depth(&w.lineages)),
            l.name,
            l.id,
            l.founded / DAYS_PER_YEAR,
            l.peak,
            sig
        );
    }
    for s in 0..species::COUNT {
        let members: Vec<_> = w.units.iter().filter(|u| u.species as usize == s).collect();
        if members.is_empty() {
            continue;
        }
        let mean_gen = members.iter().map(|u| u.generation as f32).sum::<f32>() / members.len() as f32;
        let shares: Vec<String> = Trait::ALL
            .iter()
            .filter_map(|t| {
                let n = members.iter().filter(|u| u.has(*t)).count();
                (n > 0).then(|| format!("{} {:.0}%", t.info().name, n as f32 * 100.0 / members.len() as f32))
            })
            .collect();
        println!("  {} ({}, gen {mean_gen:.1}): {}", species::SPECIES[s].plural, members.len(), shares.join(", "));
    }
    // TRAIT=Albino lists where some creatures with that trait are
    if let Ok(name) = std::env::var("TRAIT") {
        let found: Vec<String> = w
            .units
            .iter()
            .filter(|u| traits::iter(u.traits).any(|t| t.info().name.eq_ignore_ascii_case(&name)))
            .take(12)
            .map(|u| format!("{} ({},{})", species::def(u.species).name, u.tile().0, u.tile().1))
            .collect();
        println!("  {name}: {}", found.join(", "));
    }
}

fn print_cities(w: &World) {
    for c in w.living_cities() {
        println!(
            "      {:<14} ({:>3},{:>3}) {:<9} pop {:>3} (adults {:>3}) housing {:>3} sites {} food {:>4} wood {:>4} stone {:>4} farms {:>3} tiles {:>3} jobs {:?}",
            c.name,
            c.cx,
            c.cy,
            species::def(c.species).plural,
            c.pop,
            c.adults,
            c.housing,
            c.sites,
            c.food,
            c.wood,
            c.stone,
            c.farms,
            c.tiles,
            c.jobs
        );
    }
}

/// Markets, routes, convoys and treasuries at the end of the run.
fn trade_report(w: &World) {
    use orbis_sim::trade;
    let cities: Vec<_> = w.living_cities().collect();
    let markets = cities.iter().filter(|c| trade::has_market(w, c.id)).count();
    let open: Vec<_> = trade::open_routes(w).collect();
    let sea = open.iter().filter(|r| r.sea).count();
    let closed = w.routes.iter().flatten().filter(|r| r.closed.is_some()).count();
    let convoys = w.caravans.iter().flatten().count();
    let trips: u32 = w.routes.iter().flatten().map(|r| r.trips).sum();
    let goods: u32 = w.routes.iter().flatten().map(|r| r.goods).sum();
    let gold: i32 = cities.iter().map(|c| c.gold).sum();
    let traded: u32 = cities.iter().map(|c| c.traded_last).sum();
    let foreign = open.iter().filter(|r| w.city(r.a).map(|c| c.kingdom) != w.city(r.b).map(|c| c.kingdom)).count();
    let raids = w.chronicle.iter().filter(|e| e.text.contains("saquea") || e.text.contains("destroza") || e.text.contains("hunde un barco mercante")).count();
    println!(
        "trade: {markets}/{} markets, {} open routes ({sea} by sea, {foreign} between realms), {closed} closed, {convoys} convoys, \
         {trips} trips, {goods} goods, {traded} traded last year, {gold} gold, {raids} raids in the chronicle",
        cities.len(),
        open.len()
    );
}

/// Plots, great beasts, forges, blights and awakenings: one line each.
fn tales(w: &World) {
    let shares = orbis_sim::climate::shares(w);
    let biomes: Vec<String> = orbis_sim::terrain::Biome::ALL.iter().map(|b| format!("{} {:.1}%", b.name(), shares[*b as usize] * 100.0)).collect();
    println!("climate: {} tiles turned | {}", w.climate.turned, biomes.join(", "));
    println!("frost: {} frozen now, {} at most", w.frost.frozen, w.frost.most);
    let p = &w.plots;
    println!("plots: {} hatched, {} done, {} uncovered, {} active", p.hatched, p.done, p.uncovered, p.list.iter().filter(|p| p.active()).count());
    let b = &w.bestiary;
    let lords_alive = b.lords.iter().filter(|l| l.died.is_none()).count();
    println!("beasts: {} lords ({lords_alive} alive), {} worms, {} hives, {} thunderers, {} chasms", b.lords.len(), b.worms, b.hives, b.thunderers, b.chasms);
    let a = &w.armoury;
    println!(
        "forges: {} made {:?}, {} broken, {} masterpieces, {} legends",
        a.made, a.by_material, a.broken, a.masterpieces, a.legends
    );
    let bl = &w.blights;
    println!("blights: moon {} cursed, {} turnings; ember {}, cured {}", bl.cursed, bl.turned, bl.burnt, bl.cured);
    let woke: u32 = w.lineages.iter().filter(|l| orbis_sim::species::AWAKENED.contains(&l.species)).map(|l| l.alive).sum();
    println!("awakened: {} lineages, {woke} alive; natures gained {} lost {}", w.natures.awakened, w.natures.gained, w.natures.lost);
    let tired = w.units.iter().filter(|u| orbis_sim::body::has(w, u.id, orbis_sim::body::State::Asleep)).count();
    println!("asleep now: {tired} of {}", w.units.iter().count());
}

/// How the peoples with a life of their own fare: the herders and those who
/// live off the shallows.
fn peoples(w: &World) {
    use orbis_sim::civ::BuildingKind;
    use orbis_sim::species;
    use orbis_sim::terrain::Surface;
    for sp in species::SAPIENTS {
        let towns: Vec<_> = w.living_cities().filter(|c| c.species == sp).collect();
        if towns.is_empty() {
            continue;
        }
        let herds: i32 = towns.iter().map(|c| orbis_sim::crafts::herd(w, c.id)).sum();
        let beds = (0..w.grid.len())
            .filter(|&i| w.grid.is_water_i(i) && w.grid.surface[i] == Surface::Farmland && towns.iter().any(|c| c.id + 1 == w.grid.owner[i]))
            .count();
        let houses: Vec<_> = w.buildings.iter().flatten().filter(|b| b.species == sp && b.kind == BuildingKind::House).collect();
        let stilts = houses.iter().filter(|b| w.grid.is_water_i(w.grid.idx(b.x, b.y))).count();
        println!(
            "people {:<10} towns {:>2} pop {:>3} food {:>4} | herd {herds} | fields {} seaweed {beds} | houses {} stilts {stilts}",
            species::def(sp).plural,
            towns.len(),
            towns.iter().map(|c| c.pop).sum::<u32>(),
            towns.iter().map(|c| c.food).sum::<i32>(),
            towns.iter().map(|c| c.farms).sum::<u32>(),
            houses.len(),
        );
    }
}

/// Who has the gift of magic, and what each realm makes of it.
fn arcane(w: &World) {
    let m = &w.magic;
    let schools = w.buildings.iter().flatten().filter(|b| b.kind == BuildingKind::School && b.done()).count();
    println!(
        "magia: {} con el don de {} ({} en total), {} hechizos, {} desbordes, {} huidas, {} refugios, {schools} escuelas",
        m.mages.len(),
        w.sapient_population(),
        m.gifted,
        m.cast,
        m.slips,
        m.banished,
        m.sheltered
    );
    for k in w.living_kingdoms() {
        let s = m.standing(k.id);
        println!("  {}: {} ({:+.2}, hechos {:+.2}), {} con el don", k.name, s.stance.name(), magic::esteem(w, k.id), s.deeds, magic::of_kingdom(w, k.id).count());
    }
    for g in &m.mages {
        let Some(u) = w.units.get(g.who) else { continue };
        println!("  {} · {} · {} · {} años · fuerza {} · {} hechizos · {} desbordes", u.name, g.art.info().name, g.rank_name(), u.age_years(), g.power, g.casts, g.slips);
    }
}

/// Armies in the field, and the battles fought.
fn wars(w: &World) {
    let m = &w.warfare;
    let men: u32 = m.battles.iter().map(|b| (b.force[0] + b.force[1]) as u32).sum();
    let dead: u32 = m.battles.iter().map(|b| (b.fallen[0] + b.fallen[1]) as u32).sum();
    let (n, even) = (m.battles.len().max(1) as f32, m.battles.iter().filter(|b| b.winner.is_none()).count());
    println!(
        "guerra: {} batallas ({:.1} en liza y {:.1} caídos de media, {even} sin vencedor), {} brechas, {} estandartes perdidos, {} ejércitos",
        m.fought,
        men as f32 / n,
        dead as f32 / n,
        m.breaches,
        m.trophies.len(),
        m.armies.len()
    );
    for a in &m.armies {
        let realm = w.kingdom(a.realm).map_or("?", |k| k.name.as_str());
        let goal = a.goal.and_then(|c| w.city(c)).map_or("-", |c| c.name.as_str());
        println!("  {realm}: {:?} {} días, {} en armas ({} cerca, salieron {}), hacia {goal}, {:?}", a.stage, w.day() - a.since, a.men, a.close, a.set_out, a.engine.map(|e| (e.kind, e.work)));
    }
    for b in &m.battles {
        println!(
            "  {} · {} · {} contra {} · {:?} en liza, {:?} caídos · gana {:?} · {:?} · {} ticks",
            b.year(),
            b.title(),
            b.names[0],
            b.names[1],
            b.force,
            b.fallen,
            b.winner.map(|k| &b.names[k as usize]),
            b.generals,
            b.last - b.since
        );
    }
}

/// Ruins still standing, and the expeditions sent to them.
fn relics(w: &World) {
    use orbis_sim::relics::{self, KINDS};
    let r = &w.relics;
    let by_kind: Vec<String> = KINDS.iter().map(|&k| format!("{} {}", r.list.iter().filter(|o| o.kind == k).count(), k.name().to_lowercase())).collect();
    println!("reliquias: {} hechas ({}) | {} en circulación, {} perdidas, {} tomadas al conquistar", r.made, by_kind.join(", "), r.about().count(), r.lost, r.seized);
    for o in &r.list {
        println!("  {} · año {} · {} manos · {}", o.title(), o.year(), o.hands, relics::whereabouts(w, o));
        for d in &o.story {
            println!("      año {}: {}", d.year(), d.text);
        }
    }
}

fn ruins(w: &World) {
    let r = &w.ruins;
    let standing: Vec<_> = r.iter().collect();
    let gold: i32 = standing.iter().map(|o| o.gold).sum();
    let books: usize = standing.iter().map(|o| o.books.len()).sum();
    println!(
        "ruinas: {} en pie ({gold} de oro y {books} libros enterrados) | expediciones: {} enviadas, {} de vuelta, {} perdidas, {} en curso | traído: {} de oro, {} libros ({} perdidos)",
        standing.len(),
        r.sent,
        r.back,
        r.lost,
        r.parties.len(),
        r.gold,
        r.books,
        r.rescued
    );
    for o in &standing {
        println!(
            "  {} · cayó el año {} · {} de oro, {} libros, {} escombros, pavor {}, {} visitas",
            o.title(),
            o.fell_year(),
            o.gold,
            o.books.len(),
            o.stones.len(),
            o.dread,
            o.searched
        );
    }
}
