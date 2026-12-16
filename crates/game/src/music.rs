//! Generative music. A small composer writes the score one eighth note at a
//! time: chord progressions, a harp melody built from short motifs, pads,
//! bass and, when blood is being shed, drums. The mood follows the world:
//! calm in peace, tense in battle, sombre in hard eras and disasters.
//! Pieces come and go with silences in between.

use std::collections::HashMap;

use crate::synth::{self, Noise};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Inst {
    Harp,
    Pad,
    Bass,
    Bell,
    Drum,
    Rim,
}

impl Inst {
    pub const ALL: [Inst; 6] = [Inst::Harp, Inst::Pad, Inst::Bass, Inst::Bell, Inst::Drum, Inst::Rim];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Calm,
    Tense,
    Somber,
}

impl Mood {
    pub fn from_u8(v: u8) -> Mood {
        match v {
            1 => Mood::Tense,
            2 => Mood::Somber,
            _ => Mood::Calm,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Note {
    pub inst: Inst,
    pub midi: u8,
    pub vol: f32,
}

/// MIDI pitch class of the key note (D).
const KEY: u8 = 2;
/// Pitch classes, as semitones above the key note, that each instrument
/// may be asked for: chords use all of them, melodies the moods' scales,
/// bass and bells only chord roots.
fn pitches(inst: Inst) -> &'static [u8] {
    match inst {
        Inst::Pad => &[0, 2, 3, 4, 5, 7, 8, 9, 10],
        Inst::Harp => &[0, 2, 3, 4, 5, 7, 9, 10],
        _ => &[0, 5, 7, 8, 9, 10],
    }
}

fn degree(midi: u8) -> u8 {
    (midi + 12 - KEY) % 12
}

fn range(inst: Inst) -> (u8, u8) {
    match inst {
        Inst::Harp => (62, 81),
        Inst::Pad => (50, 61),
        Inst::Bass => (38, 49),
        Inst::Bell => (74, 85),
        Inst::Drum | Inst::Rim => (0, 0),
    }
}

/// Every note an instrument may be asked to play (and so is rendered).
pub fn notes(inst: Inst) -> Vec<u8> {
    let (lo, hi) = range(inst);
    if hi == 0 {
        return vec![0];
    }
    (lo..=hi).filter(|&m| pitches(inst).contains(&degree(m))).collect()
}

/// Length of each rendered note, in seconds.
pub fn length(inst: Inst) -> f32 {
    match inst {
        Inst::Harp => 1.5,
        Inst::Pad => 3.0,
        Inst::Bass => 1.8,
        Inst::Bell => 2.0,
        Inst::Drum => 0.6,
        Inst::Rim => 0.08,
    }
}

/// A chord as pitch classes above the key note, root first.
type Chord = [u8; 3];

struct MoodDef {
    /// Length of a bar (eight steps) in mixer buffers; see `step_samples`.
    bar: usize,
    /// Melody scale.
    scale: &'static [u8],
    progressions: &'static [[Chord; 4]],
    /// Share of steps that carry a melody note.
    density: f32,
    drums: bool,
    /// Chance of a bell on each new chord.
    bell: f32,
}

const I: Chord = [0, 4, 7];
const VI: Chord = [9, 0, 4];
const IV: Chord = [5, 9, 0];
const VSUS: Chord = [7, 0, 2];
const MI: Chord = [0, 3, 7];
const BVI: Chord = [8, 0, 3];
const BVII: Chord = [10, 2, 5];
const MIV: Chord = [5, 8, 0];
const MV: Chord = [7, 10, 2];

fn def(m: Mood) -> MoodDef {
    match m {
        Mood::Calm => MoodDef {
            bar: 31,
            scale: &[0, 2, 4, 7, 9],
            progressions: &[[I, VI, IV, I], [I, IV, VI, VSUS], [VI, IV, I, VSUS], [I, VSUS, VI, IV]],
            density: 0.42,
            drums: false,
            bell: 0.15,
        },
        Mood::Tense => MoodDef {
            bar: 25,
            scale: &[0, 3, 5, 7, 10],
            progressions: &[[MI, BVI, BVII, MI], [MI, MIV, BVI, MV], [MI, BVII, BVI, BVII], [BVI, BVII, MI, MI]],
            density: 0.34,
            drums: true,
            bell: 0.0,
        },
        Mood::Somber => MoodDef {
            bar: 39,
            scale: &[0, 2, 3, 7, 9],
            progressions: &[[MI, IV, MI, BVII], [MI, BVII, IV, MI], [MI, MV, IV, MI]],
            density: 0.2,
            drums: false,
            bell: 0.55,
        },
    }
}

/// Steps per bar, per chord (two bars) and per phrase (four chords).
/// Everything, silences included, is a whole number of chords.
pub const BAR: u32 = 8;
pub const CHORD: u32 = 16;
const PHRASE: u32 = 64;

pub struct Composer {
    rng: Noise,
    mood: Mood,
    want: Mood,
    /// Step within the phrase.
    step: u32,
    /// Phrases left in this piece.
    phrases: u32,
    /// Silent steps left before the next piece.
    rest: u32,
    prog: [Chord; 4],
    /// Two bars of rhythm and melodic motion, repeated with variations.
    motif: [Option<i8>; 16],
    /// Index into the melody ladder.
    pos: i32,
}

impl Composer {
    pub fn new(seed: u32) -> Self {
        let mut c = Composer {
            rng: Noise::new(seed),
            mood: Mood::Calm,
            want: Mood::Calm,
            step: 0,
            phrases: 0,
            rest: CHORD,
            prog: [I; 4],
            motif: [None; 16],
            pos: 4,
        };
        c.new_phrase();
        c
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// The mood to move to; it takes over at the next chord.
    pub fn set_mood(&mut self, m: Mood) {
        self.want = m;
    }

    /// Samples (at `RATE`) between two calls to `tick`.
    pub fn step_samples(&self) -> usize {
        step_samples(self.mood)
    }

    #[cfg(test)]
    pub fn resting(&self) -> bool {
        self.rest > 0
    }

    /// Notes of the melody's current scale, low to high.
    fn ladder(&self) -> Vec<u8> {
        let scale = def(self.mood).scale;
        notes(Inst::Harp).into_iter().filter(|&m| scale.contains(&degree(m))).collect()
    }

    fn new_phrase(&mut self) {
        let d = def(self.mood);
        self.prog = d.progressions[(self.rng.unit() * d.progressions.len() as f32) as usize % d.progressions.len()];
        for k in 0..16 {
            let strong = k % 4 == 0;
            let p = if k == 0 { 1.0 } else if strong { d.density * 1.5 } else { d.density };
            self.motif[k] = (self.rng.unit() < p).then(|| {
                let r = self.rng.unit();
                if r < 0.35 {
                    1
                } else if r < 0.7 {
                    -1
                } else if r < 0.82 {
                    2
                } else if r < 0.94 {
                    -2
                } else {
                    0
                }
            });
        }
    }

    fn new_piece(&mut self) {
        self.phrases = 2 + (self.rng.unit() * 3.0) as u32;
        self.step = 0;
        self.mood = self.want;
        self.new_phrase();
    }

    /// The notes that start now; call every `step_samples`.
    pub fn tick(&mut self) -> Vec<Note> {
        let mut out = Vec::new();
        if self.rest > 0 {
            self.rest -= 1;
            if self.rest == 0 {
                self.new_piece();
            }
            return out;
        }
        if self.step % CHORD == 0 && self.want != self.mood {
            // change mood at the chord: start a fresh phrase in the new key
            self.mood = self.want;
            self.step = 0;
            self.new_phrase();
        }
        let d = def(self.mood);
        let s = self.step;
        let chord = self.prog[(s / CHORD) as usize % 4];
        let in_chord = s % CHORD;

        // pads: the chord, voiced in one octave
        if in_chord == 0 || in_chord == 8 {
            let vol = if in_chord == 0 { 0.26 } else { 0.17 };
            for pc in chord {
                out.push(Note { inst: Inst::Pad, midi: place(Inst::Pad, pc), vol });
            }
        }
        // bass on the root
        let bass_steps: &[u32] = match self.mood {
            Mood::Calm => &[0, 8],
            Mood::Tense => &[0, 6, 8, 14],
            Mood::Somber => &[0],
        };
        if bass_steps.contains(&in_chord) {
            let vol = if in_chord == 0 { 0.5 } else { 0.36 };
            out.push(Note { inst: Inst::Bass, midi: place(Inst::Bass, chord[0]), vol });
        }
        if in_chord == 0 && self.rng.unit() < d.bell {
            out.push(Note { inst: Inst::Bell, midi: place(Inst::Bell, chord[0]), vol: 0.3 });
        }
        if d.drums {
            let bar = s % 8;
            match bar {
                0 => out.push(Note { inst: Inst::Drum, midi: 0, vol: 0.55 }),
                3 | 6 => out.push(Note { inst: Inst::Drum, midi: 0, vol: 0.34 }),
                4 if self.rng.unit() < 0.6 => out.push(Note { inst: Inst::Rim, midi: 0, vol: 0.22 }),
                _ => {}
            }
        }

        // the melody: motif, motif again, a variation, then a cadence
        let ladder = self.ladder();
        let k = (s % 16) as usize;
        let section = s / 16;
        let mut step = self.motif[k];
        if section == 2 && self.rng.unit() < 0.25 {
            step = if step.is_some() { None } else { Some(if self.rng.unit() < 0.5 { 1 } else { -1 }) };
        }
        if section == 3 && k >= 8 {
            // land on the key note and let it ring
            step = None;
            if k == 8 {
                let target = nearest(&ladder, self.pos, |m| degree(m) == 0);
                self.pos = target;
                out.push(Note { inst: Inst::Harp, midi: ladder[target as usize], vol: 0.5 });
            }
        }
        if let Some(dv) = step {
            let mut pos = (self.pos + dv as i32).clamp(0, ladder.len() as i32 - 1);
            if k % 4 == 0 {
                pos = nearest(&ladder, pos, |m| chord.contains(&degree(m)));
            }
            // drift back towards the middle of the range
            let mid = ladder.len() as i32 / 2;
            if (pos - mid).abs() > 4 && self.rng.unit() < 0.4 {
                pos += (mid - pos).signum();
            }
            self.pos = pos;
            let accent = if k % 4 == 0 { 0.52 } else { 0.4 };
            out.push(Note { inst: Inst::Harp, midi: ladder[pos as usize], vol: accent * self.rng.range(0.85, 1.1) });
        }

        self.step += 1;
        if self.step >= PHRASE {
            self.step = 0;
            self.phrases = self.phrases.saturating_sub(1);
            if self.phrases == 0 {
                // a silence of 20 to 45 seconds, in whole chords
                let step = step_samples(self.mood) as f32 / RATE;
                let chords = (self.rng.range(20.0, 45.0) / (step * CHORD as f32)).ceil() as u32;
                self.rest = chords.max(1) * CHORD;
            } else {
                self.new_phrase();
            }
        }
        out
    }
}

/// Sample rate of the mixed music: half the effects' rate, so a chunk is
/// cheap to hand to the mixer (the instruments are mellow anyway).
pub const RATE: f32 = synth::RATE / 2.0;

/// The mixer (quad-snd) takes new sounds only between its buffers of 4096
/// frames at 44.1 kHz, 2048 at our rate. A bar lasts a whole number of
/// them, so a bar sent on time starts exactly where the last one ends.
const MIXER_BUFFER: usize = 2048;

fn step_samples(m: Mood) -> usize {
    def(m).bar * MIXER_BUFFER / BAR as usize
}

/// One bar of music.
pub struct Chunk {
    /// None when there is nothing to hear.
    pub samples: Option<Vec<f32>>,
    /// Exact length, in seconds: the next bar follows right after.
    pub secs: f32,
    pub mood: Mood,
    /// No new notes (the music is resting, or only echoes remain).
    pub resting: bool,
}

/// Gentle limiter: transparent below 0.6, never above 0.85.
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.6 { x } else { x.signum() * (0.6 + 0.25 * ((a - 0.6) / 0.25).tanh()) }
}

/// Composes the next bar and mixes it, sample-exact, from notes rendered
/// at `RATE`. Notes still ringing at the bar's end are kept in `overhang`
/// and mixed into the next bar.
pub fn render_bar(c: &mut Composer, notes: &HashMap<(Inst, u8), Vec<f32>>, overhang: &mut Vec<f32>) -> Chunk {
    let mut first = None;
    let mut score = Vec::new();
    for k in 0..BAR as usize {
        let played = c.tick();
        // the mood may switch on the first step only, so read the tempo then
        let (step, _) = *first.get_or_insert((c.step_samples(), c.mood()));
        score.extend(played.into_iter().map(|n| (k * step, n)));
    }
    let (step, mood) = first.unwrap_or((step_samples(Mood::Calm), Mood::Calm));
    let len = step * BAR as usize;
    let resting = score.is_empty();
    let need = score.iter().filter_map(|(t, n)| notes.get(&(n.inst, n.midi)).map(|s| t + s.len())).fold(len.max(overhang.len()), usize::max);
    let mut out = std::mem::take(overhang);
    out.resize(need, 0.0);
    for (t, n) in score {
        let Some(src) = notes.get(&(n.inst, n.midi)) else { continue };
        for (o, s) in out[t..].iter_mut().zip(src) {
            *o += s * n.vol;
        }
    }
    *overhang = out.split_off(len);
    if overhang.iter().all(|s| s.abs() < 1e-4) {
        overhang.clear();
    }
    let silent = out.iter().all(|s| s.abs() < 1e-4);
    out.iter_mut().for_each(|s| *s = soft(*s));
    Chunk { samples: (!silent).then_some(out), secs: len as f32 / RATE, mood, resting }
}

/// The note of pitch class `pc` within an instrument's range.
fn place(inst: Inst, pc: u8) -> u8 {
    let (lo, _) = range(inst);
    (lo..lo + 12).find(|&m| degree(m) == pc).unwrap_or(lo)
}

/// Index of the ladder note closest to `from` that satisfies `ok`.
fn nearest(ladder: &[u8], from: i32, ok: impl Fn(u8) -> bool) -> i32 {
    (0..ladder.len() as i32)
        .filter(|&i| ok(ladder[i as usize]))
        .min_by_key(|&i| ((i - from).abs(), i))
        .unwrap_or(from.clamp(0, ladder.len() as i32 - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_note_played_is_rendered() {
        for mood in [Mood::Calm, Mood::Tense, Mood::Somber] {
            let mut c = Composer::new(7);
            c.set_mood(mood);
            for _ in 0..20_000 {
                for n in c.tick() {
                    assert!(notes(n.inst).contains(&n.midi), "{mood:?}: {n:?} was never rendered");
                    assert!(n.vol > 0.0 && n.vol < 1.0);
                }
            }
        }
    }

    #[test]
    fn melodies_stay_in_the_mood_s_scale() {
        for mood in [Mood::Calm, Mood::Tense, Mood::Somber] {
            let mut c = Composer::new(11);
            c.set_mood(mood);
            let scale = def(mood).scale;
            let mut harp = 0;
            for _ in 0..5_000 {
                for n in c.tick().into_iter().filter(|n| n.inst == Inst::Harp) {
                    if c.mood() == mood {
                        assert!(scale.contains(&degree(n.midi)) || def(mood).progressions.iter().flatten().any(|ch| ch.contains(&degree(n.midi))));
                        harp += 1;
                    }
                }
            }
            assert!(harp > 200, "{mood:?}: only {harp} melody notes");
        }
    }

    #[test]
    fn pieces_alternate_with_silence() {
        let mut c = Composer::new(3);
        let (mut silent, mut busy) = (0, 0);
        for _ in 0..20_000 {
            if c.resting() {
                silent += 1;
            } else {
                busy += 1;
            }
            c.tick();
        }
        assert!(silent > 2_000 && busy > silent, "silent {silent}, busy {busy}");
    }

    #[test]
    fn bars_are_seamless_and_never_clip() {
        let notes: HashMap<(Inst, u8), Vec<f32>> = Inst::ALL
            .iter()
            .flat_map(|&i| notes(i).into_iter().map(move |n| ((i, n), vec![0.5f32; (length(i) * RATE) as usize])))
            .collect();
        let mut c = Composer::new(9);
        let mut overhang = Vec::new();
        let (mut sound, mut quiet) = (0, 0);
        for k in 0..240 {
            c.set_mood([Mood::Calm, Mood::Tense, Mood::Somber][k / 80]);
            let ch = render_bar(&mut c, &notes, &mut overhang);
            // a whole number of mixer buffers, at the mood's tempo
            let len = (ch.secs * RATE).round() as usize;
            assert_eq!(len, step_samples(ch.mood) * BAR as usize);
            assert_eq!(len % MIXER_BUFFER, 0);
            match ch.samples {
                Some(s) => {
                    sound += 1;
                    assert_eq!(s.len(), len);
                    assert!(s.iter().all(|v| v.abs() <= 0.85));
                }
                None => quiet += 1,
            }
        }
        assert!(sound > 80 && quiet > 0, "{sound} with music, {quiet} silent");
    }

    #[test]
    fn echoes_carry_into_the_next_bar() {
        let mut notes: HashMap<(Inst, u8), Vec<f32>> = HashMap::new();
        for i in Inst::ALL {
            for n in super::notes(i) {
                notes.insert((i, n), vec![0.1; (length(i) * RATE) as usize]);
            }
        }
        let mut c = Composer::new(1);
        let mut overhang = Vec::new();
        // skip the opening silence, then the first bar starts the pads
        while render_bar(&mut c, &notes, &mut overhang).resting {}
        assert!(!overhang.is_empty(), "pads ring past the bar");
        let next = render_bar(&mut c, &notes, &mut overhang).samples.expect("sound");
        assert!(next[0] > 0.0);
    }

    #[test]
    fn the_mood_changes_on_a_chord() {
        let mut c = Composer::new(5);
        while c.resting() {
            c.tick();
        }
        for _ in 0..5 {
            c.tick();
        }
        c.set_mood(Mood::Tense);
        let mut waited = 0;
        while c.mood() != Mood::Tense {
            c.tick();
            waited += 1;
            assert!(waited <= 1000, "never switched");
        }
        let drums = (0..64).flat_map(|_| c.tick()).filter(|n| n.inst == Inst::Drum).count();
        assert!(drums > 0 || c.resting());
    }
}
