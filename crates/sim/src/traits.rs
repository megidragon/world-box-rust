//! Traits: what sets each creature apart from the rest of its kind.
//!
//! There are three families:
//! - *hereditary* traits live in the genes (see `genetics`) and pass from
//!   parents to children following simple Mendelian rules;
//! - *character* traits are learnt at home more than inherited, and only
//!   the thinking peoples have them;
//! - *acquired* traits are earned (or suffered) during a lifetime.
//!
//! Most hereditary traits come with a trade-off, so which ones spread
//! depends on what the world rewards: famine favours the frugal, war the
//! robust, fire the fireproof.

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trait {
    // hereditary: one gene each, bits 0..GENETIC
    Robust,
    Frail,
    Swift,
    Sluggish,
    LongLived,
    ShortLived,
    Fecund,
    Barren,
    Frugal,
    Voracious,
    Giant,
    Small,
    Fireproof,
    KeenEyed,
    Albino,
    Melanic,
    // character
    Brave,
    Coward,
    Warlike,
    Peaceful,
    Diligent,
    Lazy,
    Ambitious,
    Charismatic,
    // acquired
    Veteran,
    Survivor,
    Blessed,
    Cursed,
    Prophet,
    // character too, added later
    Cheerful,
    Gloomy,
    Vengeful,
    Forgiving,
    // acquired too: the gift of magic (see `magic`)
    Mage,
}

pub const TRAIT_COUNT: usize = 34;
/// Traits `0..GENETIC` are carried by genes.
pub const GENETIC: usize = 16;
/// Bit mask of every hereditary trait.
pub const GENE_MASK: u32 = (1 << GENETIC) - 1;
pub const CHARACTER: [Trait; 12] = [
    Trait::Brave,
    Trait::Coward,
    Trait::Warlike,
    Trait::Peaceful,
    Trait::Diligent,
    Trait::Lazy,
    Trait::Ambitious,
    Trait::Charismatic,
    Trait::Cheerful,
    Trait::Gloomy,
    Trait::Vengeful,
    Trait::Forgiving,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Hereditary,
    Character,
    Acquired,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Hereditary => "Hereditario",
            Group::Character => "Carácter",
            Group::Acquired => "Adquirido",
        }
    }
}

/// How a trait looks from the creature's point of view, for the interface.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Good,
    Bad,
    Mixed,
    Neutral,
}

/// Multipliers applied to a creature's base stats.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mods {
    pub hp: f32,
    pub damage: f32,
    pub speed: f32,
    /// Appetite: above 1 the creature needs to eat more often.
    pub hunger: f32,
    pub life: f32,
    pub fertility: f32,
    pub work: f32,
    pub sight: f32,
    /// Age of adulthood.
    pub maturity: f32,
}

impl Mods {
    pub const ONE: Mods = Mods { hp: 1.0, damage: 1.0, speed: 1.0, hunger: 1.0, life: 1.0, fertility: 1.0, work: 1.0, sight: 1.0, maturity: 1.0 };

    fn combine(&mut self, o: &Mods) {
        self.hp *= o.hp;
        self.damage *= o.damage;
        self.speed *= o.speed;
        self.hunger *= o.hunger;
        self.life *= o.life;
        self.fertility *= o.fertility;
        self.work *= o.work;
        self.sight *= o.sight;
        self.maturity *= o.maturity;
    }
}

impl Default for Mods {
    fn default() -> Self {
        Mods::ONE
    }
}

pub struct TraitInfo {
    pub t: Trait,
    pub name: &'static str,
    /// Plural adjective for lineage names, masculine and feminine.
    pub adj_m: &'static str,
    pub adj_f: &'static str,
    pub desc: &'static str,
    pub group: Group,
    pub tone: Tone,
    /// Hereditary traits: shows with a single copy of the gene.
    pub dominant: bool,
    /// Hereditary traits: share of gene copies among the first creatures.
    /// Character traits: chance of appearing without any parental example.
    pub freq: f32,
    pub opposite: Option<Trait>,
    pub mods: Mods,
}

const fn m(hp: f32, damage: f32, speed: f32, hunger: f32, life: f32, fertility: f32) -> Mods {
    Mods { hp, damage, speed, hunger, life, fertility, work: 1.0, sight: 1.0, maturity: 1.0 }
}

