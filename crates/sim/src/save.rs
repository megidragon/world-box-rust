//! Saving and loading whole worlds.
//!
//! Layout: `ORBS` magic, format version (u32 LE), metadata length (u32 LE),
//! metadata, world. The small metadata block lets a client list save slots
//! without decoding entire worlds.

use serde::{Deserialize, Serialize};

use crate::era;
use crate::world::World;
use crate::worldgen::GenParams;

const MAGIC: &[u8; 4] = b"ORBS";
/// Bump whenever the serialized world layout changes.
pub const FORMAT: u32 = 13;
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
    if version != FORMAT {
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
    postcard::from_bytes(meta).map_err(err)
}

pub fn decode(bytes: &[u8]) -> Result<(SaveMeta, World), String> {
    let (meta, body) = split(bytes)?;
    let meta: SaveMeta = postcard::from_bytes(meta).map_err(err)?;
    let mut world: World = postcard::from_bytes(body).map_err(err)?;
    world.rebuild_runtime();
    Ok((meta, world))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laws::Law;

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
    fn rejects_foreign_files() {
        assert!(decode(b"hello world, not a save").is_err());
        let mut bytes = b"ORBS".to_vec();
        bytes.extend_from_slice(&99u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        assert!(meta_len(&bytes).unwrap_err().contains("otra versión"));
    }
}
