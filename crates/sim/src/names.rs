//! Procedural names for people, settlements and realms.

use crate::rng::Rng;
use crate::species::{BURROWER, HOWLER, HUMAN, NIVAL, SAURIAN, SHAGGY, STONEBORN, SYLVAN, SpeciesId, TIDEFOLK, VIXEN};

struct Syllables {
    start: &'static [&'static str],
    mid: &'static [&'static str],
    end: &'static [&'static str],
    town: &'static [&'static str],
    realm: &'static [&'static str],
}

const HUMAN_S: Syllables = Syllables {
    start: &["Al", "Bel", "Cor", "Dar", "Ed", "Fer", "Gal", "Hel", "Is", "Jor", "Lu", "Mar", "Nor", "Os", "Per", "Ram", "Sel", "Tor", "Ul", "Val"],
    mid: &["a", "e", "i", "o", "an", "er", "or", "el", "", ""],
    end: &["do", "ra", "mir", "ten", "ric", "na", "lo", "sa", "via", "ro", "tin", "mon"],
    town: &["burgo", "villa", "mar", "dal", "fuerte", "ona", "ía", "vado"],
    realm: &["Reino de {}", "Ducado de {}", "Principado de {}", "Marca de {}"],
};

const SYLVAN_S: Syllables = Syllables {
    start: &["Ae", "Lyr", "Syl", "Fae", "Thal", "Ny", "Ela", "Ari", "Vae", "Lin", "Ith", "Myr"],
    mid: &["a", "e", "i", "ia", "ae", "o", ""],
    end: &["wen", "las", "riel", "nor", "thil", "ndra", "lis", "ven", "rin", "sa"],
    town: &["alis", "enna", "ithel", "omar", "uvia", "ellin"],
    realm: &["Concordia de {}", "Arboleda de {}", "Enclave de {}", "Círculo de {}"],
};

const STONE_S: Syllables = Syllables {
    start: &["Gor", "Brak", "Dur", "Krag", "Thor", "Bom", "Grum", "Dok", "Hal", "Rok", "Bar", "Mog"],
    mid: &["", "u", "o", "a", "ur"],
    end: &["din", "rak", "mek", "grim", "bur", "dum", "tok", "gar", "nar", "dor"],
    town: &["peña", "forja", "hondo", "roca", "grad", "hold"],
    realm: &["Clan de {}", "Fortaleza de {}", "Hermandad de {}", "Cantera de {}"],
};

const SAURIAN_S: Syllables = Syllables {
    start: &["Ss", "Zs", "Kss", "Xa", "Sza", "Tzi", "His", "Ix", "Zor", "Sk", "Tsa", "Vex"],
    mid: &["a", "i", "e", "aa", "ii", "", ""],
    end: &["ssik", "zar", "tl", "xal", "rak", "ssa", "kith", "zz", "qa", "ss"],
    town: &["tlan", "zak", "ssa", "xol", "tepec", "qiz"],
    realm: &["Horda de {}", "Imperio de {}", "Nido de {}", "Dominio de {}"],
};

const NIVAL_S: Syllables = Syllables {
    start: &["Yor", "Hal", "Fro", "Vin", "Ulv", "Sig", "Nev", "Isk", "Bri", "Olv", "Tun", "Eir"],
    mid: &["", "", "a", "i", "o", "e"],
    end: &["nir", "dra", "vik", "lek", "mund", "sta", "ra", "gel", "run", "hil"],
    town: &["nieve", "helada", "fiordo", "blanca", "cumbre", "vik"],
    realm: &["Estirpe de {}", "Consejo de {}", "Corona de {}", "Alto Rebaño de {}"],
};

const TIDE_S: Syllables = Syllables {
    start: &["Ona", "Mai", "Nau", "Lou", "Pe", "Ka", "Ulu", "Tia", "Moa", "Ne", "Ru", "Wai"],
    mid: &["", "", "la", "ri", "no", "ke"],
    end: &["lu", "ma", "ri", "no", "wa", "ne", "lai", "ko", "mea", "to"],
    town: &["cala", "mar", "ría", "laguna", "bajío", "marea"],
    realm: &["Marea de {}", "Atolón de {}", "Liga de {}", "Señorío de {}"],
};

// The awakened peoples: their names still sound like what they were.

const HOWLER_S: Syllables = Syllables {
    start: &["Aru", "Ow", "Ral", "Gra", "Wol", "Hau", "Uur", "Vrel", "Ska", "Fen", "Rho", "Kaw"],
    mid: &["", "", "u", "a", "uu", "o"],
    end: &["wul", "rau", "ghan", "ruk", "hul", "vara", "ka", "ren", "llo", "gar"],
    town: &["aullido", "cubil", "manada", "hondo", "luna", "rastro"],
    realm: &["Manada de {}", "Coro de {}", "Jauría de {}", "Luna de {}"],
};

