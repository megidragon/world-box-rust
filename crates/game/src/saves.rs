//! Save slots on disk, in the user's data folder.

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use orbis_sim::World;
use orbis_sim::save::{self, HEADER_LEN, SaveMeta};

pub const SLOTS: usize = 6;

/// `$XDG_DATA_HOME/orbis/saves`, `~/.local/share/orbis/saves`, the macOS or
/// Windows equivalents, or `./saves` as a last resort.
pub fn dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| if cfg!(windows) { std::env::var_os("APPDATA").map(PathBuf::from) } else { None })
        .or_else(|| {
            std::env::var_os("HOME").map(|h| {
                let h = PathBuf::from(h);
                if cfg!(target_os = "macos") { h.join("Library").join("Application Support") } else { h.join(".local").join("share") }
            })
        });
    match base {
        Some(b) => b.join("orbis").join("saves"),
        None => PathBuf::from("saves"),
    }
}

pub fn path(slot: usize) -> PathBuf {
    dir().join(format!("ranura-{}.orbis", slot + 1))
}

/// Metadata of a slot, reading only the start of the file. None = empty slot.
pub fn read_meta(slot: usize) -> Option<Result<SaveMeta, String>> {
    let mut f = fs::File::open(path(slot)).ok()?;
    let mut buf = vec![0u8; HEADER_LEN];
    if let Err(e) = f.read_exact(&mut buf) {
        return Some(Err(e.to_string()));
    }
    let n = match save::meta_len(&buf) {
        Ok(n) => n,
        Err(e) => return Some(Err(e)),
    };
    buf.resize(HEADER_LEN + n, 0);
    if let Err(e) = f.read_exact(&mut buf[HEADER_LEN..]) {
        return Some(Err(e.to_string()));
    }
    Some(save::read_meta(&buf))
}

/// Writes atomically: a crash mid-save never corrupts the previous file.
pub fn write(slot: usize, world: &World, meta: &SaveMeta) -> Result<PathBuf, String> {
    let bytes = save::encode(world, meta)?;
    fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    let p = path(slot);
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
    Ok(p)
}

pub fn load(slot: usize) -> Result<(SaveMeta, World), String> {
    let bytes = fs::read(path(slot)).map_err(|e| e.to_string())?;
    save::decode(&bytes)
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn ago(then: u64) -> String {
    let d = now().saturating_sub(then);
    match d {
        0..60 => "hace un momento".into(),
        60..3600 => format!("hace {} min", d / 60),
        3600..86400 => format!("hace {} h", d / 3600),
        _ => format!("hace {} días", d / 86400),
    }
}
