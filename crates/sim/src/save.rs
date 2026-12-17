//! Saving and loading whole worlds.
//!
//! Layout: `ORBS` magic, format version (u32 LE), metadata length (u32 LE),
//! metadata, world. The small metadata block lets a client list save slots
//! without decoding entire worlds.

use serde::{Deserialize, Serialize};

use crate::era;
use crate::world::World;
use crate::worldgen::{Dial, GenParams, MapShape};

const MAGIC: &[u8; 4] = b"ORBS";
/// Bump whenever the serialized world layout changes.
pub const FORMAT: u32 = 29;
/// Formats still understood, the oldest first, with what each lacked: the
/// encoded defaults of the fields added at the end of `World` right after it.
const MISSING: [(u32, &[u8]); 12] = [
    // 18 added `roadworks`, an empty list
    (17, &[0]),
    // 19 added `hearts`: no minds and no feasts
    (18, &[0, 0]),
    // 20 added `tongues` and `books`, two empty lists each
    (19, &[0, 0, 0, 0]),
    // 21 knows two peoples more, whose lineages are grafted on loading
    (20, &[]),
    // 22 keeps more map settings in the metadata (see `OldMeta`)
    (21, &[]),
    // 23 added `earth`, whose lodes are laid out on loading
    (22, &[0; 8]),
    // 24 added `magic`: no mages, no opinions and five counts at zero
    (23, &[0; 7]),
    // 25 added `warfare`: no armies, battles or trophies, and two counts
    (24, &[0; 7]),
    // 26 added `ruins`: none, no expeditions and six counts
    (25, &[0; 8]),
    // 27 added `relics`: none, and three counts
    (26, &[0; 4]),
    // 28 added `bodies`, `natures`, `armoury`, `blights`, `bestiary` and
    // `plots`, all empty; the peoples woken from beasts and the new beasts
    // get their lineages grafted on loading
    (27, &[0; 32]),
    // 29 added `climate`, `frost` and `shaping`, all empty: the warmth is
    // worked out from the biomes on loading
    (28, &[0; 10]),
];
pub const HEADER_LEN: usize = 12;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveMeta {
    pub params: GenParams,
    pub year: u64,
    pub population: u32,
    pub kingdoms: u32,
    pub cities: u32,
    pub era: String,
    /// Seconds since the Unix epoch.
    pub saved_at: u64,
    /// Camera hint for the client: centre tile and zoom level.
    pub view: (f32, f32, u8),
}

impl SaveMeta {
    pub fn describe(w: &World, params: &GenParams, view: (f32, f32, u8), saved_at: u64) -> SaveMeta {
        SaveMeta {
            params: params.clone(),
            year: w.year(),
            population: w.sapient_population(),
            kingdoms: w.living_kingdoms().count() as u32,
            cities: w.living_cities().count() as u32,
            era: era::def(w.era.era).name.to_string(),
            saved_at,
            view,
        }
    }
}

/// The metadata up to format 21, when maps had hardly any settings.
#[derive(Serialize, Deserialize)]
struct OldMeta {
    params: OldParams,
    year: u64,
    population: u32,
    kingdoms: u32,
    cities: u32,
    era: String,
    saved_at: u64,
    view: (f32, f32, u8),
}

#[derive(Serialize, Deserialize)]
struct OldParams {
    width: i32,
    height: i32,
    seed: u64,
    shape: MapShape,
    animals: bool,
    civilizations: bool,
}

impl From<OldMeta> for SaveMeta {
    fn from(m: OldMeta) -> SaveMeta {
        let o = m.params;
        let mut params = GenParams { width: o.width, height: o.height, seed: o.seed, shape: o.shape, ..Default::default() };
        if !o.animals {
            params = params.with(Dial::Beasts, 0);
        }
        if !o.civilizations {
            params.peoples = 0;
        }
        SaveMeta { params, year: m.year, population: m.population, kingdoms: m.kingdoms, cities: m.cities, era: m.era, saved_at: m.saved_at, view: m.view }
    }
}

