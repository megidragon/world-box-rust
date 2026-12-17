//! Things that happened during a tick: transient visual cues for the
//! renderer and chronicle entries for the player.

use serde::{Deserialize, Serialize};

use crate::species::SpeciesId;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LogKind {
    Info,
    Civ,
    War,
    Peace,
    Disaster,
    Death,
    Era,
    /// Lineages that arise or die out.
    Life,
    /// Prophets, conversions and schisms.
    Faith,
    /// Books written and lost, languages born and forgotten.
    Letters,
    /// Magic found, feared, sheltered and out of hand.
    Arcane,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Emote {
    Love,
    Joy,
    Sorrow,
    Anger,
}

#[derive(Clone, Debug)]
pub enum Event {
    Died { x: f32, y: f32, species: SpeciesId },
    Born { x: f32, y: f32 },
    /// A blow landed. `battle`: between peoples, against a building or a
    /// monster (not a hunt).
    Hit { x: f32, y: f32, battle: bool },
    Explosion { x: f32, y: f32, radius: f32 },
    Lightning { x: f32, y: f32 },
    Rain { x: f32, y: f32, radius: f32 },
    BuildingDone { x: f32, y: f32 },
    BuildingLost { x: f32, y: f32 },
    Eruption { x: f32, y: f32 },
    /// A god power touched a creature: sparkles of `color`.
    Magic { x: f32, y: f32, color: u32 },
    /// A watchtower shoots from (x0, y0) at (x1, y1).
    Arrow { x0: f32, y0: f32, x1: f32, y1: f32 },
    /// A locust swarm buzzing over (x, y).
    Swarm { x: f32, y: f32 },
    /// A tornado tears along at (x, y).
    Whirl { x: f32, y: f32 },
    /// A whale surfaces and blows at (x, y).
    Spout { x: f32, y: f32 },
    /// A caravan or merchant ship sold its goods at (x, y).
    Trade { x: f32, y: f32 },
    /// Someone at (x, y) feels something strongly enough to show it.
    Emote { x: f32, y: f32, kind: Emote },
    /// A workshop's forge hammered out iron arms at (x, y).
    Forge { x: f32, y: f32 },
    /// Someone at (x0, y0) casts a spell on (x1, y1), in the colour of its art.
    Spell { x0: f32, y0: f32, x1: f32, y1: f32, color: u32 },
    /// A battle worth the name breaks out at (x, y).
    Clash { x: f32, y: f32 },
    /// A siege engine at (x0, y0) hurls a stone, or a ball, at (x1, y1).
    Boulder { x0: f32, y0: f32, x1: f32, y1: f32, fire: bool },
    /// A ram pounds a wall at (x, y).
    Batter { x: f32, y: f32 },
    /// Someone digs in the ruins at (x, y).
    Dig { x: f32, y: f32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub seq: u64,
    pub tick: u64,
    pub kind: LogKind,
    pub text: String,
    pub x: i32,
    pub y: i32,
}
