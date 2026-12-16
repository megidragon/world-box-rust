//! A tiny offline synthesizer. Every sound in Orbis is built here, sample by
//! sample, from oscillators, noise, filters and envelopes: there are no audio
//! files. The results are mono 16-bit WAV images ready for the mixer.

use std::f32::consts::{PI, TAU};

pub const RATE: f32 = 44100.0;

/// Number of samples in `secs` seconds.
pub fn samples(secs: f32) -> usize {
    (secs * RATE).round() as usize
}

/// A cheap deterministic noise source (xorshift).
#[derive(Clone)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Noise(seed.wrapping_mul(2_654_435_761).max(1))
    }

    /// White noise in [-1, 1).
    #[inline]
    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }

    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f32 {
        self.next() * 0.5 + 0.5
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave {
    Sine,
    Tri,
    Saw,
}

/// One period of `wave` at `phase` in [0, 1).
#[inline]
pub fn osc(wave: Wave, phase: f32) -> f32 {
    match wave {
        Wave::Sine => (phase * TAU).sin(),
        Wave::Tri => 1.0 - 4.0 * (phase - 0.5).abs(),
        Wave::Saw => 2.0 * phase - 1.0,
    }
}

/// Percussive envelope: linear attack, then an exponential decay that
/// reaches -60 dB at `dur`.
#[inline]
pub fn perc(t: f32, attack: f32, dur: f32) -> f32 {
    if t < 0.0 || t >= dur {
        0.0
    } else if t < attack {
        t / attack
    } else {
        (-6.9 * (t - attack) / (dur - attack).max(1e-4)).exp()
    }
}

/// Sustained envelope: linear attack, flat, linear release ending at `dur`.
#[inline]
pub fn swell(t: f32, attack: f32, release: f32, dur: f32) -> f32 {
    if t < 0.0 || t >= dur {
        0.0
    } else if t < attack {
        t / attack
    } else if t > dur - release {
        (dur - t) / release
    } else {
        1.0
    }
}

/// Frequency of a MIDI note.
pub fn midi_hz(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

/// One-pole low-pass filter.
#[derive(Clone, Copy, Default)]
pub struct LowPass {
    y: f32,
}

impl LowPass {
    #[inline]
    pub fn run(&mut self, x: f32, cutoff: f32) -> f32 {
        let k = 1.0 - (-TAU * cutoff / RATE).exp();
        self.y += k * (x - self.y);
        self.y
    }
}

/// Chamberlin state-variable filter; `run` returns (low, band, high).
#[derive(Clone, Copy, Default)]
pub struct Svf {
    low: f32,
    band: f32,
}

impl Svf {
    #[inline]
    pub fn run(&mut self, x: f32, cutoff: f32, q: f32) -> (f32, f32, f32) {
        let f = 2.0 * (PI * cutoff.min(RATE / 6.5) / RATE).sin();
        let damp = 1.0 / q.max(0.5);
        self.low += f * self.band;
        let high = x - self.low - damp * self.band;
        self.band += f * high;
        (self.low, self.band, high)
    }

    #[inline]
    pub fn band(&mut self, x: f32, cutoff: f32, q: f32) -> f32 {
        self.run(x, cutoff, q).1
    }
}

/// A sound being built: a mono sample buffer that voices are mixed into.
pub struct Buf {
    pub data: Vec<f32>,
}

impl Buf {
    pub fn new(secs: f32) -> Self {
        Buf { data: vec![0.0; samples(secs)] }
    }

    /// Mixes `f(t)` (t in seconds from `at`) for `dur` seconds.
    pub fn add(&mut self, at: f32, dur: f32, mut f: impl FnMut(f32) -> f32) {
        let start = samples(at.max(0.0));
        let end = (start + samples(dur)).min(self.data.len());
        for i in start..end {
            let t = (i - start) as f32 / RATE;
            self.data[i] += f(t);
        }
    }

    /// An oscillator gliding exponentially from `f0` to `f1` Hz, with a
    /// percussive envelope.
    #[allow(clippy::too_many_arguments)]
    pub fn tone(&mut self, at: f32, dur: f32, wave: Wave, f0: f32, f1: f32, vol: f32, attack: f32) {
        let mut phase = 0.0f32;
        let ratio = f1 / f0;
        self.add(at, dur, |t| {
            let f = f0 * ratio.powf(t / dur);
            phase = (phase + f / RATE).fract();
            osc(wave, phase) * vol * perc(t, attack, dur)
        });
    }

    /// Band-passed noise whose centre sweeps from `c0` to `c1` Hz, with a
    /// percussive envelope.
    #[allow(clippy::too_many_arguments)]
    pub fn hiss(&mut self, at: f32, dur: f32, c0: f32, c1: f32, q: f32, vol: f32, attack: f32, seed: u32) {
        let mut n = Noise::new(seed);
        let mut svf = Svf::default();
        let ratio = c1 / c0;
        self.add(at, dur, |t| {
            let c = c0 * ratio.powf(t / dur);
            svf.band(n.next(), c, q) * vol * perc(t, attack, dur)
        });
    }

    /// Low-passed noise: rumbles, thuds and roars.
    #[allow(clippy::too_many_arguments)]
    pub fn rumble(&mut self, at: f32, dur: f32, cutoff: f32, vol: f32, attack: f32, seed: u32) {
        let mut n = Noise::new(seed);
        let (mut a, mut b) = (LowPass::default(), LowPass::default());
        // two poles, and a gain that makes up for the lost energy
        let gain = (2200.0 / cutoff).sqrt().min(12.0);
        self.add(at, dur, |t| b.run(a.run(n.next(), cutoff), cutoff) * gain * vol * perc(t, attack, dur));
    }

    /// A plucked string (Karplus-Strong, tuned with an all-pass filter):
    /// harps, twangs.
    pub fn pluck(&mut self, at: f32, dur: f32, freq: f32, vol: f32, bright: f32, seed: u32) {
        let total = samples(dur);
        // the averaging filter delays half a sample; the rest is a whole
        // delay line plus a fraction made by the all-pass
        let d = (RATE / freq - 0.5).max(2.2);
        let mut whole = d.floor() as usize;
        let mut frac = d - whole as f32;
        if frac < 0.1 {
            whole -= 1;
            frac += 1.0;
        }
        let c = (1.0 - frac) / (1.0 + frac);
        let loss = (-6.9 / (dur * freq)).exp();
        // the pluck: one period of filtered noise
        let mut n = Noise::new(seed);
        let mut lp = LowPass::default();
        let mut burst: Vec<f32> = (0..=whole).map(|_| lp.run(n.next(), 800.0 + 7000.0 * bright)).collect();
        let mean = burst.iter().sum::<f32>() / burst.len() as f32;
        burst.iter_mut().for_each(|s| *s -= mean);
        let peak = burst.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
        burst.iter_mut().for_each(|s| *s /= peak);
        let mut y = vec![0.0f32; total];
        let (mut ax, mut ay) = (0.0f32, 0.0f32);
        for k in 0..total {
            let mut v = burst.get(k).copied().unwrap_or(0.0);
            if k > whole {
                let avg = 0.5 * (y[k - whole] + y[k - whole - 1]);
                let ap = c * avg + ax - c * ay;
                ax = avg;
                ay = ap;
                v += ap * loss;
            }
            y[k] = v;
        }
        let mut k = 0;
        self.add(at, dur, |t| {
            let out = y.get(k).copied().unwrap_or(0.0);
            k += 1;
            out * vol * swell(t, 0.002, 0.05, dur)
        });
    }

    /// An FM bell: inharmonic, long, shimmering.
    pub fn bell(&mut self, at: f32, dur: f32, freq: f32, vol: f32) {
        let (mut pc, mut pm) = (0.0f32, 0.0f32);
        self.add(at, dur, |t| {
            pm = (pm + freq * 1.4 / RATE).fract();
            let index = 2.2 * perc(t, 0.001, dur * 0.5);
            pc = (pc + freq / RATE).fract();
            ((pc + index * (pm * TAU).sin() / TAU).fract() * TAU).sin() * vol * perc(t, 0.003, dur)
        });
    }

    /// Scales to the given peak.
    pub fn normalize(&mut self, peak: f32) {
        let max = self.data.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        if max > 1e-6 {
            let k = peak / max;
            self.data.iter_mut().for_each(|s| *s *= k);
        }
    }

    /// Fades in and out over a few milliseconds so nothing clicks.
    pub fn declick(&mut self) {
        let n = samples(0.004).min(self.data.len() / 2);
        let len = self.data.len();
        for i in 0..n {
            let k = i as f32 / n as f32;
            self.data[i] *= k;
            self.data[len - 1 - i] *= k;
        }
    }

    /// Small room reverb (Schroeder: four combs, two all-passes).
    pub fn reverb(&mut self, mix: f32, size: f32) {
        const COMBS: [usize; 4] = [1116, 1188, 1277, 1356];
        const PASSES: [usize; 2] = [556, 441];
        let mut wet = vec![0.0f32; self.data.len()];
        for d in COMBS {
            let d = ((d as f32) * size) as usize;
            let mut line = vec![0.0f32; d];
            let (mut k, mut damp) = (0usize, 0.0f32);
            for (i, &x) in self.data.iter().enumerate() {
                let y = line[k];
                damp = y * 0.6 + damp * 0.4;
                line[k] = x + damp * 0.8;
                k = (k + 1) % d;
                wet[i] += y * 0.25;
            }
        }
        for d in PASSES {
            let mut line = vec![0.0f32; d];
            let mut k = 0usize;
            for s in wet.iter_mut() {
                let y = line[k];
                line[k] = *s + y * 0.5;
                *s = y - *s * 0.5;
                k = (k + 1) % d;
            }
        }
        for (s, w) in self.data.iter_mut().zip(wet) {
            *s = *s * (1.0 - mix * 0.5) + w * mix;
        }
    }

    /// Makes the buffer loop seamlessly: the extra `fade` seconds at the end
    /// are blended into the beginning, then dropped.
    pub fn make_loop(&mut self, fade: f32) {
        let n = samples(fade).min(self.data.len() / 2);
        let body = self.data.len() - n;
        for i in 0..n {
            let k = i as f32 / n as f32;
            // equal-power crossfade
            let (a, b) = ((k * PI / 2.0).sin(), (k * PI / 2.0).cos());
            self.data[i] = self.data[i] * a + self.data[body + i] * b;
        }
        self.data.truncate(body);
    }
}

/// Encodes mono samples as a 16-bit PCM WAV image.
pub fn wav(data: &[f32]) -> Vec<u8> {
    wav_at(data, RATE as u32)
}

/// Halves the sample rate (averaging pairs, a gentle anti-alias filter).
pub fn halve(data: &[f32]) -> Vec<f32> {
    data.chunks(2).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect()
}

/// Encodes mono samples at `rate` Hz as a 16-bit PCM WAV image.
pub fn wav_at(data: &[f32], rate: u32) -> Vec<u8> {
    let bytes = data.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&bytes.to_le_bytes());
    for &s in data {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_well_formed() {
        let w = wav(&[0.0, 0.5, -0.5, 1.0]);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()), 8);
        assert_eq!(i16::from_le_bytes(w[46..48].try_into().unwrap()), 16383);
        assert_eq!(i16::from_le_bytes(w[50..52].try_into().unwrap()), 32767);
    }

    #[test]
    fn plucked_strings_are_in_tune() {
        // the strongest autocorrelation near the expected period
        for note in [62u8, 69, 81] {
            let f = midi_hz(note);
            let mut b = Buf::new(0.5);
            b.pluck(0.0, 0.5, f, 1.0, 0.3, 3);
            let x = &b.data[samples(0.05)..samples(0.35)];
            let expect = RATE / f;
            let lo = (expect * 0.8) as usize;
            let hi = (expect * 1.25) as usize;
            let corr = |lag: usize| x.iter().zip(&x[lag..]).map(|(a, b)| a * b).sum::<f32>();
            let best = (lo..=hi).max_by(|&a, &b| corr(a).total_cmp(&corr(b))).unwrap();
            // refine between samples with a parabola
            let (y0, y1, y2) = (corr(best - 1), corr(best), corr(best + 1));
            let period = best as f32 + 0.5 * (y0 - y2) / (y0 - 2.0 * y1 + y2);
            let measured = RATE / period;
            assert!((measured / f - 1.0).abs() < 0.012, "note {note}: {measured} Hz, wanted {f}");
        }
    }

    #[test]
    fn loops_join_without_a_jump() {
        let mut b = Buf::new(2.5);
        b.rumble(0.0, 2.5, 400.0, 1.0, 0.0, 9);
        // a flat envelope for the loop body
        let mut flat = Buf::new(2.5);
        let mut lp = LowPass::default();
        let mut n = Noise::new(4);
        flat.add(0.0, 2.5, |_| lp.run(n.next(), 300.0) * 8.0);
        flat.make_loop(0.5);
        assert_eq!(flat.data.len(), samples(2.0));
        let first = flat.data[0];
        let last = *flat.data.last().unwrap();
        let step = flat.data.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        assert!((first - last).abs() <= step * 1.5, "seam {first} vs {last}, largest step {step}");
    }

    #[test]
    fn reverb_and_normalize_stay_finite_and_bounded() {
        let mut b = Buf::new(1.0);
        b.bell(0.0, 0.8, 880.0, 1.0);
        b.reverb(0.4, 1.0);
        b.normalize(0.9);
        b.declick();
        assert!(b.data.iter().all(|s| s.is_finite() && s.abs() <= 0.9001));
        assert!(b.data.iter().any(|s| s.abs() > 0.5));
    }
}
