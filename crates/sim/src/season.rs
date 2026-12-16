//! The seasons. A year opens in spring and turns through summer, autumn and
//! winter, three months each. They follow from the tick alone, so nothing is
//! stored: spring quickens growth and births, summer dries the land for fire,
//! autumn brings richer harvests, and winter freezes the fields of the cold
//! lands, slows births and sharpens hunger.

use std::f32::consts::TAU;

use crate::era::Era;
use crate::laws::Law;
use crate::terrain::Biome;
use crate::world::{TICKS_PER_YEAR, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

pub const SEASONS: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];

impl Season {
    pub fn name(self) -> &'static str {
        match self {
            Season::Spring => "Primavera",
            Season::Summer => "Verano",
            Season::Autumn => "Otoño",
            Season::Winter => "Invierno",
        }
    }

    /// Colour of the season's name in the interface.
    pub fn color(self) -> u32 {
        match self {
            Season::Spring => 0x9ee07a,
            Season::Summer => 0xf2d060,
            Season::Autumn => 0xe8904a,
            Season::Winter => 0xcfe6ff,
        }
    }
}

/// Ticks in a season.
pub const LENGTH: u64 = TICKS_PER_YEAR / 4;

/// The season at a given tick.
pub fn at(tick: u64) -> Season {
    SEASONS[((tick % TICKS_PER_YEAR) / LENGTH) as usize]
}

/// The world's season, or None when the Seasons law is off (an endless,
/// mild summer with no seasonal effects).
pub fn of(w: &World) -> Option<Season> {
    w.laws.get(Law::Seasons).then(|| at(w.tick))
}

/// How deep into the cold half of the year we are, smoothly: 0 at the
/// height of summer, 1 early in winter. Spring is milder than autumn, so a
/// new year opens with the thaw.
pub fn chill_at(tick: u64) -> f32 {
    let t = (tick % TICKS_PER_YEAR) as f32 / TICKS_PER_YEAR as f32;
    0.5 + 0.5 * (TAU * (t - COLDEST)).cos()
}

/// Point of the year (0 to 1) when it is coldest: early winter.
const COLDEST: f32 = 0.82;

/// The world's chill, counting the law and a frosty era.
pub fn chill(w: &World) -> f32 {
    if !w.laws.get(Law::Seasons) {
        return if w.era.era == Era::Frost { 0.7 } else { 0.0 };
    }
    let c = chill_at(w.tick);
    if w.era.era == Era::Frost { (0.35 + c * 0.8).min(1.0) } else { c }
}

/// Plant growth (on top of the era's).
pub fn growth(s: Option<Season>, biome: Biome) -> f32 {
    match (s, biome) {
        (None, _) => 1.0,
        // the glowing woods live by their own light
        (_, Biome::Radiant) => 1.0,
        (Some(Season::Spring), Biome::Arid) => 1.2,
        (Some(Season::Spring), Biome::Blossom) => 1.7,
        (Some(Season::Spring), _) => 1.4,
        (Some(Season::Summer), Biome::Arid) => 0.7,
        (Some(Season::Summer), Biome::Savanna) => 0.8,
        (Some(Season::Summer), _) => 1.05,
        (Some(Season::Autumn), _) => 0.8,
        (Some(Season::Winter), Biome::Cold) => 0.1,
        (Some(Season::Winter), Biome::Temperate | Biome::Blossom) => 0.35,
        (Some(Season::Winter), Biome::Marsh) => 0.5,
        (Some(Season::Winter), Biome::Lush) => 0.85,
        (Some(Season::Winter), Biome::Arid | Biome::Savanna) => 0.95,
    }
}

/// Chance that a farmer's work on a field moves the crop along: frozen
/// ground in the cold lands' winter barely yields.
pub fn fieldwork(s: Option<Season>, biome: Biome) -> f32 {
    match (s, biome) {
        (Some(Season::Winter), Biome::Cold) => 0.2,
        (Some(Season::Winter), Biome::Temperate | Biome::Blossom | Biome::Marsh) => 0.5,
        _ => 1.0,
    }
}

