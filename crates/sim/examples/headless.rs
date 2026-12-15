//! Runs a world without graphics and prints a yearly summary.
//!
//! cargo run --release -p orbis-sim --example headless -- [years] [seed]

use std::time::Instant;

use orbis_sim::species::{self, Kind};
use orbis_sim::{GenParams, TICKS_PER_YEAR, World};

fn main() {
    let mut args = std::env::args().skip(1);
    let years: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(7);
    let t0 = Instant::now();
    let civilizations = std::env::var("NOCIV").is_err();
    let mut w = World::new(&GenParams { seed, civilizations, ..Default::default() });
    if std::env::var("NODISASTERS").is_ok() {
        w.laws.set(orbis_sim::laws::Law::Disasters, false);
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
            println!(
                "year {year:>4}: units {:>5} | {} | cities {sapient_cities} (max pop {biggest}, food {food}) | realms {kingdoms} | wars {} | fires {} | {:.3} ms/tick",
                w.units.len(),
                per_species.join(" "),
                w.wars.len(),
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