const NONE: Mods = Mods::ONE;

#[allow(clippy::too_many_arguments)]
const fn gene(
    t: Trait,
    name: &'static str,
    adj_m: &'static str,
    adj_f: &'static str,
    desc: &'static str,
    tone: Tone,
    dominant: bool,
    freq: f32,
    opposite: Option<Trait>,
    mods: Mods,
) -> TraitInfo {
    TraitInfo { t, name, adj_m, adj_f, desc, group: Group::Hereditary, tone, dominant, freq, opposite, mods }
}

const fn trait_(t: Trait, group: Group, name: &'static str, desc: &'static str, tone: Tone, freq: f32, opposite: Option<Trait>, mods: Mods) -> TraitInfo {
    TraitInfo { t, name, adj_m: "", adj_f: "", desc, group, tone, dominant: false, freq, opposite, mods }
}

use Tone::*;
use Trait::*;

/// In the same order as [`Trait`].
pub const TRAITS: [TraitInfo; TRAIT_COUNT] = [
    gene(Robust, "Robusto", "robustos", "robustas", "Más salud (+35 %), a cambio de más apetito.", Mixed, true, 0.07, Some(Frail), m(1.35, 1.0, 1.0, 1.1, 1.0, 1.0)),
    gene(Frail, "Frágil", "frágiles", "frágiles", "Menos salud (-30 %), aunque come algo menos.", Bad, false, 0.2, Some(Robust), m(0.7, 1.0, 1.0, 0.9, 1.0, 1.0)),
    gene(Swift, "Veloz", "veloces", "veloces", "Se mueve un 20 % más rápido, pero aguanta menos golpes.", Mixed, true, 0.07, Some(Sluggish), m(0.9, 1.0, 1.2, 1.0, 1.0, 1.0)),
    gene(Sluggish, "Lento", "lentos", "lentas", "Se mueve un 20 % más despacio, aunque resiste algo más.", Mixed, false, 0.2, Some(Swift), m(1.1, 1.0, 0.8, 1.0, 1.0, 1.0)),
    gene(LongLived, "Longevo", "longevos", "longevas", "Vive un 35 % más, pero tiene menos descendencia.", Mixed, false, 0.2, Some(ShortLived), m(1.0, 1.0, 1.0, 1.0, 1.35, 0.75)),
    gene(
        ShortLived,
        "Efímero",
        "efímeros",
        "efímeras",
        "Vive un 30 % menos, pero madura antes y tiene más descendencia.",
        Mixed,
        true,
        0.06,
        Some(LongLived),
        Mods { hp: 1.0, damage: 1.0, speed: 1.0, hunger: 1.0, life: 0.7, fertility: 1.3, work: 1.0, sight: 1.0, maturity: 0.75 },
    ),
    gene(Fecund, "Fecundo", "fecundos", "fecundas", "Tiene un 40 % más de descendencia, pero vive algo menos.", Mixed, false, 0.2, Some(Barren), m(1.0, 1.0, 1.0, 1.0, 0.9, 1.4)),
    gene(Barren, "Infecundo", "infecundos", "infecundas", "Tiene la mitad de descendencia.", Bad, false, 0.15, Some(Fecund), m(1.0, 1.0, 1.0, 1.0, 1.0, 0.5)),
    gene(Frugal, "Frugal", "frugales", "frugales", "Necesita un 30 % menos de comida, pero golpea más flojo.", Mixed, true, 0.07, Some(Voracious), m(1.0, 0.85, 1.0, 0.7, 1.0, 1.0)),
    gene(Voracious, "Voraz", "voraces", "voraces", "Golpea más fuerte, pero necesita un 30 % más de comida.", Mixed, false, 0.2, Some(Frugal), m(1.0, 1.2, 1.0, 1.3, 1.0, 1.0)),
    gene(Giant, "Gigante", "gigantes", "gigantes", "Enorme: mucha más salud y fuerza, pero lento y glotón.", Mixed, false, 0.1, Some(Small), m(1.5, 1.35, 0.9, 1.4, 1.0, 1.0)),
    gene(Small, "Menudo", "menudos", "menudas", "Pequeño y ligero: come poco y es ágil, pero débil.", Mixed, false, 0.1, Some(Giant), m(0.75, 0.75, 1.1, 0.7, 1.0, 1.0)),
    gene(Fireproof, "Ignífugo", "ignífugos", "ignífugas", "Las llamas no le queman y la lava le hace la mitad de daño.", Good, false, 0.12, None, NONE),
    gene(
        KeenEyed,
        "Vista aguda",
        "de vista aguda",
        "de vista aguda",
        "Ve peligros, presas y enemigos desde mucho más lejos.",
        Good,
        true,
        0.05,
        None,
        Mods { hp: 1.0, damage: 1.0, speed: 1.0, hunger: 1.0, life: 1.0, fertility: 1.0, work: 1.0, sight: 1.4, maturity: 1.0 },
    ),
    gene(
        Albino,
        "Albino",
        "albinos",
        "albinas",
        "Piel o pelaje blanquecino. Ve algo peor que los demás.",
        Neutral,
        false,
        0.12,
        None,
        Mods { hp: 1.0, damage: 1.0, speed: 1.0, hunger: 1.0, life: 1.0, fertility: 1.0, work: 1.0, sight: 0.75, maturity: 1.0 },
    ),
    gene(Melanic, "Melánico", "melánicos", "melánicas", "Piel o pelaje muy oscuro.", Neutral, true, 0.015, None, NONE),
    trait_(Brave, Group::Character, "Valiente", "No huye de un combate y golpea algo más fuerte.", Good, 0.05, Some(Coward), m(1.0, 1.1, 1.0, 1.0, 1.0, 1.0)),
    trait_(Coward, Group::Character, "Cobarde", "Huye a la menor herida y golpea más flojo.", Bad, 0.05, Some(Brave), m(1.0, 0.9, 1.0, 1.0, 1.0, 1.0)),
    trait_(
        Warlike,
        Group::Character,
        "Belicoso",
        "Prefiere las armas. Como soberano, declara muchas más guerras.",
        Mixed,
        0.05,
        Some(Peaceful),
        m(1.0, 1.05, 1.0, 1.0, 1.0, 1.0),
    ),
    trait_(
        Peaceful,
        Group::Character,
        "Pacífico",
        "Rehúye las armas. Como soberano, evita las guerras y firma antes la paz.",
        Mixed,
        0.05,
        Some(Warlike),
        NONE,
    ),
    trait_(
        Diligent,
        Group::Character,
        "Laborioso",
        "Trabaja un 30 % más rápido.",
        Good,
        0.05,
        Some(Lazy),
        Mods { hp: 1.0, damage: 1.0, speed: 1.0, hunger: 1.0, life: 1.0, fertility: 1.0, work: 1.3, sight: 1.0, maturity: 1.0 },
    ),
    trait_(
        Lazy,
        Group::Character,
        "Perezoso",
        "Trabaja un 25 % más despacio.",
        Bad,
        0.05,
        Some(Diligent),
        Mods { hp: 1.0, damage: 1.0, speed: 1.0, hunger: 1.0, life: 1.0, fertility: 1.0, work: 0.75, sight: 1.0, maturity: 1.0 },
    ),
    trait_(Ambitious, Group::Character, "Ambicioso", "Como soberano, envía muchos más colonos a fundar ciudades.", Mixed, 0.03, None, NONE),
    trait_(Charismatic, Group::Character, "Carismático", "Como soberano, sus provincias rara vez se rebelan.", Good, 0.03, None, NONE),
    trait_(Veteran, Group::Acquired, "Veterano", "Curtido tras cinco victorias en combate: más fuerza y salud.", Good, 0.0, None, m(1.15, 1.2, 1.0, 1.0, 1.0, 1.0)),
    trait_(Survivor, Group::Acquired, "Superviviente", "Sobrevivió a una catástrofe y salió de ella más fuerte.", Good, 0.0, None, m(1.1, 1.0, 1.0, 1.0, 1.0, 1.0)),
    trait_(
        Blessed,
        Group::Acquired,
        "Bendecido",
        "Tocado por los dioses: más salud, fuerza, fertilidad y años de vida.",
        Good,
        0.0,
        Some(Cursed),
        m(1.3, 1.3, 1.0, 1.0, 1.25, 1.2),
    ),
    trait_(
        Cursed,
        Group::Acquired,
        "Maldito",
        "Castigado por los dioses: enfermizo, poco fértil y de vida corta.",
        Bad,
        0.0,
        Some(Blessed),
        m(0.75, 0.8, 1.0, 1.0, 0.7, 0.5),
    ),
    trait_(Prophet, Group::Acquired, "Profeta", "Fundó una fe y la predicó a su pueblo.", Good, 0.0, None, NONE),
    trait_(Cheerful, Group::Character, "Alegre", "Casi nada le quita el buen ánimo, y hace amigos con facilidad.", Good, 0.05, Some(Gloomy), NONE),
    trait_(Gloomy, Group::Character, "Melancólico", "Lo ve todo negro: vive con el ánimo bajo.", Bad, 0.05, Some(Cheerful), NONE),
    trait_(Vengeful, Group::Character, "Vengativo", "No olvida una ofensa: si matan a alguien de los suyos, irá a por quien lo hizo.", Mixed, 0.05, Some(Forgiving), NONE),
    trait_(Forgiving, Group::Character, "Indulgente", "Se lleva bien con casi todos y nunca jura venganza.", Good, 0.05, Some(Vengeful), NONE),
    trait_(Mage, Group::Acquired, "Mago", "Tiene el don de la magia: conoce un arte y lo usa según lo que pase a su alrededor.", Good, 0.0, None, NONE),
];

