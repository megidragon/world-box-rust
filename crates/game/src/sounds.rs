//! The sound catalogue: what every effect, ambience and instrument note is
//! made of. Rendering happens off the main thread at start-up.

use crate::music::{self, Inst};
use crate::synth::{Buf, LowPass, Noise, Svf, Wave, midi_hz, osc, perc, swell};
use std::f32::consts::TAU;

/// One-shot effects.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sfx {
    // interface
    Click,
    Chime,
    Fanfare,
    // god powers
    Dig,
    Splash,
    Grow,
    Sizzle,
    Pop,
    Ignite,
    Bless,
    Curse,
    Mutate,
    Plague,
    Heal,
    // the world
    Hit,
    Arrow,
    Death,
    Birth,
    Build,
    Collapse,
    Thunder,
    Boom,
    Quake,
    Shower,
    Eruption,
    /// The howl of a tornado going by.
    Whirl,
    /// Coins changing hands at a market.
    Coins,
    /// Hammer on anvil at a workshop's forge.
    Anvil,
    /// A whale's long call from the deep.
    WhaleSong,
    /// A spell: a quick shimmer that climbs.
    Spell,
    // the chronicle
    Founding,
    WarHorn,
    Drums,
    Accord,
    Toll,
    Gong,
    Omen,
    Choir,
    Lineage,
    Roar,
}

impl Sfx {
    pub const ALL: [Sfx; 40] = [
        Sfx::Click,
        Sfx::Chime,
        Sfx::Fanfare,
        Sfx::Dig,
        Sfx::Splash,
        Sfx::Grow,
        Sfx::Sizzle,
        Sfx::Pop,
        Sfx::Ignite,
        Sfx::Bless,
        Sfx::Curse,
        Sfx::Mutate,
        Sfx::Plague,
        Sfx::Heal,
        Sfx::Hit,
        Sfx::Arrow,
        Sfx::Death,
        Sfx::Birth,
        Sfx::Build,
        Sfx::Collapse,
        Sfx::Thunder,
        Sfx::Boom,
        Sfx::Quake,
        Sfx::Shower,
        Sfx::Eruption,
        Sfx::Whirl,
        Sfx::Coins,
        Sfx::Anvil,
        Sfx::WhaleSong,
        Sfx::Spell,
        Sfx::Founding,
        Sfx::WarHorn,
        Sfx::Drums,
        Sfx::Accord,
        Sfx::Toll,
        Sfx::Gong,
        Sfx::Omen,
        Sfx::Choir,
        Sfx::Lineage,
        Sfx::Roar,
    ];

    /// Takes of the same sound, so repeated ones don't sound mechanical.
    pub fn variants(self) -> u8 {
        match self {
            Sfx::Hit => 4,
            Sfx::Build | Sfx::Dig | Sfx::Pop | Sfx::Death | Sfx::Arrow => 3,
            Sfx::Splash | Sfx::Birth | Sfx::Thunder | Sfx::Coins | Sfx::Anvil | Sfx::WhaleSong => 2,
            _ => 1,
        }
    }

    /// Shortest time between two plays, in seconds.
    pub fn gap(self) -> f64 {
        match self {
            Sfx::Click => 0.04,
            Sfx::Hit => 0.07,
            Sfx::Dig | Sfx::Splash | Sfx::Sizzle | Sfx::Grow => 0.11,
            Sfx::Arrow | Sfx::Pop => 0.1,
            Sfx::Death | Sfx::Birth => 0.18,
            Sfx::Build => 0.3,
            Sfx::Collapse | Sfx::Thunder => 0.25,
            Sfx::Bless | Sfx::Curse | Sfx::Mutate | Sfx::Heal | Sfx::Ignite | Sfx::Spell => 0.2,
            Sfx::Boom | Sfx::Quake | Sfx::Eruption | Sfx::Shower => 0.3,
            // one howl runs into the next
            Sfx::Whirl => 1.1,
            _ => 0.5,
        }
    }
}

/// Ambient loops.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Amb {
    Ocean,
    Wind,
    Birds,
    Fire,
    Rain,
    Swarm,
    /// Crickets, and now and then an owl.
    Night,
}

