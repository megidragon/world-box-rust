//! Save slots on disk, in the user's data folder: the player's own and the
//! automatic ones.

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use orbis_sim::World;
use orbis_sim::save::{self, HEADER_LEN, SaveMeta};

/// The player's slots, and how many worlds keep an automatic save.
pub const SLOTS: usize = 6;
pub const AUTOSAVES: usize = 3;
/// Minutes between automatic saves offered to the player (0 = never).
pub const AUTOSAVE_CHOICES: [u32; 4] = [0, 5, 10, 20];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Own(usize),
    Auto(usize),
}

impl Slot {
    /// As told to the player: "la ranura 2", "el autoguardado".
    pub fn called(self) -> String {
        match self {
            Slot::Own(n) => format!("la ranura {}", n + 1),
            Slot::Auto(_) => "el autoguardado".into(),
        }
    }
}

/// What a slot holds: None when empty, an error when it cannot be read.
pub type Info = Option<Result<SaveMeta, String>>;

/// The automatic slot for a world: the one it already has, else an empty or
/// unreadable one, else the one left alone the longest. A slot from later
/// years is another story of the same world, started again: it is kept.
pub fn auto_slot_for(meta: &SaveMeta, held: &[Info]) -> usize {
    let ok = |k: usize| held[k].as_ref().and_then(|i| i.as_ref().ok());
    let own = (0..held.len()).filter(|&k| ok(k).is_some_and(|m| m.params == meta.params && m.year <= meta.year)).max_by_key(|&k| ok(k).map(|m| m.saved_at));
    own.or_else(|| held.iter().position(|i| !matches!(i, Some(Ok(_)))))
        .or_else(|| (0..held.len()).min_by_key(|&k| held[k].as_ref().and_then(|i| i.as_ref().ok()).map_or(0, |m| m.saved_at)))
        .unwrap_or(0)
}

pub fn read_autosaves() -> Vec<Info> {
    (0..AUTOSAVES).map(|k| read_meta(Slot::Auto(k))).collect()
}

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

pub fn path(slot: Slot) -> PathBuf {
    dir().join(match slot {
        Slot::Own(n) => format!("ranura-{}.orbis", n + 1),
        Slot::Auto(n) => format!("auto-{}.orbis", n + 1),
    })
}

/// Metadata of a slot, reading only the start of the file. None = empty slot.
pub fn read_meta(slot: Slot) -> Info {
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
pub fn write(slot: Slot, bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    let p = path(slot);
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

pub fn load(slot: Slot) -> Result<(SaveMeta, World), String> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use orbis_sim::GenParams;

    fn meta(seed: u64, saved_at: u64) -> SaveMeta {
        let params = GenParams::bare(48, 32, seed);
        SaveMeta::describe(&World::new(&params), &params, (0.0, 0.0, 0), saved_at)
    }

    fn held(seed: u64, saved_at: u64) -> Info {
        Some(Ok(meta(seed, saved_at)))
    }

    #[test]
    fn each_world_keeps_to_its_own_automatic_slot() {
        let slots = [held(1, 300), held(2, 100), held(3, 200)];
        assert_eq!(auto_slot_for(&meta(3, 0), &slots), 2, "a known world reuses its slot");
        let new = meta(9, 0);
        assert_eq!(auto_slot_for(&new, &slots), 1, "a new one takes the place of the oldest");
        assert_eq!(auto_slot_for(&new, &[held(1, 5), None, held(3, 1)]), 1, "an empty slot comes first");
        assert_eq!(auto_slot_for(&new, &[held(1, 5), held(2, 1), Some(Err("vieja".into()))]), 2, "then one nobody can open");
    }

    #[test]
    fn a_world_started_again_leaves_the_old_one_alone() {
        let lived = |year, saved_at| Some(Ok(SaveMeta { year, ..meta(3, saved_at) }));
        let slots = [lived(110, 300), held(1, 100), held(2, 200)];
        assert_eq!(auto_slot_for(&meta(3, 0), &slots), 1, "the hundred years are not lost");
        let slots = [lived(110, 300), lived(8, 400), held(2, 200)];
        assert_eq!(auto_slot_for(&SaveMeta { year: 9, ..meta(3, 0) }, &slots), 1);
        // the same seed with other settings is another world
        let drier = SaveMeta { params: meta(2, 0).params.with(orbis_sim::Dial::Wetness, 0), ..meta(2, 0) };
        assert_eq!(auto_slot_for(&drier, &slots), 2, "only for being the oldest");
        assert_eq!(auto_slot_for(&drier, &[held(2, 500), held(1, 100), held(5, 200)]), 1);
    }
}