/// Extra food per harvest: autumn is the harvest season, winter's crops
/// are meagre.
pub fn harvest_bonus(s: Option<Season>) -> i32 {
    match s {
        Some(Season::Autumn) => 3,
        Some(Season::Winter) => -1,
        _ => 0,
    }
}

/// Births among the peoples.
pub fn births(s: Option<Season>) -> f32 {
    match s {
        None => 1.0,
        Some(Season::Spring) => 1.25,
        Some(Season::Summer) => 1.05,
        Some(Season::Autumn) => 0.95,
        Some(Season::Winter) => 0.75,
    }
}

/// Animals breed in spring, hardly at all in winter.
pub fn breeding(s: Option<Season>) -> f32 {
    match s {
        None => 1.0,
        Some(Season::Spring) => 1.7,
        Some(Season::Summer) => 1.1,
        Some(Season::Autumn) => 0.7,
        Some(Season::Winter) => 0.45,
    }
}

/// How fast hunger grows.
pub fn hunger(s: Option<Season>) -> f32 {
    match s {
        Some(Season::Winter) => 1.12,
        _ => 1.0,
    }
}

/// How easily fire spreads.
pub fn fire(s: Option<Season>) -> f32 {
    match s {
        None => 1.0,
        Some(Season::Spring) => 0.75,
        Some(Season::Summer) => 1.4,
        Some(Season::Autumn) => 1.05,
        Some(Season::Winter) => 0.55,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    #[test]
    fn the_year_turns_through_four_seasons() {
        assert_eq!(at(0), Season::Spring);
        assert_eq!(at(LENGTH), Season::Summer);
        assert_eq!(at(2 * LENGTH + 5), Season::Autumn);
        assert_eq!(at(TICKS_PER_YEAR - 1), Season::Winter);
        assert_eq!(at(TICKS_PER_YEAR), Season::Spring);
    }

    #[test]
    fn chill_peaks_in_winter_and_vanishes_in_summer() {
        let mid = |s: u64| s * LENGTH + LENGTH / 2;
        assert!(chill_at(mid(3)) > 0.95);
        assert!(chill_at(mid(1)) < 0.05);
        assert!(chill_at(mid(2)) > chill_at(mid(0)), "autumn is colder than spring");
        assert!(chill_at(0) < 0.75, "the year opens with the thaw");
        // smooth: no jumps from one day to the next
        for t in 0..TICKS_PER_YEAR * 2 {
            assert!((chill_at(t + 1) - chill_at(t)).abs() < 0.01);
        }
    }

    #[test]
    fn the_law_stops_the_seasons() {
        let mut w = World::new(&GenParams { width: 64, height: 48, seed: 3, civilizations: false, ..Default::default() });
        w.tick = 3 * LENGTH + 10;
        assert_eq!(of(&w), Some(Season::Winter));
        assert!(chill(&w) > 0.8);
        w.laws.set(Law::Seasons, false);
        assert_eq!(of(&w), None);
        assert_eq!(chill(&w), 0.0);
        assert_eq!(growth(of(&w), Biome::Cold), 1.0);
    }

    #[test]
    fn a_year_is_365_days_of_twenty_steps() {
        use crate::world::{DAYS_PER_YEAR, TICKS_PER_DAY};
        assert_eq!(TICKS_PER_YEAR, DAYS_PER_YEAR * TICKS_PER_DAY);
        let mut w = World::new(&GenParams { width: 48, height: 32, seed: 5, civilizations: false, animals: false, ..Default::default() });
        w.step_days(DAYS_PER_YEAR - 1);
        assert_eq!((w.year(), w.day_of_year(), w.month()), (0, 364, 11));
        assert_eq!(of(&w), Some(Season::Winter));
        w.step_days(1);
        assert_eq!((w.year(), w.day_of_year(), w.month()), (1, 0, 0));
        assert_eq!(of(&w), Some(Season::Spring));
    }

    #[test]
    fn cold_winters_freeze_the_fields() {
        assert!(fieldwork(Some(Season::Winter), Biome::Cold) < fieldwork(Some(Season::Winter), Biome::Temperate));
        assert_eq!(fieldwork(Some(Season::Winter), Biome::Arid), 1.0);
        assert!(growth(Some(Season::Spring), Biome::Temperate) > growth(Some(Season::Winter), Biome::Temperate));
    }
}