impl Trait {
    pub const ALL: [Trait; TRAIT_COUNT] = {
        let mut all = [Robust; TRAIT_COUNT];
        let mut i = 0;
        while i < TRAIT_COUNT {
            all[i] = TRAITS[i].t;
            i += 1;
        }
        all
    };

    #[inline]
    pub fn info(self) -> &'static TraitInfo {
        &TRAITS[self as usize]
    }

    #[inline]
    pub fn bit(self) -> u64 {
        1 << self as u32
    }

    #[inline]
    pub fn is_genetic(self) -> bool {
        (self as usize) < GENETIC
    }
}

/// Combined multipliers of a set of traits.
pub fn mods_of(traits: u64) -> Mods {
    let mut out = Mods::ONE;
    for t in iter(traits) {
        out.combine(&t.info().mods);
    }
    out
}

/// The traits in a set, in catalogue order.
pub fn iter(traits: u64) -> impl Iterator<Item = Trait> {
    Trait::ALL.into_iter().filter(move |t| traits & t.bit() != 0)
}

/// Drops one of each pair of opposite traits present together, keeping the
/// one `keep_first` decides on.
pub fn resolve_opposites(mut traits: u64, mut keep_first: impl FnMut() -> bool) -> u64 {
    for t in Trait::ALL {
        if let Some(o) = t.info().opposite {
            if (t as u8) < (o as u8) && traits & t.bit() != 0 && traits & o.bit() != 0 {
                traits &= !if keep_first() { o.bit() } else { t.bit() };
            }
        }
    }
    traits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_enum_order() {
        for (i, info) in TRAITS.iter().enumerate() {
            assert_eq!(info.t as usize, i, "{}", info.name);
            assert_eq!(info.group == Group::Hereditary, i < GENETIC, "{}", info.name);
            if info.group == Group::Hereditary {
                assert!(!info.adj_m.is_empty() && !info.adj_f.is_empty(), "{}", info.name);
            }
        }
        for c in CHARACTER {
            assert_eq!(c.info().group, Group::Character);
        }
    }

    #[test]
    fn opposites_are_mutual() {
        for info in &TRAITS {
            if let Some(o) = info.opposite {
                assert_eq!(o.info().opposite, Some(info.t), "{}", info.name);
                assert_eq!(o.info().group, info.group, "{}", info.name);
            }
        }
    }

    #[test]
    fn mods_multiply() {
        let both = mods_of(Robust.bit() | Giant.bit());
        assert!((both.hp - 1.35 * 1.5).abs() < 1e-4);
        assert_eq!(mods_of(0), Mods::ONE);
        let kept = resolve_opposites(Robust.bit() | Frail.bit() | Swift.bit(), || true);
        assert_eq!(kept, Robust.bit() | Swift.bit());
    }
}
