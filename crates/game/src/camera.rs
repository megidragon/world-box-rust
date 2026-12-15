//! Map camera with pixel-friendly zoom levels.

use macroquad::prelude::*;

/// Screen pixels per tile. The detailed map has 4 texels per tile, so from
/// level 4 upwards every art pixel is a whole number of screen pixels.
pub const ZOOMS: [f32; 9] = [1.0, 2.0, 3.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0];

pub struct Camera {
    /// World position (in tiles) shown at the centre of the screen.
    pub x: f32,
    pub y: f32,
    pub level: usize,
    pub tile_px: f32,
    /// While zooming, keeps a world point under a screen point.
    anchor: Option<(f32, f32, f32, f32)>,
    pub shake: (f32, f32),
}

impl Camera {
    pub fn new(x: f32, y: f32, level: usize) -> Self {
        let level = level.min(ZOOMS.len() - 1);
        Camera { x, y, level, tile_px: ZOOMS[level], anchor: None, shake: (0.0, 0.0) }
    }

    pub fn zoom_at(&mut self, steps: i32, sx: f32, sy: f32) {
        let new = (self.level as i32 + steps).clamp(0, ZOOMS.len() as i32 - 1) as usize;
        if new == self.level {
            return;
        }
        let (wx, wy) = self.screen_to_world(sx, sy);
        self.level = new;
        self.anchor = Some((wx, wy, sx, sy));
    }

    pub fn update(&mut self, dt: f32) {
        let target = ZOOMS[self.level];
        if self.tile_px != target {
            // interpolate in log space so every step feels the same
            let k = 1.0 - (-dt * 16.0).exp();
            let l = self.tile_px.ln() + (target.ln() - self.tile_px.ln()) * k;
            self.tile_px = l.exp();
            if (self.tile_px - target).abs() < 0.03 * target {
                self.tile_px = target;
            }
        }
        if let Some((wx, wy, sx, sy)) = self.anchor {
            self.x = wx - (sx - screen_width() / 2.0) / self.tile_px;
            self.y = wy - (sy - screen_height() / 2.0) / self.tile_px;
            if self.tile_px == target {
                self.anchor = None;
            }
        }
    }

    /// Screen position of the world origin, snapped to whole pixels so that
    /// tile edges stay crisp while panning.
    fn origin(&self) -> (f32, f32) {
        (
            (screen_width() / 2.0 - self.x * self.tile_px + self.shake.0).round(),
            (screen_height() / 2.0 - self.y * self.tile_px + self.shake.1).round(),
        )
    }

    #[inline]
    pub fn world_to_screen(&self, wx: f32, wy: f32) -> (f32, f32) {
        let (ox, oy) = self.origin();
        (ox + wx * self.tile_px, oy + wy * self.tile_px)
    }

    #[inline]
    pub fn screen_to_world(&self, sx: f32, sy: f32) -> (f32, f32) {
        let (ox, oy) = self.origin();
        ((sx - ox) / self.tile_px, (sy - oy) / self.tile_px)
    }

    pub fn pan_pixels(&mut self, dx: f32, dy: f32) {
        self.x -= dx / self.tile_px;
        self.y -= dy / self.tile_px;
        self.anchor = None;
    }

    pub fn center_on(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.anchor = None;
    }

    pub fn clamp(&mut self, w: i32, h: i32) {
        self.x = self.x.clamp(0.0, w as f32);
        self.y = self.y.clamp(0.0, h as f32);
    }

    /// Visible tile range (inclusive), grown by `margin` tiles.
    pub fn view_tiles(&self, margin: i32) -> (i32, i32, i32, i32) {
        let (x0, y0) = self.screen_to_world(0.0, 0.0);
        let (x1, y1) = self.screen_to_world(screen_width(), screen_height());
        (x0.floor() as i32 - margin, y0.floor() as i32 - margin, x1.ceil() as i32 + margin, y1.ceil() as i32 + margin)
    }

    /// Whether the detailed (4 texels per tile) view is in use.
    pub fn detailed(&self) -> bool {
        self.tile_px >= 4.0
    }
}
