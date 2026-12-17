//! The sky over the world: the hours of the day and the look of the
//! seasons. Day and night are for the eye only (the simulation counts a
//! whole day per tick, far too fast to watch), so they run on the player's
//! clock; the seasons come from the simulation.

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use orbis_sim::World;
use orbis_sim::civ::BuildingKind;
use orbis_sim::laws::Law;
use orbis_sim::rng::hash2;
use orbis_sim::season;
use orbis_sim::terrain::{Biome, Flora, Surface, Terrain};

use crate::camera::{Camera, ZOOMS};

/// Real seconds in a day at normal speed.
const DAY_SECS: f32 = 150.0;
/// Snow starts to settle when the chill passes this, by biome (in the order
/// of orbis_sim::terrain::Biome).
const SNOW_FROM: [f32; Biome::COUNT] = [0.8, 0.99, 0.45, 0.94, 0.86, 0.98, 0.82, 0.99];
/// The most snow each biome gets: deserts only ever see a dusting, and the
/// glowing woods none.
const SNOW_MAX: [f32; Biome::COUNT] = [1.0, 0.4, 1.0, 1.0, 0.8, 0.3, 1.0, 0.0];

/// How the season dresses the land, as the terrain and plants show it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Look {
    /// Snow cover by biome, 0 to 1.
    pub snow: [f32; Biome::COUNT],
    /// Autumn colours, 0 to 1.
    pub autumn: f32,
    /// Spring flowers, 0 to 1.
    pub bloom: f32,
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

impl Look {
    /// The look of the world at its point of the year.
    pub fn of(world: &World) -> Look {
        let chill = season::chill(world);
        let mut snow = [0.0; Biome::COUNT];
        for b in 0..Biome::COUNT {
            snow[b] = ((chill - SNOW_FROM[b]) / (1.0 - SNOW_FROM[b])).clamp(0.0, 1.0) * SNOW_MAX[b];
        }
        if !world.laws.get(Law::Seasons) {
            return Look { snow, autumn: 0.0, bloom: 0.0 };
        }
        let t = (world.tick % orbis_sim::TICKS_PER_YEAR) as f32 / orbis_sim::TICKS_PER_YEAR as f32;
        Look {
            snow,
            autumn: ramp(t, 0.5, 0.58) * (1.0 - ramp(t, 0.77, 0.84)),
            bloom: ramp(t, 0.02, 0.09) * (1.0 - ramp(t, 0.2, 0.27)),
        }
    }

    fn scaled(self, k: f32) -> Look {
        Look { snow: self.snow.map(|s| s * k), autumn: self.autumn * k, bloom: self.bloom * k }
    }

    /// Rounded to a few steps, so the land is re-baked only now and then.
    pub fn quantized(self) -> Look {
        let q = |v: f32, n: f32| (v * n).round() / n;
        Look { snow: self.snow.map(|s| q(s, 8.0)), autumn: q(self.autumn, 4.0), bloom: q(self.bloom, 2.0) }
    }
}

/// How dark it is at `hour`: 0 by day, 1 in the dead of night.
pub fn darkness_at(hour: f32) -> f32 {
    let h = hour.rem_euclid(24.0);
    let dusk = ramp(h, 18.0, 20.5);
    let dawn = 1.0 - ramp(h, 4.5, 7.0);
    let d = dusk.max(dawn);
    // ease, so twilight lingers a little
    d * d * (3.0 - 2.0 * d)
}

/// Warmth of the light at dawn and dusk, 0 to 1.
fn golden_at(hour: f32) -> f32 {
    let h = hour.rem_euclid(24.0);
    let bump = |c: f32, w: f32| (1.0 - ((h - c) / w).abs()).max(0.0);
    bump(18.7, 1.6).max(bump(6.0, 1.3) * 0.7)
}

#[derive(Clone, Copy)]
struct Flake {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    phase: f32,
    color: Color,
    leaf: bool,
}

pub struct Sky {
    /// Hour of the day, 0 to 24.
    pub hour: f32,
    /// Whether the Day and Night law is on.
    night_on: bool,
    /// How strongly the seasons show (they blur at high speeds).
    strength: f32,
    pub look: Look,
    multiply: Option<Material>,
    additive: Option<Material>,
    glow: Texture2D,
    flakes: Vec<Flake>,
    scan_clock: f32,
    /// Share of the view under snow, and of autumn woods in it.
    snowy: f32,
    leafy: f32,
    seed: u32,
    snowing: f32,
}

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const FRAGMENT: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}"#;

