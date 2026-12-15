//! Pixel-font text drawing (glyphs live in the sprite atlas).

use macroquad::prelude::*;

use crate::art::{Art, Spr};

/// Letters whose bitmaps sit two rows high so their tails hang below the baseline.
fn descends(c: char) -> bool {
    matches!(c, 'g' | 'p' | 'q' | 'y')
}

fn glyph(art: &Art, c: char) -> (Spr, u8) {
    art.glyphs.get(&c).or_else(|| art.glyphs.get(&'?')).copied().unwrap_or((0, 3))
}

pub fn width(art: &Art, s: &str, scale: f32) -> f32 {
    let mut w = 0.0;
    for (n, c) in s.chars().enumerate() {
        if n > 0 {
            w += 1.0;
        }
        w += glyph(art, c).1 as f32;
    }
    w * scale
}

/// Draws `s` with its top-left at (x, y); returns the drawn width.
pub fn draw(art: &Art, s: &str, x: f32, y: f32, scale: f32, color: Color) -> f32 {
    let (x, y) = (x.round(), y.round());
    let mut cx = x;
    for c in s.chars() {
        let (spr, w) = glyph(art, c);
        if c != ' ' {
            let dy = if descends(c) { 2.0 * scale } else { 0.0 };
            art.draw(spr, cx, y + dy, scale, false, color);
        }
        cx += (w as f32 + 1.0) * scale;
    }
    (cx - x - scale).max(0.0)
}

/// Greedy word wrap to `max_w` screen pixels.
pub fn wrap(art: &Art, s: &str, scale: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if width(art, &candidate, scale) > max_w && !cur.is_empty() {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = candidate;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Shortens `s` with an ellipsis so it fits in `max_w`.
pub fn fit(art: &Art, s: &str, scale: f32, max_w: f32) -> String {
    if width(art, s, scale) <= max_w {
        return s.to_string();
    }
    let mut out: String = s.to_string();
    while !out.is_empty() && width(art, &format!("{out}…"), scale) > max_w {
        out.pop();
    }
    format!("{out}…")
}
