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

/// Tunic colour of people who belong to no realm.
pub const NEUTRAL_TEAM: u32 = 0x8a7a60;

pub fn kingdom(i: u8) -> Color {
    col(KINGDOM[i as usize % KINGDOM.len()])
}

pub mod ui {
    pub const BG: u32 = 0x1c1826;
    pub const BG2: u32 = 0x2a2438;
    pub const BG3: u32 = 0x3a3250;
    pub const BORDER: u32 = 0x625684;
    pub const HILITE: u32 = 0x9a8cc8;
    pub const TEXT: u32 = 0xf2ead6;
    pub const DIM: u32 = 0xa39a88;
    pub const ACCENT: u32 = 0xf2c25a;
    pub const RED: u32 = 0xe8584c;
    pub const GREEN: u32 = 0x78c860;
    pub const BLUE: u32 = 0x60a8e8;
    pub const SHADOW: u32 = 0x0c0a12;
}
