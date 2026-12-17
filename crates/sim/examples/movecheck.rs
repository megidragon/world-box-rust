//! Diagnostic: where ground creatures stand and how fast they move on each terrain.
use orbis_sim::species;
use orbis_sim::terrain::Terrain;
use orbis_sim::{GenParams, World};

fn main() {
    let seed: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let mut w = World::new(&GenParams { width: 256, height: 192, seed, ..Default::default() });
    for _ in 0..20 * orbis_sim::TICKS_PER_YEAR {
        w.step();
        w.events.clear();
    }
    // per terrain: (samples, total distance moved by moving units)
    let mut on = [(0u64, 0f64); 7];
    let mut mountain: std::collections::BTreeMap<&str, (u64, f64)> = Default::default();
    let mut wet: Vec<String> = Vec::new();
    for _ in 0..720 {
        w.step();
        w.events.clear();
        for u in w.units.iter() {
            if species::swims(u.species) || species::flies(u.species) || u.aboard() {
                continue;
            }
            let (x, y) = u.tile();
            if !w.grid.in_bounds(x, y) {
                continue;
            }
            let t = w.grid.terrain(x, y);
            if u.moving {
                let d = (((u.x - u.px).powi(2) + (u.y - u.py).powi(2)) as f64).sqrt() / species::def(u.species).speed as f64;
                on[t as usize].0 += 1;
                on[t as usize].1 += d;
                if t == Terrain::Mountain {
                    let e = mountain.entry(species::def(u.species).plural).or_default();
                    e.0 += 1;
                    e.1 += d;
                }
            }
            let bridge = w.grid.surface[w.grid.idx(x, y)].is_bridge();
            if (t.is_water() && !bridge || t == Terrain::Peak) && wet.len() < 12 {
                wet.push(format!("{} on {:?} task {:?} at ({x},{y})", species::def(u.species).name, t, u.task));
            }
        }
    }
    for t in Terrain::ALL {
        let (n, d) = on[t as usize];
        if n > 0 {
            println!("{:<9?} moving samples {:>7}  speed vs base {:.2}", t, n, d / n as f64);
        }
    }
    for (name, (n, d)) in &mountain {
        println!("  on mountains: {:<18} samples {:>6}  speed {:.2}", name, n, d / *n as f64);
    }
    println!("ground creatures on water or peaks (first 12): {}", wet.len());
    for s in wet {
        println!("  {s}");
    }
}
