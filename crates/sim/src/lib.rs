//! Orbis simulation core: a deterministic, headless model of a small world —
//! terrain, ecology, creatures and civilizations — driven one tick at a time.
//! The game crate renders it; nothing here depends on graphics.

pub mod ai;
pub mod awakening;
pub mod bestiary;
pub mod blight;
pub mod body;
pub mod books;
pub mod civ;
pub mod crafts;
pub mod defense;
pub mod disasters;
pub mod edit;
pub mod ecology;
pub mod era;
pub mod events;
pub mod genetics;
pub mod geology;
pub mod grid;
pub mod health;
pub mod heart;
pub mod history;
pub mod laws;
pub mod lore;
pub mod magic;
pub mod names;
pub mod nature;
pub mod noise;
pub mod path;
pub mod plots;
pub mod politics;
pub mod possess;
pub mod powers;
pub mod relics;
pub mod religion;
pub mod rng;
pub mod roads;
pub mod ruins;
pub mod save;
pub mod sea;
pub mod season;
pub mod smithy;
pub mod society;
pub mod spatial;
pub mod species;
pub mod terrain;
pub mod trade;
pub mod tongue;
pub mod traits;
pub mod unit;
pub mod wonders;
pub mod war;
pub mod world;
pub mod worldgen;

pub use world::{DAYS_PER_MONTH, DAYS_PER_YEAR, TICKS_PER_DAY, TICKS_PER_YEAR, World};
pub use worldgen::{Dial, GenParams, MapShape};