fn material(blend: BlendState) -> Option<Material> {
    let params = MaterialParams { pipeline_params: PipelineParams { color_blend: Some(blend), ..Default::default() }, ..Default::default() };
    load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT }, params).ok()
}

/// A round glow in a few hard bands, to suit the pixel art.
fn glow_texture() -> Texture2D {
    const N: u16 = 24;
    let mut img = Image::gen_image_color(N, N, Color::new(1.0, 1.0, 1.0, 0.0));
    let c = (N as f32 - 1.0) / 2.0;
    for y in 0..N {
        for x in 0..N {
            let d = (((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt() / (c + 0.5)).min(1.0);
            let a = (1.0 - d).powf(1.4);
            let banded = (a * 4.0).ceil() / 4.0;
            img.set_pixel(x as u32, y as u32, Color::new(1.0, 1.0, 1.0, banded * 0.9));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Nearest);
    t
}

impl Sky {
    pub fn new(hour: f32, seed: u32) -> Sky {
        Sky {
            hour: hour.rem_euclid(24.0),
            night_on: true,
            strength: 1.0,
            look: Look::default(),
            multiply: material(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::DestinationColor), BlendFactor::Zero)),
            additive: material(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One)),
            glow: glow_texture(),
            flakes: Vec::new(),
            scan_clock: 0.0,
            snowy: 0.0,
            leafy: 0.0,
            seed: seed | 1,
            snowing: 0.0,
        }
    }

    /// How dark it is now, 0 to 1 (always 0 with the law off).
    pub fn darkness(&self) -> f32 {
        if self.night_on { darkness_at(self.hour) } else { 0.0 }
    }

    /// Advances the clock and the season's look. Returns the look to bake.
    pub fn update(&mut self, dt: f32, world: &World, cam: &Camera, speed: usize, paused: bool) -> Look {
        self.night_on = world.laws.get(Law::DayNight);
        if !paused {
            self.hour = (self.hour + dt * 24.0 / DAY_SECS * (1.0 + 0.35 * speed as f32)).rem_euclid(24.0);
        }
        // the seasons blur into a mild summer when years fly by
        let target = match speed {
            0..=2 => 1.0,
            3 | 4 => 0.5,
            _ => 0.0,
        };
        self.strength += (target - self.strength) * (1.0 - (-dt * 1.5).exp());
        if (self.strength - target).abs() < 0.02 {
            self.strength = target;
        }
        self.look = Look::of(world).scaled(self.strength).quantized();
        self.weather(dt, world, cam);
        self.look
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Snow and autumn leaves drifting across the screen.
    fn weather(&mut self, dt: f32, world: &World, cam: &Camera) {
        self.scan_clock -= dt;
        if self.scan_clock <= 0.0 {
            self.scan_clock = 0.5;
            (self.snowy, self.leafy) = self.scan(world, cam);
        }
        let (w, h) = (screen_width(), screen_height());
        let near = ((cam.tile_px.ln() / ZOOMS[ZOOMS.len() - 1].ln() - 0.15) / 0.45).clamp(0.0, 1.0);
        // snow falls in spells through the depth of winter
        let chill = season::chill(world);
        // snowy and clear spells of a few weeks
        let days = world.tick as f32 / orbis_sim::TICKS_PER_DAY as f32;
        let spell = 0.5 + 0.5 * (days * 0.021).sin() * (days * 0.0047 + 1.0).cos();
        let want = ((chill - 0.7) / 0.3).clamp(0.0, 1.0) * self.snowy * near * self.strength * spell.clamp(0.0, 1.0);
        self.snowing += (want - self.snowing) * (1.0 - (-dt).exp());
        let leaves = self.leafy * near * self.look.autumn;
        let area = w * h / (1280.0 * 800.0);
        let snow_rate = self.snowing * 140.0 * area;
        let leaf_rate = leaves * 10.0 * area;
        let ps = (cam.tile_px / 8.0).clamp(1.0, 3.0).round();
        for (rate, leaf) in [(snow_rate, false), (leaf_rate, true)] {
            let mut n = rate * dt;
            while n > 0.0 && self.flakes.len() < 400 {
                if n < 1.0 && self.rand() > n {
                    break;
                }
                n -= 1.0;
                let (x, y) = (self.rand() * (w + 100.0) - 50.0, -10.0 - self.rand() * 30.0);
                let flake = if leaf {
                    let c = [0xe8903a, 0xd0602c, 0xf0c050, 0xb04a2a][(self.rand() * 4.0) as usize % 4];
                    Flake { x, y, vx: 14.0 + self.rand() * 18.0, vy: 22.0 + self.rand() * 18.0, phase: self.rand() * 6.0, color: crate::palette::col(c), leaf }
                } else {
                    let shade = 0.85 + self.rand() * 0.15;
                    Flake { x, y, vx: -6.0 + self.rand() * 12.0, vy: 26.0 + self.rand() * 30.0, phase: self.rand() * 6.0, color: Color::new(shade, shade, 1.0, 0.9), leaf }
                };
                self.flakes.push(flake);
            }
        }
        let size = ps;
        for f in &mut self.flakes {
            f.phase += dt * if f.leaf { 3.0 } else { 1.3 };
            f.x += (f.vx + f.phase.sin() * if f.leaf { 22.0 } else { 9.0 }) * dt * size.max(1.0) * 0.6;
            f.y += f.vy * dt * size.max(1.0) * 0.6;
        }
        self.flakes.retain(|f| f.y < h + 10.0 && f.x > -60.0 && f.x < w + 60.0);
    }

    /// Shares of the view under snow and of autumn woods.
    fn scan(&self, world: &World, cam: &Camera) -> (f32, f32) {
        let g = &world.grid;
        let (x0, y0, x1, y1) = cam.view_tiles(0);
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(g.w - 1), y1.min(g.h - 1));
        if x1 < x0 || y1 < y0 {
            return (0.0, 0.0);
        }
        let area = ((x1 - x0 + 1) * (y1 - y0 + 1)) as f32;
        let stride = (area / 1500.0).sqrt().ceil().max(1.0) as usize;
        let (mut n, mut snowy, mut leafy) = (0.0f32, 0.0f32, 0.0f32);
        for y in (y0..=y1).step_by(stride) {
            for x in (x0..=x1).step_by(stride) {
                let i = g.idx(x, y);
                n += 1.0;
                let b = g.biome[i] as usize;
                if !g.terrain_i(i).is_water() {
                    snowy += self.look.snow[b].min(1.0);
                } else {
                    snowy += self.look.snow[b] * 0.5;
                }
                if g.flora[i] == Flora::Tree && g.biome[i] == Biome::Temperate {
                    leafy += 1.0;
                }
            }
        }
        let n = n.max(1.0);
        (snowy / n, (leafy / n * 3.0).min(1.0))
    }

    /// The colour the world is multiplied by: blue at night, golden at the
    /// turn of the day.
    fn tint(&self) -> Color {
        let d = self.darkness();
        let g = if self.night_on { golden_at(self.hour) } else { 0.0 };
        let night = [0.30, 0.34, 0.56];
        let warm = [1.0, 0.78, 0.6];
        let c: Vec<f32> = (0..3).map(|k| {
            let lit = 1.0 + (warm[k] - 1.0) * g * (1.0 - d);
            lit + (night[k] - lit) * d
        }).collect();
        Color::new(c[0], c[1], c[2], 1.0)
    }

    /// Darkens the world for the night and lights its fires and windows.
    pub fn draw_night(&self, world: &World, cam: &Camera, time: f64) {
        let d = self.darkness();
        let g = if self.night_on { golden_at(self.hour) } else { 0.0 };
        if d < 0.01 && g < 0.01 {
            return;
        }
        let (sw, sh) = (screen_width(), screen_height());
        match &self.multiply {
            Some(m) => {
                gl_use_material(m);
                draw_rectangle(0.0, 0.0, sw, sh, self.tint());
                gl_use_default_material();
            }
            None => draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.04, 0.06, 0.18, d * 0.55)),
        }
        if d < 0.05 {
            return;
        }
        if let Some(m) = &self.additive {
            gl_use_material(m);
        }
        self.lights(world, cam, d, time);
        gl_use_default_material();
    }

    fn light(&self, cam: &Camera, x: f32, y: f32, radius: f32, color: u32, strength: f32) {
        let (sx, sy) = cam.world_to_screen(x, y);
        let r = (radius * cam.tile_px).max(2.5);
        if sx + r < 0.0 || sy + r < 0.0 || sx - r > screen_width() || sy - r > screen_height() {
            return;
        }
        let mut c = crate::palette::col(color);
        c.a = strength.min(1.0);
        draw_texture_ex(&self.glow, (sx - r).round(), (sy - r).round(), c, DrawTextureParams { dest_size: Some(vec2(2.0 * r, 2.0 * r)), ..Default::default() });
    }

    fn lights(&self, world: &World, cam: &Camera, d: f32, time: f64) {
        let flicker = |seed: u32| 0.88 + 0.12 * ((time as f32 * 7.0 + (seed % 97) as f32).sin() * 0.5 + 0.5);
        let (x0, y0, x1, y1) = cam.view_tiles(4);
        let seen = |x: i32, y: i32| x >= x0 && x <= x1 && y >= y0 && y <= y1;
        // windows, hearths and torches
        for b in world.buildings.iter().flatten().filter(|b| b.done()) {
            let (cx, cy) = b.center();
            if !seen(cx, cy) {
                continue;
            }
            let (radius, color, strength, dy) = match b.kind {
                BuildingKind::Hall => (3.2, 0xffc070, 0.5, 0.0),
                BuildingKind::Temple => (2.6, 0xffe0a0, 0.42, 0.0),
                BuildingKind::Tower => (2.2, 0xffa040, 0.55, -1.2),
                BuildingKind::Port => (1.6, 0xffd080, 0.4, 0.0),
                BuildingKind::House => (1.6, 0xffb060, 0.36, 0.0),
                BuildingKind::Market => (1.8, 0xffc878, 0.4, 0.0),
                BuildingKind::Granary => (1.2, 0xffc070, 0.25, 0.0),
                BuildingKind::Workshop => (2.4, 0xff7a28, 0.6, 0.0),
                // scholars read until late
                BuildingKind::Library => (2.0, 0xffe0a0, 0.45, 0.0),
                BuildingKind::School => (2.6, 0x90a8ff, 0.55, -0.6),
                BuildingKind::Wonder => {
                    if orbis_sim::wonders::of_building(world, b.id) == Some(orbis_sim::wonders::Wonder::Lighthouse) {
                        // the lamp, and its beam sweeping round
                        let (lx, ly) = (cx as f32 + 0.5, cy as f32 - 2.0);
                        let turn = time as f32 * 1.3 + b.id as f32;
                        for k in 1..=4 {
                            let r = k as f32 * 1.6;
                            self.light(cam, lx + turn.cos() * r, ly + turn.sin() * r * 0.5, 1.2 + k as f32 * 0.3, 0xfff0b0, 0.3 * d);
                        }
                        (3.0, 0xfff0b0, 0.8, -2.0)
                    } else {
                        (2.6, 0xffd890, 0.45, 0.0)
                    }
                }
            };
            // not every window is lit
            if b.kind == BuildingKind::House && hash2(b.x, b.y, 0x11) % 5 == 0 {
                continue;
            }
            self.light(cam, cx as f32 + 0.5, cy as f32 + 0.5 + dy, radius, color, strength * d * flicker(b.id));
        }
        // fires and lava
        let g = &world.grid;
        for &i in &world.fires {
            let (x, y) = g.xy(i as usize);
            if seen(x, y) {
                // many burning tiles add up: each glows softly
                self.light(cam, x as f32 + 0.5, y as f32 + 0.5, 2.4, 0xff6a1c, 0.2 * d * flicker(i));
            }
        }
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(g.w - 1), y1.min(g.h - 1));
        let stride = if cam.tile_px >= 4.0 { 1 } else { 2 };
        for y in (y0..=y1).step_by(stride) {
            for x in (x0..=x1).step_by(stride) {
                let i = g.idx(x, y);
                if g.surface[i] == Surface::Lava && g.terrain_i(i) != Terrain::Deep {
                    self.light(cam, x as f32 + 0.5, y as f32 + 0.5, 1.5 * stride as f32, 0xff5a20, 0.22 * d);
                }
                if g.biome[i] == Biome::Radiant && g.flora[i] == Flora::Tree {
                    // the glowing woods breathe light, each tree in its time
                    let h = hash2(x, y, 0x61);
                    if h % 3 == 0 {
                        let pulse = 0.75 + 0.25 * (time as f32 * 0.9 + (h % 628) as f32 / 100.0).sin();
                        let c = if h & 64 == 0 { 0x58d8e8 } else { 0xa078f4 };
                        self.light(cam, x as f32 + 0.5, y as f32 - 0.6, 1.9 * stride as f32, c, 0.2 * d * pulse);
                    }
                }
            }
        }
        // lanterns on boats and caravans
        for b in world.boats.iter().flatten() {
            if seen(b.x as i32, b.y as i32) {
                self.light(cam, b.x, b.y - 0.3, 1.3, 0xffd890, 0.45 * d);
            }
        }
        // ember birds glow as they fly
        for u in world.units.iter().filter(|u| u.species == orbis_sim::species::EMBERBIRD) {
            if seen(u.x as i32, u.y as i32) {
                self.light(cam, u.x, u.y - 1.5, 2.0, 0xff7a28, 0.5 * d);
            }
        }
        for c in world.caravans.iter().flatten() {
            if seen(c.x as i32, c.y as i32) {
                self.light(cam, c.x, c.y - 0.3, 1.1, 0xffd890, 0.4 * d);
            }
        }
    }

    /// Falling snow and leaves, over the world and under the interface.
    pub fn draw_weather(&self, cam: &Camera) {
        if self.flakes.is_empty() {
            return;
        }
        let ps = (cam.tile_px / 8.0).clamp(1.0, 3.0).round();
        for f in &self.flakes {
            let (w, h) = if f.leaf { (ps * 2.0, ps) } else { (ps, ps) };
            draw_rectangle(f.x.round(), f.y.round(), w, h, f.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nights_are_dark_and_days_bright() {
        assert_eq!(darkness_at(12.0), 0.0);
        assert_eq!(darkness_at(1.0), 1.0);
        assert_eq!(darkness_at(23.0), 1.0);
        let dusk = darkness_at(19.2);
        assert!(dusk > 0.2 && dusk < 0.8, "{dusk}");
        // continuous through the whole day
        for k in 0..2400 {
            let h = k as f32 / 100.0;
            assert!((darkness_at(h + 0.01) - darkness_at(h)).abs() < 0.02, "jump at {h}");
        }
    }

    #[test]
    fn looks_follow_the_year() {
        use orbis_sim::worldgen::GenParams;
        let mut w = World::new(&GenParams::wild(64, 48, 4));
        let at = |w: &mut World, season: u64| {
            w.tick = season * season::LENGTH + season::LENGTH / 2;
            Look::of(w)
        };
        let summer = at(&mut w, 1);
        assert_eq!(summer.snow, [0.0; Biome::COUNT]);
        let autumn = at(&mut w, 2);
        assert!(autumn.autumn > 0.9 && autumn.snow[0] == 0.0);
        let winter = at(&mut w, 3);
        assert!(winter.snow[Biome::Cold as usize] > 0.9 && winter.snow[Biome::Temperate as usize] > 0.5);
        assert_eq!(winter.snow[Biome::Arid as usize], 0.0, "deserts stay bare");
        w.tick = 30 * orbis_sim::TICKS_PER_DAY;
        assert!(Look::of(&w).bloom > 0.0, "spring flowers");
        // the law turns it all off
        w.laws.set(Law::Seasons, false);
        assert_eq!(at(&mut w, 3), Look::default());
    }

    #[test]
    fn quantized_looks_change_in_few_steps() {
        let a = Look { snow: [0.51, 0.0, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0], autumn: 0.3, bloom: 0.2 }.quantized();
        let b = Look { snow: [0.52, 0.0, 0.81, 0.0, 0.0, 0.0, 0.0, 0.0], autumn: 0.32, bloom: 0.24 }.quantized();
        assert_eq!(a, b);
    }
}
