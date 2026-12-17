//! Short-lived visual effects driven by simulation events.

use macroquad::prelude::*;
use orbis_sim::World;
use orbis_sim::events::{Emote, Event};
use orbis_sim::rng::Rng;

use crate::art::Art;
use crate::camera::Camera;
use crate::palette::{col, col_a};

const MAX_PARTICLES: usize = 4000;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Pixel,
    Ghost,
    /// A feeling floating over someone's head.
    Emote(Emote),
}

#[derive(Clone, Copy)]
struct Particle {
    /// Ground position in tiles.
    x: f32,
    y: f32,
    /// Height above the ground in tiles.
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    gravity: f32,
    life: f32,
    max: f32,
    /// Size in art pixels.
    size: f32,
    color: Color,
    shape: Shape,
}

struct Bolt {
    x: f32,
    y: f32,
    /// Offsets in tiles from the strike point, going up into the sky.
    pts: Vec<(f32, f32)>,
    life: f32,
}

struct Ring {
    x: f32,
    y: f32,
    radius: f32,
    life: f32,
}

struct Arrow {
    from: (f32, f32),
    to: (f32, f32),
    life: f32,
}

const ARROW_TIME: f32 = 0.3;

/// A stone or a ball thrown by a siege engine.
struct Boulder {
    from: (f32, f32),
    to: (f32, f32),
    fire: bool,
    life: f32,
}

impl Boulder {
    /// Seconds in the air.
    fn time(fire: bool) -> f32 {
        if fire { 0.3 } else { 0.75 }
    }
}

/// A spell on its way: a wavering thread of light from hand to target.
struct Thread {
    from: (f32, f32),
    to: (f32, f32),
    color: u32,
    life: f32,
    twist: f32,
}

const THREAD_TIME: f32 = 0.7;

struct Shower {
    x: f32,
    y: f32,
    radius: f32,
    life: f32,
}

pub struct Fx {
    parts: Vec<Particle>,
    bolts: Vec<Bolt>,
    rings: Vec<Ring>,
    showers: Vec<Shower>,
    arrows: Vec<Arrow>,
    boulders: Vec<Boulder>,
    threads: Vec<Thread>,
    flash: f32,
    shake: f32,
    rng: Rng,
}

impl Fx {
    pub fn new() -> Self {
        Fx {
            parts: Vec::new(),
            bolts: Vec::new(),
            rings: Vec::new(),
            showers: Vec::new(),
            arrows: Vec::new(),
            boulders: Vec::new(),
            threads: Vec::new(),
            flash: 0.0,
            shake: 0.0,
            rng: Rng::new(99),
        }
    }

