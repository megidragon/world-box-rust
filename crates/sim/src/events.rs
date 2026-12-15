//! Things that happened during a tick: transient visual cues for the
//! renderer and chronicle entries for the player.

use crate::species::SpeciesId;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogKind {
    Info,
    Civ,
    War,
    Peace,
    Disaster,
    Death,
}

#[derive(Clone, Debug)]
pub enum Event {
    Died { x: f32, y: f32, species: SpeciesId },
    Born { x: f32, y: f32 },
    Hit { x: f32, y: f32 },
    Explosion { x: f32, y: f32, radius: f32 },
    Lightning { x: f32, y: f32 },
    Rain { x: f32, y: f32, radius: f32 },
    BuildingDone { x: f32, y: f32 },
    BuildingLost { x: f32, y: f32 },
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub seq: u64,
    pub tick: u64,
    pub kind: LogKind,
    pub text: String,
    pub x: i32,
    pub y: i32,
}
