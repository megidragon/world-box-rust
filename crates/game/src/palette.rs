//! Colours shared by the renderer and the interface.

use macroquad::prelude::Color;

#[inline]
pub const fn rgb8(hex: u32) -> [u8; 4] {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255]
}

#[inline]
pub fn col(hex: u32) -> Color {
    Color::from_rgba((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

#[inline]
pub fn col_a(hex: u32, a: f32) -> Color {
    let mut c = col(hex);
    c.a = a;
    c
}

/// Banner colours of the realms, indexed by `Kingdom::color`.
pub const KINGDOM: [u32; 16] = [
    0xd8433f, 0x3f74d8, 0xf0c83a, 0x9b52d8, 0xf08a3a, 0x3ad0d8, 0xe04aa8, 0xf4f0e4, 0x8fd843, 0x2fa48a, 0xf49ab8,
    0x9a6038, 0x3a4aa8, 0xd0aa50, 0xa02038, 0x404048,
];

/// A colour for each species, for charts and the map of peoples.
pub const SPECIES: [u32; orbis_sim::species::COUNT] = [
    0xe0b070, 0x7ac060, 0xa8a8b8, 0x50c8a0, 0xf0f0e8, 0xc0a080, 0x8a8aa0, 0x9a6a40, 0x8a8478, 0x3aa08e, 0xc07a40, 0xd8d4c8, 0xe0c080, 0xf08a3a,
    0x6a5040, 0xe8e4d8, 0x9ac8e0, 0x5a6a88, 0x7a8494, 0xe05030, 0x2f6a30, 0xff7a28, 0x7a8a4a, 0x7aa0e8, 0xf08070, 0xa4a4ae, 0x8a6040,
    0xc0a888, 0xf09048, 0xff8a30, 0xc07a6a, 0xd8b870, 0xf0c020, 0x8a94a4,
];

/// Tunic colour of people who belong to no realm.
pub const NEUTRAL_TEAM: u32 = 0x8a7a60;

pub fn kingdom(i: u8) -> Color {
    col(KINGDOM[i as usize % KINGDOM.len()])
}

pub mod ui {
    pub const BG: u32 = 0x262a33;
    pub const BG2: u32 = 0x343945;
    pub const BG3: u32 = 0x454b5a;
    pub const BORDER: u32 = 0x4b5160;
    pub const HILITE: u32 = 0x8a93a8;
    pub const TEXT: u32 = 0xf1ecdc;
    pub const DIM: u32 = 0xb0aa9a;
    pub const ACCENT: u32 = 0xf2c25a;
    pub const RED: u32 = 0xe8584c;
    pub const GREEN: u32 = 0x78c860;
    pub const BLUE: u32 = 0x60a8e8;
    pub const SHADOW: u32 = 0x0c0a12;
    /// The dark line around every panel and button.
    pub const EDGE: u32 = 0x0d0e12;
    /// The lit top and the shaded foot of a panel.
    pub const LIT: u32 = 0x4b5160;
    pub const SHADE: u32 = 0x181a20;
    /// The same two for a button, and the gold of the one in use.
    pub const BTN_LIT: u32 = 0x5a6172;
    pub const BTN_SHADE: u32 = 0x22252d;
    pub const GOLD_BG: u32 = 0x5a4a1e;
    pub const GOLD_LIT: u32 = 0x8a742e;
    /// The powers dock and the wells sunk into it.
    pub const DOCK: u32 = 0x1d2027;
    pub const WELL: u32 = 0x14161b;
}