    pub fn clear(&mut self) {
        self.parts.clear();
        self.bolts.clear();
        self.rings.clear();
        self.showers.clear();
        self.arrows.clear();
        self.boulders.clear();
        self.flash = 0.0;
        self.shake = 0.0;
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn(&mut self, x: f32, y: f32, z: f32, speed: f32, up: f32, life: f32, size: f32, color: u32, gravity: f32) {
        if self.parts.len() >= MAX_PARTICLES {
            return;
        }
        let a = self.rng.f32() * std::f32::consts::TAU;
        let v = speed * (0.4 + 0.6 * self.rng.f32());
        self.parts.push(Particle {
            x,
            y,
            z,
            vx: a.cos() * v,
            vy: a.sin() * v * 0.6,
            vz: up * (0.5 + 0.5 * self.rng.f32()),
            gravity,
            life: life * (0.7 + 0.3 * self.rng.f32()),
            max: life,
            size,
            color: col(color),
            shape: Shape::Pixel,
        });
    }

    pub fn event(&mut self, e: &Event) {
        match *e {
            Event::Died { x, y, .. } => {
                if self.parts.len() < MAX_PARTICLES {
                    self.parts.push(Particle {
                        x,
                        y,
                        z: 0.5,
                        vx: 0.0,
                        vy: 0.0,
                        vz: 0.9,
                        gravity: 0.0,
                        life: 1.3,
                        max: 1.3,
                        size: 1.0,
                        color: WHITE,
                        shape: Shape::Ghost,
                    });
                }
            }
            Event::Emote { x, y, kind } => {
                if self.parts.len() < MAX_PARTICLES {
                    let life = 1.6;
                    self.parts.push(Particle {
                        x,
                        y,
                        z: 1.9,
                        vx: 0.0,
                        vy: 0.0,
                        vz: 0.45,
                        gravity: 0.0,
                        life,
                        max: life,
                        size: 1.0,
                        color: WHITE,
                        shape: Shape::Emote(kind),
                    });
                }
            }
            Event::Spout { x, y } => {
                // a whale blows: a column of spray
                for _ in 0..14 {
                    self.spawn(x, y, 0.2, 0.25, 3.2, 0.9, 1.0, 0xe8f4fa, 4.0);
                }
            }
            Event::Forge { x, y } => {
                // sparks off the anvil
                for _ in 0..10 {
                    self.spawn(x, y, 0.6, 1.6, 2.4, 0.5, 1.0, 0xffb040, 7.0);
                }
            }
            Event::Trade { x, y } => {
                // a glint of coins changing hands
                for _ in 0..6 {
                    self.spawn(x, y, 0.8, 0.5, 1.4, 0.8, 1.0, 0xffd040, 2.0);
                }
            }
            Event::Born { x, y } => {
                for _ in 0..4 {
                    self.spawn(x, y, 0.6, 0.6, 1.0, 0.6, 1.0, 0xfff0a0, 0.0);
                }
            }
            Event::Hit { x, y, .. } => {
                for _ in 0..3 {
                    self.spawn(x, y, 0.4, 2.0, 2.0, 0.25, 1.0, 0xffffff, 6.0);
                }
                self.spawn(x, y, 0.4, 1.0, 1.5, 0.35, 1.0, 0xd83a3a, 6.0);
            }
            Event::Explosion { x, y, radius } => {
                if radius <= 0.0 {
                    // earthquake: dust and a long shake
                    self.shake = self.shake.max(1.2);
                    for _ in 0..60 {
                        let (dx, dy) = (self.rng.range_f32(-5.0, 5.0), self.rng.range_f32(-5.0, 5.0));
                        self.spawn(x + dx, y + dy, 0.0, 0.5, 1.5, 0.9, 2.0, 0x9a8466, 3.0);
                    }
                    return;
                }
                // small ones pop, great ones blind and shake
                let might = (radius / 5.0).clamp(0.5, 3.0);
                self.flash = self.flash.max((0.7 * might).min(1.6));
                self.shake = self.shake.max(might);
                self.rings.push(Ring { x, y, radius: radius + 2.0, life: 0.6 });
                if radius > 10.0 {
                    // the shock wave runs on far beyond the crater
                    self.rings.push(Ring { x, y, radius: radius * 2.2, life: 0.6 });
                    for _ in 0..500 {
                        let c = *self.rng.pick(&[0xff8a30, 0xffd050, 0xfff0a0, 0x504848, 0x3a3230]);
                        self.spawn(x, y, 1.0, radius * 1.6, 12.0, 2.4, 4.0, c, 5.0);
                    }
                }
                for _ in 0..(70.0 * might.min(1.5)) as usize {
                    let c = *self.rng.pick(&[0x5a4a44, 0x8a7060, 0xff8a30, 0xffd050, 0x3a3230]);
                    self.spawn(x, y, 0.3, radius * 2.2, 6.0, 1.3, 2.0, c, 9.0);
                }
                for _ in 0..30 {
                    self.spawn(x, y, 0.5, radius * 0.8, 2.5, 2.2, 3.0, 0x504848, -0.3);
                }
            }
            Event::Lightning { x, y } => {
                self.flash = self.flash.max(0.55);
                self.shake = self.shake.max(0.3);
                let mut pts = vec![(0.0, 0.0)];
                let (mut px, mut py) = (0.0f32, 0.0f32);
                while py > -40.0 {
                    px += self.rng.range_f32(-1.2, 1.2);
                    py -= self.rng.range_f32(1.0, 2.5);
                    pts.push((px, py));
                }
                self.bolts.push(Bolt { x, y, pts, life: 0.28 });
                for _ in 0..10 {
                    self.spawn(x, y, 0.2, 3.0, 3.0, 0.4, 1.0, 0xfff6a0, 8.0);
                }
            }
            Event::Rain { x, y, radius } => self.showers.push(Shower { x, y, radius, life: 1.6 }),
            Event::BuildingDone { x, y } => {
                for _ in 0..10 {
                    self.spawn(x, y + 0.5, 0.2, 1.2, 0.8, 0.8, 2.0, 0xc8b08a, 1.0);
                }
            }
            Event::Eruption { x, y } => {
                self.shake = self.shake.max(0.4);
                for _ in 0..24 {
                    let c = *self.rng.pick(&[0xff8a30, 0xffd050, 0xf05a20]);
                    self.spawn(x, y, 0.8, 1.6, 7.0, 1.1, 1.0, c, 9.0);
                }
                for _ in 0..10 {
                    self.spawn(x, y, 1.0, 0.4, 1.8, 2.5, 3.0, 0x3a3230, -0.2);
                }
            }
            Event::Magic { x, y, color } => {
                for _ in 0..8 {
                    self.spawn(x, y, 0.4, 0.8, 2.2, 0.9, 1.0, color, 0.5);
                }
                self.spawn(x, y, 1.2, 0.1, 1.0, 1.2, 1.0, 0xffffff, 0.0);
            }
            Event::Whirl { x, y } => {
                // dust and leaves caught in the spin
                for _ in 0..16 {
                    let a = self.rng.f32() * std::f32::consts::TAU;
                    let c = *self.rng.pick(&[0x9a8466, 0xc8b08a, 0x6aaa4a, 0x7a6a54]);
                    let z = self.rng.f32() * 3.0;
                    self.spawn(x + a.cos() * (0.6 + z * 0.4), y + a.sin() * 0.6, z, 2.6, 2.4, 0.8, 1.0, c, 0.0);
                }
            }
            Event::Swarm { x, y } => {
                // a buzzing cloud: dark specks darting about for a moment
                for _ in 0..90 {
                    let (dx, dy) = (self.rng.range_f32(-3.5, 3.5), self.rng.range_f32(-3.5, 3.5));
                    if dx * dx + dy * dy > 12.0 {
                        continue;
                    }
                    let c = if self.rng.chance(0.3) { 0x6a5a1a } else { 0x1a160e };
                    let z = 0.8 + self.rng.f32() * 1.5;
                    let size = if self.rng.chance(0.25) { 2.0 } else { 1.0 };
                    self.spawn(x + dx, y + dy, z, 2.2, 0.6, 1.0, size, c, 0.0);
                }
            }
            Event::Arrow { x0, y0, x1, y1 } => {
                if self.arrows.len() < 400 {
                    self.arrows.push(Arrow { from: (x0, y0), to: (x1, y1), life: ARROW_TIME });
                }
            }
            Event::Boulder { x0, y0, x1, y1, fire } => {
                if self.boulders.len() < 60 {
                    self.boulders.push(Boulder { from: (x0, y0), to: (x1, y1), fire, life: Boulder::time(fire) });
                }
                if fire {
                    // flame and smoke at the muzzle
                    for c in [0xffd050, 0xff8a30, 0xffd050] {
                        self.spawn(x0, y0, 0.8, 1.6, 1.0, 0.25, 2.0, c, 0.0);
                    }
                    for _ in 0..8 {
                        self.spawn(x0, y0, 0.8, 0.6, 1.0, 1.4, 2.0, 0xb0acac, -0.2);
                    }
                }
            }
            Event::Batter { x, y } => {
                for _ in 0..6 {
                    let c = *self.rng.pick(&[0x9a7a5a, 0xc8b08a, 0x8a8a96]);
                    self.spawn(x, y, 0.5, 1.4, 1.8, 0.6, 1.0, c, 6.0);
                }
            }
            Event::Clash { x, y } => self.rings.push(Ring { x, y, radius: 5.0, life: 0.6 }),
            Event::Dig { x, y } => {
                // earth and grit thrown up by the spade
                for _ in 0..4 {
                    let c = *self.rng.pick(&[0x8a6a4a, 0x6a5038, 0xa8a49a]);
                    self.spawn(x, y + 0.3, 0.3, 0.7, 1.4, 0.7, 1.0, c, 5.0);
                }
            }
            Event::Spell { x0, y0, x1, y1, color } => {
                if self.threads.len() < 100 {
                    let twist = self.rng.range_f32(0.0, 6.3);
                    self.threads.push(Thread { from: (x0, y0 - 0.5), to: (x1, y1 - 0.3), color, life: THREAD_TIME, twist });
                }
                for _ in 0..6 {
                    self.spawn(x1, y1, 0.4, 1.0, 1.6, 0.9, 1.0, color, 0.8);
                }
            }
            Event::BuildingLost { x, y } => {
                for _ in 0..20 {
                    let c = *self.rng.pick(&[0x6a4a2a, 0x9a7a5a, 0x5a5a5a]);
                    self.spawn(x, y, 0.5, 2.0, 2.5, 0.9, 2.0, c, 7.0);
                }
            }
        }
    }

    pub fn update(&mut self, dt: f32, world: &World, cam: &mut Camera) {
        for p in &mut self.parts {
            p.life -= dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vz -= p.gravity * dt;
            p.z += p.vz * dt;
            if p.z < 0.0 {
                p.z = 0.0;
                p.vz = 0.0;
                p.vx *= 0.5;
                p.vy *= 0.5;
            }
        }
        self.parts.retain(|p| p.life > 0.0);
        self.bolts.iter_mut().for_each(|b| b.life -= dt);
        self.bolts.retain(|b| b.life > 0.0);
        self.rings.iter_mut().for_each(|r| r.life -= dt);
        self.rings.retain(|r| r.life > 0.0);
        self.arrows.iter_mut().for_each(|a| a.life -= dt);
        self.arrows.retain(|a| a.life > 0.0);
        self.boulders.iter_mut().for_each(|b| b.life -= dt);
        let landed: Vec<(f32, f32)> = self.boulders.iter().filter(|b| b.life <= 0.0).map(|b| b.to).collect();
        self.boulders.retain(|b| b.life > 0.0);
        for (x, y) in landed {
            for _ in 0..10 {
                let c = *self.rng.pick(&[0x8a8a96, 0xc8b08a, 0x6a5a4a]);
                self.spawn(x, y, 0.3, 1.8, 2.6, 0.7, 2.0, c, 7.0);
            }
        }
        self.threads.iter_mut().for_each(|t| t.life -= dt);
        self.threads.retain(|t| t.life > 0.0);

        // falling rain
        let mut drops = Vec::new();
        for s in &mut self.showers {
            s.life -= dt;
            let n = (s.radius * s.radius * 0.6) as usize + 4;
            for _ in 0..n {
                let (dx, dy) = (self.rng.range_f32(-1.0, 1.0) * s.radius, self.rng.range_f32(-1.0, 1.0) * s.radius);
                if dx * dx + dy * dy <= s.radius * s.radius {
                    drops.push((s.x + dx, s.y + dy));
                }
            }
        }
        self.showers.retain(|s| s.life > 0.0);
        for (x, y) in drops {
            if self.parts.len() < MAX_PARTICLES {
                self.parts.push(Particle {
                    x,
                    y,
                    z: 2.5 + self.rng.f32(),
                    vx: -0.6,
                    vy: 0.0,
                    vz: -14.0,
                    gravity: 0.0,
                    life: 0.22,
                    max: 0.22,
                    size: 1.0,
                    color: col_a(0x8ac8ff, 0.85),
                    shape: Shape::Pixel,
                });
            }
        }

        // smoke rising from fires on screen
        if !world.fires.is_empty() {
            let (x0, y0, x1, y1) = cam.view_tiles(0);
            let tries = world.fires.len().min(12);
            for _ in 0..tries {
                let i = world.fires[self.rng.below(world.fires.len() as u32) as usize] as usize;
                let (x, y) = world.grid.xy(i);
                if x < x0 || x > x1 || y < y0 || y > y1 || !self.rng.chance(0.35) {
                    continue;
                }
                let c = if self.rng.chance(0.3) { 0xffa040 } else { 0x5a5250 };
                self.spawn(x as f32 + 0.5, y as f32 + 0.5, 0.8, 0.2, 1.4, 1.6, 2.0, c, -0.2);
            }
        }

        self.flash = (self.flash - dt * 2.5).max(0.0);
        self.shake = (self.shake - dt * 1.8).max(0.0);
        cam.shake = if self.shake > 0.0 {
            let a = self.shake * 6.0;
            (self.rng.range_f32(-a, a), self.rng.range_f32(-a, a))
        } else {
            (0.0, 0.0)
        };
    }

    pub fn draw(&self, cam: &Camera, art: &Art) {
        let s = (cam.tile_px / 4.0).max(1.0);
        for r in &self.rings {
            let t = 1.0 - r.life / 0.6;
            let (sx, sy) = cam.world_to_screen(r.x, r.y);
            draw_circle_lines(sx, sy, r.radius * t * cam.tile_px, 2.0 * s, col_a(0xffe0a0, 1.0 - t));
        }
        for p in &self.parts {
            let (sx, sy) = cam.world_to_screen(p.x, p.y - p.z);
            let fade = (p.life / p.max).clamp(0.0, 1.0);
            match p.shape {
                Shape::Pixel => {
                    let mut c = p.color;
                    c.a *= fade.sqrt();
                    let size = (p.size * s).round().max(1.0);
                    draw_rectangle(sx.round(), sy.round(), size, size, c);
                }
                // from afar they would only litter the map
                Shape::Emote(kind) if cam.tile_px >= 8.0 => {
                    let spr = art.emotes[kind as usize];
                    let w = art.size(spr).0;
                    art.draw(spr, (sx - w * s / 2.0).round(), sy.round(), s, false, Color::new(1.0, 1.0, 1.0, (fade * 2.0).min(1.0)));
                }
                Shape::Emote(_) => {}
                Shape::Ghost => {
                    let (w, h) = art.size(art.ghost);
                    art.draw(art.ghost, (sx - w * s / 2.0).round(), (sy - h * s).round(), s, false, Color::new(1.0, 1.0, 1.0, fade * 0.8));
                }
            }
        }
        for a in &self.arrows {
            // a short shaft flying along a shallow arc
            let t = 1.0 - a.life / ARROW_TIME;
            let at = |t: f32| {
                let lift = 4.0 * t * (1.0 - t) * 1.2;
                (a.from.0 + (a.to.0 - a.from.0) * t, a.from.1 + (a.to.1 - a.from.1) * t - lift)
            };
            let (hx, hy) = cam.world_to_screen(at(t).0, at(t).1);
            let (tx, ty) = cam.world_to_screen(at((t - 0.12).max(0.0)).0, at((t - 0.12).max(0.0)).1);
            draw_line(tx, ty, hx, hy, s.max(1.0), col(0x5a3a22));
            draw_rectangle(hx - s / 2.0, hy - s / 2.0, s, s, col(0xe0e0e8));
        }
        for b in &self.boulders {
            let t = 1.0 - b.life / Boulder::time(b.fire);
            let (x, y) = (b.from.0 + (b.to.0 - b.from.0) * t, b.from.1 + (b.to.1 - b.from.1) * t);
            let lift = 0.6 * (1.0 - t) + if b.fire { 0.6 } else { 3.2 } * 4.0 * t * (1.0 - t);
            // its shadow runs along the ground
            let (gx, gy) = cam.world_to_screen(x, y);
            draw_ellipse(gx, gy, 1.4 * s, 0.7 * s, 0.0, col_a(0x10141c, 0.35));
            let (sx, sy) = cam.world_to_screen(x, y - lift);
            let r = if b.fire { 1.0 } else { 1.5 };
            draw_circle(sx, sy, (r + 0.6) * s, col(0x2a2a30));
            draw_circle(sx, sy, r * s, col(if b.fire { 0x6a6e7a } else { 0xb0b0b8 }));
        }
        for h in &self.threads {
            // it shoots out, then fades from the tail
            let age = 1.0 - h.life / THREAD_TIME;
            let (head, tail) = ((age * 3.0).min(1.0), ((age - 0.4) / 0.6).max(0.0));
            let (dx, dy) = (h.to.0 - h.from.0, h.to.1 - h.from.1);
            let len = (dx * dx + dy * dy).sqrt().max(0.01);
            let steps = (len * 4.0).clamp(6.0, 60.0) as i32;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                if t > head || t < tail {
                    continue;
                }
                // two strands that wind round each other
                for side in [-1.0f32, 1.0] {
                    let sway = (t * len * 2.2 + h.twist + age * 7.0).sin() * 0.28 * side * (t * (1.0 - t) * 4.0).min(1.0);
                    let (px, py) = cam.world_to_screen(h.from.0 + dx * t - dy / len * sway, h.from.1 + dy * t + dx / len * sway);
                    let mut c = col(if side > 0.0 { h.color } else { 0xffffff });
                    c.a = if side > 0.0 { 0.95 } else { 0.55 };
                    draw_rectangle((px - s / 2.0).round(), (py - s / 2.0).round(), s, s, c);
                }
            }
        }
        for b in &self.bolts {
            let a = (b.life / 0.28).clamp(0.0, 1.0);
            for w in b.pts.windows(2) {
                let (ax, ay) = cam.world_to_screen(b.x + w[0].0, b.y + w[0].1);
                let (bx, by) = cam.world_to_screen(b.x + w[1].0, b.y + w[1].1);
                draw_line(ax, ay, bx, by, 4.0 * s, col_a(0xfff2a0, 0.35 * a));
                draw_line(ax, ay, bx, by, 1.5 * s, col_a(0xffffff, a));
            }
        }
    }

    /// Full-screen flash, drawn after the world.
    pub fn draw_flash(&self) {
        if self.flash > 0.0 {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 1.0, 0.95, self.flash * 0.45));
        }
    }
}