impl Amb {
    pub const ALL: [Amb; 7] = [Amb::Ocean, Amb::Wind, Amb::Birds, Amb::Fire, Amb::Rain, Amb::Swarm, Amb::Night];
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SoundId {
    Sfx(Sfx, u8),
    Loop(Amb),
    Note(Inst, u8),
}

/// The sounds handed to the mixer, in loading order: effects, then loops.
pub fn catalogue() -> Vec<SoundId> {
    let mut all = Vec::new();
    for s in Sfx::ALL {
        for v in 0..s.variants() {
            all.push(SoundId::Sfx(s, v));
        }
    }
    all.extend(Amb::ALL.iter().map(|&a| SoundId::Loop(a)));
    all
}

/// Every instrument note the composer may ask for. These stay with the
/// music thread, which mixes them into whole chords.
pub fn instrument_notes() -> Vec<SoundId> {
    Inst::ALL.iter().flat_map(|&inst| music::notes(inst).into_iter().map(move |n| SoundId::Note(inst, n))).collect()
}

fn seed(id: SoundId) -> u32 {
    let k = match id {
        SoundId::Sfx(s, v) => (s as u32) * 8 + v as u32,
        SoundId::Loop(a) => 1000 + a as u32,
        SoundId::Note(i, n) => 2000 + (i as u32) * 128 + n as u32,
    };
    k.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995
}

/// Renders a sound to mono samples.
pub fn render(id: SoundId) -> Vec<f32> {
    let mut b = match id {
        SoundId::Sfx(s, v) => sfx(s, v, seed(id)),
        SoundId::Loop(a) => ambience(a, seed(id)),
        SoundId::Note(i, n) => note(i, n, seed(id)),
    };
    if !matches!(id, SoundId::Loop(_)) {
        b.declick();
    }
    b.data
}

/// Sparse random clicks: crackles, raindrops, gravel.
fn grains(b: &mut Buf, from: f32, to: f32, rate: f32, cutoff: f32, vol: f32, seed: u32) {
    let mut n = Noise::new(seed);
    let count = ((to - from) * rate) as usize;
    for k in 0..count {
        let at = n.range(from, to);
        let len = n.range(0.002, 0.012);
        let amp = vol * n.range(0.2, 1.0);
        let c = cutoff * n.range(0.6, 1.6);
        b.hiss(at, len, c, c, 1.2, amp, 0.0005, seed ^ (k as u32 * 7919));
    }
}

/// A brass-like voice: a saw whose filter opens with the envelope.
#[allow(clippy::too_many_arguments)]
fn brass(b: &mut Buf, at: f32, dur: f32, freq: f32, vol: f32, attack: f32, release: f32) {
    let (mut p1, mut p2) = (0.0f32, 0.3f32);
    let mut lp = LowPass::default();
    let mut lp2 = LowPass::default();
    b.add(at, dur, |t| {
        let e = swell(t, attack, release, dur);
        p1 = (p1 + freq / crate::synth::RATE).fract();
        p2 = (p2 + freq * 1.004 / crate::synth::RATE).fract();
        let x = osc(Wave::Saw, p1) + osc(Wave::Saw, p2);
        let c = freq * (1.5 + 5.0 * e);
        lp2.run(lp.run(x, c), c) * vol * e
    });
}

/// A deep drum: a falling sine with a thump of noise.
fn drum(b: &mut Buf, at: f32, vol: f32, pitch: f32, seed: u32) {
    b.tone(at, 0.55, Wave::Sine, 110.0 * pitch, 42.0 * pitch, vol, 0.002);
    b.rumble(at, 0.12, 260.0, vol * 0.5, 0.001, seed);
}

fn sfx(s: Sfx, v: u8, seed: u32) -> Buf {
    let vf = v as f32;
    match s {
        Sfx::Click => {
            let mut b = Buf::new(0.05);
            b.tone(0.0, 0.035, Wave::Sine, 1500.0, 1050.0, 0.8, 0.001);
            b.hiss(0.0, 0.012, 3500.0, 3500.0, 1.0, 0.4, 0.0005, seed);
            b.normalize(0.45);
            b
        }
        Sfx::Chime => {
            let mut b = Buf::new(1.0);
            b.bell(0.0, 0.7, 1318.5, 0.7);
            b.bell(0.09, 0.7, 1760.0, 0.6);
            b.reverb(0.3, 1.0);
            b.normalize(0.45);
            b
        }
        Sfx::Fanfare => {
            let mut b = Buf::new(1.8);
            for (k, n) in [74u8, 78, 81, 86].into_iter().enumerate() {
                let at = k as f32 * 0.09;
                b.pluck(at, 1.2, midi_hz(n), 0.6, 0.6, seed + k as u32);
                b.bell(at, 0.9, midi_hz(n), 0.25);
            }
            for n in [62u8, 66, 69] {
                b.tone(0.36, 1.3, Wave::Tri, midi_hz(n), midi_hz(n), 0.18, 0.05);
            }
            b.reverb(0.35, 1.0);
            b.normalize(0.55);
            b
        }
        Sfx::Dig => {
            let mut b = Buf::new(0.2);
            b.rumble(0.0, 0.16, 420.0 + 90.0 * vf, 1.0, 0.004, seed);
            b.hiss(0.0, 0.12, 1300.0, 600.0, 1.0, 0.25, 0.002, seed + 1);
            grains(&mut b, 0.0, 0.1, 50.0, 2500.0, 0.25, seed + 2);
            b.normalize(0.35);
            b
        }
        Sfx::Splash => {
            let mut b = Buf::new(0.35);
            b.hiss(0.0, 0.28, 800.0, 3200.0, 0.9, 0.8, 0.01, seed);
            let mut n = Noise::new(seed + 3);
            for _ in 0..5 {
                let at = n.range(0.0, 0.2);
                let f = n.range(500.0, 900.0) * (1.0 + 0.2 * vf);
                b.tone(at, 0.07, Wave::Sine, f, f * 2.2, 0.35, 0.003);
            }
            b.normalize(0.35);
            b
        }
        Sfx::Grow => {
            let mut b = Buf::new(0.4);
            for (k, f) in [660.0f32, 880.0, 1100.0].into_iter().enumerate() {
                b.tone(k as f32 * 0.05, 0.18, Wave::Sine, f, f * 1.1, 0.5, 0.004);
            }
            b.hiss(0.0, 0.3, 4000.0, 6000.0, 2.0, 0.12, 0.05, seed);
            b.normalize(0.3);
            b
        }
        Sfx::Sizzle => {
            let mut b = Buf::new(0.55);
            b.hiss(0.0, 0.5, 4500.0, 3000.0, 0.7, 0.7, 0.01, seed);
            let mut n = Noise::new(seed + 1);
            for _ in 0..4 {
                let at = n.range(0.0, 0.35);
                b.tone(at, 0.09, Wave::Sine, n.range(110.0, 160.0), 70.0, 0.7, 0.003);
            }
            b.normalize(0.35);
            b
        }
        Sfx::Pop => {
            let mut b = Buf::new(0.16);
            let k = 1.0 + 0.08 * vf;
            b.tone(0.0, 0.13, Wave::Sine, 280.0 * k, 720.0 * k, 0.9, 0.004);
            b.tone(0.03, 0.07, Wave::Tri, 1400.0 * k, 1600.0 * k, 0.2, 0.002);
            b.normalize(0.4);
            b
        }
        Sfx::Ignite => {
            let mut b = Buf::new(0.7);
            b.rumble(0.0, 0.6, 900.0, 0.9, 0.05, seed);
            b.hiss(0.0, 0.5, 700.0, 2600.0, 0.8, 0.5, 0.03, seed + 1);
            grains(&mut b, 0.05, 0.6, 40.0, 3000.0, 0.6, seed + 2);
            b.normalize(0.45);
            b
        }
        Sfx::Bless => {
            let mut b = Buf::new(1.3);
            for (k, n) in [74u8, 78, 81, 86, 90].into_iter().enumerate() {
                b.bell(k as f32 * 0.06, 0.55, midi_hz(n), 0.4);
            }
            b.hiss(0.0, 0.9, 6000.0, 9000.0, 4.0, 0.25, 0.2, seed);
            b.reverb(0.4, 1.0);
            b.normalize(0.4);
            b
        }
        Sfx::Spell => {
            let mut b = Buf::new(0.6);
            for (k, n) in [81u8, 84, 88, 91].into_iter().enumerate() {
                b.bell(k as f32 * 0.045, 0.3, midi_hz(n) * (1.0 + 0.06 * vf), 0.3);
            }
            b.tone(0.0, 0.35, Wave::Sine, 520.0, 1560.0 * (1.0 + 0.08 * vf), 0.25, 0.02);
            b.hiss(0.0, 0.45, 3000.0, 8000.0, 3.0, 0.2, 0.08, seed);
            b.normalize(0.32);
            b
        }
        Sfx::Curse => {
            let mut b = Buf::new(1.0);
            let mut lp = LowPass::default();
            let (mut p1, mut p2) = (0.0f32, 0.0f32);
            b.add(0.0, 0.9, |t| {
                let k = 0.5f32.powf(t / 0.9);
                p1 = (p1 + 220.0 * k / crate::synth::RATE).fract();
                p2 = (p2 + 311.0 * k / crate::synth::RATE).fract();
                lp.run(osc(Wave::Saw, p1) + osc(Wave::Saw, p2), 900.0) * perc(t, 0.03, 0.9)
            });
            b.rumble(0.0, 0.8, 160.0, 0.6, 0.05, seed);
            b.reverb(0.25, 1.1);
            b.normalize(0.4);
            b
        }
        Sfx::Mutate => {
            let mut b = Buf::new(0.75);
            let mut phase = 0.0f32;
            let mut lfo = 0.0f32;
            b.add(0.0, 0.7, |t| {
                let rate = 4.0 + 22.0 * t / 0.7;
                lfo = (lfo + rate / crate::synth::RATE).fract();
                let f = 520.0 * (1.0 + 0.25 * (lfo * TAU).sin()) * (1.0 + 0.6 * t);
                phase = (phase + f / crate::synth::RATE).fract();
                (osc(Wave::Sine, phase) + 0.3 * osc(Wave::Tri, (phase * 2.0).fract())) * perc(t, 0.02, 0.7)
            });
            b.normalize(0.35);
            b
        }
        Sfx::Plague => {
            let mut b = Buf::new(1.1);
            let mut svf = Svf::default();
            let mut phase = 0.0f32;
            b.add(0.0, 1.0, |t| {
                phase = (phase + 96.0 / crate::synth::RATE).fract();
                let am = 0.6 + 0.4 * (t * 23.0 * TAU).sin();
                svf.band(osc(Wave::Saw, phase), 420.0, 2.0) * am * swell(t, 0.15, 0.4, 1.0) * 3.0
            });
            let mut w = 0.0f32;
            b.add(0.1, 0.8, |t| {
                let f = 620.0 + 60.0 * (t * 9.0 * TAU).sin();
                w = (w + f / crate::synth::RATE).fract();
                osc(Wave::Sine, w) * 0.15 * swell(t, 0.1, 0.3, 0.8)
            });
            b.normalize(0.35);
            b
        }
        Sfx::Heal => {
            let mut b = Buf::new(1.2);
            b.tone(0.0, 1.0, Wave::Sine, 880.0, 880.0, 0.4, 0.02);
            b.tone(0.04, 1.0, Wave::Sine, 1318.5, 1318.5, 0.3, 0.02);
            b.bell(0.1, 0.8, 1760.0, 0.2);
            b.reverb(0.4, 1.0);
            b.normalize(0.35);
            b
        }
        Sfx::Hit => {
            let mut b = Buf::new(0.16);
            let k = [1.0f32, 1.13, 0.9, 1.24][v as usize % 4];
            b.tone(0.0, 0.14, Wave::Sine, 1800.0 * k, 1750.0 * k, 0.35, 0.001);
            b.tone(0.0, 0.1, Wave::Sine, 2650.0 * k, 2600.0 * k, 0.25, 0.001);
            b.hiss(0.0, 0.04, 3000.0 * k, 2000.0 * k, 1.5, 1.0, 0.0005, seed);
            b.rumble(0.0, 0.05, 900.0, 0.4, 0.001, seed + 1);
            b.normalize(0.4);
            b
        }
        Sfx::Arrow => {
            let mut b = Buf::new(0.3);
            b.pluck(0.0, 0.16, 170.0 + 25.0 * vf, 0.6, 0.9, seed);
            b.hiss(0.02, 0.22, 2400.0, 800.0, 2.0, 0.6, 0.02, seed + 1);
            b.normalize(0.3);
            b
        }
        Sfx::Death => {
            let mut b = Buf::new(0.3);
            let k = 1.0 + 0.1 * vf;
            b.tone(0.0, 0.26, Wave::Sine, 460.0 * k, 170.0 * k, 0.6, 0.01);
            b.hiss(0.0, 0.2, 900.0, 300.0, 1.0, 0.15, 0.02, seed);
            b.normalize(0.22);
            b
        }
        Sfx::Birth => {
            let mut b = Buf::new(0.25);
            let k = 1.0 + 0.12 * vf;
            b.tone(0.0, 0.12, Wave::Sine, 1568.0 * k, 2093.0 * k, 0.5, 0.003);
            b.tone(0.05, 0.12, Wave::Sine, 2637.0 * k, 2637.0 * k, 0.3, 0.003);
            b.normalize(0.2);
            b
        }
        Sfx::Build => {
            let mut b = Buf::new(0.55);
            let mut n = Noise::new(seed);
            let mut at = 0.0;
            for _ in 0..3 {
                let f = n.range(360.0, 470.0);
                b.tone(at, 0.08, Wave::Sine, f, f * 0.85, 0.8, 0.001);
                b.hiss(at, 0.025, 2200.0, 1800.0, 2.0, 0.6, 0.0005, n.next().to_bits());
                at += n.range(0.13, 0.19);
            }
            b.normalize(0.35);
            b
        }
        Sfx::Collapse => {
            let mut b = Buf::new(1.0);
            b.rumble(0.0, 0.9, 650.0, 0.8, 0.01, seed);
            b.tone(0.0, 0.45, Wave::Sine, 95.0, 48.0, 0.7, 0.002);
            grains(&mut b, 0.05, 0.75, 45.0, 2000.0, 0.7, seed + 1);
            b.normalize(0.5);
            b
        }
        Sfx::Thunder => {
            let mut b = Buf::new(2.6);
            b.hiss(0.0, 0.09, 3200.0, 2400.0, 0.7, 1.0, 0.0005, seed);
            b.rumble(0.0, 0.12, 1800.0, 0.9, 0.0005, seed + 1);
            // a rolling rumble: noise whose loudness flutters
            let mut n = Noise::new(seed + 2);
            let (mut lp, mut lp2, mut flutter) = (LowPass::default(), LowPass::default(), LowPass::default());
            b.add(0.03, 2.4, |t| {
                let f = flutter.run(n.next().abs(), 6.0) * 4.0;
                lp2.run(lp.run(n.next(), 170.0 + 40.0 * vf), 170.0) * 9.0 * perc(t, 0.06, 2.4) * (0.4 + f)
            });
            b.reverb(0.3, 1.2);
            b.normalize(0.65);
            b
        }
        Sfx::Boom => {
            let mut b = Buf::new(2.2);
            b.tone(0.0, 0.9, Wave::Sine, 95.0 - 10.0 * vf, 30.0, 1.0, 0.003);
            b.rumble(0.0, 1.9, 420.0, 1.0, 0.004, seed);
            b.hiss(0.0, 0.5, 1600.0, 300.0, 0.8, 0.6, 0.002, seed + 1);
            grains(&mut b, 0.1, 1.2, 30.0, 2500.0, 0.4, seed + 2);
            b.reverb(0.25, 1.3);
            b.normalize(0.7);
            b
        }
        Sfx::Quake => {
            let mut b = Buf::new(2.8);
            b.rumble(0.0, 2.7, 95.0, 1.0, 0.35, seed);
            let mut p = 0.0f32;
            b.add(0.0, 2.7, |t| {
                p = (p + (36.0 + 4.0 * (t * 3.0).sin()) / crate::synth::RATE).fract();
                osc(Wave::Sine, p) * 0.5 * swell(t, 0.4, 1.4, 2.7)
            });
            grains(&mut b, 0.3, 2.2, 25.0, 900.0, 0.5, seed + 1);
            b.normalize(0.65);
            b
        }
        Sfx::Shower => {
            let mut b = Buf::new(1.6);
            let mut n = Noise::new(seed);
            let mut svf = Svf::default();
            b.add(0.0, 1.6, |t| svf.run(n.next(), 5000.0, 0.6).2 * 0.5 * swell(t, 0.25, 0.8, 1.6));
            grains(&mut b, 0.1, 1.3, 60.0, 3500.0, 0.6, seed + 1);
            b.normalize(0.35);
            b
        }
        Sfx::Eruption => {
            let mut b = Buf::new(3.0);
            b.tone(0.0, 1.2, Wave::Sine, 80.0, 28.0, 1.0, 0.005);
            b.rumble(0.0, 2.8, 300.0, 1.0, 0.01, seed);
            b.hiss(0.1, 2.5, 900.0, 2200.0, 0.7, 0.5, 0.2, seed + 1);
            grains(&mut b, 0.2, 2.6, 35.0, 1800.0, 0.5, seed + 2);
            b.reverb(0.3, 1.3);
            b.normalize(0.7);
            b
        }
        Sfx::Whirl => {
            // wind rising and falling in pitch, over a low roar
            let mut b = Buf::new(2.2);
            b.rumble(0.0, 2.0, 220.0, 0.8, 0.3, seed);
            b.hiss(0.0, 1.2, 420.0, 900.0, 0.5, 0.7, 0.4, seed + 1);
            b.hiss(0.8, 1.2, 900.0, 380.0, 0.5, 0.7, 0.3, seed + 2);
            b.hiss(0.2, 1.6, 1600.0, 2400.0, 1.5, 0.15, 0.5, seed + 3);
            b.normalize(0.5);
            b
        }
        Sfx::Coins => {
            // a handful of small metal discs clinking together
            let mut b = Buf::new(0.45);
            let mut n = Noise::new(seed);
            for k in 0..5 {
                let at = k as f32 * n.range(0.04, 0.07) + n.range(0.0, 0.02);
                let f = n.range(2600.0, 3600.0) * (1.0 + 0.06 * vf);
                b.tone(at, 0.12, Wave::Sine, f, f * 0.99, 0.5, 0.0008);
                b.tone(at, 0.09, Wave::Sine, f * 1.47, f * 1.46, 0.3, 0.0008);
                b.hiss(at, 0.015, 5000.0, 4500.0, 2.0, 0.4, 0.0004, seed + k);
            }
            b.normalize(0.32);
            b
        }
        Sfx::Anvil => {
            // three ringing blows on hot iron
            let mut b = Buf::new(0.9);
            let k = 1.0 + 0.05 * vf;
            for (n, at) in [0.0f32, 0.22, 0.44].into_iter().enumerate() {
                let f = 1250.0 * k * if n == 2 { 0.94 } else { 1.0 };
                b.tone(at, 0.4, Wave::Sine, f, f, 0.6, 0.0005);
                b.tone(at, 0.3, Wave::Sine, f * 2.76, f * 2.76, 0.25, 0.0005);
                b.hiss(at, 0.02, 3500.0, 3000.0, 1.5, 0.8, 0.0003, seed + n as u32);
            }
            b.reverb(0.2, 0.9);
            b.normalize(0.32);
            b
        }
        Sfx::WhaleSong => {
            // low, slow glides with a hollow overtone, far under the sea
            let mut b = Buf::new(3.2);
            let k = 1.0 + 0.12 * vf;
            let mut lp = LowPass::default();
            let (mut p, mut q) = (0.0f32, 0.0f32);
            b.add(0.0, 2.8, |t| {
                let f = k * (170.0 + 90.0 * (t * 1.9).sin() + 60.0 * (t / 2.8));
                p = (p + f / crate::synth::RATE).fract();
                q = (q + f * 2.02 / crate::synth::RATE).fract();
                let x = osc(Wave::Sine, p) + 0.35 * osc(Wave::Tri, q);
                lp.run(x, 900.0) * swell(t, 0.5, 1.0, 2.8)
            });
            b.reverb(0.55, 1.4);
            b.normalize(0.3);
            b
        }
        Sfx::Founding => {
            let mut b = Buf::new(2.0);
            b.bell(0.0, 1.6, 587.3, 0.6);
            b.bell(0.02, 1.6, 880.0, 0.4);
            b.bell(0.35, 1.4, 1174.7, 0.3);
            b.reverb(0.45, 1.1);
            b.normalize(0.4);
            b
        }
        Sfx::WarHorn => {
            let mut b = Buf::new(2.3);
            brass(&mut b, 0.0, 0.45, 146.8, 0.6, 0.08, 0.1);
            brass(&mut b, 0.45, 0.45, 220.0, 0.6, 0.05, 0.1);
            brass(&mut b, 0.9, 1.2, 293.7, 0.6, 0.05, 0.7);
            brass(&mut b, 0.9, 1.2, 146.8, 0.4, 0.05, 0.7);
            drum(&mut b, 0.9, 0.7, 0.9, seed);
            b.reverb(0.35, 1.2);
            b.normalize(0.5);
            b
        }
        Sfx::Drums => {
            let mut b = Buf::new(1.8);
            for (k, at) in [0.0f32, 0.25, 0.45, 0.6, 0.8].into_iter().enumerate() {
                let big = k == 4;
                drum(&mut b, at, if big { 1.0 } else { 0.6 }, if big { 0.8 } else { 1.1 }, seed + k as u32);
            }
            brass(&mut b, 0.8, 0.9, 110.0, 0.4, 0.05, 0.5);
            b.reverb(0.2, 1.0);
            b.normalize(0.5);
            b
        }
        Sfx::Accord => {
            let mut b = Buf::new(2.0);
            for n in [62u8, 66, 69, 74] {
                b.add(0.0, 1.7, {
                    let f = midi_hz(n);
                    let mut p = 0.0f32;
                    move |t| {
                        p = (p + f / crate::synth::RATE).fract();
                        (osc(Wave::Tri, p) * 0.6 + osc(Wave::Sine, p) * 0.4) * swell(t, 0.3, 0.9, 1.7) * 0.25
                    }
                });
            }
            b.bell(0.2, 1.2, midi_hz(86), 0.15);
            b.reverb(0.4, 1.1);
            b.normalize(0.38);
            b
        }
        Sfx::Toll => {
            let mut b = Buf::new(2.8);
            b.bell(0.0, 2.7, 146.8, 0.8);
            b.bell(0.0, 2.2, 293.7 * 1.002, 0.25);
            b.reverb(0.45, 1.3);
            b.normalize(0.45);
            b
        }
        Sfx::Gong => {
            let mut b = Buf::new(3.6);
            b.bell(0.0, 3.5, 98.0, 0.8);
            b.bell(0.0, 2.6, 147.0 * 1.01, 0.3);
            b.rumble(0.0, 1.5, 200.0, 0.4, 0.01, seed);
            b.hiss(0.2, 3.0, 5000.0, 7000.0, 3.0, 0.12, 1.0, seed + 1);
            b.reverb(0.5, 1.4);
            b.normalize(0.5);
            b
        }
        Sfx::Omen => {
            let mut b = Buf::new(2.6);
            brass(&mut b, 0.0, 2.3, 73.4, 0.6, 0.6, 1.0);
            brass(&mut b, 0.0, 2.3, 77.8, 0.6, 0.6, 1.0);
            let mut n = Noise::new(seed);
            let (mut lp, mut lp2) = (LowPass::default(), LowPass::default());
            b.add(0.0, 2.0, |t| {
                let roll = 0.55 + 0.45 * (t * 15.0 * TAU).sin();
                lp2.run(lp.run(n.next(), 160.0), 160.0) * 7.0 * roll * swell(t, 1.2, 0.6, 2.0)
            });
            b.reverb(0.35, 1.3);
            b.normalize(0.45);
            b
        }
        Sfx::Choir => {
            let mut b = Buf::new(2.6);
            for (k, n) in [62u8, 69, 74, 78].into_iter().enumerate() {
                let f = midi_hz(n);
                let mut ps = [0.0f32, 0.33, 0.66];
                let (mut f1, mut f2) = (Svf::default(), Svf::default());
                b.add(0.05 * k as f32, 2.2, move |t| {
                    let mut x = 0.0;
                    for (j, p) in ps.iter_mut().enumerate() {
                        let detune = 1.0 + (j as f32 - 1.0) * 0.004 + 0.003 * (t * 5.0 + j as f32).sin();
                        *p = (*p + f * detune / crate::synth::RATE).fract();
                        x += osc(Wave::Saw, *p);
                    }
                    (f1.band(x, 700.0, 4.0) + 0.7 * f2.band(x, 1150.0, 5.0)) * 0.3 * swell(t, 0.5, 1.0, 2.2)
                });
            }
            b.reverb(0.5, 1.3);
            b.normalize(0.38);
            b
        }
        Sfx::Lineage => {
            let mut b = Buf::new(1.4);
            for (k, n) in [62u8, 66, 69, 74, 81].into_iter().enumerate() {
                b.pluck(k as f32 * 0.07, 1.0, midi_hz(n), 0.5, 0.4, seed + k as u32);
            }
            b.reverb(0.3, 1.0);
            b.normalize(0.32);
            b
        }
        Sfx::Roar => {
            let mut b = Buf::new(1.8);
            let mut svf = Svf::default();
            let mut n = Noise::new(seed);
            let (mut p, mut lfo) = (0.0f32, 0.0f32);
            b.add(0.0, 1.6, |t| {
                lfo = (lfo + 28.0 / crate::synth::RATE).fract();
                let f = 62.0 - 18.0 * t / 1.6 + 6.0 * (lfo * TAU).sin();
                p = (p + f / crate::synth::RATE).fract();
                let growl = osc(Wave::Saw, p) * (0.6 + 0.4 * (lfo * TAU).sin());
                svf.band(growl + 0.6 * n.next(), 320.0 + 200.0 * perc(t, 0.2, 1.6), 1.6) * 2.5 * swell(t, 0.12, 0.6, 1.6)
            });
            b.rumble(0.0, 1.2, 500.0, 0.4, 0.1, seed + 1);
            b.reverb(0.2, 1.2);
            b.normalize(0.55);
            b
        }
    }
}

fn ambience(a: Amb, seed: u32) -> Buf {
    let mut n = Noise::new(seed);
    let mut b;
    match a {
        Amb::Ocean => {
            let (len, fade) = (6.3, 1.5);
            b = Buf::new(len + fade);
            let (mut lp, mut lp2) = (LowPass::default(), LowPass::default());
            let mut foam = Svf::default();
            b.add(0.0, len + fade, |t| {
                // waves every few seconds, never fully quiet
                // periods that divide the loop, so the seam falls mid-wave
                let w = 0.5 - 0.5 * (t * TAU / 3.15).cos();
                let w2 = 0.5 - 0.5 * (t * TAU / 2.1 + 1.0).cos();
                let swell = 0.35 + 0.45 * w * w + 0.2 * w2;
                let x = n.next();
                let body = lp2.run(lp.run(x, 380.0 + 400.0 * w), 600.0) * 3.0;
                let spray = foam.band(x, 1800.0, 0.8) * 0.25 * w * w;
                (body + spray) * swell
            });
            b.make_loop(fade);
            b.normalize(0.5);
        }
        Amb::Wind => {
            let (len, fade) = (7.0, 2.0);
            b = Buf::new(len + fade);
            let mut svf = Svf::default();
            let mut svf2 = Svf::default();
            b.add(0.0, len + fade, |t| {
                let g = 0.5 + 0.3 * (t * TAU / 7.0).sin() + 0.2 * (t * TAU / 3.5 + 2.0).sin();
                let c = 350.0 + 500.0 * g;
                let x = n.next();
                (svf.band(x, c, 3.5) + 0.4 * svf2.band(x, c * 2.7, 6.0)) * (0.3 + 0.7 * g * g)
            });
            b.make_loop(fade);
            b.normalize(0.45);
        }
        Amb::Birds => {
            let (len, fade) = (8.0, 1.0);
            b = Buf::new(len + fade);
            let mut svf = Svf::default();
            let mut leaves = Noise::new(seed + 1);
            b.add(0.0, len + fade, |t| svf.band(leaves.next(), 3000.0, 0.8) * 0.05 * (0.6 + 0.4 * (t * 0.9).sin()));
            let mut at = 0.3;
            while at < len - 0.5 {
                // a call: a few quick sweeping notes
                let base = n.range(2300.0, 3800.0);
                let notes = 2 + (n.unit() * 4.0) as usize;
                let rise = n.unit() < 0.6;
                let step = n.range(0.07, 0.12);
                for k in 0..notes {
                    let f0 = base * (1.0 + 0.04 * k as f32);
                    let (a, z) = if rise { (f0 * 0.8, f0 * 1.25) } else { (f0 * 1.2, f0 * 0.85) };
                    b.tone(at + k as f32 * step, step * 0.8, Wave::Sine, a, z, 0.35 * n.range(0.5, 1.0), 0.005);
                }
                at += n.range(0.6, 2.2);
            }
            b.make_loop(fade);
            b.normalize(0.32);
        }
        Amb::Fire => {
            let (len, fade) = (3.5, 1.0);
            b = Buf::new(len + fade);
            let (mut lp, mut lp2) = (LowPass::default(), LowPass::default());
            b.add(0.0, len + fade, |t| lp2.run(lp.run(n.next(), 260.0), 260.0) * 5.0 * (0.8 + 0.2 * (t * 3.3).sin()));
            grains(&mut b, 0.0, len + fade, 30.0, 2600.0, 1.2, seed + 2);
            b.make_loop(fade);
            b.normalize(0.42);
        }
        Amb::Rain => {
            let (len, fade) = (3.5, 1.0);
            b = Buf::new(len + fade);
            let mut svf = Svf::default();
            let mut lp = LowPass::default();
            b.add(0.0, len + fade, |_| {
                let x = n.next();
                svf.run(x, 4500.0, 0.6).2 * 0.35 + lp.run(x, 700.0) * 0.6
            });
            grains(&mut b, 0.0, len + fade, 70.0, 3800.0, 0.35, seed + 2);
            b.make_loop(fade);
            b.normalize(0.38);
        }
        Amb::Swarm => {
            let (len, fade) = (3.0, 0.8);
            b = Buf::new(len + fade);
            let voices: Vec<(f32, f32, f32)> = (0..9).map(|_| (n.range(170.0, 270.0), n.range(5.0, 11.0), n.unit())).collect();
            let mut ps = vec![0.0f32; voices.len()];
            let mut svf = Svf::default();
            b.add(0.0, len + fade, |t| {
                let mut x = 0.0;
                for (p, &(f, wob, ph)) in ps.iter_mut().zip(&voices) {
                    let ff = f * (1.0 + 0.03 * (t * wob * TAU + ph * TAU).sin());
                    *p = (*p + ff / crate::synth::RATE).fract();
                    x += osc(Wave::Saw, *p) * (0.6 + 0.4 * (t * wob * 1.7 + ph * 9.0).sin());
                }
                svf.band(x, 650.0, 1.2) * 0.5
            });
            b.make_loop(fade);
            b.normalize(0.38);
        }
        Amb::Night => {
            let (len, fade) = (8.0, 1.0);
            b = Buf::new(len + fade);
            // a few crickets, each chirping in its own rhythm
            for c in 0..4 {
                let f = n.range(4200.0, 5600.0);
                let period = n.range(0.45, 0.8);
                let pulses = 2 + (n.unit() * 3.0) as usize;
                let vol = n.range(0.25, 0.5);
                let mut at = n.range(0.0, period);
                while at < len + fade - 0.2 {
                    if n.unit() < 0.85 {
                        for k in 0..pulses {
                            b.tone(at + k as f32 * 0.028, 0.02, Wave::Sine, f, f * 0.98, vol, 0.002);
                        }
                    }
                    at += period * (1.0 + 0.05 * c as f32);
                }
            }
            // an owl: two soft low hoots
            for (at, f) in [(2.6f32, 410.0f32), (3.05, 380.0)] {
                b.tone(at, 0.32, Wave::Sine, f, f * 0.94, 0.5, 0.06);
                b.tone(at, 0.3, Wave::Tri, f * 2.0, f * 1.9, 0.06, 0.06);
            }
            b.reverb(0.3, 1.2);
            b.make_loop(fade);
            b.normalize(0.3);
        }
    }
    b
}

fn note(inst: Inst, n: u8, seed: u32) -> Buf {
    let f = midi_hz(n);
    let dur = music::length(inst);
    let mut b = Buf::new(dur);
    match inst {
        Inst::Harp => {
            b.pluck(0.0, dur, f, 0.8, 0.35, seed);
            b.tone(0.0, dur * 0.8, Wave::Sine, f, f, 0.25, 0.004);
            b.reverb(0.22, 0.9);
            b.normalize(0.5);
        }
        Inst::Pad => {
            let mut ps = [0.0f32, 0.31, 0.67];
            let mut sub = 0.0f32;
            let (mut lp, mut lp2) = (LowPass::default(), LowPass::default());
            b.add(0.0, dur, |t| {
                let vib = 1.0 + 0.0025 * (t * 4.6 * TAU).sin();
                let mut x = 0.0;
                for (j, p) in ps.iter_mut().enumerate() {
                    let d = 1.0 + (j as f32 - 1.0) * 0.0045;
                    *p = (*p + f * d * vib / crate::synth::RATE).fract();
                    x += osc(Wave::Saw, *p);
                }
                sub = (sub + f * 0.5 / crate::synth::RATE).fract();
                let c = f * 2.5 + 400.0;
                (lp2.run(lp.run(x, c), c) * 0.5 + osc(Wave::Sine, sub) * 0.4) * swell(t, 1.1, 1.4, dur)
            });
            b.normalize(0.5);
        }
        Inst::Bass => {
            let mut p = 0.0f32;
            let mut lp = LowPass::default();
            b.add(0.0, dur, |t| {
                p = (p + f / crate::synth::RATE).fract();
                let x = osc(Wave::Sine, p) + 0.35 * osc(Wave::Tri, (p * 2.0).fract());
                lp.run(x, 600.0) * perc(t, 0.012, dur)
            });
            b.normalize(0.55);
        }
        Inst::Bell => {
            b.bell(0.0, dur * 0.9, f, 0.7);
            b.reverb(0.35, 1.1);
            b.normalize(0.4);
        }
        Inst::Drum => {
            drum(&mut b, 0.0, 1.0, 0.9, seed);
            b.normalize(0.6);
        }
        Inst::Rim => {
            b.hiss(0.0, 0.05, 1900.0, 1600.0, 2.0, 0.8, 0.0005, seed);
            b.tone(0.0, 0.05, Wave::Tri, 950.0, 720.0, 0.5, 0.0005);
            b.normalize(0.35);
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::RATE;

    #[test]
    fn every_sound_renders_audible_bounded_audio() {
        for id in catalogue().into_iter().chain(instrument_notes()) {
            let data = render(id);
            assert!(!data.is_empty(), "{id:?} is empty");
            assert!(data.iter().all(|s| s.is_finite()), "{id:?} has NaNs");
            let peak = data.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(peak > 0.1 && peak <= 0.75, "{id:?} peaks at {peak}");
            assert!(data.len() as f32 / RATE <= 13.0, "{id:?} is too long");
        }
    }

    #[test]
    fn the_mixer_can_decode_every_sound() {
        for id in [SoundId::Sfx(Sfx::Click, 0), SoundId::Loop(Amb::Ocean), SoundId::Note(Inst::Pad, 50)] {
            let data = render(id);
            let bytes = crate::synth::wav(&data);
            let mut reader = audrey::Reader::new(std::io::Cursor::new(bytes)).expect("readable");
            let d = reader.description();
            assert_eq!((d.channel_count(), d.sample_rate()), (1, 44100));
            let decoded: Vec<f32> = reader.samples::<f32>().map(Result::unwrap).collect();
            assert_eq!(decoded.len(), data.len());
            let err = decoded.iter().zip(&data).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
            assert!(err < 1e-3, "{id:?}: decoded off by {err}");
        }
    }

    #[test]
    fn the_catalogue_fits_in_memory() {
        // the mixer keeps every sound as stereo f32 samples; the music
        // thread keeps its notes as mono
        let secs: f32 = catalogue().into_iter().map(|id| render(id).len() as f32 / RATE).sum();
        let notes: f32 = instrument_notes().into_iter().map(|id| render(id).len() as f32 / RATE).sum();
        let mb = (secs * 8.0 + notes * 4.0) * RATE / 1e6;
        assert!(mb < 52.0, "{secs:.0} s of effects, {notes:.0} s of notes: {mb:.0} MB");
    }
}