const SHAGGY_S: Syllables = Syllables {
    start: &["Bru", "Mum", "Hon", "Ur", "Bram", "Mol", "Grob", "Dun", "Ho", "Bal", "Mau", "Ols"],
    mid: &["", "o", "u", "um", "ol"],
    end: &["bo", "mo", "rud", "dum", "nok", "bur", "gu", "ho", "lum", "rob"],
    town: &["madriguera", "colmenar", "zarzal", "cueva", "hondón", "miel"],
    realm: &["Clan de {}", "Guarida de {}", "Comarca de {}", "Sueño Largo de {}"],
};

const BURROWER_S: Syllables = Syllables {
    start: &["Pip", "Tim", "Nib", "Fil", "Mim", "Tup", "Bib", "Lili", "Pem", "Rit", "Nuz", "Tib"],
    mid: &["", "i", "e", "pi", "li", ""],
    end: &["pin", "kin", "bel", "li", "mo", "net", "si", "pa", "rin", "wick"],
    town: &["agujero", "trébol", "huerta", "túnel", "loma", "brote"],
    realm: &["Conejar de {}", "Huertas de {}", "Galerías de {}", "Camada de {}"],
};

const VIXEN_S: Syllables = Syllables {
    start: &["Ren", "Vix", "Ros", "Zor", "Fal", "Ral", "Sir", "Mir", "Cal", "Tav", "Lis", "Rux"],
    mid: &["", "a", "e", "i", "ar"],
    end: &["ard", "ina", "ix", "elle", "ot", "aine", "ic", "ette", "an", "uy"],
    town: &["raposera", "zorrera", "mercado", "vado", "trato", "atajo"],
    realm: &["Gremio de {}", "Compañía de {}", "Mesa de {}", "Señorío de {}"],
};

fn table(species: SpeciesId) -> &'static Syllables {
    match species {
        HUMAN => &HUMAN_S,
        SYLVAN => &SYLVAN_S,
        STONEBORN => &STONE_S,
        SAURIAN => &SAURIAN_S,
        NIVAL => &NIVAL_S,
        TIDEFOLK => &TIDE_S,
        HOWLER => &HOWLER_S,
        SHAGGY => &SHAGGY_S,
        BURROWER => &BURROWER_S,
        VIXEN => &VIXEN_S,
        _ => &HUMAN_S,
    }
}

pub fn person_name(rng: &mut Rng, species: SpeciesId) -> String {
    let t = table(species);
    format!("{}{}{}", rng.pick(t.start), rng.pick(t.mid), rng.pick(t.end))
}

pub fn city_name(rng: &mut Rng, species: SpeciesId) -> String {
    let t = table(species);
    let mut s = String::from(*rng.pick(t.start));
    if rng.chance(0.5) {
        s.push_str(rng.pick(t.mid));
    }
    s.push_str(rng.pick(t.town));
    s
}

pub fn kingdom_name(rng: &mut Rng, species: SpeciesId, city: &str) -> String {
    let t = table(species);
    rng.pick(t.realm).replace("{}", city)
}

/// A family name for a house of the given people.
pub fn clan_name(rng: &mut Rng, species: SpeciesId) -> String {
    let t = table(species);
    format!("{}{}", rng.pick(t.start), rng.pick(t.end))
}

/// A name for a stretch of wild land: "Cerro Alto", "Valle Umbrío"...
pub fn place_name(rng: &mut Rng) -> String {
    const NOUNS: [&str; 10] = ["Valle", "Cerro", "Llano", "Monte", "Collado", "Paso", "Prado", "Soto", "Páramo", "Alcor"];
    const ADJECTIVES: [&str; 12] =
        ["Hondo", "Alto", "Verde", "Umbrío", "Frío", "Claro", "Seco", "Largo", "Viejo", "Lejano", "Ventoso", "Callado"];
    format!("{} {}", rng.pick(&NOUNS), rng.pick(&ADJECTIVES))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_not_empty() {
        let mut rng = Rng::new(3);
        for sp in crate::species::all_peoples() {
            for _ in 0..50 {
                assert!(!person_name(&mut rng, sp).is_empty());
                let c = city_name(&mut rng, sp);
                assert!(kingdom_name(&mut rng, sp, &c).contains(&c));
            }
        }
    }
}