/// Reads the metadata block of a save whose header is sound.
fn parse_meta(bytes: &[u8], meta: &[u8]) -> Result<SaveMeta, String> {
    let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    if version < 22 { postcard::from_bytes::<OldMeta>(meta).map(Into::into) } else { postcard::from_bytes(meta) }.map_err(err)
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn encode(world: &World, meta: &SaveMeta) -> Result<Vec<u8>, String> {
    let meta = postcard::to_stdvec(meta).map_err(err)?;
    let body = postcard::to_stdvec(world).map_err(err)?;
    let mut out = Vec::with_capacity(HEADER_LEN + meta.len() + body.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&(meta.len() as u32).to_le_bytes());
    out.extend_from_slice(&meta);
    out.extend_from_slice(&body);
    Ok(out)
}

/// Validates the fixed header and returns the length of the metadata block.
pub fn meta_len(header: &[u8]) -> Result<usize, String> {
    if header.len() < HEADER_LEN || &header[0..4] != MAGIC {
        return Err("no es una partida de Orbis".into());
    }
    let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
    if version != FORMAT && !MISSING.iter().any(|m| m.0 == version) {
        return Err(format!("partida de otra versión del juego (formato {version}, se esperaba {FORMAT})"));
    }
    Ok(u32::from_le_bytes(header[8..12].try_into().unwrap()) as usize)
}

fn split(bytes: &[u8]) -> Result<(&[u8], &[u8]), String> {
    let n = meta_len(bytes)?;
    if bytes.len() < HEADER_LEN + n {
        return Err("partida incompleta".into());
    }
    Ok((&bytes[HEADER_LEN..HEADER_LEN + n], &bytes[HEADER_LEN + n..]))
}

/// Reads only the metadata; `bytes` may stop right after it.
pub fn read_meta(bytes: &[u8]) -> Result<SaveMeta, String> {
    let (meta, _) = split(bytes)?;
    parse_meta(bytes, meta)
}

pub fn decode(bytes: &[u8]) -> Result<(SaveMeta, World), String> {
    let (meta, body) = split(bytes)?;
    let meta = parse_meta(bytes, meta)?;
    let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let mut world: World = if version == FORMAT {
        postcard::from_bytes(body).map_err(err)?
    } else {
        let mut whole = body.to_vec();
        MISSING.iter().filter(|m| m.0 >= version).for_each(|m| whole.extend_from_slice(m.1));
        postcard::from_bytes(&whole).map_err(err)?
    };
    world.rebuild_runtime();
    Ok((meta, world))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laws::Law;

    #[test]
    fn whoever_was_held_is_loaded_free() {
        use crate::body::{self, State};
        let params = GenParams { width: 96, height: 64, seed: 11, ..Default::default() };
        let mut w = World::new(&params);
        let id = w.units.iter().next().map(|u| u.id).unwrap();
        assert!(crate::possess::seize(&mut w, id));
        let meta = SaveMeta::describe(&w, &params, (0.0, 0.0, 1), 0);
        let (_, back) = decode(&encode(&w, &meta).unwrap()).unwrap();
        assert_eq!(back.possession.who, None);
        assert!(!body::has(&back, id, State::Possessed));
    }

    #[test]
    fn ice_walls_and_warmth_survive_a_save() {
        use crate::terrain::Surface;
        let params = GenParams::bare(96, 64, 11);
        let mut w = World::new(&params);
        let sea = (0..w.grid.len()).find(|&i| w.grid.is_water_i(i)).unwrap();
        let land = (0..w.grid.len()).find(|&i| w.grid.terrain_i(i) == crate::terrain::Terrain::Land && w.grid.building[i] == 0).unwrap();
        let ((sx, sy), (lx, ly)) = (w.grid.xy(sea), w.grid.xy(land));
        crate::frost::freeze(&mut w, sx, sy, 0);
        crate::shaping::wall(&mut w, lx, ly, 0, Surface::Wall);
        let meta = SaveMeta::describe(&w, &params, (0.0, 0.0, 1), 0);
        let (_, back) = decode(&encode(&w, &meta).unwrap()).unwrap();
        assert!(back.grid.iced(sea) && back.grid.walkable_i(sea), "the ice is still there");
        assert_eq!(back.grid.surface[land], Surface::Wall);
        assert!(!back.grid.walkable_i(land));
        assert_eq!(back.climate.warmth, w.climate.warmth);
    }

    #[test]
    fn worlds_survive_a_round_trip() {
        let params = GenParams { width: 96, height: 64, seed: 11, ..Default::default() };
        let mut w = World::new(&params);
        for _ in 0..600 {
            w.step();
        }
        w.laws.set(Law::Wars, false);
        let meta = SaveMeta::describe(&w, &params, (10.0, 20.0, 4), 123);
        let bytes = encode(&w, &meta).unwrap();

        let head = read_meta(&bytes[..HEADER_LEN + meta_len(&bytes).unwrap()]).unwrap();
        assert_eq!(head.year, w.year());
        assert_eq!(head.view, (10.0, 20.0, 4));

        let (_, mut back) = decode(&bytes).unwrap();
        assert_eq!(back.tick, w.tick);
        assert_eq!(back.units.len(), w.units.len());
        assert_eq!(back.grid.height, w.grid.height);
        assert_eq!(back.grid.owner, w.grid.owner);
        assert_eq!(back.living_cities().count(), w.living_cities().count());
        assert_eq!(back.living_kingdoms().count(), w.living_kingdoms().count());
        assert_eq!(back.chronicle.len(), w.chronicle.len());
        assert!(!back.laws.get(Law::Wars));
        assert!(back.grid.dirty.iter().all(|&d| d), "everything must be redrawn after loading");
        for _ in 0..300 {
            back.step();
        }
        assert!(back.tick > w.tick);
    }

    #[test]
    fn saves_from_older_versions_still_load() {
        let params = GenParams { width: 96, height: 64, seed: 11, ..Default::default() };
        let mut w = World::new(&params);
        w.step_days(5);
        w.roadworks.clear();
        w.hearts = Default::default();
        (w.tongues, w.books) = Default::default();
        w.earth = Default::default();
        w.magic = Default::default();
        w.warfare = Default::default();
        w.ruins = Default::default();
        w.relics = Default::default();
        w.bodies = Default::default();
        w.natures = Default::default();
        w.armoury = Default::default();
        w.blights = Default::default();
        w.bestiary = Default::default();
        w.plots = Default::default();
        let old = OldParams { width: 96, height: 64, seed: 11, shape: MapShape::Continents, animals: true, civilizations: false };
        let old = OldMeta { params: old, year: w.year(), population: 7, kingdoms: 0, cities: 0, era: "Era".into(), saved_at: 1, view: (3.0, 4.0, 2) };
        // up to 21 the metadata said less of the map
        let meta = postcard::to_stdvec(&old).unwrap();
        let mut bytes = [MAGIC.as_slice(), &21u32.to_le_bytes(), &(meta.len() as u32).to_le_bytes(), &meta, &postcard::to_stdvec(&w).unwrap()].concat();
        // 27 and before knew no bodies, natures, arms, blights, beasts or plots
        assert_eq!(bytes.split_off(bytes.len() - 32), [0; 32]);
        // 26 and before knew no relics
        assert_eq!(bytes.split_off(bytes.len() - 4), [0; 4]);
        // 25 and before knew no ruins
        assert_eq!(bytes.split_off(bytes.len() - 8), [0; 8]);
        // 24 and before knew no armies
        assert_eq!(bytes.split_off(bytes.len() - 7), [0; 7]);
        // 23 and before knew no magic
        assert_eq!(bytes.split_off(bytes.len() - 7), [0; 7]);
        // 22 and before knew no lodes: they are found on loading
        assert_eq!(bytes.split_off(bytes.len() - 8), [0; 8]);
        let (meta, back) = decode(&bytes).unwrap();
        assert!(back.earth.surveyed && !back.earth.lodes.is_empty());
        assert!(back.earth.lodes.iter().all(|l| back.grid.lode[l.at as usize] == l.mineral as u8 + 1));
        assert_eq!((back.units.len(), meta.population, meta.view), (w.units.len(), 7, (3.0, 4.0, 2)));
        assert_eq!(meta.params, GenParams { peoples: 0, ..params.clone() });
        // 20 had the same layout
        bytes[4..8].copy_from_slice(&20u32.to_le_bytes());
        assert_eq!(decode(&bytes).unwrap().1.units.len(), w.units.len());
        // format 19 was the same without languages and books, two empty lists
        // each, 18 without the minds, two more, and 17 without the roadworks
        assert_eq!(bytes.split_off(bytes.len() - 4), [0; 4]);
        bytes[4..8].copy_from_slice(&19u32.to_le_bytes());
        assert_eq!(decode(&bytes).unwrap().1.units.len(), w.units.len());
        assert_eq!((bytes.pop(), bytes.pop()), (Some(0), Some(0)));
        bytes[4..8].copy_from_slice(&18u32.to_le_bytes());
        assert_eq!(decode(&bytes).unwrap().1.units.len(), w.units.len());
        assert_eq!(bytes.pop(), Some(0));
        bytes[4..8].copy_from_slice(&17u32.to_le_bytes());
        let (meta, mut back) = decode(&bytes).unwrap();
        assert_eq!((meta.year, back.tick, back.units.len()), (w.year(), w.tick, w.units.len()));
        assert!(back.roadworks.is_empty() && back.laws.get(Law::Roads));
        back.step_days(70);
        // anything older is turned away
        bytes[4..8].copy_from_slice(&16u32.to_le_bytes());
        assert!(decode(&bytes).is_err());
    }

    #[test]
    fn rejects_foreign_files() {
        assert!(decode(b"hello world, not a save").is_err());
        let mut bytes = b"ORBS".to_vec();
        bytes.extend_from_slice(&99u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        assert!(meta_len(&bytes).unwrap_err().contains("otra versión"));
    }
}
