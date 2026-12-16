//! Eras: decades-long moods of the world that bend plant growth, fire,
//! births, hunger, war and how often disasters strike.

use serde::{Deserialize, Serialize};

use crate::events::LogKind;
use crate::laws::Law;
use crate::rng::Rng;
use crate::world::{DAYS_PER_YEAR, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Era {
    Calm,
    Bounty,
    Drought,
    Storms,
    Frost,
    Fire,
    Strife,
}

pub const ERAS: [Era; 7] = [Era::Calm, Era::Bounty, Era::Drought, Era::Storms, Era::Frost, Era::Fire, Era::Strife];

pub struct EraDef {
    pub name: &'static str,
    pub desc: &'static str,
    /// Multipliers applied to the world's base rates.
    pub growth: f32,
    pub fire: f32,
    pub births: f32,
    pub war: f32,
    pub rebellion: f32,
    pub hunger: f32,
    /// How likely a spontaneous disaster is.
    pub disasters: f32,
    /// Relative odds of storm, meteors, quake, wildfire, eruption, locusts,
    /// golem, sea serpent, risen dead, ember birds and ogre.
    pub weights: [f32; 12],
    /// Translucent colour the client may lay over the map (RGBA).
    pub tint: [u8; 4],
    /// Colour of the era's name in the interface.
    pub color: u32,
    /// Odds of being the next era.
    pub weight: f32,
    /// Whether it is hard times (calmer eras become likelier afterwards).
    pub harsh: bool,
}

static DEFS: [EraDef; 7] = [
    EraDef {
        name: "Era de Calma",
        desc: "años tranquilos, con pocos desastres y menos guerras",
        growth: 1.0,
        fire: 0.9,
        births: 1.0,
        war: 0.6,
        rebellion: 0.6,
        hunger: 1.0,
        disasters: 0.25,
        weights: [1.0, 0.5, 1.0, 1.0, 0.5, 0.5, 0.2, 0.3, 0.2, 0.1, 0.4, 0.5],
        tint: [0, 0, 0, 0],
        color: 0x9ad0f0,
        weight: 3.0,
        harsh: false,
    },
    EraDef {
        name: "Era de Bonanza",
        desc: "la tierra rebosa: plantas y cosechas crecen deprisa y nacen más niños",
        growth: 1.7,
        fire: 0.8,
        births: 1.4,
        war: 0.8,
        rebellion: 0.8,
        hunger: 0.9,
        disasters: 0.6,
        weights: [1.5, 0.5, 1.0, 0.5, 0.5, 1.2, 0.3, 0.3, 0.1, 0.1, 0.5, 0.3],
        tint: [255, 235, 150, 14],
        color: 0xf2d36a,
        weight: 2.0,
        harsh: false,
    },
    EraDef {
        name: "Era de Sequía",
        desc: "el sol abrasa: la vegetación languidece y los incendios se extienden",
        growth: 0.45,
        fire: 1.9,
        births: 0.85,
        war: 1.2,
        rebellion: 1.1,
        hunger: 1.15,
        disasters: 1.2,
        weights: [0.5, 0.5, 1.0, 4.0, 1.0, 3.0, 0.5, 0.2, 0.4, 2.0, 0.5, 0.8],
        tint: [255, 190, 110, 24],
        color: 0xf0a04a,
        weight: 2.0,
        harsh: true,
    },
    EraDef {
        name: "Era de Tormentas",
        desc: "cielos cargados: caen rayos sin cesar, aunque las lluvias hacen crecer las plantas",
        growth: 1.25,
        fire: 0.7,
        births: 1.0,
        war: 1.0,
        rebellion: 1.0,
        hunger: 1.0,
        disasters: 1.6,
        weights: [5.0, 0.5, 0.5, 0.5, 0.5, 0.2, 0.5, 2.0, 0.6, 0.1, 0.4, 3.0],
        tint: [40, 55, 95, 44],
        color: 0x8aa0d0,
        weight: 2.0,
        harsh: true,
    },
    EraDef {
        name: "Era de Escarcha",
        desc: "un frío cortante: casi nada crece y el hambre aprieta",
        growth: 0.3,
        fire: 0.5,
        births: 0.75,
        war: 0.8,
        rebellion: 1.2,
        hunger: 1.35,
        disasters: 0.8,
        weights: [1.0, 0.5, 1.5, 0.2, 0.5, 0.1, 0.8, 0.5, 0.8, 0.0, 0.6, 0.3],
        tint: [190, 215, 255, 36],
        color: 0xc8e4ff,
        weight: 1.5,
        harsh: true,
    },
    EraDef {
        name: "Era Ígnea",
        desc: "la tierra despierta: volcanes en erupción y fuego que cae del cielo",
        growth: 0.8,
        fire: 1.4,
        births: 0.9,
        war: 1.1,
        rebellion: 1.0,
        hunger: 1.05,
        disasters: 2.0,
        weights: [0.5, 3.0, 2.0, 1.0, 4.0, 1.0, 1.5, 0.5, 1.0, 3.0, 0.4, 0.3],
        tint: [255, 90, 40, 26],
        color: 0xff7040,
        weight: 1.0,
        harsh: true,
    },
    EraDef {
        name: "Era de Discordia",
        desc: "odio y ambición: las guerras y las rebeliones se multiplican",
        growth: 1.0,
        fire: 1.0,
        births: 1.0,
        war: 2.6,
        rebellion: 2.5,
        hunger: 1.0,
        disasters: 0.8,
        weights: [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 2.5, 0.3, 0.8, 0.8],
        tint: [120, 40, 90, 24],
        color: 0xd070b0,
        weight: 1.5,
        harsh: true,
    },
];

#[inline]
pub fn def(e: Era) -> &'static EraDef {
    &DEFS[e as usize]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EraState {
    pub era: Era,
    pub since: u64,
    pub until: u64,
}

fn duration(rng: &mut Rng) -> u64 {
    rng.range(25, 46) as u64 * DAYS_PER_YEAR
}

impl EraState {
    pub fn new(rng: &mut Rng, tick: u64) -> Self {
        EraState { era: Era::Calm, since: tick, until: tick + duration(rng) }
    }

    /// Whole years left in the current era.
    pub fn years_left(&self, tick: u64) -> u64 {
        self.until.saturating_sub(tick) / DAYS_PER_YEAR
    }
}

/// Moves on to the next era once the current one has run its course.
pub fn update(w: &mut World) {
    if w.day() < w.era.until || !w.laws.get(Law::Eras) {
        return;
    }
    let current = w.era.era;
    let after_hard_times = def(current).harsh;
    let total: f32 = ERAS.iter().filter(|&&e| e != current).map(|&e| odds(e, after_hard_times)).sum();
    let mut r = w.rng.f32() * total;
    let mut next = Era::Calm;
    for e in ERAS.into_iter().filter(|&e| e != current) {
        r -= odds(e, after_hard_times);
        next = e;
        if r <= 0.0 {
            break;
        }
    }
    start(w, next);
}

fn odds(e: Era, after_hard_times: bool) -> f32 {
    let d = def(e);
    if after_hard_times && !d.harsh { d.weight * 1.5 } else { d.weight }
}

/// Begins an era right now (also used by the player).
pub fn start(w: &mut World, era: Era) {
    let d = duration(&mut w.rng);
    w.era = EraState { era, since: w.day(), until: w.day() + d };
    let def = def(era);
    w.log(LogKind::Era, format!("Comienza la {}: {}", def.name, def.desc), 0, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::GenParams;

    #[test]
    fn eras_rotate_when_due() {
        let mut w = World::new(&GenParams { width: 64, height: 48, seed: 3, civilizations: false, ..Default::default() });
        assert_eq!(w.era.era, Era::Calm);
        w.era.until = w.day() + 1;
        w.step_days(2);
        assert_ne!(w.era.era, Era::Calm);
        assert!(w.chronicle.iter().any(|e| e.kind == LogKind::Era));
        // a frozen cycle keeps the era
        let now = w.era.era;
        w.laws.set(Law::Eras, false);
        w.era.until = w.day();
        w.step_days(1);
        assert_eq!(w.era.era, now);
    }
}
